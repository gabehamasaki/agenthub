use uuid::Uuid;

use super::{agent::AgentId, project::ProjectId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkItemId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkItemKind {
    Epic,
    Story,
    Task,
    Subtask,
    Bug,
}

impl WorkItemKind {
    /// Epics group work, subtasks split one item, and the rest stand alone or inside an epic.
    fn accepts_parent(self, parent: Option<WorkItemKind>) -> bool {
        use WorkItemKind::*;
        matches!(
            (self, parent),
            (Epic, None)
                | (Story | Task | Bug, None | Some(Epic))
                | (Subtask, Some(Story | Task | Bug))
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkItemStatus {
    /// Parked: planned or being written, and not worked on yet.
    Backlog,
    Todo,
    InProgress,
    Testing,
    /// Waiting to be merged, such as an open pull request.
    ReadyToDeploy,
    Done,
}

impl WorkItemStatus {
    /// The pipeline an agent follows: a card goes forward one stage at a time and comes back only
    /// to development, when whoever checked it rejects it. The user moves cards freely.
    pub fn follows(self, next: Self) -> bool {
        use WorkItemStatus::*;
        matches!(
            (self, next),
            (Backlog, Todo)
                | (Todo, Backlog | InProgress)
                | (InProgress, Testing)
                | (Testing, ReadyToDeploy | InProgress)
                | (ReadyToDeploy, Done | InProgress)
        )
    }

    pub fn is_rejection(self, next: Self) -> bool {
        next == Self::InProgress && matches!(self, Self::Testing | Self::ReadyToDeploy)
    }
}

/// A card of the project's board. It plans the work; the tasks of the queue carry it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkItem {
    id: WorkItemId,
    project_id: ProjectId,
    /// Unique in the project, so people and agents can call it `#12`.
    number: u32,
    kind: WorkItemKind,
    title: String,
    description: String,
    status: WorkItemStatus,
    parent_id: Option<WorkItemId>,
    assignee_id: Option<AgentId>,
    /// `None` when the user created it.
    reporter_id: Option<AgentId>,
    /// Who took the card to test it. Empty while it waits for a tester and after it goes back.
    tested_by: Option<AgentId>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum WorkItemError {
    #[error("the title cannot be blank")]
    BlankTitle,
    #[error("this kind of item cannot go under that parent")]
    WrongParent,
}

/// What a new card says. `number` comes from the project's sequence.
pub struct NewWorkItem<'a> {
    pub project_id: ProjectId,
    pub number: u32,
    pub kind: WorkItemKind,
    pub title: &'a str,
    pub description: &'a str,
    pub parent: Option<&'a WorkItem>,
    pub assignee_id: Option<AgentId>,
    pub reporter_id: Option<AgentId>,
}

impl WorkItem {
    pub fn create(new: NewWorkItem) -> Result<Self, WorkItemError> {
        let parent_kind = new.parent.map(|parent| parent.kind);
        let parent_elsewhere = new
            .parent
            .is_some_and(|parent| parent.project_id != new.project_id);
        if parent_elsewhere || !new.kind.accepts_parent(parent_kind) {
            return Err(WorkItemError::WrongParent);
        }
        Ok(Self {
            id: WorkItemId(Uuid::new_v4()),
            project_id: new.project_id,
            number: new.number,
            kind: new.kind,
            title: clean_title(new.title)?,
            description: new.description.trim().to_owned(),
            status: WorkItemStatus::Todo,
            parent_id: new.parent.map(|parent| parent.id),
            assignee_id: new.assignee_id,
            reporter_id: new.reporter_id,
            tested_by: None,
        })
    }

    /// Rebuilds an item that was already validated when it was created.
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: WorkItemId,
        project_id: ProjectId,
        number: u32,
        kind: WorkItemKind,
        title: String,
        description: String,
        status: WorkItemStatus,
        parent_id: Option<WorkItemId>,
        assignee_id: Option<AgentId>,
        reporter_id: Option<AgentId>,
    ) -> Self {
        Self {
            id,
            project_id,
            number,
            kind,
            title,
            description,
            status,
            parent_id,
            assignee_id,
            reporter_id,
            tested_by: None,
        }
    }

    #[must_use]
    pub fn with_tested_by(mut self, tested_by: Option<AgentId>) -> Self {
        self.tested_by = tested_by;
        self
    }

    pub fn rewrite(&mut self, title: &str, description: &str) -> Result<(), WorkItemError> {
        self.title = clean_title(title)?;
        self.description = description.trim().to_owned();
        Ok(())
    }

    /// Any column can follow any other, as on a physical board.
    pub fn move_to(&mut self, status: WorkItemStatus) {
        // A card that goes back is tested again from scratch.
        if matches!(
            status,
            WorkItemStatus::Backlog | WorkItemStatus::Todo | WorkItemStatus::InProgress
        ) {
            self.tested_by = None;
        }
        self.status = status;
    }

    /// The tester took the card from the queue.
    pub fn test_by(&mut self, tester: AgentId) {
        self.tested_by = Some(tester);
    }

    pub fn assign(&mut self, assignee_id: Option<AgentId>) {
        self.assignee_id = assignee_id;
    }

    pub fn id(&self) -> WorkItemId {
        self.id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    pub fn number(&self) -> u32 {
        self.number
    }

    pub fn kind(&self) -> WorkItemKind {
        self.kind
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn status(&self) -> WorkItemStatus {
        self.status
    }

    pub fn parent_id(&self) -> Option<WorkItemId> {
        self.parent_id
    }

    pub fn assignee_id(&self) -> Option<AgentId> {
        self.assignee_id
    }

    pub fn reporter_id(&self) -> Option<AgentId> {
        self.reporter_id
    }

    pub fn tested_by(&self) -> Option<AgentId> {
        self.tested_by
    }
}

fn clean_title(title: &str) -> Result<String, WorkItemError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(WorkItemError::BlankTitle);
    }
    Ok(title.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> ProjectId {
        ProjectId(Uuid::new_v4())
    }

    fn item(
        project_id: ProjectId,
        kind: WorkItemKind,
        parent: Option<&WorkItem>,
    ) -> Result<WorkItem, WorkItemError> {
        WorkItem::create(NewWorkItem {
            project_id,
            number: 1,
            kind,
            title: " Login ",
            description: " With Google \n",
            parent,
            assignee_id: None,
            reporter_id: None,
        })
    }

    #[test]
    fn starts_to_do_with_trimmed_texts() {
        let epic = item(project(), WorkItemKind::Epic, None).unwrap();
        assert_eq!(
            (epic.title(), epic.description(), epic.status()),
            ("Login", "With Google", WorkItemStatus::Todo)
        );
    }

    #[test]
    fn follows_the_hierarchy_of_the_board() {
        use WorkItemKind::*;
        let project_id = project();
        let epic = item(project_id, Epic, None).unwrap();
        let story = item(project_id, Story, Some(&epic)).unwrap();
        let subtask = item(project_id, Subtask, Some(&story)).unwrap();
        assert_eq!(subtask.parent_id(), Some(story.id()));
        assert!(item(project_id, Bug, None).is_ok());

        let refused = [
            (Epic, Some(&epic)),
            (Story, Some(&story)),
            (Task, Some(&subtask)),
            (Subtask, None),
            (Subtask, Some(&epic)),
            (Subtask, Some(&subtask)),
        ];
        for (kind, parent) in refused {
            assert_eq!(
                item(project_id, kind, parent),
                Err(WorkItemError::WrongParent),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn the_parent_must_be_in_the_same_project() {
        let epic = item(project(), WorkItemKind::Epic, None).unwrap();
        assert_eq!(
            item(project(), WorkItemKind::Story, Some(&epic)),
            Err(WorkItemError::WrongParent)
        );
    }

    #[test]
    fn the_title_is_never_blank() {
        let mut task = item(project(), WorkItemKind::Task, None).unwrap();
        assert_eq!(task.rewrite(" \n", "x"), Err(WorkItemError::BlankTitle));
        task.rewrite(" Logout ", "").unwrap();
        assert_eq!((task.title(), task.description()), ("Logout", ""));
    }
}
