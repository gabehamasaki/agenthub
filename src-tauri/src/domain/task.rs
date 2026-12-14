use uuid::Uuid;

use super::agent::AgentId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskStatus {
    Queued,
    Running,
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
    Unexpected(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    id: TaskId,
    assignee: AgentId,
    description: String,
    status: TaskStatus,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum TaskError {
    #[error("task description cannot be blank")]
    BlankDescription,
    #[error("task cannot change from its current status")]
    InvalidTransition,
}

impl Task {
    pub fn assign(assignee: AgentId, description: &str) -> Result<Self, TaskError> {
        let description = description.trim();
        if description.is_empty() {
            return Err(TaskError::BlankDescription);
        }
        Ok(Self::restore(
            TaskId(Uuid::new_v4()),
            assignee,
            description.to_owned(),
            TaskStatus::Queued,
        ))
    }

    /// Rebuilds a task that was already validated when it was assigned.
    pub fn restore(id: TaskId, assignee: AgentId, description: String, status: TaskStatus) -> Self {
        Self {
            id,
            assignee,
            description,
            status,
        }
    }

    pub fn start(&mut self) -> Result<(), TaskError> {
        if self.status != TaskStatus::Queued {
            return Err(TaskError::InvalidTransition);
        }
        self.status = TaskStatus::Running;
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
        if !matches!(self.status, TaskStatus::Queued | TaskStatus::Running) {
            return Err(TaskError::InvalidTransition);
        }
        self.status = status;
        Ok(())
    }

    pub fn id(&self) -> TaskId {
        self.id
    }

    pub fn assignee(&self) -> AgentId {
        self.assignee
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

    fn task() -> Task {
        Task::assign(AgentId(Uuid::new_v4()), " Fix the build ").unwrap()
    }

    #[test]
    fn starts_queued_with_a_trimmed_description() {
        let task = task();
        assert_eq!(task.description(), "Fix the build");
        assert_eq!(task.status(), &TaskStatus::Queued);
        assert_eq!(
            Task::assign(AgentId(Uuid::new_v4()), " \n"),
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
