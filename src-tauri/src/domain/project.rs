use std::path::{Path, PathBuf};

use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    id: ProjectId,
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
    pub fn create(name: &str, path: PathBuf) -> Result<Self, ProjectError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(ProjectError::BlankName);
        }
        if !path.is_absolute() {
            return Err(ProjectError::RelativePath);
        }
        Ok(Self::restore(
            ProjectId(Uuid::new_v4()),
            name.to_owned(),
            path,
        ))
    }

    /// Rebuilds a project that was already validated when it was created.
    pub fn restore(id: ProjectId, name: String, path: PathBuf) -> Self {
        Self { id, name, path }
    }

    pub fn id(&self) -> ProjectId {
        self.id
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

    #[test]
    fn trims_the_name() {
        let project = Project::create("  AgentHub ", "/work/agenthub".into()).unwrap();
        assert_eq!(project.name(), "AgentHub");
    }

    #[test]
    fn rejects_blank_name_and_relative_path() {
        assert_eq!(
            Project::create("  ", "/work".into()),
            Err(ProjectError::BlankName)
        );
        assert_eq!(
            Project::create("AgentHub", "work".into()),
            Err(ProjectError::RelativePath)
        );
    }
}
