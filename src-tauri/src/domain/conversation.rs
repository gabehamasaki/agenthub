use uuid::Uuid;

use super::task::TaskId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntryId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    Read,
    Edit,
    Delete,
    Move,
    Search,
    Execute,
    Fetch,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolStatus {
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepStatus {
    Pending,
    InProgress,
    Completed,
}

/// One item of the list of steps that an agent keeps for what it is doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    pub text: String,
    pub status: StepStatus,
}

/// A file as an agent changed it, or asks to change it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    /// `None` when the file is new.
    pub old_text: Option<String>,
    pub new_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryContent {
    Text(String),
    Tool {
        kind: ToolKind,
        title: String,
        status: ToolStatus,
        changes: Vec<FileChange>,
    },
    /// The previous chat could not be resumed, so the agent lost its memory of it.
    ChatLost,
    /// The note the agent left for its next chat when the previous one got too long.
    Handoff(String),
    /// The agent's list of steps. Each update replaces the whole list, so it is one entry.
    Plan(Vec<PlanStep>),
}

/// Something an agent said or did while working on a task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: EntryId,
    pub task_id: TaskId,
    pub content: EntryContent,
}

impl Entry {
    pub fn new(task_id: TaskId, content: EntryContent) -> Self {
        Self {
            id: EntryId(Uuid::new_v4()),
            task_id,
            content,
        }
    }
}
