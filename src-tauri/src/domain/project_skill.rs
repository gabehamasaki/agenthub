use uuid::Uuid;

use super::project::ProjectId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectSkillId(pub Uuid);

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProjectSkillError {
    #[error(
        "a skill name has only lowercase letters, digits and hyphens, because it is typed as /name"
    )]
    InvalidName,
    #[error("a skill needs a description, so that agents know when to use it")]
    BlankDescription,
    #[error("a skill needs steps")]
    BlankSteps,
}

/// A procedure that belongs to one project, that agents follow when a task matches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectSkill {
    id: ProjectSkillId,
    project_id: ProjectId,
    name: String,
    description: String,
    steps: String,
}

impl ProjectSkill {
    pub fn new(
        project_id: ProjectId,
        name: &str,
        description: &str,
        steps: &str,
    ) -> Result<Self, ProjectSkillError> {
        let (name, description, steps) = (name.trim(), description.trim(), steps.trim());
        let is_valid_name = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !is_valid_name {
            return Err(ProjectSkillError::InvalidName);
        }
        if description.is_empty() {
            return Err(ProjectSkillError::BlankDescription);
        }
        if steps.is_empty() {
            return Err(ProjectSkillError::BlankSteps);
        }
        Ok(Self::restore(
            ProjectSkillId(Uuid::new_v4()),
            project_id,
            name.into(),
            description.into(),
            steps.into(),
        ))
    }

    pub fn restore(
        id: ProjectSkillId,
        project_id: ProjectId,
        name: String,
        description: String,
        steps: String,
    ) -> Self {
        Self {
            id,
            project_id,
            name,
            description,
            steps,
        }
    }

    pub fn id(&self) -> ProjectSkillId {
        self.id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn steps(&self) -> &str {
        &self.steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_can_be_typed_after_a_slash() {
        let project = ProjectId(Uuid::new_v4());
        let skill = |name| ProjectSkill::new(project, name, "quando", "passos");
        assert!(skill("deploy-api2").is_ok());
        for name in ["", "Deploy", "two words", "a/b"] {
            assert_eq!(skill(name), Err(ProjectSkillError::InvalidName), "{name}");
        }
    }
}
