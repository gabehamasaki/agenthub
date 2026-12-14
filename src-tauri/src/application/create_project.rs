use std::path::PathBuf;

use crate::domain::{
    project::{Project, ProjectError},
    repositories::{ProjectRepository, RepositoryError},
};

#[derive(Debug, thiserror::Error)]
pub enum CreateProjectError {
    #[error(transparent)]
    Invalid(#[from] ProjectError),
    #[error("project directory does not exist")]
    DirectoryNotFound,
    #[error("a project already uses this directory")]
    DirectoryInUse,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub fn create_project(
    projects: &impl ProjectRepository,
    name: &str,
    path: PathBuf,
) -> Result<Project, CreateProjectError> {
    let project = Project::create(name, path)?;
    if !project.path().is_dir() {
        return Err(CreateProjectError::DirectoryNotFound);
    }
    if projects.find_by_path(project.path())?.is_some() {
        return Err(CreateProjectError::DirectoryInUse);
    }
    projects.save(&project)?;
    Ok(project)
}
