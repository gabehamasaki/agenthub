use std::{future::Future, path::PathBuf, sync::Arc, time::Duration};

use tokio_util::sync::CancellationToken;

use super::approvals::ApprovalRequest;

use crate::domain::{
    agent::{ModelChoice, Provider},
    attachment::Attachment,
    chat::ContextUsage,
    comment::Comment,
    conversation::{Entry, FileChange, PlanStep, ToolKind, ToolStatus},
    project::{Project, ProjectId},
    seat::Seat,
    task::Task,
    team::TeamId,
    usage::TokenSpend,
    voice::Voice,
    work_item::WorkItem,
};

pub struct TurnRequest {
    /// Who works and where, for the tools that the app gives to the agent.
    pub seat: Seat,
    pub provider: Provider,
    pub model: Option<ModelChoice>,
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
    #[error("the CLI does not offer {0}")]
    ModelUnavailable(String),
    #[error("the plan's usage limit was reached: {0}")]
    UsageLimit(String),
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
        kind: Option<ToolKind>,
        title: Option<String>,
        status: Option<ToolStatus>,
        changes: Option<Vec<FileChange>>,
    },
    ContextMeasured(ContextUsage),
    /// The agent's whole list of steps, which replaces the previous one.
    Plan(Vec<PlanStep>),
    /// Sent once, when the turn ends.
    TokensSpent(Vec<TokenSpend>),
    /// What the whole chat has cost so far, in millionths of a dollar, as the CLI reports it.
    SessionCost(u64),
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
    pub tool_kind: ToolKind,
    pub title: String,
    /// The command or arguments the agent wants to use.
    pub detail: Option<String>,
    /// What the files would look like, when the agent wants to change them.
    pub changes: Vec<FileChange>,
    /// The files the tool touches, as the CLI reports them.
    pub paths: Vec<String>,
    pub options: Vec<PermissionOption>,
}

impl PermissionQuestion {
    /// `None` when there is a choice to make, which only the user can.
    pub fn allow_option(&self) -> Option<&str> {
        let mut allowing = self
            .options
            .iter()
            .filter(|option| option.kind == PermissionKind::AllowOnce);
        let only = allowing.next()?;
        allowing.next().is_none().then_some(&only.id)
    }

    pub fn reject_option(self) -> Option<String> {
        self.options
            .into_iter()
            .find(|option| option.kind == PermissionKind::RejectOnce)
            .map(|option| option.id)
    }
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
        kind: ToolKind,
        title: String,
    },
    /// Writing the note that its next chat starts from.
    WritingHandoff,
    /// Left the desk for a break, until its next chat starts.
    Resting,
    /// The plan's usage limit ran out, so the task stays at the desk until it can try again.
    WaitingForLimit {
        /// When it asks the CLI again, in milliseconds since the Unix epoch.
        retry_at_ms: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingPermission {
    pub id: u64,
    pub question: PermissionQuestion,
}

/// What an agent is doing right now in a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveAgent {
    pub seat: Seat,
    pub activity: AgentActivity,
    pub permissions: Vec<PendingPermission>,
}

pub trait OfficeEvents: Send + Sync + 'static {
    fn task_changed(&self, task: &Task);
    fn entry_changed(&self, seat: Seat, entry: &Entry);
    fn agent_changed(&self, agent: &LiveAgent);
    /// `None` when the seat has no chat or the new one was not measured yet.
    fn context_changed(&self, seat: Seat, context: Option<ContextUsage>);
    /// The chat on screen was moved to the history and started empty.
    fn chat_archived(&self, _seat: Seat) {}
    /// Live, while a turn runs; nothing of it is stored.
    fn session_cost_changed(&self, seat: Seat, cost_micros: u64);
    fn project_changed(&self, project: &Project);
    fn proposal_changed(&self, project_id: ProjectId);
    /// The CEO proposed a graph of cards, or it was approved or discarded.
    fn dag_proposal_changed(&self, _project_id: ProjectId) {}
    fn work_item_changed(&self, item: &WorkItem);
    fn attachment_changed(&self, attachment: &Attachment);
    fn comment_added(&self, comment: &Comment);
    /// An agent waits for the owner's yes or no.
    fn approval_requested(&self, request: &ApprovalRequest);
    /// Someone of the team changed manager, area or role.
    fn team_changed(&self, team_id: TeamId);
}

/// The models that each CLI offers.
pub trait ModelCatalog {
    fn list(
        &self,
        provider: Provider,
    ) -> impl Future<Output = Result<Vec<Model>, RuntimeError>> + Send;
}

/// A model the user can give to an agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub name: String,
    /// From the lightest to the heaviest. Empty when the model has no levels.
    pub efforts: Vec<Effort>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effort {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanWindow {
    FiveHours,
    Weekly,
}

/// How much of one of the user's plan limits is spent.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanLimit {
    /// The models the limit covers; `None` when it covers the whole plan.
    pub group: Option<String>,
    pub window: PlanWindow,
    pub used_percent: f64,
    /// RFC 3339.
    pub resets_at: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum LoginError {
    #[error("no login is waiting for a code")]
    NotStarted,
    #[error("the CLI did not accept the code")]
    Rejected,
}

/// The user's account in each CLI. The CLI itself keeps the credentials.
pub trait PlanAccounts {
    fn limits(
        &self,
        provider: Provider,
    ) -> impl Future<Output = Result<Vec<PlanLimit>, RuntimeError>> + Send;
    /// Returns the link where the user logs in and gets a code.
    fn start_login(
        &self,
        provider: Provider,
    ) -> impl Future<Output = Result<String, RuntimeError>> + Send;
    fn finish_login(
        &self,
        provider: Provider,
        code: &str,
    ) -> impl Future<Output = Result<(), LoginError>> + Send;
}

#[derive(Debug, thiserror::Error)]
pub enum SpeechError {
    #[error("the voice is not downloaded yet")]
    NotInstalled,
    #[error("the voice could not read the text: {0}")]
    Failed(String),
}

/// Reads text aloud on the user's machine.
pub trait Speech {
    /// Returns a WAV file.
    fn read_aloud(
        &self,
        text: &str,
        voice: Voice,
    ) -> impl Future<Output = Result<Vec<u8>, SpeechError>> + Send;
}

/// One run of Godot without a window, which ends by itself or is killed.
pub struct GodotRun {
    pub executable: PathBuf,
    /// The folder that has `project.godot`.
    pub project_directory: PathBuf,
    /// What follows `--headless --path <folder>`, like a scene and `--quit-after 60`.
    pub arguments: Vec<String>,
    /// Godot is killed after this long, if it did not quit.
    pub timeout: Duration,
}

pub struct GodotOutput {
    /// `None` when Godot was killed.
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub took: Duration,
    /// What Godot printed, errors included.
    pub log: String,
}

pub trait GodotRunner: Send + Sync {
    fn run(&self, run: &GodotRun) -> Result<GodotOutput, String>;
}
