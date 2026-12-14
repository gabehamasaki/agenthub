use crate::domain::{
    project::{BriefError, Project, ProjectBrief, ProjectId},
    repositories::{ProjectRepository, RepositoryError},
};

#[derive(Debug, thiserror::Error)]
pub enum DescribeProjectError {
    #[error(transparent)]
    Invalid(#[from] BriefError),
    #[error("project not found")]
    ProjectNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub fn describe_project(
    projects: &impl ProjectRepository,
    project_id: ProjectId,
    kind: &str,
    scope: &str,
    tags: &[String],
) -> Result<Project, DescribeProjectError> {
    let brief = ProjectBrief::new(kind, scope, tags)?;
    let mut project = projects
        .find(project_id)?
        .ok_or(DescribeProjectError::ProjectNotFound)?;
    project.describe(brief);
    projects.save(&project)?;
    Ok(project)
}
