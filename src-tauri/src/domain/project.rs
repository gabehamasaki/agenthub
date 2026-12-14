use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::team::TeamId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    id: ProjectId,
    team_id: TeamId,
    name: String,
    path: PathBuf,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProjectError {
    #[error("project name cannot be blank")]
    BlankName,
    #[error("project path must be absolute")]
    RelativePath,
}

impl Project {
    pub fn create(name: &str, path: PathBuf, team_id: TeamId) -> Result<Self, ProjectError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(ProjectError::BlankName);
        }
        if !path.is_absolute() {
            return Err(ProjectError::RelativePath);
        }
        Ok(Self::restore(
            ProjectId(Uuid::new_v4()),
            team_id,
            name.to_owned(),
            path,
        ))
    }

    /// Rebuilds a project that was already validated when it was created.
    pub fn restore(id: ProjectId, team_id: TeamId, name: String, path: PathBuf) -> Self {
        Self {
            id,
            team_id,
            name,
            path,
        }
    }

    pub fn assign_team(&mut self, team_id: TeamId) {
        self.team_id = team_id;
    }

    pub fn id(&self) -> ProjectId {
        self.id
    }

    pub fn team_id(&self) -> TeamId {
        self.team_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create(name: &str, path: &str) -> Result<Project, ProjectError> {
        Project::create(name, path.into(), TeamId(Uuid::new_v4()))
    }

    #[test]
    fn trims_the_name() {
        let project = create("  AgentHub ", "/work/agenthub").unwrap();
        assert_eq!(project.name(), "AgentHub");
    }

    #[test]
    fn rejects_blank_name_and_relative_path() {
        assert_eq!(create("  ", "/work"), Err(ProjectError::BlankName));
        assert_eq!(create("AgentHub", "work"), Err(ProjectError::RelativePath));
    }
}
