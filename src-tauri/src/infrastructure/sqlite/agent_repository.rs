use rusqlite::{Connection, OptionalExtension, Row, params};

use super::{SqliteDatabase, invalid_column, parse_uuid};
use crate::domain::{
    agent::{Agent, AgentId, AgentProfile, ModelChoice, Provider},
    outfit::Outfit,
    repositories::{AgentRepository, RepositoryError},
    team::TeamId,
    gender::Gender,
    voice::Voice,
};

impl AgentRepository for SqliteDatabase {
    fn save(&self, agent: &Agent) -> Result<(), RepositoryError> {
        Ok(save_agent(&self.connection(), agent)?)
    }

    fn save_all(&self, agents: &[Agent]) -> Result<(), RepositoryError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        // Someone may come before their manager in the list.
        transaction.pragma_update(None, "defer_foreign_keys", true)?;
        for agent in agents {
            save_agent(&transaction, agent)?;
        }
        Ok(transaction.commit()?)
    }

    fn find(&self, id: AgentId) -> Result<Option<Agent>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT id, team_id, name, role_title, instructions, outfit, provider, reports_to,
                        model, effort, voice, area, gender
                 FROM agents WHERE id = ?1",
                [id.0.to_string()],
                read_agent,
            )
            .optional()?)
    }

    fn find_ceo(&self) -> Result<Option<Agent>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT id, team_id, name, role_title, instructions, outfit, provider, reports_to,
                        model, effort, voice, area, gender
                 FROM agents WHERE team_id IS NULL",
                [],
                read_agent,
            )
            .optional()?)
    }

    fn list_by_team(&self, team_id: TeamId) -> Result<Vec<Agent>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT id, team_id, name, role_title, instructions, outfit, provider, reports_to,
                        model, effort, voice, area, gender
             FROM agents WHERE team_id = ?1 ORDER BY created_at, rowid",
        )?;
        let agents = statement
            .query_map([team_id.0.to_string()], read_agent)?
            .collect::<Result<_, _>>()?;
        Ok(agents)
    }
}

fn save_agent(connection: &Connection, agent: &Agent) -> rusqlite::Result<()> {
    let profile = agent.profile();
    connection.execute(
        "INSERT INTO agents
                 (id, team_id, name, role_title, instructions, outfit, provider, reports_to,
                  model, effort, voice, area, gender)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
             ON CONFLICT (id) DO UPDATE SET
                 name = excluded.name,
                 role_title = excluded.role_title,
                 instructions = excluded.instructions,
                 outfit = excluded.outfit,
                 provider = excluded.provider,
                 reports_to = excluded.reports_to,
                 model = excluded.model,
                 effort = excluded.effort,
                 voice = excluded.voice,
                 area = excluded.area,
                 gender = excluded.gender",
        params![
            agent.id().0.to_string(),
            agent.team_id().map(|id| id.0.to_string()),
            profile.name,
            profile.role_title,
            profile.instructions,
            profile.outfit.map(Outfit::key),
            provider_text(profile.provider),
            agent.reports_to().map(|id| id.0.to_string()),
            profile.model.as_ref().map(|choice| &choice.model),
            profile
                .model
                .as_ref()
                .and_then(|choice| choice.effort.as_ref()),
            profile.voice.map(voice_text),
            profile.area,
            profile.gender.map(gender_text),
        ],
    )?;
    Ok(())
}

fn read_agent(row: &Row) -> rusqlite::Result<Agent> {
    let id: String = row.get(0)?;
    let team_id: Option<String> = row.get(1)?;
    let reports_to: Option<String> = row.get(7)?;
    let model: Option<String> = row.get(8)?;
    let effort: Option<String> = row.get(9)?;
    let outfit: Option<String> = row.get(5)?;
    let outfit = outfit
        .map(|key| {
            Outfit::parse(&key).ok_or_else(|| invalid_column(5, format!("unknown outfit: {key}")))
        })
        .transpose()?;
    let voice: Option<String> = row.get(10)?;
    let voice = voice
        .map(|voice| {
            Voice::ALL
                .into_iter()
                .find(|known| voice_text(*known) == voice)
                .ok_or_else(|| invalid_column(10, format!("unknown voice: {voice}")))
        })
        .transpose()?;
    let gender: Option<String> = row.get(12)?;
    let gender = gender
        .map(|gender| {
            Gender::ALL
                .into_iter()
                .find(|known| gender_text(*known) == gender)
                .ok_or_else(|| invalid_column(12, format!("unknown gender: {gender}")))
        })
        .transpose()?;
    let profile = AgentProfile {
        name: row.get(2)?,
        role_title: row.get(3)?,
        area: row.get(11)?,
        instructions: row.get(4)?,
        outfit,
        provider: read_provider(row, 6)?,
        model: model.map(|model| ModelChoice { model, effort }),
        voice,
        gender,
    };
    let team_id = team_id
        .map(|id| parse_uuid(1, &id).map(TeamId))
        .transpose()?;
    let reports_to = reports_to
        .map(|id| parse_uuid(7, &id).map(AgentId))
        .transpose()?;
    Ok(Agent::restore(
        AgentId(parse_uuid(0, &id)?),
        team_id,
        profile,
        reports_to,
    ))
}

fn gender_text(gender: Gender) -> &'static str {
    match gender {
        Gender::Female => "female",
        Gender::Male => "male",
    }
}

fn voice_text(voice: Voice) -> &'static str {
    match voice {
        Voice::Cadu => "cadu",
        Voice::CaduHigh => "cadu-high",
        Voice::Faber => "faber",
        Voice::FaberHigh => "faber-high",
        Voice::Jeff => "jeff",
        Voice::JeffLow => "jeff-low",
        Voice::Edresson => "edresson",
        Voice::EdressonHigh => "edresson-high",
    }
}

pub(super) fn read_provider(row: &Row, column: usize) -> rusqlite::Result<Provider> {
    let provider: String = row.get(column)?;
    parse_provider(&provider)
        .ok_or_else(|| invalid_column(column, format!("unknown provider: {provider}")))
}

pub(super) fn provider_text(provider: Provider) -> &'static str {
    match provider {
        Provider::Claude => "claude",
        Provider::Antigravity => "antigravity",
    }
}

fn parse_provider(value: &str) -> Option<Provider> {
    match value {
        "claude" => Some(Provider::Claude),
        "antigravity" => Some(Provider::Antigravity),
        _ => None,
    }
}
