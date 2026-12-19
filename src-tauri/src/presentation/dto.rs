use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    application::{
        approvals::ApprovalRequest,
        cli_extensions::{CliExtension, CliExtensions, ExtensionKind, ExtensionOrigin},
        cycle_report::ReportedTask,
        godot::GodotStatus,
        ports::{
            AgentActivity, LiveAgent, Model, PendingPermission, PermissionKind, PermissionOption,
            PlanLimit, PlanWindow,
        },
        prompts::{CurrentPrompt, PromptKind},
        review_comments::CommentDraft,
        team_choice::TeamChoice,
        work_items::{WorkItemDraft, WorkItemEdit},
    },
    domain::{
        agent::{Agent, AgentId, AgentProfile, ModelChoice, Provider},
        attachment::Attachment,
        chat::ContextUsage,
        comment::Comment,
        conversation::{
            Entry, EntryContent, FileChange, PlanStep, StepStatus, ToolKind, ToolStatus,
        },
        gender::Gender,
        hiring::{Candidate, NewMember, Proposal},
        meeting::{Meeting, MeetingMessage, MeetingStatus, Speaker},
        memory::Memory,
        outfit::Outfit,
        plugin::Plugin,
        project::{Permissions, Project},
        project_skill::ProjectSkill,
        review_comment::{DiffSide, ReviewComment},
        seat::Seat,
        task::{Task, TaskFailure, TaskStatus},
        team::{Team, TeamId},
        usage::{DailySpend, TokenSpend},
        voice::Voice,
        voice_settings::{
            DictationModel, DictationProvider, ElevenLabsModel, SpeechProvider, VoiceSettings,
            VoiceSettingsError,
        },
        work_item::{WorkItem, WorkItemId, WorkItemKind, WorkItemStatus},
    },
    infrastructure::{
        git::GitStatus,
        git_changes::{ChangeKind, ChangedFile, FileDiff},
        voice::DownloadProgress,
    },
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitStatusDto {
    branch: Option<String>,
    changed_files: usize,
}

