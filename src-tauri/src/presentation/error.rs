use serde::Serialize;

use crate::{
    application::dag_proposal::DagError,
    application::{
        change_team::ChangeTeamError,
        cli_extensions::CliExtensionsError,
        commit_changes::CommitError,
        create_agent::CreateAgentError,
        create_ceo::CreateCeoError,
        create_project::CreateProjectError,
        cycle_report::CycleReportError,
        describe_project::DescribeProjectError,
        documents::DocumentError,
        godot::GodotError,
        hire_team::HireTeamError,
        meetings::MeetingsError,
        ports::{LoginError, RuntimeError, SpeechError},
        project_skills::SaveSkillError,
        prompts::PromptError,
        read_aloud::ReadAloudError,
        review_comments::ReviewError,
        task_runner::TaskRunnerError,
        team_choice::TeamChoiceError,
        update_agent::UpdateAgentError,
        work_items::WorkItemsError,
    },
    domain::{
        agent::AgentError,
        meeting::MeetingError,
        memory::MemoryError,
        project::{BriefError, ProjectError},
        project_skill::ProjectSkillError,
        repositories::RepositoryError,
        review_comment::ReviewCommentError,
        task::TaskError,
        team::TeamError,
        work_item::WorkItemError,
    },
    infrastructure::{
        attachments::PastedImageError, cli_installer::InstallError, git::GitError,
        voice::VoiceError,
    },
    orchestration::{
        dependency_graph::{AddDependencyError, DependencyError},
        merge_queue::MergeError,
        workflow_engine::WorkflowError,
    },
};

/// The frontend translates `code`; `detail` carries the technical cause.
#[derive(Debug, Serialize)]
pub struct CommandError {
    code: &'static str,
    detail: String,
}

impl From<PastedImageError> for CommandError {
    fn from(error: PastedImageError) -> Self {
        let code = match error {
            PastedImageError::UnsupportedType(_) => "unsupportedImage",
            PastedImageError::Empty => "emptyImage",
            PastedImageError::RelativePath(_) => "relativePath",
            PastedImageError::TooLarge => "imageTooLarge",
            PastedImageError::Io(_) => "attachmentNotSaved",
        };
        Self::new(code, &error)
    }
}

impl CommandError {
    fn new(code: &'static str, error: &impl ToString) -> Self {
        Self {
            code,
            detail: error.to_string(),
        }
    }
}

impl CommandError {
    pub fn invalid_audio() -> Self {
        Self::new("invalidAudio", &"the recording is not 32-bit floats")
    }

    pub fn home_not_found(error: &tauri::Error) -> Self {
        Self::new("homeNotFound", error)
    }

    pub fn project_not_found() -> Self {
        Self::new("projectNotFound", &"project not found")
    }

    pub fn invalid_autonomy_mode(key: &str) -> Self {
        Self::new(
            "invalidAutonomyMode",
            &format!("not an autonomy mode: {key}"),
        )
    }

    pub fn blank_playbook_subject() -> Self {
        Self::new("blankPlaybookSubject", &"say what the playbook is about")
    }

    pub fn unknown_playbook(id: &str) -> Self {
        Self::new("unknownPlaybook", &format!("no playbook named {id}"))
    }

    pub fn agent_not_found() -> Self {
        Self::new("agentNotFound", &"agent not found")
    }

    pub fn plugin_not_found() -> Self {
        Self::new("pluginNotFound", &"plugin not found")
    }

    pub fn not_main_window() -> Self {
        Self::new("notMainWindow", &"only the main window installs updates")
    }

    pub fn no_update() -> Self {
        Self::new("noUpdate", &"this is already the latest version")
    }
}

impl From<tauri_plugin_updater::Error> for CommandError {
    fn from(error: tauri_plugin_updater::Error) -> Self {
        Self::new("updateFailed", &error)
    }
}

impl From<VoiceError> for CommandError {
    fn from(error: VoiceError) -> Self {
        let code = match error {
            VoiceError::Download(_) | VoiceError::WrongSize(..) => "voiceDownloadFailed",
            VoiceError::NotInstalled => "voiceNotInstalled",
            VoiceError::Unsupported => "voiceUnsupported",
            VoiceError::NothingHeard => "nothingHeard",
            VoiceError::Engine(_) | VoiceError::Io(_) => "voiceFailed",
        };
        Self::new(code, &error)
    }
}

