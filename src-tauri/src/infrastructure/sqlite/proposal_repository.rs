use rusqlite::{Row, params};

use super::{
    SqliteDatabase,
    agent_repository::{outfit_text, provider_text, read_outfit, read_provider},
};
use crate::domain::{
    agent::AgentProfile,
    hiring::{Candidate, NewMember},
    project::ProjectId,
    repositories::{ProposalRepository, RepositoryError},
};

impl ProposalRepository for SqliteDatabase {
    fn save_proposal(
        &self,
        project_id: ProjectId,
        candidates: &[Candidate],
    ) -> Result<(), RepositoryError> {
        let project_id = project_id.0.to_string();
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute(
            "DELETE FROM hire_candidates WHERE project_id = ?1",
            [&project_id],
        )?;
        for (position, Candidate { member, reason }) in (0_i64..).zip(candidates) {
            transaction.execute(
                "INSERT INTO hire_candidates
                     (project_id, key, position, name, role_title, instructions, outfit, provider,
                      manager, reason)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    project_id,
                    member.key,
                    position,
                    member.profile.name,
                    member.profile.role_title,
                    member.profile.instructions,
                    outfit_text(member.profile.outfit),
                    provider_text(member.profile.provider),
                    member.manager,
                    reason,
                ],
            )?;
        }
        Ok(transaction.commit()?)
    }

    fn proposal_of(&self, project_id: ProjectId) -> Result<Vec<Candidate>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT key, name, role_title, instructions, outfit, provider, manager, reason
             FROM hire_candidates WHERE project_id = ?1 ORDER BY position",
        )?;
        let candidates = statement
            .query_map([project_id.0.to_string()], read_candidate)?
            .collect::<Result<_, _>>()?;
        Ok(candidates)
    }
}

fn read_candidate(row: &Row) -> rusqlite::Result<Candidate> {
    Ok(Candidate {
        member: NewMember {
            key: row.get(0)?,
            profile: AgentProfile {
                name: row.get(1)?,
                role_title: row.get(2)?,
                instructions: row.get(3)?,
                outfit: read_outfit(row, 4)?,
                provider: read_provider(row, 5)?,
                model: None,
            },
            manager: row.get(6)?,
        },
        reason: row.get(7)?,
    })
}
