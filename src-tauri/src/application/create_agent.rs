use crate::domain::{
    agent::{Agent, AgentError, AgentId, AgentProfile},
    project::ProjectId,
    repositories::{AgentRepository, ProjectRepository, RepositoryError},
};

#[derive(Debug, thiserror::Error)]
pub enum CreateAgentError {
    #[error(transparent)]
    Invalid(#[from] AgentError),
    #[error("project not found")]
    ProjectNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub fn create_agent(
    projects: &impl ProjectRepository,
    agents: &impl AgentRepository,
    project_id: ProjectId,
    profile: AgentProfile,
    manager: Option<AgentId>,
) -> Result<Agent, CreateAgentError> {
    if projects.find(project_id)?.is_none() {
        return Err(CreateAgentError::ProjectNotFound);
    }
    let mut agent = Agent::create(project_id, profile)?;
    agent.change_manager(manager, &agents.list_by_project(project_id)?)?;
    agents.save(&agent)?;
    Ok(agent)
}
