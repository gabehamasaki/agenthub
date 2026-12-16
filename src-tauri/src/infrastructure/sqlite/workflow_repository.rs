use rusqlite::{OptionalExtension, params};

use super::{SqliteDatabase, invalid_column, parse_uuid};
use crate::{
    domain::{project::ProjectId, repositories::RepositoryError, work_item::WorkItemId},
    orchestration::{
        dependency_graph::{Dependency, DependencyRepository},
        workflow_engine::{AutonomyMode, WorkflowSettings},
    },
};

impl DependencyRepository for SqliteDatabase {
    fn dependencies_of_project(
        &self,
        project_id: ProjectId,
    ) -> Result<Vec<Dependency>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT dependency.work_item_id, dependency.depends_on_id
             FROM work_item_dependencies AS dependency
             JOIN work_items AS item ON item.id = dependency.work_item_id
             WHERE item.project_id = ?1",
        )?;
        let dependencies = statement
            .query_map([project_id.0.to_string()], |row| {
                let item: String = row.get(0)?;
                let depends_on: String = row.get(1)?;
                Ok(Dependency {
                    item: WorkItemId(parse_uuid(0, &item)?),
                    depends_on: WorkItemId(parse_uuid(1, &depends_on)?),
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(dependencies)
    }

    fn insert_dependency(&self, dependency: Dependency) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT OR IGNORE INTO work_item_dependencies (work_item_id, depends_on_id)
             VALUES (?1, ?2)",
            params![
                dependency.item.0.to_string(),
                dependency.depends_on.0.to_string()
            ],
        )?;
        Ok(())
    }

    fn delete_dependency(&self, dependency: Dependency) -> Result<(), RepositoryError> {
        self.connection().execute(
            "DELETE FROM work_item_dependencies WHERE work_item_id = ?1 AND depends_on_id = ?2",
            params![
                dependency.item.0.to_string(),
                dependency.depends_on.0.to_string()
            ],
        )?;
        Ok(())
    }
}

impl WorkflowSettings for SqliteDatabase {
    fn autonomy_of(&self, item: WorkItemId) -> Result<AutonomyMode, RepositoryError> {
        let key: Option<String> = self
            .connection()
            .query_row(
                "SELECT autonomy_mode FROM work_items WHERE id = ?1",
                [item.0.to_string()],
                |row| row.get(0),
            )
            .optional()?;
        let Some(key) = key else {
            return Ok(AutonomyMode::Supervised);
        };
        AutonomyMode::from_key(&key).ok_or_else(|| {
            RepositoryError(invalid_column(0, format!("unknown autonomy mode: {key}")).into())
        })
    }

    fn set_autonomy(&self, item: WorkItemId, mode: AutonomyMode) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE work_items SET autonomy_mode = ?2 WHERE id = ?1",
            params![item.0.to_string(), mode.key()],
        )?;
        Ok(())
    }

    fn auto_merge_enabled(&self, project_id: ProjectId) -> Result<bool, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT auto_merge_enabled FROM projects WHERE id = ?1",
                [project_id.0.to_string()],
                |row| row.get::<_, bool>(0),
            )
            .optional()?
            .unwrap_or(false))
    }

    fn set_auto_merge_enabled(
        &self,
        project_id: ProjectId,
        enabled: bool,
    ) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE projects SET auto_merge_enabled = ?2 WHERE id = ?1",
            params![project_id.0.to_string(), enabled],
        )?;
        Ok(())
    }
}
