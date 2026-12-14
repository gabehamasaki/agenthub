use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    application::ports::{
        AgentActivity, LiveAgent, PendingPermission, PermissionKind, PermissionOption, PlanLimit,
        PlanWindow,
    },
    domain::{
        agent::{Agent, AgentId, AgentProfile, Outfit, Provider},
        chat::{ContextLimit, ContextLimitTooLow, ContextUsage},
        conversation::{Entry, EntryContent, ToolStatus},
        project::Project,
        task::{Task, TaskFailure, TaskStatus},
    },
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDto {
    id: Uuid,
    name: String,
    path: String,
}

impl From<Project> for ProjectDto {
    fn from(project: Project) -> Self {
        Self {
            id: project.id().0,
            name: project.name().to_owned(),
            path: project.path().display().to_string(),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OutfitDto {
    Leader,
    Dev,
    Qa,
    Designer,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderDto {
    Claude,
    Antigravity,
}

impl From<ProviderDto> for Provider {
    fn from(provider: ProviderDto) -> Self {
        match provider {
            ProviderDto::Claude => Self::Claude,
            ProviderDto::Antigravity => Self::Antigravity,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentDto {
    id: Uuid,
    project_id: Uuid,
    name: String,
    role_title: String,
    instructions: String,
    outfit: OutfitDto,
    provider: ProviderDto,
    context_limit_tokens: u64,
    reports_to: Option<Uuid>,
}

impl From<Agent> for AgentDto {
    fn from(agent: Agent) -> Self {
        let profile = agent.profile().clone();
        Self {
            id: agent.id().0,
            project_id: agent.project_id().0,
            name: profile.name,
            role_title: profile.role_title,
            instructions: profile.instructions,
            outfit: match profile.outfit {
                Outfit::Leader => OutfitDto::Leader,
                Outfit::Dev => OutfitDto::Dev,
                Outfit::Qa => OutfitDto::Qa,
                Outfit::Designer => OutfitDto::Designer,
            },
            provider: match profile.provider {
                Provider::Claude => ProviderDto::Claude,
                Provider::Antigravity => ProviderDto::Antigravity,
            },
            context_limit_tokens: profile.context_limit.tokens(),
            reports_to: agent.reports_to().map(|id| id.0),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentInput {
    name: String,
    role_title: String,
    instructions: String,
    outfit: OutfitDto,
    provider: ProviderDto,
    context_limit_tokens: u64,
    pub reports_to: Option<Uuid>,
}

impl TryFrom<AgentInput> for AgentProfile {
    type Error = ContextLimitTooLow;

    fn try_from(input: AgentInput) -> Result<Self, Self::Error> {
        Ok(Self {
            name: input.name,
            role_title: input.role_title,
            instructions: input.instructions,
            outfit: match input.outfit {
                OutfitDto::Leader => Outfit::Leader,
                OutfitDto::Dev => Outfit::Dev,
                OutfitDto::Qa => Outfit::Qa,
                OutfitDto::Designer => Outfit::Designer,
            },
            provider: input.provider.into(),
            context_limit: ContextLimit::new(input.context_limit_tokens)?,
        })
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDto {
    id: Uuid,
    assignee_id: Uuid,
    description: String,
    #[serde(flatten)]
    status: TaskStatusDto,
}

#[derive(Clone, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
enum TaskStatusDto {
    Queued,
    Running,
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
    Unexpected(String),
}

impl From<&Task> for TaskDto {
    fn from(task: &Task) -> Self {
        Self {
            id: task.id().0,
            assignee_id: task.assignee().0,
            description: task.description().to_owned(),
            status: match task.status() {
                TaskStatus::Queued => TaskStatusDto::Queued,
                TaskStatus::Running => TaskStatusDto::Running,
                TaskStatus::Done => TaskStatusDto::Done,
                TaskStatus::Failed(failure) => TaskStatusDto::Failed {
                    failure: failure.into(),
                },
                TaskStatus::Cancelled => TaskStatusDto::Cancelled,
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
            TaskFailure::Unexpected(detail) => Self::Unexpected(detail.clone()),
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryDto {
    id: Uuid,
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
    Tool {
        title: String,
        status: ToolStatusDto,
    },
    ChatLost,
    Handoff {
        note: String,
    },
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
enum ToolStatusDto {
    Running,
    Completed,
    Failed,
}

impl EntryDto {
    pub fn new(agent_id: AgentId, entry: &Entry) -> Self {
        Self {
            id: entry.id.0,
            agent_id: agent_id.0,
            task_id: entry.task_id.0,
            content: match &entry.content {
                EntryContent::Text(text) => EntryContentDto::Text { text: text.clone() },
                EntryContent::Tool { title, status } => EntryContentDto::Tool {
                    title: title.clone(),
                    status: match status {
                        ToolStatus::Running => ToolStatusDto::Running,
                        ToolStatus::Completed => ToolStatusDto::Completed,
                        ToolStatus::Failed => ToolStatusDto::Failed,
                    },
                },
                EntryContent::ChatLost => EntryContentDto::ChatLost,
                EntryContent::Handoff(note) => EntryContentDto::Handoff { note: note.clone() },
            },
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveAgentDto {
    id: Uuid,
    activity: ActivityDto,
    permissions: Vec<PermissionDto>,
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum ActivityDto {
    Idle,
    Thinking,
    UsingTool { title: String },
    WritingHandoff,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PermissionDto {
    id: u64,
    title: String,
    detail: Option<String>,
    options: Vec<PermissionOptionDto>,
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
            id: agent.agent_id.0,
            activity: match &agent.activity {
                AgentActivity::Idle => ActivityDto::Idle,
                AgentActivity::Thinking => ActivityDto::Thinking,
                AgentActivity::UsingTool { title } => ActivityDto::UsingTool {
                    title: title.clone(),
                },
                AgentActivity::WritingHandoff => ActivityDto::WritingHandoff,
            },
            permissions: agent.permissions.iter().map(Into::into).collect(),
        }
    }
}

impl From<&PendingPermission> for PermissionDto {
    fn from(permission: &PendingPermission) -> Self {
        Self {
            id: permission.id,
            title: permission.question.title.clone(),
            detail: permission.question.detail.clone(),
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

/// `id` is the agent's.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextUsageDto {
    id: Uuid,
    used_tokens: Option<u64>,
}

impl ContextUsageDto {
    pub fn new(agent_id: AgentId, context: Option<ContextUsage>) -> Self {
        Self {
            id: agent_id.0,
            used_tokens: context.map(|context| context.used_tokens),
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
