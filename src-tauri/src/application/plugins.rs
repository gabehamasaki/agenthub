use std::path::Path;

use crate::domain::{
    plugin::Plugin,
    project::ProjectId,
    project_skill::ProjectSkill,
    repositories::{PluginRepository, ProjectSkillRepository, RepositoryError},
};

/// How the agents learn to use what a plugin gives them.
struct PluginSkill {
    name: &'static str,
    description: &'static str,
    steps: &'static str,
}

fn skill_of(plugin: Plugin) -> PluginSkill {
    match plugin {
        Plugin::Godot => PluginSkill {
            name: "godot",
            description: "Rodar, testar, importar assets e ler cenas do jogo em Godot com as \
                          ferramentas godot_*, sem rodar o Godot no terminal.",
            steps: include_str!("prompts/godot_skill.md"),
        },
    }
}

/// Turns a plugin on or off for a project. The skill that teaches its tools exists for as long as it
/// is on, so the agents never read about tools they do not have. A skill of the same name that
/// the owner already wrote is kept.
pub fn set_plugin_enabled(
    store: &(impl PluginRepository + ProjectSkillRepository),
    project_id: ProjectId,
    plugin: Plugin,
    enabled: bool,
) -> Result<(), RepositoryError> {
    store.set_plugin_enabled(project_id, plugin, enabled)?;
    let skill = skill_of(plugin);
    if !enabled {
        store.delete_project_skill(project_id, skill.name)?;
        return Ok(());
    }
    if store.find_project_skill(project_id, skill.name)?.is_some() {
        return Ok(());
    }
    let taught = ProjectSkill::new(project_id, skill.name, skill.description, skill.steps)
        .expect("the skill of a plugin is valid");
    store.save_project_skill(&taught)
}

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
/// turns off afterwards stays off. The skill of each plugin that is on is there too. Returns the
/// plugins that the owner was not told about yet.
pub fn detect_plugins(
    store: &(impl PluginRepository + ProjectSkillRepository),
    project_id: ProjectId,
    project_directory: &Path,
) -> Result<Vec<Plugin>, RepositoryError> {
    for plugin in Plugin::ALL {
        if plugin.is_for(project_directory) && store.record_detection(project_id, plugin)? {
            set_plugin_enabled(store, project_id, plugin, true)?;
        }
    }
    // Plugins turned on before they had a skill get it now.
    for plugin in store.enabled_plugins_of(project_id)? {
        set_plugin_enabled(store, project_id, plugin, true)?;
    }
    store.unacknowledged_detections_of(project_id)
}
