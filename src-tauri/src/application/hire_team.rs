use std::collections::HashMap;

use crate::domain::{
    agent::{Agent, AgentError, AgentId},
    hiring::NewMember,
    project::ProjectId,
    repositories::{AgentRepository, ProjectRepository, ProposalRepository, RepositoryError},
    team::TeamId,
};

#[derive(Debug, thiserror::Error)]
pub enum HireTeamError {
    #[error(transparent)]
    Invalid(#[from] AgentError),
    #[error("a member reports to someone who is neither in the list nor in the team: {0}")]
    UnknownManager(String),
    #[error("two members have the same key: {0}")]
    RepeatedKey(String),
    #[error("project not found")]
    ProjectNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Hires everyone or nobody, and closes the project's open proposal.
pub fn hire_team(
    store: &(impl ProjectRepository + AgentRepository + ProposalRepository),
    project_id: ProjectId,
    members: Vec<NewMember>,
) -> Result<(), HireTeamError> {
    let project =
        ProjectRepository::find(store, project_id)?.ok_or(HireTeamError::ProjectNotFound)?;
    let team = store.list_by_team(project.team_id())?;
    let hired = build_agents(project.team_id(), &team, members)?;
    store.save_all(&hired)?;
    Ok(store.save_proposal(project_id, &[])?)
}

/// Applies the domain rules to the whole list.
pub(super) fn build_agents(
    team_id: TeamId,
    team: &[Agent],
    members: Vec<NewMember>,
) -> Result<Vec<Agent>, HireTeamError> {
    let mut agents = Vec::new();
    let mut ids: HashMap<String, AgentId> = team
        .iter()
        .map(|agent| (agent.id().0.to_string(), agent.id()))
        .collect();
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
        let everyone = [team, &agents].concat();
        agents[index].change_manager(Some(id), &everyone)?;
    }
    Ok(agents)
}
