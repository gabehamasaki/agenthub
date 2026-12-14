use crate::domain::{
    agent::{Agent, AgentError, AgentId, AgentProfile},
    repositories::{AgentRepository, RepositoryError, TeamRepository},
    team::TeamId,
};

#[derive(Debug, thiserror::Error)]
pub enum CreateAgentError {
    #[error(transparent)]
    Invalid(#[from] AgentError),
    #[error("team not found")]
    TeamNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub fn create_agent(
    teams: &impl TeamRepository,
    agents: &impl AgentRepository,
    team_id: TeamId,
    profile: AgentProfile,
    manager: Option<AgentId>,
) -> Result<Agent, CreateAgentError> {
    if teams.find_team(team_id)?.is_none() {
        return Err(CreateAgentError::TeamNotFound);
    }
    let mut agent = Agent::create(team_id, profile)?;
    agent.change_manager(manager, &agents.list_by_team(team_id)?)?;
    agents.save(&agent)?;
    Ok(agent)
}
