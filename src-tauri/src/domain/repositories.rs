use std::path::Path;

use super::{
    agent::{Agent, AgentId},
    attachment::Attachment,
    chat::Chat,
    comment::Comment,
    conversation::Entry,
    hiring::Proposal,
    meeting::{Meeting, MeetingId, MeetingMessage, MeetingTaskKind},
    memory::Memory,
    plugin::Plugin,
    project::{Project, ProjectId},
    project_skill::ProjectSkill,
    review_comment::{ReviewComment, ReviewCommentId},
    seat::Seat,
    task::{Task, TaskId},
    team::{Team, TeamId},
    usage::{DailySpend, TokenSpend},
    voice_settings::VoiceSettings,
    work_item::{WorkItem, WorkItemId},
};

#[derive(Debug, thiserror::Error)]
#[error("storage failure: {0}")]
pub struct RepositoryError(#[source] pub Box<dyn std::error::Error + Send + Sync>);

pub trait ProjectRepository {
    fn save(&self, project: &Project) -> Result<(), RepositoryError>;
    fn find(&self, id: ProjectId) -> Result<Option<Project>, RepositoryError>;
    fn find_by_path(&self, path: &Path) -> Result<Option<Project>, RepositoryError>;
    /// Oldest first.
    fn list(&self) -> Result<Vec<Project>, RepositoryError>;
}

pub trait TeamRepository {
    fn save_team(&self, team: &Team) -> Result<(), RepositoryError>;
    fn find_team(&self, id: TeamId) -> Result<Option<Team>, RepositoryError>;
    /// Oldest first.
    fn list_teams(&self) -> Result<Vec<Team>, RepositoryError>;
}

pub trait AgentRepository {
    fn save(&self, agent: &Agent) -> Result<(), RepositoryError>;
    /// Saves every agent or none.
    fn save_all(&self, agents: &[Agent]) -> Result<(), RepositoryError>;
    fn find(&self, id: AgentId) -> Result<Option<Agent>, RepositoryError>;
    fn find_ceo(&self) -> Result<Option<Agent>, RepositoryError>;
    /// Oldest first.
    fn list_by_team(&self, team_id: TeamId) -> Result<Vec<Agent>, RepositoryError>;
}

pub trait TaskRepository {
    fn save_task(&self, task: &Task) -> Result<(), RepositoryError>;
    fn find_task(&self, id: TaskId) -> Result<Option<Task>, RepositoryError>;
    /// Oldest first.
    fn tasks_of(&self, seat: Seat) -> Result<Vec<Task>, RepositoryError>;
    /// Oldest first. The tasks of the chat on screen, or, when `archived`, those of the chats
    /// the agent already left behind.
    fn tasks_shown(&self, seat: Seat, archived: bool) -> Result<Vec<Task>, RepositoryError>;
    /// The agent's queued tasks in every project, oldest first.
    fn queued_tasks_of(&self, agent_id: AgentId) -> Result<Vec<Task>, RepositoryError>;
    /// Oldest first.
    fn tasks_delegated_from(&self, id: TaskId) -> Result<Vec<Task>, RepositoryError>;
    /// Every task that is still open, from all agents.
    fn unfinished_tasks(&self) -> Result<Vec<Task>, RepositoryError>;
}

pub trait ConversationRepository {
    fn save_entry(&self, entry: &Entry) -> Result<(), RepositoryError>;
    /// Entries of every task of the seat, oldest first.
    fn entries_of(&self, seat: Seat) -> Result<Vec<Entry>, RepositoryError>;
    /// Like `entries_of`, for the chat on screen or, when `archived`, the chats left behind.
    fn entries_shown(&self, seat: Seat, archived: bool) -> Result<Vec<Entry>, RepositoryError>;
    fn latest_handoff(&self, seat: Seat) -> Result<Option<String>, RepositoryError>;
}

pub trait ChatRepository {
    /// Replaces the seat's current chat.
    fn save_chat(&self, chat: &Chat) -> Result<(), RepositoryError>;
    fn chat_of(&self, seat: Seat) -> Result<Option<Chat>, RepositoryError>;
    /// Chats the agents will continue, which excludes those from a CLI they no longer use.
    fn current_chats(&self) -> Result<Vec<Chat>, RepositoryError>;
    fn delete_chat(&self, seat: Seat) -> Result<(), RepositoryError>;
    /// Moves what was said until now to the history, so that the chat on screen starts empty.
    fn archive_chat(&self, seat: Seat) -> Result<(), RepositoryError>;
    /// Drops the chat and hides everything said until now, so the agent starts from nothing.
    fn clear_history(&self, seat: Seat) -> Result<(), RepositoryError>;
}

/// The hires that the CEO proposed and the user has not answered, one proposal per project.
pub trait ProposalRepository {
    /// Replaces the open proposal. Without candidates, closes it.
    fn save_proposal(
        &self,
        project_id: ProjectId,
        proposal: &Proposal,
    ) -> Result<(), RepositoryError>;
    fn proposal_of(&self, project_id: ProjectId) -> Result<Proposal, RepositoryError>;
}

/// Only the prompts that the user changed.
pub trait PromptRepository {
    fn edited_prompt(&self, id: &str) -> Result<Option<String>, RepositoryError>;
    fn save_prompt(&self, id: &str, text: &str) -> Result<(), RepositoryError>;
    fn forget_prompt(&self, id: &str) -> Result<(), RepositoryError>;
}

/// What the agents keep about each project.
pub trait MemoryRepository {
    /// A memory with the same owner and title in the project (ignoring case) is replaced.
    fn save_memory(&self, memory: &Memory) -> Result<(), RepositoryError>;
    /// `owner` is the agent whose note it is, or `None` for the project's.
    fn find_memory(
        &self,
        project_id: ProjectId,
        owner: Option<AgentId>,
        title: &str,
    ) -> Result<Option<Memory>, RepositoryError>;
    /// Everyone's, the project's and each agent's, by title.
    fn memories_of(&self, project_id: ProjectId) -> Result<Vec<Memory>, RepositoryError>;
    /// Counts a consultation of the memory with this owner and title, if there is one.
    fn record_recall(
        &self,
        project_id: ProjectId,
        owner: Option<AgentId>,
        title: &str,
    ) -> Result<(), RepositoryError>;
    /// Whether there was one to delete.
    fn delete_memory(
        &self,
        project_id: ProjectId,
        owner: Option<AgentId>,
        title: &str,
    ) -> Result<bool, RepositoryError>;
}

/// The skills that the owner taught to each project.
pub trait ProjectSkillRepository {
    /// A skill with the same name in the project (ignoring case) is replaced.
    fn save_project_skill(&self, skill: &ProjectSkill) -> Result<(), RepositoryError>;
    fn find_project_skill(
        &self,
        project_id: ProjectId,
        name: &str,
    ) -> Result<Option<ProjectSkill>, RepositoryError>;
    /// By name.
    fn project_skills_of(
        &self,
        project_id: ProjectId,
    ) -> Result<Vec<ProjectSkill>, RepositoryError>;
    /// Whether there was one to delete.
    fn delete_project_skill(
        &self,
        project_id: ProjectId,
        name: &str,
    ) -> Result<bool, RepositoryError>;
}

/// The cards of each project's board.
pub trait WorkItemRepository {
    fn save_work_item(&self, item: &WorkItem) -> Result<(), RepositoryError>;
    fn find_work_item(&self, id: WorkItemId) -> Result<Option<WorkItem>, RepositoryError>;
    fn find_work_item_by_number(
        &self,
        project_id: ProjectId,
        number: u32,
    ) -> Result<Option<WorkItem>, RepositoryError>;
    /// Ordered by number.
    fn work_items_of(&self, project_id: ProjectId) -> Result<Vec<WorkItem>, RepositoryError>;
    /// The number that the project's next item takes.
    fn next_work_item_number(&self, project_id: ProjectId) -> Result<u32, RepositoryError>;
}

/// The notes written on cards.
pub trait CommentRepository {
    /// Stores the comment and returns it with the time it was stored.
    fn add_comment(&self, comment: &Comment) -> Result<Comment, RepositoryError>;
    /// Oldest first.
    fn comments_of(&self, work_item_id: WorkItemId) -> Result<Vec<Comment>, RepositoryError>;
}

/// The documents attached to cards.
pub trait AttachmentRepository {
    fn save_attachment(&self, attachment: &Attachment) -> Result<(), RepositoryError>;
    fn find_attachment_by_name(
        &self,
        work_item_id: WorkItemId,
        name: &str,
    ) -> Result<Option<Attachment>, RepositoryError>;
    /// Oldest first.
    fn attachments_of(&self, work_item_id: WorkItemId) -> Result<Vec<Attachment>, RepositoryError>;
}

/// What the user said about the code that the agents changed.
pub trait ReviewRepository {
    fn save_review_comment(&self, comment: &ReviewComment) -> Result<(), RepositoryError>;
    fn find_review_comment(
        &self,
        id: ReviewCommentId,
    ) -> Result<Option<ReviewComment>, RepositoryError>;
    /// Ordered by file and line.
    fn review_comments_of(
        &self,
        project_id: ProjectId,
    ) -> Result<Vec<ReviewComment>, RepositoryError>;
    fn delete_review_comment(&self, id: ReviewCommentId) -> Result<(), RepositoryError>;
}

/// The planning meetings and what was said in them.
pub trait MeetingRepository {
    fn save_meeting(&self, meeting: &Meeting) -> Result<(), RepositoryError>;
    fn find_meeting(&self, id: MeetingId) -> Result<Option<Meeting>, RepositoryError>;
    /// Newest first.
    fn meetings_of(&self, project_id: ProjectId) -> Result<Vec<Meeting>, RepositoryError>;
    fn append_meeting_message(&self, message: &MeetingMessage) -> Result<(), RepositoryError>;
    /// In the order they were said.
    fn meeting_messages_of(&self, id: MeetingId) -> Result<Vec<MeetingMessage>, RepositoryError>;
    /// Marks the task as one that the CEO runs for the meeting.
    fn link_meeting_task(
        &self,
        id: MeetingId,
        task_id: TaskId,
        kind: MeetingTaskKind,
    ) -> Result<(), RepositoryError>;
    fn meeting_of_task(
        &self,
        task_id: TaskId,
    ) -> Result<Option<(MeetingId, MeetingTaskKind)>, RepositoryError>;
    /// Whether the CEO is still writing the minutes: a task for them that has not ended.
    fn is_writing_minutes(&self, id: MeetingId) -> Result<bool, RepositoryError>;
    /// Who speaks in the round, in order, as the CEO chose.
    fn save_speaking_order(
        &self,
        id: MeetingId,
        round: u32,
        order: &[AgentId],
    ) -> Result<(), RepositoryError>;
    fn speaking_order(&self, id: MeetingId, round: u32) -> Result<Vec<AgentId>, RepositoryError>;
}

pub trait UsageRepository {
    /// Records what a turn of the task spent, dated now.
    fn record_spend(
        &self,
        seat: Seat,
        task_id: TaskId,
        spends: &[TokenSpend],
    ) -> Result<(), RepositoryError>;
    /// What the task spent, summed by model.
    fn spends_of_task(&self, task_id: TaskId) -> Result<Vec<TokenSpend>, RepositoryError>;
    /// Summed by day, project, agent and model. `days` counts back from now; `None` reads
    /// everything. Days begin at midnight `utc_offset_minutes` away from UTC.
    fn daily_spends(
        &self,
        days: Option<u32>,
        utc_offset_minutes: i32,
    ) -> Result<Vec<DailySpend>, RepositoryError>;
}

/// The plugins that the owner turned on, for each project. A project starts with none.
pub trait PluginRepository {
    fn enabled_plugins_of(&self, project_id: ProjectId) -> Result<Vec<Plugin>, RepositoryError>;
    fn set_plugin_enabled(
        &self,
        project_id: ProjectId,
        plugin: Plugin,
        enabled: bool,
    ) -> Result<(), RepositoryError>;
    /// Remembers that the plugin was found in the project. `false` if it already was, so that
    /// a plugin that the owner turned off is not turned on again.
    fn record_detection(
        &self,
        project_id: ProjectId,
        plugin: Plugin,
    ) -> Result<bool, RepositoryError>;
    /// Found plugins that the owner has not been told about yet.
    fn unacknowledged_detections_of(
        &self,
        project_id: ProjectId,
    ) -> Result<Vec<Plugin>, RepositoryError>;
    fn acknowledge_detection(
        &self,
        project_id: ProjectId,
        plugin: Plugin,
    ) -> Result<(), RepositoryError>;
}

/// The settings of the Godot plugin, for each project.
pub trait GodotSettingsRepository {
    fn godot_executable_of(&self, project_id: ProjectId)
    -> Result<Option<String>, RepositoryError>;
    /// `None` forgets the path.
    fn set_godot_executable(
        &self,
        project_id: ProjectId,
        executable_path: Option<&str>,
    ) -> Result<(), RepositoryError>;
}

/// How voice works for the whole app: dictation, reading aloud and talking.
pub trait VoiceSettingsRepository {
    /// The defaults while nothing has been saved.
    fn voice_settings(&self) -> Result<VoiceSettings, RepositoryError>;
    fn save_voice_settings(&self, settings: &VoiceSettings) -> Result<(), RepositoryError>;
    fn elevenlabs_api_key(&self) -> Result<Option<String>, RepositoryError>;
    /// Permissions found on the saved key that AgentHub does not need.
    fn elevenlabs_key_extras(&self) -> Result<Vec<String>, RepositoryError>;
    /// `None` forgets the key and its extras.
    fn save_elevenlabs_api_key(
        &self,
        api_key: Option<&str>,
        extra_permissions: &[&str],
    ) -> Result<(), RepositoryError>;
}
