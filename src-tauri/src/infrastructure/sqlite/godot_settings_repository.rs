use rusqlite::{OptionalExtension, params};

use super::SqliteDatabase;
use crate::domain::{
    project::ProjectId,
    repositories::{GodotSettingsRepository, RepositoryError},
};

impl GodotSettingsRepository for SqliteDatabase {
    fn godot_executable_of(
        &self,
        project_id: ProjectId,
    ) -> Result<Option<String>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT executable_path FROM godot_settings WHERE project_id = ?1",
                [project_id.0.to_string()],
                |row| row.get(0),
            )
            .optional()?)
    }

    fn set_godot_executable(
        &self,
        project_id: ProjectId,
        executable_path: Option<&str>,
    ) -> Result<(), RepositoryError> {
        let project_id = project_id.0.to_string();
        match executable_path {
            Some(path) => self.connection().execute(
                "INSERT INTO godot_settings (project_id, executable_path) VALUES (?1, ?2)
                 ON CONFLICT (project_id) DO UPDATE SET executable_path = excluded.executable_path",
                params![project_id, path],
            )?,
            None => self.connection().execute(
                "DELETE FROM godot_settings WHERE project_id = ?1",
                [project_id],
            )?,
        };
        Ok(())
    }
}
