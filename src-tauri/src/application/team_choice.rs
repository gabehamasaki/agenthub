use crate::domain::{
    repositories::{RepositoryError, TeamRepository},
    team::{Team, TeamError, TeamId},
};

/// The team a project will work with.
#[derive(Debug, Clone)]
pub enum TeamChoice {
    Existing(TeamId),
    New { name: String },
}

#[derive(Debug, thiserror::Error)]
pub enum TeamChoiceError {
    #[error(transparent)]
    Invalid(#[from] TeamError),
    #[error("team not found")]
    TeamNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

impl TeamChoice {
    /// A new team is not saved yet, so the caller can still give up.
    pub(super) fn resolve(self, teams: &impl TeamRepository) -> Result<Team, TeamChoiceError> {
        match self {
            Self::Existing(id) => teams.find_team(id)?.ok_or(TeamChoiceError::TeamNotFound),
            Self::New { name } => Ok(Team::create(&name)?),
        }
    }
}
