use rusqlite::{OptionalExtension, Row, params};

use super::{
    SqliteDatabase,
    agent_repository::{provider_text, read_provider},
};
use crate::domain::{
    agent::{AgentProfile, ModelChoice},
    hiring::{Candidate, NewMember, Proposal},
    project::ProjectId,
    repositories::{ProposalRepository, RepositoryError},
};

impl ProposalRepository for SqliteDatabase {
    fn save_proposal(
        &self,
        project_id: ProjectId,
        proposal: &Proposal,
    ) -> Result<(), RepositoryError> {
        let project_id = project_id.0.to_string();
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute(
            "DELETE FROM hire_candidates WHERE project_id = ?1",
            [&project_id],
        )?;
        transaction.execute(
            "DELETE FROM hire_proposals WHERE project_id = ?1",
            [&project_id],
        )?;
        if proposal.candidates.is_empty() {
            return Ok(transaction.commit()?);
        }
        transaction.execute(
            "INSERT INTO hire_proposals (project_id, new_team_name) VALUES (?1, ?2)",
            params![project_id, proposal.new_team],
        )?;
        for (position, Candidate { member, reason }) in (0_i64..).zip(&proposal.candidates) {
            transaction.execute(
                "INSERT INTO hire_candidates
                     (project_id, key, position, name, role_title, instructions, provider,
                      manager, reason, model, effort, area)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    project_id,
                    member.key,
                    position,
                    member.profile.name,
                    member.profile.role_title,
                    member.profile.instructions,
                    provider_text(member.profile.provider),
                    member.manager,
                    reason,
                    member.profile.model.as_ref().map(|choice| &choice.model),
                    member
                        .profile
                        .model
                        .as_ref()
                        .and_then(|choice| choice.effort.as_ref()),
                    member.profile.area,
                ],
            )?;
        }
        Ok(transaction.commit()?)
    }

    fn proposal_of(&self, project_id: ProjectId) -> Result<Proposal, RepositoryError> {
        let connection = self.connection();
        let new_team: Option<Option<String>> = connection
            .query_row(
                "SELECT new_team_name FROM hire_proposals WHERE project_id = ?1",
                [project_id.0.to_string()],
                |row| row.get(0),
            )
            .optional()?;
        let mut statement = connection.prepare(
            "SELECT key, name, role_title, instructions, provider, manager, reason, model,
                    effort, area
             FROM hire_candidates WHERE project_id = ?1 ORDER BY position",
        )?;
        let candidates = statement
            .query_map([project_id.0.to_string()], read_candidate)?
            .collect::<Result<_, _>>()?;
        Ok(Proposal {
            new_team: new_team.flatten(),
            candidates,
        })
    }
}

fn read_candidate(row: &Row) -> rusqlite::Result<Candidate> {
    Ok(Candidate {
        member: NewMember {
            key: row.get(0)?,
            profile: AgentProfile {
                name: row.get(1)?,
                role_title: row.get(2)?,
                area: row.get(9)?,
                instructions: row.get(3)?,
                outfit: None,
                provider: read_provider(row, 4)?,
                model: row
                    .get::<_, Option<String>>(7)?
                    .map(|model| -> rusqlite::Result<_> {
                        Ok(ModelChoice {
                            model,
                            effort: row.get(8)?,
                        })
                    })
                    .transpose()?,
                voice: None,
                gender: None,
            },
            manager: row.get(5)?,
        },
        reason: row.get(6)?,
    })
}
