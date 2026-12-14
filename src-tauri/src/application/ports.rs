use std::{future::Future, path::PathBuf, sync::Arc};

use tokio_util::sync::CancellationToken;

use crate::domain::{
    agent::{AgentId, Provider},
    chat::ContextUsage,
    conversation::{Entry, ToolStatus},
    task::Task,
};

pub struct TurnRequest {
    pub provider: Provider,
    pub directory: PathBuf,
    pub role_instructions: String,
    /// Chat to continue; `None` starts a new one.
    pub session_id: Option<String>,
    pub prompt: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnOutcome {
    Completed,
    Cancelled,
    Refused,
    LimitReached,
}

#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    #[error("agent program not found: {0}")]
    ProgramNotFound(String),
    #[error("agent requires login")]
    LoginRequired,
    #[error("{0}")]
    Unexpected(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnUpdate {
    /// `session_id` differs from the requested one when that chat could not be resumed.
    ChatOpened {
        session_id: String,
    },
    Text(String),
    /// Absent fields keep the value from the previous update of the same call.
    Tool {
        call_id: String,
        title: Option<String>,
        status: Option<ToolStatus>,
    },
    ContextMeasured(ContextUsage),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionKind {
    AllowOnce,
    AllowAlways,
    RejectOnce,
    RejectAlways,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionOption {
    pub id: String,
    pub label: String,
    pub kind: PermissionKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionQuestion {
    pub title: String,
    /// The command or arguments the agent wants to use.
    pub detail: Option<String>,
    pub options: Vec<PermissionOption>,
}

pub trait TurnObserver: Send + Sync + 'static {
    fn on_update(&self, update: TurnUpdate);
    /// Resolves to the chosen option id, or `None` when the turn is cancelled.
    fn ask_permission(
        &self,
        question: PermissionQuestion,
    ) -> impl Future<Output = Option<String>> + Send;
}

pub trait AgentRuntime: Send + Sync + 'static {
    /// Runs one prompt to the end. Cancelling the token must make this return soon.
    fn run_turn(
        &self,
        request: TurnRequest,
        cancel: CancellationToken,
        observer: Arc<impl TurnObserver>,
    ) -> impl Future<Output = Result<TurnOutcome, RuntimeError>> + Send;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentActivity {
    Idle,
    Thinking,
    UsingTool {
        title: String,
    },
    /// Writing the note that its next chat starts from.
    WritingHandoff,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingPermission {
    pub id: u64,
    pub question: PermissionQuestion,
}

/// What an agent is doing right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveAgent {
    pub agent_id: AgentId,
    pub activity: AgentActivity,
    pub permissions: Vec<PendingPermission>,
}

pub trait OfficeEvents: Send + Sync + 'static {
    fn task_changed(&self, task: &Task);
    fn entry_changed(&self, agent_id: AgentId, entry: &Entry);
    fn agent_changed(&self, agent: &LiveAgent);
    /// `None` when the agent has no chat or the new one was not measured yet.
    fn context_changed(&self, agent_id: AgentId, context: Option<ContextUsage>);
}
