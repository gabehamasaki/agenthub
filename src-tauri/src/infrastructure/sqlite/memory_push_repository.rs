use rusqlite::{OptionalExtension, params};

use super::SqliteDatabase;
use crate::{
    context::memory_hygiene::{MemoryKey, MemoryPushRepository},
    domain::{project::ProjectId, repositories::RepositoryError},
};

const OWNED_BY: &str = "ifnull(owner_id, '') = ifnull(?3, '')";

impl MemoryPushRepository for SqliteDatabase {
    fn inject_budget(&self, project_id: ProjectId) -> Result<Option<usize>, RepositoryError> {
        let bytes: Option<i64> = self
            .connection()
            .query_row(
                "SELECT memory_inject_budget_bytes FROM projects WHERE id = ?1",
                [project_id.0.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        Ok(bytes.and_then(|bytes| usize::try_from(bytes).ok()))
    }

    fn set_inject_budget(
        &self,
        project_id: ProjectId,
        bytes: Option<usize>,
    ) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE projects SET memory_inject_budget_bytes = ?2 WHERE id = ?1",
            params![
                project_id.0.to_string(),
                bytes.map(|bytes| bytes.cast_signed())
            ],
        )?;
        Ok(())
    }

    fn record_injections(
        &self,
        project_id: ProjectId,
        notes: &[MemoryKey],
    ) -> Result<(), RepositoryError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        for note in notes {
            transaction.execute(
                &format!(
                    "UPDATE project_memories SET
                         injected_count = injected_count + 1,
                         recall_count = recall_count + 1,
                         last_recalled_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                     WHERE project_id = ?1 AND title = ?2 AND {OWNED_BY}"
                ),
                params![
                    project_id.0.to_string(),
                    note.title,
                    note.owner.map(|owner| owner.0.to_string())
                ],
            )?;
        }
        Ok(transaction.commit()?)
    }

    fn mark_stale(
        &self,
        project_id: ProjectId,
        notes: &[MemoryKey],
    ) -> Result<(), RepositoryError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        for note in notes {
            transaction.execute(
                &format!(
                    "UPDATE project_memories SET stale = 1
                     WHERE project_id = ?1 AND title = ?2 AND {OWNED_BY}"
                ),
                params![
                    project_id.0.to_string(),
                    note.title,
                    note.owner.map(|owner| owner.0.to_string())
                ],
            )?;
        }
        Ok(transaction.commit()?)
    }

    fn mark_expired(&self, project_id: ProjectId) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE project_memories SET stale = 1
             WHERE project_id = ?1 AND expires_at IS NOT NULL
               AND expires_at < strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            [project_id.0.to_string()],
        )?;
        Ok(())
    }
}
