use super::agent::{AgentId, Provider};

/// The CLI session that holds what an agent currently remembers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chat {
    pub agent_id: AgentId,
    pub provider: Provider,
    pub session_id: String,
    pub context: Option<ContextUsage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextUsage {
    pub used_tokens: u64,
    pub window_tokens: u64,
}
