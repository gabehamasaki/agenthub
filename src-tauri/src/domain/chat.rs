use super::{agent::Provider, seat::Seat};

/// The CLI session that holds what an agent currently remembers about a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chat {
    pub seat: Seat,
    pub provider: Provider,
    pub session_id: String,
    pub context: Option<ContextUsage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextUsage {
    pub used_tokens: u64,
    pub window_tokens: u64,
}

/// How many tokens a chat may hold before the agent moves on to a new one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextLimit(u64);

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("context limit must be at least {} tokens", ContextLimit::MINIMUM)]
pub struct ContextLimitTooLow;

impl ContextLimit {
    /// New Claude chats were measured with up to 62 thousand tokens already in use.
    pub const MINIMUM: u64 = 80_000;
    pub const DEFAULT: Self = Self(120_000);

    pub fn new(tokens: u64) -> Result<Self, ContextLimitTooLow> {
        if tokens < Self::MINIMUM {
            return Err(ContextLimitTooLow);
        }
        Ok(Self(tokens))
    }

    pub fn tokens(self) -> u64 {
        self.0
    }
}

impl Chat {
    pub fn is_over(&self, limit: ContextLimit) -> bool {
        self.context
            .is_some_and(|context| context.used_tokens > limit.0)
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::domain::{agent::AgentId, project::ProjectId};

    #[test]
    fn rejects_a_limit_that_a_new_chat_could_already_exceed() {
        assert_eq!(ContextLimit::new(79_999), Err(ContextLimitTooLow));
        assert_eq!(ContextLimit::new(80_000).unwrap().tokens(), 80_000);
    }

    #[test]
    fn is_over_only_past_the_limit_and_once_measured() {
        let limit = ContextLimit::new(80_000).unwrap();
        let chat = |used: Option<u64>| Chat {
            seat: Seat {
                project_id: ProjectId(Uuid::new_v4()),
                agent_id: AgentId(Uuid::new_v4()),
            },
            provider: Provider::Claude,
            session_id: "chat".into(),
            context: used.map(|used_tokens| ContextUsage {
                used_tokens,
                window_tokens: 1_000_000,
            }),
        };
        assert!(!chat(None).is_over(limit));
        assert!(!chat(Some(80_000)).is_over(limit));
        assert!(chat(Some(80_001)).is_over(limit));
    }
}