impl From<ReadAloudError> for CommandError {
    fn from(error: ReadAloudError) -> Self {
        match error {
            ReadAloudError::AgentNotFound => Self::new("agentNotFound", &error),
            ReadAloudError::BlankText => Self::new("blankText", &error),
            ReadAloudError::Speech(SpeechError::NotInstalled) => {
                Self::new("voiceNotInstalled", &error)
            }
            ReadAloudError::Speech(SpeechError::Failed(_)) => Self::new("voiceFailed", &error),
            ReadAloudError::Repository(error) => error.into(),
        }
    }
}

impl From<GitError> for CommandError {
    fn from(error: GitError) -> Self {
        let code = match error {
            GitError::InvalidUrl(_) => "invalidRepositoryUrl",
            GitError::CloneFailed(_) => "cloneFailed",
            GitError::BlankCommitMessage => "blankCommitMessage",
            GitError::SyncFailed(_) => "gitSyncFailed",
            GitError::Unavailable(_) | GitError::Failed(_) => "gitFailure",
        };
        Self::new(code, &error)
    }
}

impl From<CommitError> for CommandError {
    fn from(error: CommitError) -> Self {
        let code = match error {
            CommitError::NoFilesChosen => "noFilesChosen",
            CommitError::InvalidPath(_) => "invalidCommitPath",
            CommitError::RunNotFound | CommitError::RunWithoutWorkspace => "runWithoutWorkspace",
            CommitError::ProtectedFiles(_) => "protectedFiles",
            CommitError::Git(error) => return error.into(),
            CommitError::Workspace(_) => "workspaceFailure",
            CommitError::Storage(error) => return error.into(),
        };
        Self::new(code, &error)
    }
}

impl From<AddDependencyError> for CommandError {
    fn from(error: AddDependencyError) -> Self {
        match error {
            AddDependencyError::Refused(DependencyError::SelfDependency) => {
                Self::new("selfDependency", &error)
            }
            AddDependencyError::Refused(DependencyError::Cycle) => {
                Self::new("dependencyCycle", &error)
            }
            AddDependencyError::Storage(error) => error.into(),
        }
    }
}

impl From<DagError> for CommandError {
    fn from(error: DagError) -> Self {
        match error {
            DagError::Storage(error) => error.into(),
            DagError::Card(error) => error.into(),
            DagError::BlankKeyOrTitle => Self::new("blankDagTitle", &error),
            error => Self::new("invalidDagProposal", &error),
        }
    }
}

impl From<WorkflowError> for CommandError {
    fn from(error: WorkflowError) -> Self {
        match error {
            WorkflowError::Storage(error) => error.into(),
            WorkflowError::Workspace(_) => Self::new("workspaceFailure", &error),
            WorkflowError::NoSuchRun => Self::new("runNotFound", &error),
            WorkflowError::WrongStatus(_) => Self::new("runWrongStatus", &error),
        }
    }
}

impl From<MergeError> for CommandError {
    fn from(error: MergeError) -> Self {
        match error {
            MergeError::Storage(error) => error.into(),
            MergeError::Workspace(_) => Self::new("workspaceFailure", &error),
            MergeError::Verification(_) => Self::new("verificationFailure", &error),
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
            TaskRunnerError::Invalid(TaskError::BlankReport) => "blankReport",
            TaskRunnerError::Invalid(TaskError::InvalidTransition) => "taskAlreadyFinished",
            TaskRunnerError::AgentNotFound => "agentNotFound",
            TaskRunnerError::ProjectNotFound => "projectNotFound",
            TaskRunnerError::AgentOutsideProject => "agentOutsideProject",
            TaskRunnerError::TaskNotFound => "taskNotFound",
            TaskRunnerError::PermissionNotFound => "permissionNotFound",
            TaskRunnerError::Busy => "agentBusy",
            TaskRunnerError::NotWorking
            | TaskRunnerError::NotSubordinate
            | TaskRunnerError::CardRequired
            | TaskRunnerError::TooManyDelegations
            | TaskRunnerError::Peer(_)
            | TaskRunnerError::NoPeerAnswer(_)
            | TaskRunnerError::AssistRefused(_) => "delegationRefused",
            TaskRunnerError::NoCommitMessage => "noCommitMessage",
            TaskRunnerError::Runtime(error) => return error.into(),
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
            RuntimeError::UsageLimit(_) => "usageLimit",
            RuntimeError::Unexpected(_) => "cliFailure",
        };
        Self::new(code, &error)
    }
}

