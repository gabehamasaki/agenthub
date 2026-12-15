use crate::domain::{
    project::ProjectId,
    repositories::{ProjectRepository, RepositoryError, ReviewRepository},
    review_comment::{
        DiffSide, NewReviewComment, ReviewComment, ReviewCommentError, ReviewCommentId,
    },
};

#[derive(Debug, thiserror::Error)]
pub enum ReviewError {
    #[error("project not found")]
    ProjectNotFound,
    #[error("review comment not found")]
    NotFound,
    #[error(transparent)]
    Invalid(#[from] ReviewCommentError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub struct CommentDraft {
    pub path: String,
    pub side: DiffSide,
    pub first_line: u32,
    pub last_line: u32,
    pub quoted: String,
    pub body: String,
}

pub fn add_review_comment(
    store: &(impl ProjectRepository + ReviewRepository),
    project_id: ProjectId,
    draft: CommentDraft,
) -> Result<ReviewComment, ReviewError> {
    ProjectRepository::find(store, project_id)?.ok_or(ReviewError::ProjectNotFound)?;
    let comment = ReviewComment::write(NewReviewComment {
        project_id,
        path: draft.path,
        side: draft.side,
        first_line: draft.first_line,
        last_line: draft.last_line,
        quoted: draft.quoted,
        body: draft.body,
    })?;
    store.save_review_comment(&comment)?;
    Ok(comment)
}

pub fn reword_review_comment(
    store: &impl ReviewRepository,
    id: ReviewCommentId,
    body: &str,
) -> Result<ReviewComment, ReviewError> {
    let mut comment = find(store, id)?;
    comment.reword(body)?;
    store.save_review_comment(&comment)?;
    Ok(comment)
}

pub fn resolve_review_comment(
    store: &impl ReviewRepository,
    id: ReviewCommentId,
    is_resolved: bool,
) -> Result<ReviewComment, ReviewError> {
    let mut comment = find(store, id)?;
    comment.set_resolved(is_resolved);
    store.save_review_comment(&comment)?;
    Ok(comment)
}

pub fn delete_review_comment(
    store: &impl ReviewRepository,
    id: ReviewCommentId,
) -> Result<(), ReviewError> {
    find(store, id)?;
    Ok(store.delete_review_comment(id)?)
}

fn find(store: &impl ReviewRepository, id: ReviewCommentId) -> Result<ReviewComment, ReviewError> {
    store.find_review_comment(id)?.ok_or(ReviewError::NotFound)
}
