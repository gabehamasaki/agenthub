use uuid::Uuid;

use super::{agent::AgentId, seat::Seat, work_item::WorkItemId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskStatus {
    Queued,
    Running,
    /// For the tasks that were delegated from this one.
    Waiting,
    Done,
    Failed(TaskFailure),
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskFailure {
    /// AgentHub was closed before the task finished.
    Interrupted,
    /// The model declined to continue.
    Refused,
    /// The CLI stopped at its token or request limit.
    LimitReached,
    ProgramNotFound,
    LoginRequired,
    /// The CLI no longer offers the agent's model or effort level.
    ModelUnavailable(String),
    Unexpected(String),
}

/// The task that this one came from, and who delegated it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Origin {
    pub task_id: TaskId,
    pub delegator_id: AgentId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    id: TaskId,
    seat: Seat,
    /// `None` when the user assigned it.
    origin: Option<Origin>,
    description: String,
    status: TaskStatus,
    /// The card of the board that this task carries out.
    work_item: Option<WorkItemId>,
    /// What the assignee reported back, for whoever passed the task on.
    report: Option<String>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum TaskError {
    #[error("task description cannot be blank")]
    BlankDescription,
    #[error("the report cannot be blank")]
    BlankReport,
    #[error("task cannot change from its current status")]
    InvalidTransition,
}

impl Task {
    pub fn assign(seat: Seat, description: &str) -> Result<Self, TaskError> {
        Self::queue(seat, None, description)
    }

    /// Passes work from this task to someone else in the same project.
    pub fn delegate(&self, to: AgentId, description: &str) -> Result<Self, TaskError> {
        let seat = Seat {
            agent_id: to,
            ..self.seat
        };
        let origin = Origin {
            task_id: self.id,
            delegator_id: self.seat.agent_id,
        };
        Self::queue(seat, Some(origin), description)
    }

    fn queue(seat: Seat, origin: Option<Origin>, description: &str) -> Result<Self, TaskError> {
        let description = description.trim();
        if description.is_empty() {
            return Err(TaskError::BlankDescription);
        }
        Ok(Self::restore(
            TaskId(Uuid::new_v4()),
            seat,
            origin,
            description.to_owned(),
            TaskStatus::Queued,
        ))
    }

    /// Rebuilds a task that was already validated when it was assigned.
    pub fn restore(
        id: TaskId,
        seat: Seat,
        origin: Option<Origin>,
        description: String,
        status: TaskStatus,
    ) -> Self {
        Self {
            id,
            seat,
            origin,
            description,
            status,
            work_item: None,
            report: None,
        }
    }

    /// The task carries out this card, which follows it from now on.
    #[must_use]
    pub fn for_work_item(mut self, work_item: Option<WorkItemId>) -> Self {
        self.work_item = work_item;
        self
    }

    pub fn work_item(&self) -> Option<WorkItemId> {
        self.work_item
    }

    #[must_use]
    pub fn with_report(mut self, report: Option<String>) -> Self {
        self.report = report;
        self
    }

    pub fn report(&self) -> Option<&str> {
        self.report.as_deref()
    }

    pub fn write_report(&mut self, report: &str) -> Result<(), TaskError> {
        let report = report.trim();
        if report.is_empty() {
            return Err(TaskError::BlankReport);
        }
        self.report = Some(report.to_owned());
        Ok(())
    }

    pub fn start(&mut self) -> Result<(), TaskError> {
        if self.status != TaskStatus::Queued {
            return Err(TaskError::InvalidTransition);
        }
        self.status = TaskStatus::Running;
        Ok(())
    }

    /// Back to the queue after the app closed in the middle of it.
    pub fn recover(&mut self) -> Result<(), TaskError> {
        if self.status != TaskStatus::Running {
            return Err(TaskError::InvalidTransition);
        }
        self.status = TaskStatus::Queued;
        Ok(())
    }

    /// Until everything delegated from this task is closed.
    pub fn wait(&mut self) -> Result<(), TaskError> {
        if self.status != TaskStatus::Running {
            return Err(TaskError::InvalidTransition);
        }
        self.status = TaskStatus::Waiting;
        Ok(())
    }

    /// Goes back to the queue, for the agent to read the results.
    pub fn resume(&mut self) -> Result<(), TaskError> {
        if self.status != TaskStatus::Waiting {
            return Err(TaskError::InvalidTransition);
        }
        self.status = TaskStatus::Queued;
        Ok(())
    }

    pub fn complete(&mut self) -> Result<(), TaskError> {
        if self.status != TaskStatus::Running {
            return Err(TaskError::InvalidTransition);
        }
        self.status = TaskStatus::Done;
        Ok(())
    }

    pub fn fail(&mut self, failure: TaskFailure) -> Result<(), TaskError> {
        self.close(TaskStatus::Failed(failure))
    }

    pub fn cancel(&mut self) -> Result<(), TaskError> {
        self.close(TaskStatus::Cancelled)
    }

    fn close(&mut self, status: TaskStatus) -> Result<(), TaskError> {
        if !self.is_open() {
            return Err(TaskError::InvalidTransition);
        }
        self.status = status;
        Ok(())
    }

    pub fn is_open(&self) -> bool {
        matches!(
            self.status,
            TaskStatus::Queued | TaskStatus::Running | TaskStatus::Waiting
        )
    }

    pub fn origin(&self) -> Option<Origin> {
        self.origin
    }

    pub fn id(&self) -> TaskId {
        self.id
    }

    pub fn seat(&self) -> Seat {
        self.seat
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn status(&self) -> &TaskStatus {
        &self.status
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::project::ProjectId;

    fn seat() -> Seat {
        Seat {
            project_id: ProjectId(Uuid::new_v4()),
            agent_id: AgentId(Uuid::new_v4()),
        }
    }

    fn task() -> Task {
        Task::assign(seat(), " Fix the build ").unwrap()
    }

    #[test]
    fn starts_queued_with_a_trimmed_description() {
        let task = task();
        assert_eq!(task.description(), "Fix the build");
        assert_eq!(task.status(), &TaskStatus::Queued);
        assert_eq!(
            Task::assign(seat(), " \n"),
            Err(TaskError::BlankDescription)
        );
    }

    #[test]
    fn only_a_running_task_can_be_completed() {
        let mut task = task();
        assert_eq!(task.complete(), Err(TaskError::InvalidTransition));
        task.start().unwrap();
        assert_eq!(task.start(), Err(TaskError::InvalidTransition));
        task.complete().unwrap();
        assert_eq!(task.status(), &TaskStatus::Done);
    }

    #[test]
    fn whoever_delegates_waits_and_goes_back_to_the_queue() {
        let mut task = task();
        assert_eq!(task.wait(), Err(TaskError::InvalidTransition));
        task.start().unwrap();
        let passed_on = task
            .delegate(AgentId(Uuid::new_v4()), "Fix the tests")
            .unwrap();
        let origin = passed_on.origin().unwrap();
        assert_eq!(
            (origin.task_id, origin.delegator_id),
            (task.id(), task.seat().agent_id)
        );
        assert_eq!(passed_on.seat().project_id, task.seat().project_id);
        task.wait().unwrap();
        assert_eq!(task.complete(), Err(TaskError::InvalidTransition));
        task.resume().unwrap();
        assert_eq!(task.status(), &TaskStatus::Queued);
    }

    #[test]
    fn a_finished_task_never_changes_again() {
        let mut task = task();
        task.cancel().unwrap();
        assert_eq!(task.start(), Err(TaskError::InvalidTransition));
        assert_eq!(task.cancel(), Err(TaskError::InvalidTransition));
        assert_eq!(
            task.fail(TaskFailure::Interrupted),
            Err(TaskError::InvalidTransition)
        );
        assert_eq!(task.status(), &TaskStatus::Cancelled);
    }
}
