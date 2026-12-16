use crate::domain::{
    agent::AgentId,
    attachment::{Attachment, AttachmentError},
    comment::{Comment, CommentError},
    project::{Project, ProjectId},
    repositories::{
        AgentRepository, AttachmentRepository, CommentRepository, ProjectRepository,
        RepositoryError, WorkItemRepository,
    },
    work_item::{NewWorkItem, WorkItem, WorkItemError, WorkItemId, WorkItemKind, WorkItemStatus},
};

#[derive(Debug, thiserror::Error)]
pub enum WorkItemsError {
    #[error("project not found")]
    ProjectNotFound,
    #[error("work item not found")]
    NotFound,
    #[error("the parent item is not in this project")]
    ParentNotFound,
    #[error("the assignee does not work on this project")]
    AssigneeOutsideProject,
    #[error(transparent)]
    Invalid(#[from] WorkItemError),
    #[error(transparent)]
    InvalidAttachment(#[from] AttachmentError),
    #[error(transparent)]
    InvalidComment(#[from] CommentError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub struct WorkItemDraft {
    pub kind: WorkItemKind,
    pub title: String,
    pub description: String,
    pub parent_id: Option<WorkItemId>,
    pub assignee_id: Option<AgentId>,
}

/// Every field of a card that can change after it is created.
pub struct WorkItemEdit {
    pub title: String,
    pub description: String,
    pub status: WorkItemStatus,
    pub assignee_id: Option<AgentId>,
}

/// `reporter_id` is `None` when the user creates it.
pub fn create_work_item(
    store: &(impl ProjectRepository + AgentRepository + WorkItemRepository),
    project_id: ProjectId,
    reporter_id: Option<AgentId>,
    draft: WorkItemDraft,
) -> Result<WorkItem, WorkItemsError> {
    let project =
        ProjectRepository::find(store, project_id)?.ok_or(WorkItemsError::ProjectNotFound)?;
    let parent = match draft.parent_id {
        Some(parent_id) => Some(
            store
                .find_work_item(parent_id)?
                .filter(|parent| parent.project_id() == project_id)
                .ok_or(WorkItemsError::ParentNotFound)?,
        ),
        None => None,
    };
    check_assignee(store, &project, draft.assignee_id)?;
    let item = WorkItem::create(NewWorkItem {
        project_id,
        number: store.next_work_item_number(project_id)?,
        kind: draft.kind,
        title: &draft.title,
        description: &draft.description,
        parent: parent.as_ref(),
        assignee_id: draft.assignee_id,
        reporter_id,
    })?;
    store.save_work_item(&item)?;
    Ok(item)
}

pub fn edit_work_item(
    store: &(impl ProjectRepository + AgentRepository + WorkItemRepository),
    id: WorkItemId,
    edit: WorkItemEdit,
) -> Result<WorkItem, WorkItemsError> {
    let mut item = store.find_work_item(id)?.ok_or(WorkItemsError::NotFound)?;
    let project = ProjectRepository::find(store, item.project_id())?
        .ok_or(WorkItemsError::ProjectNotFound)?;
    check_assignee(store, &project, edit.assignee_id)?;
    item.rewrite(&edit.title, &edit.description)?;
    item.move_to(edit.status);
    item.assign(edit.assignee_id);
    store.save_work_item(&item)?;
    Ok(item)
}

pub(crate) fn check_assignee(
    agents: &impl AgentRepository,
    project: &Project,
    assignee_id: Option<AgentId>,
) -> Result<(), WorkItemsError> {
    let Some(assignee_id) = assignee_id else {
        return Ok(());
    };
    let works_here = agents
        .find(assignee_id)?
        .is_some_and(|agent| agent.works_on(project));
    if !works_here {
        return Err(WorkItemsError::AssigneeOutsideProject);
    }
    Ok(())
}

/// Attaches a document to a card; the same name in the same card replaces the document.
/// `author_id` is `None` when the user writes it.
pub fn attach_document(
    store: &(impl WorkItemRepository + AttachmentRepository),
    work_item_id: WorkItemId,
    author_id: Option<AgentId>,
    name: &str,
    content: &str,
) -> Result<Attachment, WorkItemsError> {
    store
        .find_work_item(work_item_id)?
        .ok_or(WorkItemsError::NotFound)?;
    let attachment = match store.find_attachment_by_name(work_item_id, name.trim())? {
        Some(mut existing) => {
            existing.rewrite(name, content)?;
            existing
        }
        None => Attachment::create(work_item_id, name, content, author_id)?,
    };
    store.save_attachment(&attachment)?;
    Ok(attachment)
}

/// `author_id` is `None` when the user writes it.
pub fn add_comment(
    store: &(impl WorkItemRepository + CommentRepository),
    work_item_id: WorkItemId,
    author_id: Option<AgentId>,
    body: &str,
) -> Result<Comment, WorkItemsError> {
    store
        .find_work_item(work_item_id)?
        .ok_or(WorkItemsError::NotFound)?;
    let comment = Comment::create(work_item_id, author_id, body)?;
    Ok(store.add_comment(&comment)?)
}
