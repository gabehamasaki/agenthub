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
