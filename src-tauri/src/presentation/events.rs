use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::dto::{
    ApprovalRequestDto, AttachmentDto, CommentDto, ContextUsageDto, EntryDto, LiveAgentDto,
    ProjectDto, ProviderDto, SessionCostDto, TaskDto, WorkItemDto,
};
use crate::{
    application::{
        approvals::ApprovalRequest,
        investor_update::{Snapshot, Working, investor_update},
        ports::{LiveAgent, OfficeEvents},
    },
    domain::{
        agent::Provider,
        attachment::Attachment,
        chat::ContextUsage,
        comment::Comment,
        conversation::Entry,
        project::{Project, ProjectId},
        repositories::{
            AgentRepository, ProjectRepository, RepositoryError, TaskRepository, WorkItemRepository,
        },
        seat::Seat,
        task::{Task, TaskStatus},
        team::TeamId,
        work_item::WorkItem,
    },
    infrastructure::{models::CachedModels, sqlite::SqliteDatabase},
};

#[derive(Clone)]
pub struct TauriEvents(pub AppHandle);

impl TauriEvents {
    fn emit(&self, event: &str, payload: impl Serialize + Clone) {
        // The window may already be closed; everything shown is also stored or queryable.
        if let Err(error) = self.0.emit(event, payload) {
            eprintln!("could not emit {event}: {error}");
        }
    }
}

impl OfficeEvents for TauriEvents {
    fn task_changed(&self, task: &Task) {
        self.emit("task-changed", TaskDto::from(task));
    }

    fn entry_changed(&self, seat: Seat, entry: &Entry) {
        self.emit("entry-changed", EntryDto::new(seat, entry));
    }

    fn agent_changed(&self, agent: &LiveAgent) {
        self.emit("agent-changed", LiveAgentDto::from(agent));
    }

    fn context_changed(&self, seat: Seat, context: Option<ContextUsage>) {
        self.emit("context-changed", ContextUsageDto::new(seat, context));
    }

    fn chat_archived(&self, seat: Seat) {
        self.emit("chat-archived", ContextUsageDto::new(seat, None));
    }

    fn session_cost_changed(&self, seat: Seat, cost_micros: u64) {
        self.emit(
            "session-cost-changed",
            SessionCostDto::new(seat, cost_micros),
        );
    }

    fn project_changed(&self, project: &Project) {
        self.emit("project-changed", ProjectDto::from(project.clone()));
    }

    fn proposal_changed(&self, project_id: ProjectId) {
        self.emit("proposal-changed", project_id.0);
    }

    fn dag_proposal_changed(&self, project_id: ProjectId) {
        self.emit("dag-proposal-changed", project_id.0);
    }

    fn work_item_changed(&self, item: &WorkItem) {
        self.emit("work-item-changed", WorkItemDto::from(item));
    }

    fn comment_added(&self, comment: &Comment) {
        self.emit("comment-added", CommentDto::from(comment));
    }

    fn attachment_changed(&self, attachment: &Attachment) {
        self.emit("attachment-changed", AttachmentDto::from(attachment));
    }

    fn approval_requested(&self, request: &ApprovalRequest) {
        self.emit("approval-requested", ApprovalRequestDto::from(request));
    }

    fn team_changed(&self, team_id: TeamId) {
        self.emit("team-changed", team_id.0);
    }
}

/// Asks each CLI for its models once per launch, and tells the screen only when a list changed.
pub async fn refresh_models(events: TauriEvents, models: CachedModels) {
    for provider in [Provider::Claude, Provider::Antigravity] {
        match models.refresh(provider).await {
            Ok(Some(_)) => events.emit("models-changed", ProviderDto::from(provider)),
            Ok(None) => {}
            Err(error) => eprintln!("could not list the models: {error}"),
        }
    }
}

/// How often the CEO looks at the board to report to the user.
const INVESTOR_UPDATE_EVERY: std::time::Duration = std::time::Duration::from_secs(30 * 60);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct InvestorUpdateDto {
    project_id: uuid::Uuid,
    ceo_id: uuid::Uuid,
    text: String,
}

/// Every half hour, gives the user the CEO's update of each project where the board moved.
/// The text is built here, so it costs no tokens and does not interrupt anyone's task.
pub async fn watch_team(events: TauriEvents, database: std::sync::Arc<SqliteDatabase>) {
    let mut last_seen: std::collections::HashMap<ProjectId, Snapshot> = Default::default();
    let mut ticker = tokio::time::interval(INVESTOR_UPDATE_EVERY);
    loop {
        ticker.tick().await;
        if let Err(error) = report_projects(&events, &database, &mut last_seen) {
            eprintln!("could not build the CEO's update: {error}");
        }
    }
}

fn report_projects(
    events: &TauriEvents,
    database: &SqliteDatabase,
    last_seen: &mut std::collections::HashMap<ProjectId, Snapshot>,
) -> Result<(), RepositoryError> {
    let Some(ceo) = AgentRepository::find_ceo(database)? else {
        return Ok(());
    };
    let open_tasks = database.unfinished_tasks()?;
    for project in ProjectRepository::list(database)? {
        if !project.ceo_updates() {
            last_seen.remove(&project.id());
            continue;
        }
        let cards = database.work_items_of(project.id())?;
        let current = Snapshot::of(&cards);
        // The first look only records where the board stands.
        let Some(previous) = last_seen.insert(project.id(), current) else {
            continue;
        };
        let mut working = Vec::new();
        for task in open_tasks.iter().filter(|task| {
            task.seat().project_id == project.id() && *task.status() == TaskStatus::Running
        }) {
            let Some(agent) = AgentRepository::find(database, task.seat().agent_id)? else {
                continue;
            };
            let card_number = match task.work_item() {
                Some(id) => database.find_work_item(id)?.map(|card| card.number()),
                None => None,
            };
            working.push(Working {
                agent: agent.profile().name.clone(),
                card_number,
            });
        }
        let Some(text) = investor_update(&previous, &cards, &working) else {
            continue;
        };
        events.emit(
            "investor-update",
            InvestorUpdateDto {
                project_id: project.id().0,
                ceo_id: ceo.id().0,
                text,
            },
        );
    }
    Ok(())
}
