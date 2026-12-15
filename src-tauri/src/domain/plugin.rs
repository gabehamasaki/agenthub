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
}
