use uuid::Uuid;

use super::{agent::AgentId, project::ProjectId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MemoryId(pub Uuid);

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MemoryError {
    #[error("a memory needs a title")]
    BlankTitle,
    #[error("a memory needs a text")]
    BlankBody,
}

/// A note about a project that the agents keep between chats, so they do not find it out again.
/// It belongs to the whole project, or to one agent who keeps it for themselves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    id: MemoryId,
    project_id: ProjectId,
    owner_id: Option<AgentId>,
    title: String,
    body: String,
    author_id: Option<AgentId>,
    usage: MemoryUsage,
}

/// When the note was last written or consulted, as stored (UTC, ISO 8601).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryUsage {
    pub recall_count: u32,
    pub last_recalled_at: Option<String>,
    pub updated_at: String,
}

impl Memory {
    /// A note of the whole project.
    pub fn new(
        project_id: ProjectId,
        title: &str,
        body: &str,
        author_id: Option<AgentId>,
    ) -> Result<Self, MemoryError> {
        Self::write(project_id, None, title, body, author_id)
    }

    /// A note that one agent keeps for themselves.
    pub fn personal(
        project_id: ProjectId,
        owner_id: AgentId,
        title: &str,
        body: &str,
    ) -> Result<Self, MemoryError> {
        Self::write(project_id, Some(owner_id), title, body, Some(owner_id))
    }

    fn write(
        project_id: ProjectId,
        owner_id: Option<AgentId>,
        title: &str,
        body: &str,
        author_id: Option<AgentId>,
    ) -> Result<Self, MemoryError> {
        let (title, body) = (title.trim(), body.trim());
        if title.is_empty() {
            return Err(MemoryError::BlankTitle);
        }
        if body.is_empty() {
            return Err(MemoryError::BlankBody);
        }
        Ok(Self::restore(
            MemoryId(Uuid::new_v4()),
            project_id,
            owner_id,
            title.into(),
            body.into(),
            author_id,
            MemoryUsage::default(),
        ))
    }

    pub fn restore(
        id: MemoryId,
        project_id: ProjectId,
        owner_id: Option<AgentId>,
        title: String,
        body: String,
        author_id: Option<AgentId>,
        usage: MemoryUsage,
    ) -> Self {
        Self {
            id,
            project_id,
            owner_id,
            title,
            body,
            author_id,
            usage,
        }
    }

    pub fn id(&self) -> MemoryId {
        self.id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    /// `None` for a note of the whole project.
    pub fn owner_id(&self) -> Option<AgentId> {
        self.owner_id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn body(&self) -> &str {
        &self.body
    }

    pub fn author_id(&self) -> Option<AgentId> {
        self.author_id
    }

    pub fn usage(&self) -> &MemoryUsage {
        &self.usage
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_a_blank_title_or_text() {
        let project = ProjectId(Uuid::new_v4());
        assert_eq!(
            Memory::new(project, "  ", "text", None),
            Err(MemoryError::BlankTitle)
        );
        assert_eq!(
            Memory::new(project, "title", "\n", None),
            Err(MemoryError::BlankBody)
        );
    }
}
