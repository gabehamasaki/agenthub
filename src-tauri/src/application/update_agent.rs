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
    let team = match agent.team_id() {
        Some(team_id) => agents.list_by_team(team_id)?,
        None => Vec::new(),
    };
    agent.change_manager(manager, &team)?;
    agents.save(&agent)?;
    Ok(agent)
}
