use serde::Serialize;

use crate::{
    application::{
        create_agent::CreateAgentError, create_project::CreateProjectError,
        task_runner::TaskRunnerError, update_agent::UpdateAgentError,
    },
    domain::{
        agent::AgentError, chat::ContextLimitTooLow, project::ProjectError,
        repositories::RepositoryError, task::TaskError,
    },
};

/// The frontend translates `code`; `detail` carries the technical cause.
#[derive(Debug, Serialize)]
pub struct CommandError {
    code: &'static str,
    detail: String,
}

impl CommandError {
    fn new(code: &'static str, error: &impl ToString) -> Self {
        Self {
            code,
            detail: error.to_string(),
        }
    }
}

impl From<RepositoryError> for CommandError {
    fn from(error: RepositoryError) -> Self {
        Self::new("storageFailure", &error)
    }
}

impl From<AgentError> for CommandError {
    fn from(error: AgentError) -> Self {
        let code = match error {
            AgentError::BlankName => "blankAgentName",
            AgentError::BlankRoleTitle => "blankRoleTitle",
            AgentError::ManagerOutsideProject => "managerOutsideProject",
            AgentError::ReportingCycle => "reportingCycle",
        };
        Self::new(code, &error)
    }
}

impl From<ContextLimitTooLow> for CommandError {
    fn from(error: ContextLimitTooLow) -> Self {
        Self::new("contextLimitTooLow", &error)
    }
}

impl From<CreateProjectError> for CommandError {
    fn from(error: CreateProjectError) -> Self {
        let code = match error {
            CreateProjectError::Invalid(ProjectError::BlankName) => "blankProjectName",
            CreateProjectError::Invalid(ProjectError::RelativePath) => "relativePath",
            CreateProjectError::DirectoryNotFound => "directoryNotFound",
            CreateProjectError::DirectoryInUse => "directoryInUse",
            CreateProjectError::Repository(error) => return error.into(),
        };
        Self::new(code, &error)
    }
}

impl From<CreateAgentError> for CommandError {
    fn from(error: CreateAgentError) -> Self {
        match error {
            CreateAgentError::Invalid(error) => error.into(),
            CreateAgentError::ProjectNotFound => Self::new("projectNotFound", &error),
            CreateAgentError::Repository(error) => error.into(),
        }
    }
}

impl From<UpdateAgentError> for CommandError {
    fn from(error: UpdateAgentError) -> Self {
        match error {
            UpdateAgentError::Invalid(error) => error.into(),
            UpdateAgentError::AgentNotFound => Self::new("agentNotFound", &error),
            UpdateAgentError::Repository(error) => error.into(),
        }
    }
}

impl From<TaskRunnerError> for CommandError {
    fn from(error: TaskRunnerError) -> Self {
        let code = match error {
            TaskRunnerError::Invalid(TaskError::BlankDescription) => "blankDescription",
            TaskRunnerError::Invalid(TaskError::InvalidTransition) => "taskAlreadyFinished",
            TaskRunnerError::AgentNotFound => "agentNotFound",
            TaskRunnerError::TaskNotFound => "taskNotFound",
            TaskRunnerError::PermissionNotFound => "permissionNotFound",
            TaskRunnerError::Repository(error) => return error.into(),
        };
        Self::new(code, &error)
    }
}
