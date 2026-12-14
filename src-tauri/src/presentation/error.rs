use serde::Serialize;

use crate::{
    application::{
        change_team::ChangeTeamError,
        create_agent::CreateAgentError,
        create_ceo::CreateCeoError,
        create_project::CreateProjectError,
        describe_project::DescribeProjectError,
        documents::DocumentError,
        hire_team::HireTeamError,
        ports::{LoginError, RuntimeError},
        prompts::PromptError,
        task_runner::TaskRunnerError,
        team_choice::TeamChoiceError,
        update_agent::UpdateAgentError,
    },
    domain::{
        agent::AgentError,
        project::{BriefError, ProjectError},
        repositories::RepositoryError,
        task::TaskError,
        team::TeamError,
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
            AgentError::ManagerOutsideTeam => "managerOutsideTeam",
            AgentError::ReportingCycle => "reportingCycle",
        };
        Self::new(code, &error)
    }
}

impl From<TeamChoiceError> for CommandError {
    fn from(error: TeamChoiceError) -> Self {
        let code = match error {
            TeamChoiceError::Invalid(TeamError::BlankName) => "blankTeamName",
            TeamChoiceError::TeamNotFound => "teamNotFound",
            TeamChoiceError::Repository(error) => return error.into(),
        };
        Self::new(code, &error)
    }
}

impl From<ChangeTeamError> for CommandError {
    fn from(error: ChangeTeamError) -> Self {
        match error {
            ChangeTeamError::Team(error) => error.into(),
            ChangeTeamError::ProjectNotFound => Self::new("projectNotFound", &error),
            ChangeTeamError::TeamIsWorking => Self::new("teamIsWorking", &error),
            ChangeTeamError::Repository(error) => error.into(),
        }
    }
}

impl From<CreateProjectError> for CommandError {
    fn from(error: CreateProjectError) -> Self {
        let code = match error {
            CreateProjectError::Invalid(ProjectError::BlankName) => "blankProjectName",
            CreateProjectError::Invalid(ProjectError::RelativePath) => "relativePath",
            CreateProjectError::DirectoryNotFound => "directoryNotFound",
            CreateProjectError::DirectoryInUse => "directoryInUse",
            CreateProjectError::Team(error) => return error.into(),
            CreateProjectError::Repository(error) => return error.into(),
        };
        Self::new(code, &error)
    }
}

impl From<CreateAgentError> for CommandError {
    fn from(error: CreateAgentError) -> Self {
        match error {
            CreateAgentError::Invalid(error) => error.into(),
            CreateAgentError::TeamNotFound => Self::new("teamNotFound", &error),
            CreateAgentError::Repository(error) => error.into(),
        }
    }
}

impl From<CreateCeoError> for CommandError {
    fn from(error: CreateCeoError) -> Self {
        match error {
            CreateCeoError::Invalid(error) => error.into(),
            CreateCeoError::AlreadyExists => Self::new("ceoAlreadyExists", &error),
            CreateCeoError::Repository(error) => error.into(),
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
            TaskRunnerError::ProjectNotFound => "projectNotFound",
            TaskRunnerError::AgentOutsideProject => "agentOutsideProject",
            TaskRunnerError::TaskNotFound => "taskNotFound",
            TaskRunnerError::PermissionNotFound => "permissionNotFound",
            TaskRunnerError::Repository(error) => return error.into(),
        };
        Self::new(code, &error)
    }
}

impl From<RuntimeError> for CommandError {
    fn from(error: RuntimeError) -> Self {
        let code = match error {
            RuntimeError::ProgramNotFound(_) => "programNotFound",
            RuntimeError::LoginRequired => "loginRequired",
            RuntimeError::ModelUnavailable(_) => "modelUnavailable",
            RuntimeError::Unexpected(_) => "cliFailure",
        };
        Self::new(code, &error)
    }
}

impl From<LoginError> for CommandError {
    fn from(error: LoginError) -> Self {
        let code = match error {
            LoginError::NotStarted => "loginNotStarted",
            LoginError::Rejected => "loginRejected",
        };
        Self::new(code, &error)
    }
}

impl From<DescribeProjectError> for CommandError {
    fn from(error: DescribeProjectError) -> Self {
        let code = match error {
            DescribeProjectError::Invalid(BriefError::BlankKind) => "blankProjectKind",
            DescribeProjectError::ProjectNotFound => "projectNotFound",
            DescribeProjectError::Repository(error) => return error.into(),
        };
        Self::new(code, &error)
    }
}

impl From<PromptError> for CommandError {
    fn from(error: PromptError) -> Self {
        let code = match error {
            PromptError::NotFound(_) => "promptNotFound",
            PromptError::Blank => "blankPrompt",
            PromptError::Repository(error) => return error.into(),
        };
        Self::new(code, &error)
    }
}

impl From<DocumentError> for CommandError {
    fn from(error: DocumentError) -> Self {
        let code = match error {
            DocumentError::ProjectNotFound => "projectNotFound",
            DocumentError::UnreadableDirectory(_) => "unreadableDirectory",
            DocumentError::NotFound => "documentNotFound",
            DocumentError::NotAllowed => "documentNotAllowed",
            DocumentError::TooLarge => "documentTooLarge",
            DocumentError::Unreadable(_) => "unreadableDocument",
            DocumentError::Repository(error) => return error.into(),
        };
        Self::new(code, &error)
    }
}

impl From<HireTeamError> for CommandError {
    fn from(error: HireTeamError) -> Self {
        match error {
            HireTeamError::Invalid(error) => error.into(),
            HireTeamError::UnknownManager(_) | HireTeamError::RepeatedKey(_) => {
                Self::new("invalidProposal", &error)
            }
            HireTeamError::ProjectNotFound => Self::new("projectNotFound", &error),
            HireTeamError::InvalidTeam(TeamError::BlankName) => Self::new("blankTeamName", &error),
            HireTeamError::TeamIsWorking => Self::new("teamIsWorking", &error),
            HireTeamError::Repository(error) => error.into(),
        }
    }
}
