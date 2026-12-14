use super::team_choice::{TeamChoice, TeamChoiceError};
use crate::domain::{
    project::{Project, ProjectId},
    repositories::{ProjectRepository, RepositoryError, TaskRepository, TeamRepository},
};

#[derive(Debug, thiserror::Error)]
pub enum ChangeTeamError {
    #[error(transparent)]
    Team(#[from] TeamChoiceError),
    #[error("project not found")]
    ProjectNotFound,
    #[error("the current team still has tasks to finish in this project")]
    TeamIsWorking,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// The previous team keeps its conversations, in case it comes back.
pub fn change_team(
    projects: &impl ProjectRepository,
    teams: &impl TeamRepository,
    tasks: &impl TaskRepository,
    project_id: ProjectId,
    choice: TeamChoice,
) -> Result<Project, ChangeTeamError> {
    let mut project = projects
        .find(project_id)?
        .ok_or(ChangeTeamError::ProjectNotFound)?;
    let is_working = tasks
        .unfinished_tasks()?
        .iter()
        .any(|task| task.seat().project_id == project_id);
    if is_working {
        return Err(ChangeTeamError::TeamIsWorking);
    }
    let team = choice.resolve(teams)?;
    teams.save_team(&team)?;
    project.assign_team(team.id());
    projects.save(&project)?;
    Ok(project)
}
