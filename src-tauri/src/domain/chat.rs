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

impl ContextUsage {
    /// Every turn reads the whole chat again, so a bigger window is not filled to the end.
    const HIGHEST_LIMIT: u64 = 400_000;

    /// How many tokens the chat may hold before the agent moves on to a new one. It leaves a fifth
    /// of the window free, or the CLI would summarize the chat before the agent wrote its note.
    pub fn limit_tokens(self) -> u64 {
        (self.window_tokens / 5 * 4).min(Self::HIGHEST_LIMIT)
    }
}

impl Chat {
    /// An agent with nothing to do renews its chat at this share of the limit above, since a new
    /// chat costs nothing when no work is waiting.
    pub const IDLE_RENEWAL_PERCENT: u64 = 50;

    pub fn is_heavy_for_idle(&self) -> bool {
        self.context.is_some_and(|context| {
            context.used_tokens > context.limit_tokens() / 100 * Self::IDLE_RENEWAL_PERCENT
        })
    }

    pub fn is_full(&self) -> bool {
        self.context
            .is_some_and(|context| context.used_tokens > context.limit_tokens())
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::domain::{agent::AgentId, project::ProjectId};

    fn chat(context: Option<(u64, u64)>) -> Chat {
        Chat {
            seat: Seat {
                project_id: ProjectId(Uuid::new_v4()),
                agent_id: AgentId(Uuid::new_v4()),
            },
            provider: Provider::Claude,
            session_id: "chat".into(),
            context: context.map(|(used_tokens, window_tokens)| ContextUsage {
                used_tokens,
                window_tokens,
            }),
        }
    }

    #[test]
    fn the_limit_follows_the_window_up_to_a_ceiling() {
        assert!(!chat(Some((160_000, 200_000))).is_full());
        assert!(chat(Some((160_001, 200_000))).is_full());
        assert!(!chat(Some((400_000, 1_000_000))).is_full());
        assert!(chat(Some((400_001, 1_000_000))).is_full());
    }

    #[test]
    fn a_chat_not_measured_yet_is_not_full() {
        assert!(!chat(None).is_full());
    }
}
