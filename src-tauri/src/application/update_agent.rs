use crate::domain::{
    agent::{Agent, AgentError, AgentId, AgentProfile},
    repositories::{AgentRepository, RepositoryError},
};

#[derive(Debug, thiserror::Error)]
pub enum UpdateAgentError {
    #[error(transparent)]
    Invalid(#[from] AgentError),
    #[error("agent not found")]
    AgentNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub fn update_agent(
    agents: &impl AgentRepository,
    id: AgentId,
    profile: AgentProfile,
    manager: Option<AgentId>,
) -> Result<Agent, UpdateAgentError> {
    let mut agent = agents.find(id)?.ok_or(UpdateAgentError::AgentNotFound)?;
    agent.change_profile(profile)?;
    agent.change_manager(manager, &agents.list_by_project(agent.project_id())?)?;
    agents.save(&agent)?;
    Ok(agent)
}