impl From<InstallError> for CommandError {
    fn from(error: InstallError) -> Self {
        Self::new("installFailed", &error)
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

impl From<CliExtensionsError> for CommandError {
    fn from(error: CliExtensionsError) -> Self {
        match error {
            CliExtensionsError::ProjectNotFound => Self::new("projectNotFound", &error),
            CliExtensionsError::Repository(error) => error.into(),
        }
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

impl From<CycleReportError> for CommandError {
    fn from(error: CycleReportError) -> Self {
        match error {
            CycleReportError::TaskNotFound => Self::new("taskNotFound", &error),
            CycleReportError::Repository(error) => error.into(),
        }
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

impl From<MemoryError> for CommandError {
    fn from(error: MemoryError) -> Self {
        let code = match error {
            MemoryError::BlankTitle => "blankMemoryTitle",
            MemoryError::BlankBody => "blankMemoryText",
        };
        Self::new(code, &error)
    }
}

impl From<SaveSkillError> for CommandError {
    fn from(error: SaveSkillError) -> Self {
        let code = match &error {
            SaveSkillError::NameTaken(_) => "skillNameTaken",
            SaveSkillError::Invalid(ProjectSkillError::InvalidName) => "invalidSkillName",
            SaveSkillError::Invalid(ProjectSkillError::BlankDescription) => "blankSkillDescription",
            SaveSkillError::Invalid(ProjectSkillError::BlankSteps) => "blankSkillSteps",
            SaveSkillError::Repository(_) => "storageFailure",
        };
        Self::new(code, &error)
    }
}

impl From<ReviewError> for CommandError {
    fn from(error: ReviewError) -> Self {
        let code = match &error {
            ReviewError::ProjectNotFound => "projectNotFound",
            ReviewError::NotFound => "reviewCommentNotFound",
            ReviewError::Invalid(ReviewCommentError::BlankBody) => "blankComment",
            ReviewError::Invalid(
                ReviewCommentError::BlankPath | ReviewCommentError::InvalidLines,
            ) => "invalidCommentLines",
            ReviewError::Repository(_) => "storageFailure",
        };
        Self::new(code, &error)
    }
}

impl From<MeetingsError> for CommandError {
    fn from(error: MeetingsError) -> Self {
        let code = match error {
            MeetingsError::MeetingNotFound => "meetingNotFound",
            MeetingsError::ProjectNotFound => "projectNotFound",
            MeetingsError::NoCeo => "noCeo",
            MeetingsError::MinutesInProgress => "minutesInProgress",
            MeetingsError::AgentNotFound => "agentNotFound",
            MeetingsError::BlankMessage => "blankMessage",
            MeetingsError::Invalid(MeetingError::BlankTopic) => "blankMeetingTopic",
            MeetingsError::Invalid(MeetingError::NoParticipants) => "noMeetingParticipants",
            MeetingsError::Invalid(MeetingError::BlankMinutes | MeetingError::NoMinutes) => {
                "noMinutesToApprove"
            }
            MeetingsError::Invalid(MeetingError::Closed) => "meetingClosed",
            MeetingsError::Task(error) => return error.into(),
            MeetingsError::Repository(error) => return error.into(),
        };
        Self::new(code, &error)
    }
}

impl From<WorkItemsError> for CommandError {
    fn from(error: WorkItemsError) -> Self {
        let code = match error {
            WorkItemsError::ProjectNotFound => "projectNotFound",
            WorkItemsError::NotFound => "workItemNotFound",
            WorkItemsError::ParentNotFound => "parentNotFound",
            WorkItemsError::AssigneeOutsideProject => "agentOutsideProject",
            WorkItemsError::Invalid(WorkItemError::BlankTitle) => "blankTitle",
            WorkItemsError::Invalid(WorkItemError::WrongParent) => "wrongParent",
            WorkItemsError::InvalidAttachment(_) => "blankAttachmentName",
            WorkItemsError::InvalidComment(_) => "blankComment",
            WorkItemsError::Repository(error) => return error.into(),
        };
        Self::new(code, &error)
    }
}

impl From<GodotError> for CommandError {
    fn from(error: GodotError) -> Self {
        match error {
            GodotError::NotGodot(_) => Self::new("notGodot", &error),
            GodotError::Repository(error) => error.into(),
        }
    }
}
