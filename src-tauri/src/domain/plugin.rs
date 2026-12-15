use std::{fs, path::Path};

/// An optional integration of the app that the owner turns on for each project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plugin {
    Godot,
}

impl Plugin {
    pub const ALL: [Plugin; 1] = [Plugin::Godot];

    pub fn id(self) -> &'static str {
        match self {
            Plugin::Godot => "godot",
        }
    }

    pub fn from_id(id: &str) -> Option<Plugin> {
        Self::ALL.into_iter().find(|plugin| plugin.id() == id)
    }

    /// Whether the folder of a project is one that the plugin is for. Godot keeps its
    /// `project.godot` in the folder of the game, which may be a subfolder of the repository.
    pub fn is_for(self, project_directory: &Path) -> bool {
        match self {
            Plugin::Godot => has_godot_project(project_directory),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Plugin::Godot => "Godot",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Plugin::Godot => {
                "Ferramentas para os agentes rodarem cenas, testes e capturas do Godot sem gastar token com o terminal."
            }
        }
    }
}

fn has_godot_project(directory: &Path) -> bool {
    if directory.join("project.godot").is_file() {
        return true;
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return false;
    };
    entries
        .flatten()
        .any(|entry| entry.path().join("project.godot").is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_plugin_is_found_by_its_id() {
        for plugin in Plugin::ALL {
            assert_eq!(Plugin::from_id(plugin.id()), Some(plugin));
        }
        assert_eq!(Plugin::from_id("unknown"), None);
    }

    #[test]
    fn godot_is_found_in_the_folder_or_in_a_direct_subfolder() {
        let directory = tempfile::tempdir().unwrap();
        assert!(!Plugin::Godot.is_for(directory.path()));

        let game = directory.path().join("game");
        fs::create_dir(&game).unwrap();
        fs::write(game.join("project.godot"), "").unwrap();
        assert!(Plugin::Godot.is_for(directory.path()));

        fs::write(directory.path().join("project.godot"), "").unwrap();
        assert!(Plugin::Godot.is_for(directory.path()));
    }
}