impl From<GitStatus> for GitStatusDto {
    fn from(status: GitStatus) -> Self {
        Self {
            branch: status.branch,
            changed_files: status.changed_files,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangedFileDto {
    path: String,
    kind: ChangeKindDto,
    /// `None` for a binary file.
    added: Option<usize>,
    removed: Option<usize>,
    /// A tracked file that the project's `protected_paths` keep out of commits.
    protected: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum ChangeKindDto {
    Added,
    Modified,
    Deleted,
}

impl ChangedFileDto {
    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn mark_protected(&mut self) {
        self.protected = true;
    }
}

impl From<ChangedFile> for ChangedFileDto {
    fn from(file: ChangedFile) -> Self {
        Self {
            path: file.path,
            kind: match file.kind {
                ChangeKind::Added => ChangeKindDto::Added,
                ChangeKind::Modified => ChangeKindDto::Modified,
                ChangeKind::Deleted => ChangeKindDto::Deleted,
            },
            added: file.lines.map(|lines| lines.added),
            removed: file.lines.map(|lines| lines.removed),
            protected: false,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDiffDto {
    text: String,
    truncated: bool,
}

impl From<FileDiff> for FileDiffDto {
    fn from(diff: FileDiff) -> Self {
        Self {
            text: diff.text,
            truncated: diff.truncated,
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDto {
    id: Uuid,
    team_id: Uuid,
    name: String,
    path: String,
    brief: Option<ProjectBriefDto>,
    permissions: PermissionsDto,
    /// Estimated, in millionths of a dollar. Absent: no limit.
    cycle_cost_cap_micros: Option<u64>,
    resumes_after_limit: bool,
    ceo_updates: bool,
    idle_renewal_percent: u8,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PermissionsDto {
    Ask,
    InsideProject,
    Everything,
}

impl From<Permissions> for PermissionsDto {
    fn from(permissions: Permissions) -> Self {
        match permissions {
            Permissions::Ask => Self::Ask,
            Permissions::InsideProject => Self::InsideProject,
            Permissions::Everything => Self::Everything,
        }
    }
}

impl From<PermissionsDto> for Permissions {
    fn from(permissions: PermissionsDto) -> Self {
        match permissions {
            PermissionsDto::Ask => Self::Ask,
            PermissionsDto::InsideProject => Self::InsideProject,
            PermissionsDto::Everything => Self::Everything,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ProjectBriefDto {
    pub kind: String,
    pub scope: String,
    pub tags: Vec<String>,
}

impl From<Project> for ProjectDto {
    fn from(project: Project) -> Self {
        Self {
            id: project.id().0,
            team_id: project.team_id().0,
            name: project.name().to_owned(),
            path: project.path().display().to_string(),
            brief: project.brief().map(|brief| ProjectBriefDto {
                kind: brief.kind().to_owned(),
                scope: brief.scope().to_owned(),
                tags: brief.tags().to_vec(),
            }),
            permissions: project.permissions().into(),
            cycle_cost_cap_micros: project.cycle_cost_cap(),
            resumes_after_limit: project.resumes_after_limit(),
            ceo_updates: project.ceo_updates(),
            idle_renewal_percent: project.idle_renewal_percent(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamDto {
    id: Uuid,
    name: String,
}

impl From<Team> for TeamDto {
    fn from(team: Team) -> Self {
        Self {
            id: team.id().0,
            name: team.name().to_owned(),
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TeamChoiceInput {
    Existing { id: Uuid },
    New { name: String },
}

impl From<TeamChoiceInput> for TeamChoice {
    fn from(choice: TeamChoiceInput) -> Self {
        match choice {
            TeamChoiceInput::Existing { id } => Self::Existing(TeamId(id)),
            TeamChoiceInput::New { name } => Self::New { name },
        }
    }
}

#[derive(Serialize)]
pub struct ElevenLabsVoiceDto {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceSettingsDto {
    pub speech_provider: String,
    pub elevenlabs_model: String,
    pub elevenlabs_voice_id: String,
    pub dictation_provider: String,
    pub dictation_model: String,
    pub language: Option<String>,
    pub read_aloud: bool,
    pub speed_percent: u32,
    pub send_pause_ms: u32,
    pub push_to_talk: String,
    /// The key itself never leaves the backend. Ignored when saving.
    #[serde(default)]
    pub elevenlabs_key_saved: bool,
    /// Permissions of the saved key that AgentHub does not need. Ignored when saving.
    #[serde(default)]
    pub elevenlabs_key_extra_permissions: Vec<String>,
}

impl From<VoiceSettings> for VoiceSettingsDto {
    fn from(settings: VoiceSettings) -> Self {
        Self {
            speech_provider: settings.speech_provider.id().to_string(),
            elevenlabs_model: settings.elevenlabs_model.id().to_string(),
            elevenlabs_voice_id: settings.elevenlabs_voice_id,
            dictation_provider: settings.dictation_provider.id().to_string(),
            dictation_model: settings.dictation_model.id().to_string(),
            language: settings.language,
            read_aloud: settings.read_aloud,
            speed_percent: settings.speed_percent,
            send_pause_ms: settings.send_pause_ms,
            push_to_talk: settings.push_to_talk,
            elevenlabs_key_saved: false,
            elevenlabs_key_extra_permissions: Vec::new(),
        }
    }
}

impl TryFrom<VoiceSettingsDto> for VoiceSettings {
    type Error = VoiceSettingsError;

    fn try_from(dto: VoiceSettingsDto) -> Result<Self, Self::Error> {
        Self {
            speech_provider: SpeechProvider::from_id(&dto.speech_provider)
                .ok_or(VoiceSettingsError::UnknownSpeechProvider)?,
            elevenlabs_model: ElevenLabsModel::from_id(&dto.elevenlabs_model)
                .ok_or(VoiceSettingsError::UnknownSpeechModel)?,
            elevenlabs_voice_id: dto.elevenlabs_voice_id,
            dictation_provider: DictationProvider::from_id(&dto.dictation_provider)
                .ok_or(VoiceSettingsError::UnknownProvider)?,
            dictation_model: DictationModel::from_id(&dto.dictation_model)
                .ok_or(VoiceSettingsError::UnknownModel)?,
            language: dto.language,
            read_aloud: dto.read_aloud,
            speed_percent: dto.speed_percent,
            send_pause_ms: dto.send_pause_ms,
            push_to_talk: dto.push_to_talk,
        }
        .validated()
    }
}

/// Megabytes still to download for each feature, `None` when it is ready.
#[derive(Serialize)]
pub struct MissingVoicesDto {
    pub dictation: Option<u64>,
    pub speech: Option<u64>,
}

#[derive(Clone, Serialize)]
pub struct DownloadProgressDto {
    received: u64,
    total: u64,
}

impl From<DownloadProgress> for DownloadProgressDto {
    fn from(progress: DownloadProgress) -> Self {
        Self {
            received: progress.received,
            total: progress.total,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VoiceDto {
    Cadu,
    CaduHigh,
    Faber,
    FaberHigh,
    Jeff,
    JeffLow,
    Edresson,
    EdressonHigh,
}

impl From<Voice> for VoiceDto {
    fn from(voice: Voice) -> Self {
        match voice {
            Voice::Cadu => Self::Cadu,
            Voice::CaduHigh => Self::CaduHigh,
            Voice::Faber => Self::Faber,
            Voice::FaberHigh => Self::FaberHigh,
            Voice::Jeff => Self::Jeff,
            Voice::JeffLow => Self::JeffLow,
            Voice::Edresson => Self::Edresson,
            Voice::EdressonHigh => Self::EdressonHigh,
        }
    }
}

impl From<VoiceDto> for Voice {
    fn from(voice: VoiceDto) -> Self {
        match voice {
            VoiceDto::Cadu => Self::Cadu,
            VoiceDto::CaduHigh => Self::CaduHigh,
            VoiceDto::Faber => Self::Faber,
            VoiceDto::FaberHigh => Self::FaberHigh,
            VoiceDto::Jeff => Self::Jeff,
            VoiceDto::JeffLow => Self::JeffLow,
            VoiceDto::Edresson => Self::Edresson,
            VoiceDto::EdressonHigh => Self::EdressonHigh,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GenderDto {
    Female,
    Male,
}

impl From<Gender> for GenderDto {
    fn from(gender: Gender) -> Self {
        match gender {
            Gender::Female => Self::Female,
            Gender::Male => Self::Male,
        }
    }
}

impl From<GenderDto> for Gender {
    fn from(gender: GenderDto) -> Self {
        match gender {
            GenderDto::Female => Self::Female,
            GenderDto::Male => Self::Male,
        }
    }
}

#[derive(Deserialize)]
#[serde(try_from = "String")]
pub struct OutfitDto(Outfit);

impl TryFrom<String> for OutfitDto {
    type Error = String;

    fn try_from(key: String) -> Result<Self, Self::Error> {
        Outfit::parse(&key)
            .map(Self)
            .ok_or_else(|| format!("unknown outfit: {key}"))
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderDto {
    Claude,
    Antigravity,
}

impl From<Provider> for ProviderDto {
    fn from(provider: Provider) -> Self {
        match provider {
            Provider::Claude => Self::Claude,
            Provider::Antigravity => Self::Antigravity,
        }
    }
}

impl From<ProviderDto> for Provider {
    fn from(provider: ProviderDto) -> Self {
        match provider {
            ProviderDto::Claude => Self::Claude,
            ProviderDto::Antigravity => Self::Antigravity,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct ModelChoiceDto {
    id: String,
    effort: Option<String>,
}

impl From<ModelChoice> for ModelChoiceDto {
    fn from(choice: ModelChoice) -> Self {
        Self {
            id: choice.model,
            effort: choice.effort,
        }
    }
}

impl From<ModelChoiceDto> for ModelChoice {
    fn from(choice: ModelChoiceDto) -> Self {
        Self {
            model: choice.id,
            effort: choice.effort,
        }
    }
}

#[derive(Serialize)]
pub struct ModelDto {
    id: String,
    name: String,
    efforts: Vec<EffortDto>,
}

#[derive(Serialize)]
struct EffortDto {
    id: String,
    name: String,
}

impl From<Model> for ModelDto {
    fn from(model: Model) -> Self {
        let efforts = model.efforts.into_iter().map(|effort| EffortDto {
            id: effort.id,
            name: effort.name,
        });
        Self {
            id: model.id,
            name: model.name,
            efforts: efforts.collect(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentDto {
    id: Uuid,
    /// Absent for the CEO.
    team_id: Option<Uuid>,
    name: String,
    role_title: String,
    area: Option<String>,
    instructions: String,
    /// Always set, as the voice: an agent without a chosen one has it picked by the app.
    outfit: &'static str,
    provider: ProviderDto,
    model: Option<ModelChoiceDto>,
    voice: VoiceDto,
    gender: GenderDto,
    reports_to: Option<Uuid>,
}

impl From<Agent> for AgentDto {
    fn from(agent: Agent) -> Self {
        let profile = agent.profile().clone();
        Self {
            id: agent.id().0,
            team_id: agent.team_id().map(|id| id.0),
            name: profile.name,
            role_title: profile.role_title,
            area: profile.area,
            instructions: profile.instructions,
            outfit: agent.outfit().key(),
            provider: profile.provider.into(),
            model: profile.model.map(Into::into),
            voice: agent.voice().into(),
            gender: agent.gender().into(),
            reports_to: agent.reports_to().map(|id| id.0),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposalDto {
    new_team: Option<String>,
    candidates: Vec<CandidateDto>,
}

impl From<Proposal> for ProposalDto {
    fn from(proposal: Proposal) -> Self {
        Self {
            new_team: proposal.new_team,
            candidates: proposal.candidates.into_iter().map(Into::into).collect(),
        }
    }
}

/// Someone suggested for a team. `reports_to` is the `id` of another candidate or of an agent.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateDto {
    id: String,
    name: String,
    role_title: String,
    area: Option<String>,
    instructions: String,
    provider: ProviderDto,
    model: Option<ModelChoiceDto>,
    reports_to: Option<String>,
    reason: String,
}

impl From<Candidate> for CandidateDto {
    fn from(candidate: Candidate) -> Self {
        let NewMember {
            key,
            profile,
            manager,
        } = candidate.member;
        Self {
            id: key,
            name: profile.name,
            role_title: profile.role_title,
            area: profile.area,
            instructions: profile.instructions,
            provider: profile.provider.into(),
            model: profile.model.map(Into::into),
            reports_to: manager,
            reason: candidate.reason,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewMemberInput {
    id: String,
    reports_to: Option<String>,
    #[serde(flatten)]
    profile: ProfileInput,
}

impl From<NewMemberInput> for NewMember {
    fn from(input: NewMemberInput) -> Self {
        Self {
            key: input.id,
            profile: input.profile.into(),
            manager: input.reports_to,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentInput {
    pub reports_to: Option<Uuid>,
    #[serde(flatten)]
    pub profile: ProfileInput,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileInput {
    name: String,
    role_title: String,
    #[serde(default)]
    area: Option<String>,
    instructions: String,
    provider: ProviderDto,
    model: Option<ModelChoiceDto>,
    /// Candidates proposed by the CEO have no outfit and no voice.
    outfit: Option<OutfitDto>,
    voice: Option<VoiceDto>,
    /// Absent for a new agent: the app guesses it from the name.
    #[serde(default)]
    gender: Option<GenderDto>,
}

impl From<ProfileInput> for AgentProfile {
    fn from(input: ProfileInput) -> Self {
        Self {
            name: input.name,
            role_title: input.role_title,
            area: input.area,
            instructions: input.instructions,
            outfit: input.outfit.map(|OutfitDto(outfit)| outfit),
            provider: input.provider.into(),
            model: input.model.map(Into::into),
            voice: input.voice.map(Into::into),
            gender: input.gender.map(Into::into),
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDto {
    id: Uuid,
    project_id: Uuid,
    assignee_id: Uuid,
    /// Absent when the user assigned it.
    delegator_id: Option<Uuid>,
    description: String,
    #[serde(flatten)]
    status: TaskStatusDto,
}

#[derive(Clone, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
enum TaskStatusDto {
    Queued,
    Running,
    Waiting,
    Done,
    Failed { failure: TaskFailureDto },
    Cancelled,
}

#[derive(Clone, Serialize)]
#[serde(tag = "code", content = "detail", rename_all = "camelCase")]
enum TaskFailureDto {
    Interrupted,
    Refused,
    LimitReached,
    ProgramNotFound,
    LoginRequired,
    ModelUnavailable(String),
    Unexpected(String),
}

impl From<&Task> for TaskDto {
    fn from(task: &Task) -> Self {
        Self {
            id: task.id().0,
            project_id: task.seat().project_id.0,
            assignee_id: task.seat().agent_id.0,
            delegator_id: task.origin().map(|origin| origin.delegator_id.0),
            description: task.description().to_owned(),
            status: match task.status() {
                TaskStatus::Queued => TaskStatusDto::Queued,
                TaskStatus::Running => TaskStatusDto::Running,
                TaskStatus::Waiting => TaskStatusDto::Waiting,
                TaskStatus::Done => TaskStatusDto::Done,
                TaskStatus::Failed(failure) => TaskStatusDto::Failed {
                    failure: failure.into(),
                },
                TaskStatus::Cancelled => TaskStatusDto::Cancelled,
            },
        }
    }
}

/// A task of a cycle, with who did it and everything they did in it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportedTaskDto {
    #[serde(flatten)]
    task: TaskDto,
    /// Absent when the agent left the team.
    agent_name: Option<String>,
    role_title: Option<String>,
    entries: Vec<EntryDto>,
    /// Estimated, in millionths of a dollar. Absent when nothing was spent or a model has no price.
    cost_micros: Option<u64>,
}

impl From<ReportedTask> for ReportedTaskDto {
    fn from(reported: ReportedTask) -> Self {
        let seat = reported.task.seat();
        let profile = reported.agent.as_ref().map(Agent::profile);
        Self {
            task: (&reported.task).into(),
            agent_name: profile.map(|profile| profile.name.clone()),
            role_title: profile.map(|profile| profile.role_title.clone()),
            entries: reported
                .entries
                .iter()
                .map(|entry| EntryDto::new(seat, entry))
                .collect(),
            cost_micros: if reported.spends.is_empty() {
                None
            } else {
                reported
                    .spends
                    .iter()
                    .map(TokenSpend::estimated_cost_micros)
                    .sum()
            },
        }
    }
}

impl From<&TaskFailure> for TaskFailureDto {
    fn from(failure: &TaskFailure) -> Self {
        match failure {
            TaskFailure::Interrupted => Self::Interrupted,
            TaskFailure::Refused => Self::Refused,
            TaskFailure::LimitReached => Self::LimitReached,
            TaskFailure::ProgramNotFound => Self::ProgramNotFound,
            TaskFailure::LoginRequired => Self::LoginRequired,
            TaskFailure::ModelUnavailable(choice) => Self::ModelUnavailable(choice.clone()),
            TaskFailure::Unexpected(detail) => Self::Unexpected(detail.clone()),
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryDto {
    id: Uuid,
    project_id: Uuid,
    agent_id: Uuid,
    task_id: Uuid,
    #[serde(flatten)]
    content: EntryContentDto,
}

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum EntryContentDto {
    Text {
        text: String,
    },
    #[serde(rename_all = "camelCase")]
    Tool {
        tool_kind: ToolKindDto,
        title: String,
        status: ToolStatusDto,
        changes: Vec<FileChangeDto>,
    },
    ChatLost,
    Handoff {
        note: String,
    },
    Plan {
        steps: Vec<PlanStepDto>,
    },
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlanStepDto {
    text: String,
    status: StepStatusDto,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
enum StepStatusDto {
    Pending,
    InProgress,
    Completed,
}

impl From<&PlanStep> for PlanStepDto {
    fn from(step: &PlanStep) -> Self {
        Self {
            text: step.text.clone(),
            status: match step.status {
                StepStatus::Pending => StepStatusDto::Pending,
                StepStatus::InProgress => StepStatusDto::InProgress,
                StepStatus::Completed => StepStatusDto::Completed,
            },
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
enum ToolKindDto {
    Read,
    Edit,
    Delete,
    Move,
    Search,
    Execute,
    Fetch,
    Other,
}

impl From<ToolKind> for ToolKindDto {
    fn from(kind: ToolKind) -> Self {
        match kind {
            ToolKind::Read => Self::Read,
            ToolKind::Edit => Self::Edit,
            ToolKind::Delete => Self::Delete,
            ToolKind::Move => Self::Move,
            ToolKind::Search => Self::Search,
            ToolKind::Execute => Self::Execute,
            ToolKind::Fetch => Self::Fetch,
            ToolKind::Other => Self::Other,
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
enum ToolStatusDto {
    Running,
    Completed,
    Failed,
}

impl EntryDto {
    pub fn new(seat: Seat, entry: &Entry) -> Self {
        Self {
            id: entry.id.0,
            project_id: seat.project_id.0,
            agent_id: seat.agent_id.0,
            task_id: entry.task_id.0,
            content: match &entry.content {
                EntryContent::Text(text) => EntryContentDto::Text { text: text.clone() },
                EntryContent::Tool {
                    kind,
                    title,
                    status,
                    changes,
                } => EntryContentDto::Tool {
                    changes: changes.iter().map(Into::into).collect(),
                    tool_kind: (*kind).into(),
                    title: title.clone(),
                    status: match status {
                        ToolStatus::Running => ToolStatusDto::Running,
                        ToolStatus::Completed => ToolStatusDto::Completed,
                        ToolStatus::Failed => ToolStatusDto::Failed,
                    },
                },
                EntryContent::ChatLost => EntryContentDto::ChatLost,
                EntryContent::Handoff(note) => EntryContentDto::Handoff { note: note.clone() },
                EntryContent::Plan(steps) => EntryContentDto::Plan {
                    steps: steps.iter().map(Into::into).collect(),
                },
            },
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveAgentDto {
    id: String,
    project_id: Uuid,
    agent_id: Uuid,
    activity: ActivityDto,
    permissions: Vec<PermissionDto>,
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum ActivityDto {
    Idle,
    Thinking,
    #[serde(rename_all = "camelCase")]
    UsingTool {
        tool_kind: ToolKindDto,
        title: String,
    },
    WritingHandoff,
    Resting,
    #[serde(rename_all = "camelCase")]
    WaitingForLimit {
        retry_at_ms: u64,
    },
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PermissionDto {
    id: u64,
    tool_kind: ToolKindDto,
    title: String,
    detail: Option<String>,
    changes: Vec<FileChangeDto>,
    options: Vec<PermissionOptionDto>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FileChangeDto {
    path: String,
    old_text: Option<String>,
    new_text: String,
}

impl From<&FileChange> for FileChangeDto {
    fn from(change: &FileChange) -> Self {
        Self {
            path: change.path.clone(),
            old_text: change.old_text.clone(),
            new_text: change.new_text.clone(),
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PermissionOptionDto {
    id: String,
    label: String,
    kind: PermissionKindDto,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
enum PermissionKindDto {
    AllowOnce,
    AllowAlways,
    RejectOnce,
    RejectAlways,
}

impl From<&LiveAgent> for LiveAgentDto {
    fn from(agent: &LiveAgent) -> Self {
        Self {
            id: seat_key(agent.seat),
            project_id: agent.seat.project_id.0,
            agent_id: agent.seat.agent_id.0,
            activity: match &agent.activity {
                AgentActivity::Idle => ActivityDto::Idle,
                AgentActivity::Thinking => ActivityDto::Thinking,
                AgentActivity::UsingTool { kind, title } => ActivityDto::UsingTool {
                    tool_kind: (*kind).into(),
                    title: title.clone(),
                },
                AgentActivity::WritingHandoff => ActivityDto::WritingHandoff,
                AgentActivity::Resting => ActivityDto::Resting,
                AgentActivity::WaitingForLimit { retry_at_ms } => ActivityDto::WaitingForLimit {
                    retry_at_ms: *retry_at_ms,
                },
            },
            permissions: agent.permissions.iter().map(Into::into).collect(),
        }
    }
}

impl From<&PendingPermission> for PermissionDto {
    fn from(permission: &PendingPermission) -> Self {
        Self {
            id: permission.id,
            tool_kind: permission.question.tool_kind.into(),
            title: permission.question.title.clone(),
            detail: permission.question.detail.clone(),
            changes: permission.question.changes.iter().map(Into::into).collect(),
            options: permission.question.options.iter().map(Into::into).collect(),
        }
    }
}

impl From<&PermissionOption> for PermissionOptionDto {
    fn from(option: &PermissionOption) -> Self {
        Self {
            id: option.id.clone(),
            label: option.label.clone(),
            kind: match option.kind {
                PermissionKind::AllowOnce => PermissionKindDto::AllowOnce,
                PermissionKind::AllowAlways => PermissionKindDto::AllowAlways,
                PermissionKind::RejectOnce => PermissionKindDto::RejectOnce,
                PermissionKind::RejectAlways => PermissionKindDto::RejectAlways,
            },
        }
    }
}

/// Identifies a seat in lists that cover every project.
fn seat_key(seat: Seat) -> String {
    format!("{}:{}", seat.project_id.0, seat.agent_id.0)
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextUsageDto {
    id: String,
    project_id: Uuid,
    agent_id: Uuid,
    used_tokens: Option<u64>,
    limit_tokens: Option<u64>,
}

impl ContextUsageDto {
    pub fn new(seat: Seat, context: Option<ContextUsage>) -> Self {
        Self {
            id: seat_key(seat),
            project_id: seat.project_id.0,
            agent_id: seat.agent_id.0,
            used_tokens: context.map(|context| context.used_tokens),
            limit_tokens: context.map(ContextUsage::limit_tokens),
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionCostDto {
    id: String,
    project_id: Uuid,
    agent_id: Uuid,
    cost_micros: u64,
}

impl SessionCostDto {
    pub fn new(seat: Seat, cost_micros: u64) -> Self {
        Self {
            id: seat_key(seat),
            project_id: seat.project_id.0,
            agent_id: seat.agent_id.0,
            cost_micros,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailySpendDto {
    day: String,
    project_id: Uuid,
    project_name: String,
    agent_id: Uuid,
    agent_name: String,
    model: String,
    input_tokens: u64,
    output_tokens: u64,
    cache_read_tokens: u64,
    cache_write_tokens: u64,
    /// Millionths of a dollar at API prices; `None` for a model without a known price.
    estimated_cost_micros: Option<u64>,
}

impl From<DailySpend> for DailySpendDto {
    fn from(daily: DailySpend) -> Self {
        Self {
            estimated_cost_micros: daily.spend.estimated_cost_micros(),
            day: daily.day,
            project_id: daily.project_id.0,
            project_name: daily.project_name,
            agent_id: daily.agent_id.0,
            agent_name: daily.agent_name,
            model: daily.spend.model,
            input_tokens: daily.spend.input_tokens,
            output_tokens: daily.spend.output_tokens,
            cache_read_tokens: daily.spend.cache_read_tokens,
            cache_write_tokens: daily.spend.cache_write_tokens,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanLimitDto {
    group: Option<String>,
    window: PlanWindowDto,
    used_percent: f64,
    resets_at: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum PlanWindowDto {
    FiveHours,
    Weekly,
}

impl From<PlanLimit> for PlanLimitDto {
    fn from(limit: PlanLimit) -> Self {
        Self {
            group: limit.group,
            window: match limit.window {
                PlanWindow::FiveHours => PlanWindowDto::FiveHours,
                PlanWindow::Weekly => PlanWindowDto::Weekly,
            },
            used_percent: limit.used_percent,
            resets_at: limit.resets_at,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptDto {
    id: &'static str,
    title: &'static str,
    is_skill: bool,
    only_ceo: bool,
    description: &'static str,
    placeholders: &'static [&'static str],
    text: String,
    is_edited: bool,
}

impl From<CurrentPrompt> for PromptDto {
    fn from(current: CurrentPrompt) -> Self {
        let CurrentPrompt {
            prompt,
            text,
            is_edited,
        } = current;
        Self {
            id: prompt.id,
            title: prompt.title,
            is_skill: prompt.kind != PromptKind::Base,
            only_ceo: prompt.kind == PromptKind::Skill { only_ceo: true },
            description: prompt.description,
            placeholders: prompt.placeholders,
            text,
            is_edited,
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkItemDto {
    id: Uuid,
    project_id: Uuid,
    number: u32,
    kind: WorkItemKindDto,
    title: String,
    description: String,
    status: WorkItemStatusDto,
    parent_id: Option<Uuid>,
    assignee_id: Option<Uuid>,
    /// Absent when the user created it.
    reporter_id: Option<Uuid>,
    /// Absent while the card waits for a tester.
    tested_by_id: Option<Uuid>,
}

impl From<&WorkItem> for WorkItemDto {
    fn from(item: &WorkItem) -> Self {
        Self {
            id: item.id().0,
            project_id: item.project_id().0,
            number: item.number(),
            kind: item.kind().into(),
            title: item.title().to_owned(),
            description: item.description().to_owned(),
            status: item.status().into(),
            parent_id: item.parent_id().map(|id| id.0),
            assignee_id: item.assignee_id().map(|id| id.0),
            reporter_id: item.reporter_id().map(|id| id.0),
            tested_by_id: item.tested_by().map(|id| id.0),
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApprovalRequestDto {
    id: u64,
    project_id: Uuid,
    agent_id: Uuid,
    title: String,
    description: String,
    files: Vec<String>,
}

impl From<&ApprovalRequest> for ApprovalRequestDto {
    fn from(request: &ApprovalRequest) -> Self {
        Self {
            id: request.id,
            project_id: request.seat.project_id.0,
            agent_id: request.seat.agent_id.0,
            title: request.title.clone(),
            description: request.description.clone(),
            files: request.files.clone(),
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentDto {
    id: Uuid,
    work_item_id: Uuid,
    /// Absent when the user wrote it.
    author_id: Option<Uuid>,
    body: String,
    created_at: String,
}

impl From<&Comment> for CommentDto {
    fn from(comment: &Comment) -> Self {
        Self {
            id: comment.id().0,
            work_item_id: comment.work_item_id().0,
            author_id: comment.author_id().map(|id| id.0),
            body: comment.body().to_owned(),
            created_at: comment.created_at().to_owned(),
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentDto {
    id: Uuid,
    work_item_id: Uuid,
    name: String,
    content: String,
    /// Absent when the user wrote it.
    author_id: Option<Uuid>,
}

impl From<&Attachment> for AttachmentDto {
    fn from(attachment: &Attachment) -> Self {
        Self {
            id: attachment.id().0,
            work_item_id: attachment.work_item_id().0,
            name: attachment.name().to_owned(),
            content: attachment.content().to_owned(),
            author_id: attachment.author_id().map(|id| id.0),
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WorkItemKindDto {
    Epic,
    Story,
    Task,
    Subtask,
    Bug,
}

impl From<WorkItemKind> for WorkItemKindDto {
    fn from(kind: WorkItemKind) -> Self {
        match kind {
            WorkItemKind::Epic => Self::Epic,
            WorkItemKind::Story => Self::Story,
            WorkItemKind::Task => Self::Task,
            WorkItemKind::Subtask => Self::Subtask,
            WorkItemKind::Bug => Self::Bug,
        }
    }
}

impl From<WorkItemKindDto> for WorkItemKind {
    fn from(kind: WorkItemKindDto) -> Self {
        match kind {
            WorkItemKindDto::Epic => Self::Epic,
            WorkItemKindDto::Story => Self::Story,
            WorkItemKindDto::Task => Self::Task,
            WorkItemKindDto::Subtask => Self::Subtask,
            WorkItemKindDto::Bug => Self::Bug,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WorkItemStatusDto {
    Backlog,
    Todo,
    InProgress,
    Testing,
    ReadyToDeploy,
    Done,
}

impl From<WorkItemStatus> for WorkItemStatusDto {
    fn from(status: WorkItemStatus) -> Self {
        match status {
            WorkItemStatus::Backlog => Self::Backlog,
            WorkItemStatus::Todo => Self::Todo,
            WorkItemStatus::InProgress => Self::InProgress,
            WorkItemStatus::Testing => Self::Testing,
            WorkItemStatus::ReadyToDeploy => Self::ReadyToDeploy,
            WorkItemStatus::Done => Self::Done,
        }
    }
}

impl From<WorkItemStatusDto> for WorkItemStatus {
    fn from(status: WorkItemStatusDto) -> Self {
        match status {
            WorkItemStatusDto::Backlog => Self::Backlog,
            WorkItemStatusDto::Todo => Self::Todo,
            WorkItemStatusDto::InProgress => Self::InProgress,
            WorkItemStatusDto::Testing => Self::Testing,
            WorkItemStatusDto::ReadyToDeploy => Self::ReadyToDeploy,
            WorkItemStatusDto::Done => Self::Done,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkItemDraftInput {
    kind: WorkItemKindDto,
    title: String,
    description: String,
    parent_id: Option<Uuid>,
    assignee_id: Option<Uuid>,
}

impl From<WorkItemDraftInput> for WorkItemDraft {
    fn from(input: WorkItemDraftInput) -> Self {
        Self {
            kind: input.kind.into(),
            title: input.title,
            description: input.description,
            parent_id: input.parent_id.map(WorkItemId),
            assignee_id: input.assignee_id.map(AgentId),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkItemEditInput {
    title: String,
    description: String,
    status: WorkItemStatusDto,
    assignee_id: Option<Uuid>,
}

impl From<WorkItemEditInput> for WorkItemEdit {
    fn from(input: WorkItemEditInput) -> Self {
        Self {
            title: input.title,
            description: input.description,
            status: input.status.into(),
            assignee_id: input.assignee_id.map(AgentId),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliExtensionsDto {
    extensions: Vec<CliExtensionDto>,
    unreadable: Vec<UnreadableSourceDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliExtensionDto {
    provider: ProviderDto,
    kind: &'static str,
    name: String,
    description: Option<String>,
    /// `user`, `project` or the name of the plugin that brings it.
    origin: OriginDto,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum OriginDto {
    User,
    Project,
    Plugin { name: String },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnreadableSourceDto {
    path: String,
    reason: String,
}

impl From<CliExtensions> for CliExtensionsDto {
    fn from(found: CliExtensions) -> Self {
        Self {
            extensions: found.extensions.into_iter().map(Into::into).collect(),
            unreadable: found
                .unreadable
                .into_iter()
                .map(|source| UnreadableSourceDto {
                    path: source.path.display().to_string(),
                    reason: source.reason,
                })
                .collect(),
        }
    }
}

impl From<CliExtension> for CliExtensionDto {
    fn from(extension: CliExtension) -> Self {
        Self {
            provider: extension.provider.into(),
            kind: match extension.kind {
                ExtensionKind::Skill => "skill",
                ExtensionKind::Plugin => "plugin",
                ExtensionKind::McpServer => "mcpServer",
            },
            name: extension.name,
            description: extension.description,
            origin: match extension.origin {
                ExtensionOrigin::User => OriginDto::User,
                ExtensionOrigin::Project => OriginDto::Project,
                ExtensionOrigin::Plugin(name) => OriginDto::Plugin { name },
            },
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewCommentDto {
    id: Uuid,
    path: String,
    side: DiffSideDto,
    first_line: u32,
    last_line: u32,
    quoted: String,
    body: String,
    is_resolved: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum DiffSideDto {
    Old,
    New,
}

impl From<&ReviewComment> for ReviewCommentDto {
    fn from(comment: &ReviewComment) -> Self {
        Self {
            id: comment.id().0,
            path: comment.path().to_owned(),
            side: match comment.side() {
                DiffSide::Old => DiffSideDto::Old,
                DiffSide::New => DiffSideDto::New,
            },
            first_line: comment.first_line(),
            last_line: comment.last_line(),
            quoted: comment.quoted().to_owned(),
            body: comment.body().to_owned(),
            is_resolved: comment.is_resolved(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentDraftInput {
    path: String,
    side: DiffSideDto,
    first_line: u32,
    last_line: u32,
    quoted: String,
    body: String,
}

impl From<CommentDraftInput> for CommentDraft {
    fn from(input: CommentDraftInput) -> Self {
        Self {
            path: input.path,
            side: match input.side {
                DiffSideDto::Old => DiffSide::Old,
                DiffSideDto::New => DiffSide::New,
            },
            first_line: input.first_line,
            last_line: input.last_line,
            quoted: input.quoted,
            body: input.body,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryDto {
    title: String,
    text: String,
    /// Null when the owner wrote it, or when the agent no longer exists.
    author: Option<String>,
    /// The agent whose note it is. Null for a note of the whole project.
    owner_id: Option<Uuid>,
    owner: Option<String>,
    /// The titles written as `[[Title]]` in the text.
    links: Vec<String>,
    recall_count: u32,
    last_recalled_at: Option<String>,
    updated_at: String,
    /// How many of the recalls were the app handing the note over, not the agent asking for it.
    injected_count: u32,
    scope_paths: Vec<String>,
    always_inject: bool,
    /// The files of its scope changed since it was written, or it expired: it is no longer handed over.
    stale: bool,
    expires_at: Option<String>,
}

impl MemoryDto {
    pub fn new(memory: &Memory, author: Option<String>, owner: Option<String>) -> Self {
        let usage = memory.usage();
        Self {
            title: memory.title().to_owned(),
            text: memory.body().to_owned(),
            author,
            owner_id: memory.owner_id().map(|id| id.0),
            owner,
            links: memory.links(),
            recall_count: usage.recall_count,
            last_recalled_at: usage.last_recalled_at.clone(),
            updated_at: usage.updated_at.clone(),
            injected_count: memory.push().injected_count,
            scope_paths: memory.push().scope_paths.clone(),
            always_inject: memory.push().always_inject,
            stale: memory.push().stale,
            expires_at: memory.push().expires_at.clone(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSkillDto {
    name: String,
    description: String,
    steps: String,
}

impl From<&ProjectSkill> for ProjectSkillDto {
    fn from(skill: &ProjectSkill) -> Self {
        Self {
            name: skill.name().to_owned(),
            description: skill.description().to_owned(),
            steps: skill.steps().to_owned(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingDto {
    id: Uuid,
    project_id: Uuid,
    topic: String,
    is_open: bool,
    round: u32,
    /// A draft while the meeting is open, the approved ones once it is closed.
    minutes: Option<String>,
    /// The CEO is still writing the minutes.
    writing_minutes: bool,
    participant_ids: Vec<Uuid>,
}

impl MeetingDto {
    pub fn writing_minutes(mut self, writing: bool) -> Self {
        self.writing_minutes = writing;
        self
    }
}

impl From<&Meeting> for MeetingDto {
    fn from(meeting: &Meeting) -> Self {
        Self {
            id: meeting.id().0,
            project_id: meeting.project_id().0,
            topic: meeting.topic().to_owned(),
            is_open: meeting.status() == MeetingStatus::Open,
            round: meeting.round(),
            minutes: meeting.minutes().map(str::to_owned),
            writing_minutes: false,
            participant_ids: meeting.participants().iter().map(|id| id.0).collect(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingMessageDto {
    /// Empty when the owner spoke.
    agent_id: Option<Uuid>,
    round: u32,
    body: String,
}

impl From<&MeetingMessage> for MeetingMessageDto {
    fn from(message: &MeetingMessage) -> Self {
        Self {
            agent_id: match message.speaker {
                Speaker::Owner => None,
                Speaker::Agent(id) => Some(id.0),
            },
            round: message.round,
            body: message.body.clone(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginDto {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    enabled: bool,
}

impl From<(Plugin, bool)> for PluginDto {
    fn from((plugin, enabled): (Plugin, bool)) -> Self {
        Self {
            id: plugin.id(),
            name: plugin.name(),
            description: plugin.description(),
            enabled,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GodotStatusDto {
    executable_path: Option<String>,
    version: Option<String>,
    problem: Option<String>,
}

impl From<GodotStatus> for GodotStatusDto {
    fn from(status: GodotStatus) -> Self {
        Self {
            executable_path: status.executable_path,
            version: status.version,
            problem: status.problem,
        }
    }
}
