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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryContent {
    Text(String),
    Tool {
        kind: ToolKind,
        title: String,
        status: ToolStatus,
    },
    /// The previous chat could not be resumed, so the agent lost its memory of it.
    ChatLost,
    /// The note the agent left for its next chat when the previous one got too long.
    Handoff(String),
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
