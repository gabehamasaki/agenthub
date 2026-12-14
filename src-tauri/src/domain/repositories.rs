use std::path::Path;

use super::{
    agent::{Agent, AgentId},
    project::{Project, ProjectId},
};

#[derive(Debug, thiserror::Error)]
#[error("storage failure: {0}")]
pub struct RepositoryError(#[source] pub Box<dyn std::error::Error + Send + Sync>);

pub trait ProjectRepository {
    fn save(&self, project: &Project) -> Result<(), RepositoryError>;
    fn find(&self, id: ProjectId) -> Result<Option<Project>, RepositoryError>;
    fn find_by_path(&self, path: &Path) -> Result<Option<Project>, RepositoryError>;
    /// Oldest first.
    fn list(&self) -> Result<Vec<Project>, RepositoryError>;
}

pub trait AgentRepository {
    fn save(&self, agent: &Agent) -> Result<(), RepositoryError>;
    fn find(&self, id: AgentId) -> Result<Option<Agent>, RepositoryError>;
    /// Oldest first.
    fn list_by_project(&self, project_id: ProjectId) -> Result<Vec<Agent>, RepositoryError>;
}
