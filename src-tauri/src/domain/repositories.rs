use std::path::Path;

use super::{
    agent::{Agent, AgentId},
    chat::Chat,
    conversation::Entry,
    project::{Project, ProjectId},
    task::{Task, TaskId},
};

#[derive(Debug, thiserror::Error)]
#[error("storage failure: {0}")]
pub struct RepositoryError(#[source] pub Box<dyn std::error::Error + Send + Sync>);

pub trait ProjectRepository {
    fn save(&self, project: &Project) -> Result<(), RepositoryError>;
    fn find(&self, id: ProjectId) -> Result<Option<Project>, RepositoryError>;
    fn find_by_path(&self, path: &Path) -> Result<Option<Project>, RepositoryError>;
    /// Oldest first.
    fn list(&self) -> Result<Vec<Project>, RepositoryError>;
}

pub trait AgentRepository {
    fn save(&self, agent: &Agent) -> Result<(), RepositoryError>;
    fn find(&self, id: AgentId) -> Result<Option<Agent>, RepositoryError>;
    /// Oldest first.
    fn list_by_project(&self, project_id: ProjectId) -> Result<Vec<Agent>, RepositoryError>;
}

pub trait TaskRepository {
    fn save_task(&self, task: &Task) -> Result<(), RepositoryError>;
    fn find_task(&self, id: TaskId) -> Result<Option<Task>, RepositoryError>;
    /// Oldest first.
    fn tasks_of(&self, assignee: AgentId) -> Result<Vec<Task>, RepositoryError>;
    fn next_queued_task(&self, assignee: AgentId) -> Result<Option<Task>, RepositoryError>;
    /// Every queued or running task, from all agents.
    fn unfinished_tasks(&self) -> Result<Vec<Task>, RepositoryError>;
}

pub trait ConversationRepository {
    fn save_entry(&self, entry: &Entry) -> Result<(), RepositoryError>;
    /// Entries of every task of the agent, oldest first.
    fn entries_of(&self, agent: AgentId) -> Result<Vec<Entry>, RepositoryError>;
    fn latest_handoff(&self, agent: AgentId) -> Result<Option<String>, RepositoryError>;
}

pub trait ChatRepository {
    /// Replaces the agent's current chat.
    fn save_chat(&self, chat: &Chat) -> Result<(), RepositoryError>;
    fn chat_of(&self, agent: AgentId) -> Result<Option<Chat>, RepositoryError>;
    /// Chats the agents will continue, which excludes those from a CLI they no longer use.
    fn current_chats(&self) -> Result<Vec<Chat>, RepositoryError>;
    fn delete_chat(&self, agent: AgentId) -> Result<(), RepositoryError>;
}
