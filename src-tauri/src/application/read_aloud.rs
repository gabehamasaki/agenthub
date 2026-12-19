use super::ports::{Speech, SpeechError};
use crate::domain::{
    agent::AgentId,
    repositories::{AgentRepository, RepositoryError},
};

#[derive(Debug, thiserror::Error)]
pub enum ReadAloudError {
    #[error("agent not found")]
    AgentNotFound,
    #[error("there is nothing to read")]
    BlankText,
    #[error(transparent)]
    Speech(#[from] SpeechError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Reads the text in the agent's own voice and returns a WAV file.
pub async fn read_aloud(
    agents: &impl AgentRepository,
    speech: &impl Speech,
    agent_id: AgentId,
    text: &str,
    speed_percent: u32,
) -> Result<Vec<u8>, ReadAloudError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(ReadAloudError::BlankText);
    }
    let agent = agents
        .find(agent_id)?
        .ok_or(ReadAloudError::AgentNotFound)?;
    Ok(speech
        .read_aloud(text, agent.voice(), speed_percent)
        .await?)
}
