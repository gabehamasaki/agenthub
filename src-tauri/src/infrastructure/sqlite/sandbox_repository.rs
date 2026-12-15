use rusqlite::{OptionalExtension, params};

use super::SqliteDatabase;
use crate::{
    domain::{project::ProjectId, repositories::RepositoryError, work_item::WorkItemId},
    orchestration::sandbox::{SandboxPolicy, SandboxRepository},
};

impl SandboxRepository for SqliteDatabase {
    fn denied_commands(&self, project_id: ProjectId) -> Result<SandboxPolicy, RepositoryError> {
        let json: Option<String> = self
            .connection()
            .query_row(
                "SELECT sandbox_denylist_json FROM projects WHERE id = ?1",
                [project_id.0.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        let Some(json) = json else {
            return Ok(SandboxPolicy::default());
        };
        let rules = serde_json::from_str(&json).map_err(|error| RepositoryError(error.into()))?;
        Ok(SandboxPolicy::new(rules))
    }

    fn set_denied_commands(
        &self,
        project_id: ProjectId,
        rules: &[String],
    ) -> Result<(), RepositoryError> {
        let json = serde_json::to_string(rules).map_err(|error| RepositoryError(error.into()))?;
        self.connection().execute(
            "UPDATE projects SET sandbox_denylist_json = ?2 WHERE id = ?1",
            params![project_id.0.to_string(), json],
        )?;
        Ok(())
    }

    fn max_effort(&self, item_id: WorkItemId) -> Result<Option<String>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT max_effort FROM work_items WHERE id = ?1",
                [item_id.0.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .flatten())
    }

    fn set_max_effort(
        &self,
        item_id: WorkItemId,
        max_effort: Option<&str>,
    ) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE work_items SET max_effort = ?2 WHERE id = ?1",
            params![item_id.0.to_string(), max_effort],
        )?;
        Ok(())
    }
}
