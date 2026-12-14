use std::path::PathBuf;

use super::team_choice::{TeamChoice, TeamChoiceError};
use crate::domain::{
    project::{Project, ProjectError},
    repositories::{ProjectRepository, RepositoryError, TeamRepository},
};

#[derive(Debug, thiserror::Error)]
pub enum CreateProjectError {
    #[error(transparent)]
    Invalid(#[from] ProjectError),
    #[error(transparent)]
    Team(#[from] TeamChoiceError),
    #[error("project directory does not exist")]
    DirectoryNotFound,
    #[error("a project already uses this directory")]
    DirectoryInUse,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub fn create_project(
    projects: &impl ProjectRepository,
    teams: &impl TeamRepository,
    name: &str,
    path: PathBuf,
    team: TeamChoice,
) -> Result<Project, CreateProjectError> {
    let team = team.resolve(teams)?;
    let project = Project::create(name, path, team.id())?;
    if !project.path().is_dir() {
        return Err(CreateProjectError::DirectoryNotFound);
    }
    if projects.find_by_path(project.path())?.is_some() {
        return Err(CreateProjectError::DirectoryInUse);
    }
    teams.save_team(&team)?;
    projects.save(&project)?;
    Ok(project)
}
