use std::collections::HashMap;

use crate::domain::{
    agent::{Agent, AgentError, AgentId, AgentProfile},
    repositories::{AgentRepository, RepositoryError, TeamRepository},
    team::TeamId,
};

/// Someone who is not hired yet. `key` tells the members of one list apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMember {
    pub key: String,
    pub profile: AgentProfile,
    /// Key of another member of the list.
    pub manager: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum HireTeamError {
    #[error(transparent)]
    Invalid(#[from] AgentError),
    #[error("a member reports to someone who is not in the list: {0}")]
    UnknownManager(String),
    #[error("two members have the same key: {0}")]
    RepeatedKey(String),
    #[error("team not found")]
    TeamNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Hires everyone or nobody.
pub fn hire_team(
    teams: &impl TeamRepository,
    agents: &impl AgentRepository,
    team_id: TeamId,
    members: Vec<NewMember>,
) -> Result<(), HireTeamError> {
    if teams.find_team(team_id)?.is_none() {
        return Err(HireTeamError::TeamNotFound);
    }
    let hired = build_agents(team_id, members)?;
    Ok(agents.save_all(&hired)?)
}

/// Applies the domain rules to the whole list.
pub(super) fn build_agents(
    team_id: TeamId,
    members: Vec<NewMember>,
) -> Result<Vec<Agent>, HireTeamError> {
    let mut agents = Vec::new();
    let mut ids: HashMap<String, AgentId> = HashMap::new();
    let mut managers = Vec::new();
    for member in members {
        let agent = Agent::create(team_id, member.profile)?;
        if ids.insert(member.key.clone(), agent.id()).is_some() {
            return Err(HireTeamError::RepeatedKey(member.key));
        }
        agents.push(agent);
        managers.push(member.manager);
    }
    for (index, manager) in managers.into_iter().enumerate() {
        let Some(key) = manager else {
            continue;
        };
        let id = *ids.get(&key).ok_or(HireTeamError::UnknownManager(key))?;
        let team = agents.clone();
        agents[index].change_manager(Some(id), &team)?;
    }
    Ok(agents)
}
