use crate::domain::{
    agent::{Agent, AgentError, ModelChoice, Provider},
    repositories::{AgentRepository, RepositoryError},
};

#[derive(Debug, thiserror::Error)]
pub enum CreateCeoError {
    #[error(transparent)]
    Invalid(#[from] AgentError),
    #[error("the company already has a CEO")]
    AlreadyExists,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub fn create_ceo(
    agents: &impl AgentRepository,
    name: String,
    provider: Provider,
    model: Option<ModelChoice>,
) -> Result<Agent, CreateCeoError> {
    if agents.find_ceo()?.is_some() {
        return Err(CreateCeoError::AlreadyExists);
    }
    let ceo = Agent::ceo(name, provider, model)?;
    agents.save(&ceo)?;
    Ok(ceo)
}
