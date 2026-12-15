use std::path::Path;

use crate::domain::{
    project::ProjectId,
    repositories::{GodotSettingsRepository, RepositoryError},
};

#[derive(Debug, thiserror::Error)]
pub enum GodotError {
    #[error("this is not a working Godot: {0}")]
    NotGodot(String),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// What the app knows about the Godot of a project. `problem` is why the saved path stopped working.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GodotStatus {
    pub executable_path: Option<String>,
    pub version: Option<String>,
    pub problem: Option<String>,
}

/// `probe` returns the version printed by the executable.
pub fn godot_status(
    store: &impl GodotSettingsRepository,
    probe: impl Fn(&Path) -> Result<String, String>,
    project_id: ProjectId,
) -> Result<GodotStatus, RepositoryError> {
    let Some(executable_path) = store.godot_executable_of(project_id)? else {
        return Ok(GodotStatus {
            executable_path: None,
            version: None,
            problem: None,
        });
    };
    let (version, problem) = match probe(Path::new(&executable_path)) {
        Ok(version) => (Some(version), None),
        Err(problem) => (None, Some(problem)),
    };
    Ok(GodotStatus {
        executable_path: Some(executable_path),
        version,
        problem,
    })
}

/// A blank path forgets the saved one. Anything else is saved only if it runs as Godot.
pub fn set_godot_executable(
    store: &impl GodotSettingsRepository,
    probe: impl Fn(&Path) -> Result<String, String>,
    project_id: ProjectId,
    executable_path: &str,
) -> Result<GodotStatus, GodotError> {
    let executable_path = executable_path.trim();
    if executable_path.is_empty() {
        store.set_godot_executable(project_id, None)?;
        return Ok(godot_status(store, probe, project_id)?);
    }
    probe(Path::new(executable_path)).map_err(GodotError::NotGodot)?;
    store.set_godot_executable(project_id, Some(executable_path))?;
    Ok(godot_status(store, probe, project_id)?)
}
