use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, invalid_column, parse_uuid};
use crate::domain::{
    agent::{Agent, AgentId, AgentProfile, Outfit, Provider},
    chat::ContextLimit,
    project::ProjectId,
    repositories::{AgentRepository, RepositoryError},
};

impl AgentRepository for SqliteDatabase {
    fn save(&self, agent: &Agent) -> Result<(), RepositoryError> {
        let profile = agent.profile();
        self.connection().execute(
            "INSERT INTO agents
                 (id, project_id, name, role_title, instructions, outfit, provider, reports_to,
                  context_limit_tokens)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT (id) DO UPDATE SET
                 name = excluded.name,
                 role_title = excluded.role_title,
                 instructions = excluded.instructions,
                 outfit = excluded.outfit,
                 provider = excluded.provider,
                 reports_to = excluded.reports_to,
                 context_limit_tokens = excluded.context_limit_tokens",
            params![
                agent.id().0.to_string(),
                agent.project_id().0.to_string(),
                profile.name,
                profile.role_title,
                profile.instructions,
                outfit_text(profile.outfit),
                provider_text(profile.provider),
                agent.reports_to().map(|id| id.0.to_string()),
                profile.context_limit.tokens().cast_signed(),
            ],
        )?;
        Ok(())
    }

    fn find(&self, id: AgentId) -> Result<Option<Agent>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT id, project_id, name, role_title, instructions, outfit, provider, reports_to,
                        context_limit_tokens
                 FROM agents WHERE id = ?1",
                [id.0.to_string()],
                read_agent,
            )
            .optional()?)
    }

    fn list_by_project(&self, project_id: ProjectId) -> Result<Vec<Agent>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT id, project_id, name, role_title, instructions, outfit, provider, reports_to,
                        context_limit_tokens
             FROM agents WHERE project_id = ?1 ORDER BY created_at, rowid",
        )?;
        let agents = statement
            .query_map([project_id.0.to_string()], read_agent)?
            .collect::<Result<_, _>>()?;
        Ok(agents)
    }
}

fn read_agent(row: &Row) -> rusqlite::Result<Agent> {
    let id: String = row.get(0)?;
    let project_id: String = row.get(1)?;
    let outfit: String = row.get(5)?;
    let provider: String = row.get(6)?;
    let reports_to: Option<String> = row.get(7)?;
    let context_limit: i64 = row.get(8)?;
    let profile = AgentProfile {
        name: row.get(2)?,
        role_title: row.get(3)?,
        instructions: row.get(4)?,
        outfit: parse_outfit(&outfit)
            .ok_or_else(|| invalid_column(5, format!("unknown outfit: {outfit}")))?,
        provider: parse_provider(&provider)
            .ok_or_else(|| invalid_column(6, format!("unknown provider: {provider}")))?,
        context_limit: ContextLimit::new(context_limit.cast_unsigned())
            .map_err(|error| invalid_column(8, error))?,
    };
    let reports_to = reports_to
        .map(|id| parse_uuid(7, &id).map(AgentId))
        .transpose()?;
    Ok(Agent::restore(
        AgentId(parse_uuid(0, &id)?),
        ProjectId(parse_uuid(1, &project_id)?),
        profile,
        reports_to,
    ))
}

fn outfit_text(outfit: Outfit) -> &'static str {
    match outfit {
        Outfit::Leader => "leader",
        Outfit::Dev => "dev",
        Outfit::Qa => "qa",
        Outfit::Designer => "designer",
    }
}

fn parse_outfit(value: &str) -> Option<Outfit> {
    match value {
        "leader" => Some(Outfit::Leader),
        "dev" => Some(Outfit::Dev),
        "qa" => Some(Outfit::Qa),
        "designer" => Some(Outfit::Designer),
        _ => None,
    }
}

pub(super) fn provider_text(provider: Provider) -> &'static str {
    match provider {
        Provider::Claude => "claude",
        Provider::Antigravity => "antigravity",
    }
}

pub(super) fn parse_provider(value: &str) -> Option<Provider> {
    match value {
        "claude" => Some(Provider::Claude),
        "antigravity" => Some(Provider::Antigravity),
        _ => None,
    }
}
