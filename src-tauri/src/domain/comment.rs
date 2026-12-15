use uuid::Uuid;

use super::{agent::AgentId, work_item::WorkItemId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CommentId(pub Uuid);

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum CommentError {
    #[error("the comment cannot be blank")]
    Blank,
}

/// A note on a card, such as what was done to fix a bug. Comments are never edited.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    id: CommentId,
    work_item_id: WorkItemId,
    /// `None` when the user wrote it.
    author_id: Option<AgentId>,
    body: String,
    /// UTC, set when stored; empty before that.
    created_at: String,
}

impl Comment {
    pub fn create(
        work_item_id: WorkItemId,
        author_id: Option<AgentId>,
        body: &str,
    ) -> Result<Self, CommentError> {
        let body = body.trim();
        if body.is_empty() {
            return Err(CommentError::Blank);
        }
        Ok(Self {
            id: CommentId(Uuid::new_v4()),
            work_item_id,
            author_id,
            body: body.to_owned(),
            created_at: String::new(),
        })
    }

    /// Rebuilds a comment that was already validated when it was created.
    pub fn restore(
        id: CommentId,
        work_item_id: WorkItemId,
        author_id: Option<AgentId>,
        body: String,
        created_at: String,
    ) -> Self {
        Self {
            id,
            work_item_id,
            author_id,
            body,
            created_at,
        }
    }

    pub fn id(&self) -> CommentId {
        self.id
    }

    pub fn work_item_id(&self) -> WorkItemId {
        self.work_item_id
    }

    pub fn author_id(&self) -> Option<AgentId> {
        self.author_id
    }

    pub fn body(&self) -> &str {
        &self.body
    }

    pub fn created_at(&self) -> &str {
        &self.created_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_comment_is_refused() {
        let result = Comment::create(WorkItemId(Uuid::new_v4()), None, "  \n");
        assert_eq!(result, Err(CommentError::Blank));
    }
}
