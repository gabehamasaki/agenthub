use std::path::Path;

use crate::domain::{
    plugin::Plugin,
    project::ProjectId,
    repositories::{PluginRepository, RepositoryError},
};

/// Every plugin of the app, with whether the project has it turned on.
pub fn list_plugins(
    store: &impl PluginRepository,
    project_id: ProjectId,
) -> Result<Vec<(Plugin, bool)>, RepositoryError> {
    let enabled = store.enabled_plugins_of(project_id)?;
    Ok(Plugin::ALL
        .into_iter()
        .map(|plugin| (plugin, enabled.contains(&plugin)))
        .collect())
}

/// Turns on, once per project, each plugin that the folder of the project is for. What the owner
/// turns off afterwards stays off. Returns the plugins that the owner was not told about yet.
pub fn detect_plugins(
    store: &impl PluginRepository,
    project_id: ProjectId,
    project_directory: &Path,
) -> Result<Vec<Plugin>, RepositoryError> {
    for plugin in Plugin::ALL {
        if plugin.is_for(project_directory) && store.record_detection(project_id, plugin)? {
            store.set_plugin_enabled(project_id, plugin, true)?;
        }
    }
    store.unacknowledged_detections_of(project_id)
}
