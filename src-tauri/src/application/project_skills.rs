use super::prompts::skills_for;
use crate::domain::{
    project::ProjectId,
    project_skill::{ProjectSkill, ProjectSkillError},
    repositories::{ProjectSkillRepository, RepositoryError},
};

#[derive(Debug, thiserror::Error)]
pub enum SaveSkillError {
    #[error("\"{0}\" is the name of a skill of the app: choose another")]
    NameTaken(String),
    #[error(transparent)]
    Invalid(#[from] ProjectSkillError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Creates the skill, or replaces the one with the same name.
pub fn save_project_skill(
    store: &impl ProjectSkillRepository,
    project_id: ProjectId,
    name: &str,
    description: &str,
    steps: &str,
) -> Result<ProjectSkill, SaveSkillError> {
    if skills_for(true).any(|skill| skill.id == name.trim()) {
        return Err(SaveSkillError::NameTaken(name.trim().into()));
    }
    let skill = ProjectSkill::new(project_id, name, description, steps)?;
    store.save_project_skill(&skill)?;
    Ok(skill)
}
