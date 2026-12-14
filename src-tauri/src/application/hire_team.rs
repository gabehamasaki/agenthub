use std::collections::HashMap;

use crate::domain::{
    agent::{Agent, AgentError, AgentId},
    hiring::{NewMember, Proposal},
    project::ProjectId,
    repositories::{
        AgentRepository, ProjectRepository, ProposalRepository, RepositoryError, TaskRepository,
        TeamRepository,
    },
    team::{Team, TeamError, TeamId},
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
    InvalidTeam(#[from] TeamError),
    #[error("the current team still has tasks to finish in this project")]
    TeamIsWorking,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub trait HiringStore:
    ProjectRepository + AgentRepository + ProposalRepository + TeamRepository + TaskRepository
{
}

impl<T> HiringStore for T where
    T: ProjectRepository + AgentRepository + ProposalRepository + TeamRepository + TaskRepository
{
}

/// Hires everyone or nobody, and closes the project's open proposal. With `new_team`, the people
/// form a new team that takes over the project; the previous team keeps its other projects.
pub fn hire_team(
    store: &impl HiringStore,
    project_id: ProjectId,
    new_team: Option<&str>,
    members: Vec<NewMember>,
) -> Result<(), HireTeamError> {
    let mut project =
        ProjectRepository::find(store, project_id)?.ok_or(HireTeamError::ProjectNotFound)?;
    let Some(name) = new_team else {
        let team = store.list_by_team(project.team_id())?;
        let hired = build_agents(project.team_id(), &team, members)?;
        store.save_all(&hired)?;
        return Ok(store.save_proposal(project_id, &Proposal::default())?);
    };
    let current = store.list_by_team(project.team_id())?;
    let is_working = store.unfinished_tasks()?.iter().any(|task| {
        let seat = task.seat();
        seat.project_id == project_id && current.iter().any(|agent| agent.id() == seat.agent_id)
    });
    if is_working {
        return Err(HireTeamError::TeamIsWorking);
    }
    let team = Team::create(name)?;
    let hired = build_agents(team.id(), &[], members)?;
    store.save_team(&team)?;
    store.save_all(&hired)?;
    project.assign_team(team.id());
    ProjectRepository::save(store, &project)?;
    Ok(store.save_proposal(project_id, &Proposal::default())?)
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
