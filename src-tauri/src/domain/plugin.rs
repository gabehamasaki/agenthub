use std::{
    fs,
    path::{Path, PathBuf},
};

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
            Plugin::Godot => godot_project_directory(project_directory).is_some(),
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

/// The folder with `project.godot`: the one of the project, or one right inside it.
pub fn godot_project_directory(root: &Path) -> Option<PathBuf> {
    if root.join("project.godot").is_file() {
        return Some(root.to_path_buf());
    }
    let mut folders: Vec<PathBuf> = fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.join("project.godot").is_file())
        .collect();
    folders.sort();
    folders.into_iter().next()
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
