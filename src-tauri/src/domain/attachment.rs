use uuid::Uuid;

use super::{agent::AgentId, work_item::WorkItemId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttachmentId(pub Uuid);

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum AttachmentError {
    #[error("the name cannot be blank")]
    BlankName,
}

/// A document of a card, such as the PRD of an epic or the TDD of a story, written in Markdown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    id: AttachmentId,
    work_item_id: WorkItemId,
    name: String,
    content: String,
    /// `None` when the user wrote it.
    author_id: Option<AgentId>,
}

impl Attachment {
    pub fn create(
        work_item_id: WorkItemId,
        name: &str,
        content: &str,
        author_id: Option<AgentId>,
    ) -> Result<Self, AttachmentError> {
        let mut attachment = Self {
            id: AttachmentId(Uuid::new_v4()),
            work_item_id,
            name: String::new(),
            content: String::new(),
            author_id,
        };
        attachment.rewrite(name, content)?;
        Ok(attachment)
    }

    /// Rebuilds an attachment that was already validated when it was created.
    pub fn restore(
        id: AttachmentId,
        work_item_id: WorkItemId,
        name: String,
        content: String,
        author_id: Option<AgentId>,
    ) -> Self {
        Self {
            id,
            work_item_id,
            name,
            content,
            author_id,
        }
    }

    pub fn rewrite(&mut self, name: &str, content: &str) -> Result<(), AttachmentError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(AttachmentError::BlankName);
        }
        self.name = name.to_owned();
        self.content = content.to_owned();
        Ok(())
    }

    pub fn id(&self) -> AttachmentId {
        self.id
    }

    pub fn work_item_id(&self) -> WorkItemId {
        self.work_item_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn author_id(&self) -> Option<AgentId> {
        self.author_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_name_is_refused() {
        let result = Attachment::create(WorkItemId(Uuid::new_v4()), "  ", "text", None);
        assert_eq!(result, Err(AttachmentError::BlankName));
    }
}
