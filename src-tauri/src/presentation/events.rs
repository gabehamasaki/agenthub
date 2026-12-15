use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::dto::{
    ApprovalRequestDto, AttachmentDto, CommentDto, ContextUsageDto, EntryDto, LiveAgentDto,
    ProjectDto, ProviderDto, SessionCostDto, TaskDto, WorkItemDto,
};
use crate::{
    application::{
        approvals::ApprovalRequest,
        ports::{LiveAgent, OfficeEvents},
    },
    domain::{
        agent::Provider,
        attachment::Attachment,
        chat::ContextUsage,
        comment::Comment,
        conversation::Entry,
        project::{Project, ProjectId},
        seat::Seat,
        task::Task,
        team::TeamId,
        work_item::WorkItem,
    },
    infrastructure::models::CachedModels,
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
