use rusqlite::params;

use super::SqliteDatabase;
use crate::domain::{
    plugin::Plugin,
    project::ProjectId,
    repositories::{PluginRepository, RepositoryError},
};

impl PluginRepository for SqliteDatabase {
    fn enabled_plugins_of(&self, project_id: ProjectId) -> Result<Vec<Plugin>, RepositoryError> {
        let connection = self.connection();
        let mut statement =
            connection.prepare("SELECT plugin_id FROM project_plugins WHERE project_id = ?1")?;
        let ids = statement
            .query_map([project_id.0.to_string()], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ids.iter().filter_map(|id| Plugin::from_id(id)).collect())
    }

    fn set_plugin_enabled(
        &self,
        project_id: ProjectId,
        plugin: Plugin,
        enabled: bool,
    ) -> Result<(), RepositoryError> {
        let (project_id, plugin_id) = (project_id.0.to_string(), plugin.id());
        let sql = if enabled {
            "INSERT OR IGNORE INTO project_plugins (project_id, plugin_id) VALUES (?1, ?2)"
        } else {
            "DELETE FROM project_plugins WHERE project_id = ?1 AND plugin_id = ?2"
        };
        self.connection()
            .execute(sql, params![project_id, plugin_id])?;
        Ok(())
    }
}
