use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

use super::ports::{
    AgentActivity, AgentRuntime, LiveAgent, OfficeEvents, PendingPermission, PermissionQuestion,
    RuntimeError, TurnObserver, TurnOutcome, TurnRequest, TurnUpdate,
};
use crate::domain::{
    agent::{Agent, AgentId},
    chat::Chat,
    conversation::{Entry, EntryContent, ToolStatus},
    project::Project,
    repositories::{
        AgentRepository, ChatRepository, ConversationRepository, ProjectRepository,
        RepositoryError, TaskRepository,
    },
    task::{Task, TaskError, TaskFailure, TaskId},
};

pub trait WorkStore:
    ProjectRepository
    + AgentRepository
    + TaskRepository
    + ConversationRepository
    + ChatRepository
    + Send
    + Sync
    + 'static
{
}

impl<T> WorkStore for T where
    T: ProjectRepository
        + AgentRepository
        + TaskRepository
        + ConversationRepository
        + ChatRepository
        + Send
        + Sync
        + 'static
{
}

#[derive(Debug, thiserror::Error)]
pub enum TaskRunnerError {
    #[error(transparent)]
    Invalid(#[from] TaskError),
    #[error("agent not found")]
    AgentNotFound,
    #[error("task not found")]
    TaskNotFound,
    #[error("permission request was already answered or cancelled")]
    PermissionNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Gives each agent one task at a time, in the order they were assigned.
pub struct TaskRunner<S, R, E> {
    store: Arc<S>,
    runtime: R,
    events: E,
    /// Agents that are working. An agent without a desk is idle.
    desks: Mutex<HashMap<AgentId, Desk>>,
    next_permission_id: AtomicU64,
    closing: AtomicBool,
}

struct Desk {
    task_id: TaskId,
    activity: AgentActivity,
    permissions: Vec<(PendingPermission, oneshot::Sender<String>)>,
    cancel: CancellationToken,
}

impl Desk {
    fn new(task_id: TaskId) -> Self {
        Self {
            task_id,
            activity: AgentActivity::Thinking,
            permissions: Vec::new(),
            cancel: CancellationToken::new(),
        }
    }

    fn snapshot(&self, agent_id: AgentId) -> LiveAgent {
        LiveAgent {
            agent_id,
            activity: self.activity.clone(),
            permissions: self
                .permissions
                .iter()
                .map(|(permission, _)| permission.clone())
                .collect(),
        }
    }
}

impl<S: WorkStore, R: AgentRuntime, E: OfficeEvents> TaskRunner<S, R, E> {
    pub fn new(store: Arc<S>, runtime: R, events: E) -> Self {
        Self {
            store,
            runtime,
            events,
            desks: Mutex::default(),
            next_permission_id: AtomicU64::default(),
            closing: AtomicBool::default(),
        }
    }

    /// Closes tasks left behind by a previous run. Call once, before assigning work.
    pub fn fail_interrupted_tasks(&self) -> Result<(), TaskRunnerError> {
        for mut task in self.store.unfinished_tasks()? {
            task.fail(TaskFailure::Interrupted)?;
            self.store.save_task(&task)?;
        }
        Ok(())
    }

    /// Queues the task and wakes the agent up. Must be called inside a Tokio runtime.
    pub fn assign_task(
        self: &Arc<Self>,
        agent_id: AgentId,
        description: &str,
    ) -> Result<Task, TaskRunnerError> {
        if AgentRepository::find(&*self.store, agent_id)?.is_none() {
            return Err(TaskRunnerError::AgentNotFound);
        }
        let task = Task::assign(agent_id, description)?;
        self.save_task(&task)?;
        if let Some(first) = self.take_next_task(agent_id, false)? {
            tokio::spawn(Arc::clone(self).work_through_queue(agent_id, first));
        }
        Ok(task)
    }

    pub fn cancel_task(&self, task_id: TaskId) -> Result<(), TaskRunnerError> {
        // Holding the desks keeps the agent from starting this task meanwhile.
        let mut desks = self.desks();
        if let Some(desk) = desks.values_mut().find(|desk| desk.task_id == task_id) {
            desk.cancel.cancel();
            desk.permissions.clear();
            return Ok(());
        }
        let mut task = self
            .store
            .find_task(task_id)?
            .ok_or(TaskRunnerError::TaskNotFound)?;
        task.cancel()?;
        self.save_task(&task)
    }

    pub fn answer_permission(
        &self,
        agent_id: AgentId,
        permission_id: u64,
        option_id: String,
    ) -> Result<(), TaskRunnerError> {
        let mut desks = self.desks();
        let desk = desks
            .get_mut(&agent_id)
            .ok_or(TaskRunnerError::PermissionNotFound)?;
        let position = desk
            .permissions
            .iter()
            .position(|(permission, _)| {
                let options = &permission.question.options;
                permission.id == permission_id
                    && options.iter().any(|option| option.id == option_id)
            })
            .ok_or(TaskRunnerError::PermissionNotFound)?;
        let (_, reply) = desk.permissions.remove(position);
        self.events.agent_changed(&desk.snapshot(agent_id));
        reply
            .send(option_id)
            .map_err(|_| TaskRunnerError::PermissionNotFound)
    }

    pub fn working_agents(&self) -> Vec<LiveAgent> {
        self.desks()
            .iter()
            .map(|(agent_id, desk)| desk.snapshot(*agent_id))
            .collect()
    }

    /// Cancels the running tasks and waits for the agents' processes to end.
    pub async fn shut_down(&self) {
        self.closing.store(true, Ordering::Relaxed);
        for desk in self.desks().values_mut() {
            desk.cancel.cancel();
            desk.permissions.clear();
        }
        while !self.desks().is_empty() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    async fn work_through_queue(self: Arc<Self>, agent_id: AgentId, first: Started) {
        let mut next = Some(first);
        while let Some(started) = next {
            let finished = self.work_on(started).await;
            next = finished
                .and_then(|()| self.take_next_task(agent_id, true))
                .unwrap_or_else(|error| {
                    eprintln!("agent {} stopped working: {error}", agent_id.0);
                    self.leave_desk(&mut self.desks(), agent_id);
                    None
                });
        }
    }

    /// Starts the oldest queued task, or sends the agent home when there is none.
    /// `at_desk` says whether the caller is the agent's own queue loop.
    fn take_next_task(
        &self,
        agent_id: AgentId,
        at_desk: bool,
    ) -> Result<Option<Started>, TaskRunnerError> {
        let mut desks = self.desks();
        if desks.contains_key(&agent_id) != at_desk {
            return Ok(None);
        }
        let next = match self.closing.load(Ordering::Relaxed) {
            true => None,
            false => self.store.next_queued_task(agent_id)?,
        };
        let Some(mut task) = next else {
            self.leave_desk(&mut desks, agent_id);
            return Ok(None);
        };
        task.start()?;
        self.save_task(&task)?;
        let desk = Desk::new(task.id());
        self.events.agent_changed(&desk.snapshot(agent_id));
        let cancel = desk.cancel.clone();
        desks.insert(agent_id, desk);
        Ok(Some(Started { task, cancel }))
    }

    async fn work_on(self: &Arc<Self>, started: Started) -> Result<(), TaskRunnerError> {
        let Started { mut task, cancel } = started;
        let agent = AgentRepository::find(&*self.store, task.assignee())?
            .ok_or(TaskRunnerError::AgentNotFound)?;
        let project = ProjectRepository::find(&*self.store, agent.project_id())?
            .ok_or(TaskRunnerError::AgentNotFound)?;
        let chat = self
            .store
            .chat_of(agent.id())?
            .filter(|chat| chat.provider == agent.profile().provider);
        let request = TurnRequest {
            provider: agent.profile().provider,
            directory: project.path().to_owned(),
            role_instructions: role_instructions(&agent, &project),
            session_id: chat.as_ref().map(|chat| chat.session_id.clone()),
            prompt: task.description().to_owned(),
        };
        let recorder = Arc::new(TurnRecorder {
            runner: Arc::clone(self),
            agent,
            task_id: task.id(),
            cancel: cancel.clone(),
            notes: Mutex::new(Notes {
                chat,
                ..Notes::default()
            }),
        });

        let outcome = self
            .runtime
            .run_turn(request, cancel, Arc::clone(&recorder))
            .await;
        recorder.finish()?;
        match outcome {
            Ok(TurnOutcome::Completed) => task.complete()?,
            Ok(TurnOutcome::Cancelled) => task.cancel()?,
            Ok(TurnOutcome::Refused) => task.fail(TaskFailure::Refused)?,
            Ok(TurnOutcome::LimitReached) => task.fail(TaskFailure::LimitReached)?,
            Err(error) => task.fail(error.into())?,
        }
        self.save_task(&task)
    }

    fn save_task(&self, task: &Task) -> Result<(), TaskRunnerError> {
        self.store.save_task(task)?;
        self.events.task_changed(task);
        Ok(())
    }

    fn leave_desk(&self, desks: &mut HashMap<AgentId, Desk>, agent_id: AgentId) {
        desks.remove(&agent_id);
        self.events.agent_changed(&LiveAgent {
            agent_id,
            activity: AgentActivity::Idle,
            permissions: Vec::new(),
        });
    }

    fn show_activity(&self, agent_id: AgentId, activity: AgentActivity) {
        let mut desks = self.desks();
        let Some(desk) = desks.get_mut(&agent_id) else {
            return;
        };
        if desk.activity == activity {
            return;
        }
        desk.activity = activity;
        self.events.agent_changed(&desk.snapshot(agent_id));
    }

    fn desks(&self) -> MutexGuard<'_, HashMap<AgentId, Desk>> {
        self.desks.lock().expect("a desk operation panicked")
    }
}

struct Started {
    task: Task,
    cancel: CancellationToken,
}

fn role_instructions(agent: &Agent, project: &Project) -> String {
    let profile = agent.profile();
    format!(
        "You are {}, {} of the team working on the project \"{}\".\n\n{}",
        profile.name,
        profile.role_title,
        project.name(),
        profile.instructions
    )
    .trim_end()
    .to_owned()
}

impl From<RuntimeError> for TaskFailure {
    fn from(error: RuntimeError) -> Self {
        match error {
            RuntimeError::ProgramNotFound(_) => Self::ProgramNotFound,
            RuntimeError::LoginRequired => Self::LoginRequired,
            RuntimeError::Unexpected(detail) => Self::Unexpected(detail),
        }
    }
}

/// Saves what the agent says and does while a turn runs.
struct TurnRecorder<S, R, E> {
    runner: Arc<TaskRunner<S, R, E>>,
    agent: Agent,
    task_id: TaskId,
    cancel: CancellationToken,
    notes: Mutex<Notes>,
}

#[derive(Default)]
struct Notes {
    chat: Option<Chat>,
    /// Text still being streamed. A tool call closes it, so later text starts a new entry.
    open_text: Option<Entry>,
    tools: HashMap<String, Entry>,
    storage_error: Option<RepositoryError>,
}

impl<S: WorkStore, R: AgentRuntime, E: OfficeEvents> TurnRecorder<S, R, E> {
    fn record(&self, notes: &mut Notes, update: TurnUpdate) -> Result<(), RepositoryError> {
        match update {
            TurnUpdate::ChatOpened { session_id } => self.open_chat(notes, session_id),
            TurnUpdate::Text(chunk) => self.append_text(notes, &chunk),
            TurnUpdate::Tool {
                call_id,
                title,
                status,
            } => self.update_tool(notes, call_id, title, status),
            TurnUpdate::ContextMeasured(usage) => {
                let Some(chat) = &mut notes.chat else {
                    return Ok(());
                };
                chat.context = Some(usage);
                self.runner.store.save_chat(chat)
            }
        }
    }

    fn open_chat(&self, notes: &mut Notes, session_id: String) -> Result<(), RepositoryError> {
        if notes
            .chat
            .as_ref()
            .is_some_and(|chat| chat.session_id == session_id)
        {
            return Ok(());
        }
        let chat = Chat {
            agent_id: self.agent.id(),
            provider: self.agent.profile().provider,
            session_id,
            context: None,
        };
        self.runner.store.save_chat(&chat)?;
        if notes.chat.replace(chat).is_some() {
            self.save_entry(&Entry::new(self.task_id, EntryContent::ChatLost))?;
        }
        Ok(())
    }

    fn append_text(&self, notes: &mut Notes, chunk: &str) -> Result<(), RepositoryError> {
        let entry = notes
            .open_text
            .get_or_insert_with(|| Entry::new(self.task_id, EntryContent::Text(String::new())));
        if let EntryContent::Text(text) = &mut entry.content {
            text.push_str(chunk);
        }
        self.save_entry(entry)?;
        self.runner
            .show_activity(self.agent.id(), AgentActivity::Thinking);
        Ok(())
    }

    fn update_tool(
        &self,
        notes: &mut Notes,
        call_id: String,
        new_title: Option<String>,
        new_status: Option<ToolStatus>,
    ) -> Result<(), RepositoryError> {
        notes.open_text = None;
        let entry = notes.tools.entry(call_id).or_insert_with(|| {
            let content = EntryContent::Tool {
                title: String::new(),
                status: ToolStatus::Running,
            };
            Entry::new(self.task_id, content)
        });
        let EntryContent::Tool { title, status } = &mut entry.content else {
            return Ok(());
        };
        if let Some(new_title) = new_title {
            *title = new_title;
        }
        if let Some(new_status) = new_status {
            *status = new_status;
        }
        let activity = match status {
            ToolStatus::Running => AgentActivity::UsingTool {
                title: title.clone(),
            },
            ToolStatus::Completed | ToolStatus::Failed => AgentActivity::Thinking,
        };
        self.save_entry(entry)?;
        self.runner.show_activity(self.agent.id(), activity);
        Ok(())
    }

    /// Closes tool calls that a cancelled or broken turn left open.
    fn finish(&self) -> Result<(), RepositoryError> {
        let mut notes = self.notes();
        if let Some(error) = notes.storage_error.take() {
            return Err(error);
        }
        for entry in notes.tools.values_mut() {
            let EntryContent::Tool { status, .. } = &mut entry.content else {
                continue;
            };
            if *status != ToolStatus::Running {
                continue;
            }
            *status = ToolStatus::Failed;
            self.save_entry(entry)?;
        }
        Ok(())
    }

    fn save_entry(&self, entry: &Entry) -> Result<(), RepositoryError> {
        self.runner.store.save_entry(entry)?;
        self.runner.events.entry_changed(self.agent.id(), entry);
        Ok(())
    }

    fn notes(&self) -> MutexGuard<'_, Notes> {
        self.notes.lock().expect("a turn update panicked")
    }
}

impl<S: WorkStore, R: AgentRuntime, E: OfficeEvents> TurnObserver for TurnRecorder<S, R, E> {
    fn on_update(&self, update: TurnUpdate) {
        let mut notes = self.notes();
        if notes.storage_error.is_some() {
            return;
        }
        if let Err(error) = self.record(&mut notes, update) {
            notes.storage_error = Some(error);
            self.cancel.cancel();
        }
    }

    async fn ask_permission(&self, question: PermissionQuestion) -> Option<String> {
        let (reply, answer) = oneshot::channel();
        {
            let mut desks = self.runner.desks();
            let desk = desks.get_mut(&self.agent.id())?;
            if desk.cancel.is_cancelled() {
                return None;
            }
            let id = self
                .runner
                .next_permission_id
                .fetch_add(1, Ordering::Relaxed);
            desk.permissions
                .push((PendingPermission { id, question }, reply));
            self.runner
                .events
                .agent_changed(&desk.snapshot(self.agent.id()));
        }
        // Cancelling the task drops the sender.
        answer.await.ok()
    }
}
