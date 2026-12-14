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

use super::{
    hub::describe_skills,
    ports::{
        AgentActivity, AgentRuntime, LiveAgent, OfficeEvents, PendingPermission,
        PermissionQuestion, RuntimeError, TurnObserver, TurnOutcome, TurnRequest, TurnUpdate,
    },
    prompts::{self, name_requested_skills, render},
};
use crate::domain::{
    agent::{Agent, Provider},
    chat::Chat,
    conversation::{Entry, EntryContent, ToolKind, ToolStatus},
    project::{Project, ProjectBrief},
    repositories::{
        AgentRepository, ChatRepository, ConversationRepository, ProjectRepository,
        PromptRepository, RepositoryError, TaskRepository,
    },
    seat::Seat,
    task::{Task, TaskError, TaskFailure, TaskId},
};

pub trait WorkStore:
    ProjectRepository
    + AgentRepository
    + TaskRepository
    + ConversationRepository
    + ChatRepository
    + PromptRepository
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
        + PromptRepository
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
    #[error("project not found")]
    ProjectNotFound,
    #[error("agent does not belong to the project's team")]
    AgentOutsideProject,
    #[error("task not found")]
    TaskNotFound,
    #[error("permission request was already answered or cancelled")]
    PermissionNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Gives each agent one task at a time per project, in the order they were assigned.
pub struct TaskRunner<S, R, E> {
    store: Arc<S>,
    runtime: R,
    events: E,
    /// Seats where an agent is working. A seat without a desk is idle.
    desks: Mutex<HashMap<Seat, Desk>>,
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

    fn snapshot(&self, seat: Seat) -> LiveAgent {
        LiveAgent {
            seat,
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
        seat: Seat,
        description: &str,
    ) -> Result<Task, TaskRunnerError> {
        let agent = AgentRepository::find(&*self.store, seat.agent_id)?
            .ok_or(TaskRunnerError::AgentNotFound)?;
        let project = ProjectRepository::find(&*self.store, seat.project_id)?
            .ok_or(TaskRunnerError::ProjectNotFound)?;
        if !agent.works_on(&project) {
            return Err(TaskRunnerError::AgentOutsideProject);
        }
        let task = Task::assign(seat, description)?;
        self.save_task(&task)?;
        if let Some(first) = self.take_next_task(seat, false)? {
            tokio::spawn(Arc::clone(self).work_through_queue(seat, first));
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
        seat: Seat,
        permission_id: u64,
        option_id: String,
    ) -> Result<(), TaskRunnerError> {
        let mut desks = self.desks();
        let desk = desks
            .get_mut(&seat)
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
        self.events.agent_changed(&desk.snapshot(seat));
        reply
            .send(option_id)
            .map_err(|_| TaskRunnerError::PermissionNotFound)
    }

    pub fn working_agents(&self) -> Vec<LiveAgent> {
        self.desks()
            .iter()
            .map(|(seat, desk)| desk.snapshot(*seat))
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

    async fn work_through_queue(self: Arc<Self>, seat: Seat, first: Started) {
        let mut next = Some(first);
        while let Some(started) = next {
            let finished = self.work_on(started).await;
            next = finished
                .and_then(|()| self.take_next_task(seat, true))
                .unwrap_or_else(|error| {
                    eprintln!("agent {} stopped working: {error}", seat.agent_id.0);
                    self.leave_desk(&mut self.desks(), seat);
                    None
                });
        }
    }

    /// Starts the oldest queued task, or sends the agent home when there is none.
    /// `at_desk` says whether the caller is the agent's own queue loop.
    fn take_next_task(
        &self,
        seat: Seat,
        at_desk: bool,
    ) -> Result<Option<Started>, TaskRunnerError> {
        let mut desks = self.desks();
        if desks.contains_key(&seat) != at_desk {
            return Ok(None);
        }
        let next = match self.closing.load(Ordering::Relaxed) {
            true => None,
            false => self.store.next_queued_task(seat)?,
        };
        let Some(mut task) = next else {
            self.leave_desk(&mut desks, seat);
            return Ok(None);
        };
        task.start()?;
        self.save_task(&task)?;
        let desk = Desk::new(task.id());
        self.events.agent_changed(&desk.snapshot(seat));
        let cancel = desk.cancel.clone();
        desks.insert(seat, desk);
        Ok(Some(Started { task, cancel }))
    }

    async fn work_on(self: &Arc<Self>, started: Started) -> Result<(), TaskRunnerError> {
        let Started { mut task, cancel } = started;
        let seat = task.seat();
        let agent = AgentRepository::find(&*self.store, seat.agent_id)?
            .ok_or(TaskRunnerError::AgentNotFound)?;
        let project = ProjectRepository::find(&*self.store, seat.project_id)?
            .ok_or(TaskRunnerError::ProjectNotFound)?;
        let chat = self
            .store
            .chat_of(seat)?
            .filter(|chat| chat.provider == agent.profile().provider);
        let prompt = name_requested_skills(task.description(), agent.is_ceo());
        let request = self.turn_request(&agent, &project, chat.as_ref(), &prompt)?;
        let recorder = Arc::new(TurnRecorder {
            runner: Arc::clone(self),
            seat,
            provider: agent.profile().provider,
            task_id: task.id(),
            cancel: cancel.clone(),
            notes: Mutex::new(Notes {
                chat,
                ..Notes::default()
            }),
        });

        let outcome = self
            .runtime
            .run_turn(request, cancel.clone(), Arc::clone(&recorder))
            .await;
        recorder.finish()?;
        let completed = matches!(outcome, Ok(TurnOutcome::Completed));
        match outcome {
            Ok(TurnOutcome::Completed) => task.complete()?,
            Ok(TurnOutcome::Cancelled) => task.cancel()?,
            Ok(TurnOutcome::Refused) => task.fail(TaskFailure::Refused)?,
            Ok(TurnOutcome::LimitReached) => task.fail(TaskFailure::LimitReached)?,
            Err(error) => task.fail(error.into())?,
        }
        self.save_task(&task)?;
        if !completed {
            return Ok(());
        }
        self.renew_chat_if_full(&agent, &project, task.id(), cancel)
            .await
    }

    /// Trades a chat that got too long for a note that the next one starts from.
    /// When the agent cannot write the note, it keeps the chat and tries again after its next task.
    async fn renew_chat_if_full(
        &self,
        agent: &Agent,
        project: &Project,
        task_id: TaskId,
        cancel: CancellationToken,
    ) -> Result<(), TaskRunnerError> {
        let seat = Seat::of(agent, project);
        let full_chat = self.store.chat_of(seat)?.filter(Chat::is_full);
        let Some(chat) = full_chat else {
            return Ok(());
        };
        self.show_activity(seat, AgentActivity::WritingHandoff);
        let prompt = render(&*self.store, prompts::HANDOFF, &[])?;
        let request = self.turn_request(agent, project, Some(&chat), &prompt)?;
        let listener = Arc::new(HandoffListener {
            session_id: chat.session_id,
            cancel: cancel.clone(),
            note: Mutex::default(),
        });
        let outcome = self
            .runtime
            .run_turn(request, cancel.clone(), Arc::clone(&listener))
            .await;
        let note = listener.note().trim().to_owned();
        if !matches!(outcome, Ok(TurnOutcome::Completed))
            || cancel.is_cancelled()
            || note.is_empty()
        {
            eprintln!("agent {} kept its chat: {outcome:?}", agent.id().0);
            return Ok(());
        }

        let entry = Entry::new(task_id, EntryContent::Handoff(note));
        self.store.save_entry(&entry)?;
        self.store.delete_chat(seat)?;
        self.events.entry_changed(seat, &entry);
        self.events.context_changed(seat, None);
        Ok(())
    }

    fn turn_request(
        &self,
        agent: &Agent,
        project: &Project,
        chat: Option<&Chat>,
        prompt: &str,
    ) -> Result<TurnRequest, RepositoryError> {
        let seat = Seat::of(agent, project);
        let handoff = self.store.latest_handoff(seat)?;
        Ok(TurnRequest {
            seat,
            provider: agent.profile().provider,
            model: agent.profile().model.clone(),
            directory: project.path().to_owned(),
            role_instructions: self.role_instructions(agent, project, handoff.as_deref())?,
            session_id: chat.map(|chat| chat.session_id.clone()),
            prompt: prompt.to_owned(),
        })
    }

    fn role_instructions(
        &self,
        agent: &Agent,
        project: &Project,
        handoff: Option<&str>,
    ) -> Result<String, RepositoryError> {
        let profile = agent.profile();
        let prompt = match agent.is_ceo() {
            true => prompts::CEO,
            false => prompts::ROLE,
        };
        let brief = project.brief().map(describe_brief).unwrap_or_default();
        let role = render(
            &*self.store,
            prompt,
            &[
                ("name", &profile.name),
                ("role", &profile.role_title),
                ("project", project.name()),
                ("brief", &brief),
                ("skills", &describe_skills(agent.is_ceo())),
                ("instructions", &profile.instructions),
            ],
        )?;
        let Some(note) = handoff else {
            return Ok(role);
        };
        let continuation = render(&*self.store, prompts::CONTINUATION, &[("note", note)])?;
        Ok(format!("{role}\n\n{continuation}"))
    }

    fn save_task(&self, task: &Task) -> Result<(), TaskRunnerError> {
        self.store.save_task(task)?;
        self.events.task_changed(task);
        Ok(())
    }

    fn leave_desk(&self, desks: &mut HashMap<Seat, Desk>, seat: Seat) {
        desks.remove(&seat);
        self.events.agent_changed(&LiveAgent {
            seat,
            activity: AgentActivity::Idle,
            permissions: Vec::new(),
        });
    }

    fn show_activity(&self, seat: Seat, activity: AgentActivity) {
        let mut desks = self.desks();
        let Some(desk) = desks.get_mut(&seat) else {
            return;
        };
        if desk.activity == activity {
            return;
        }
        desk.activity = activity;
        self.events.agent_changed(&desk.snapshot(seat));
    }

    fn desks(&self) -> MutexGuard<'_, HashMap<Seat, Desk>> {
        self.desks.lock().expect("a desk operation panicked")
    }
}

fn describe_brief(brief: &ProjectBrief) -> String {
    let tags = brief.tags().join(", ");
    let lines = [
        ("Tipo do projeto", brief.kind()),
        ("Escopo", brief.scope()),
        ("Tags", &tags),
    ];
    let lines: Vec<_> = lines
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(label, value)| format!("{label}: {value}"))
        .collect();
    lines.join("\n")
}

struct Started {
    task: Task,
    cancel: CancellationToken,
}

impl From<RuntimeError> for TaskFailure {
    fn from(error: RuntimeError) -> Self {
        match error {
            RuntimeError::ProgramNotFound(_) => Self::ProgramNotFound,
            RuntimeError::LoginRequired => Self::LoginRequired,
            RuntimeError::ModelUnavailable(choice) => Self::ModelUnavailable(choice),
            RuntimeError::Unexpected(detail) => Self::Unexpected(detail),
        }
    }
}

/// Saves what the agent says and does while a turn runs.
struct TurnRecorder<S, R, E> {
    runner: Arc<TaskRunner<S, R, E>>,
    seat: Seat,
    provider: Provider,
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
                kind,
                title,
                status,
            } => self.update_tool(notes, call_id, kind, title, status),
            TurnUpdate::ContextMeasured(usage) => {
                let Some(chat) = &mut notes.chat else {
                    return Ok(());
                };
                chat.context = Some(usage);
                self.runner.store.save_chat(chat)?;
                self.runner.events.context_changed(self.seat, chat.context);
                Ok(())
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
            seat: self.seat,
            provider: self.provider,
            session_id,
            context: None,
        };
        self.runner.store.save_chat(&chat)?;
        if notes.chat.replace(chat).is_some() {
            self.runner.events.context_changed(self.seat, None);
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
            .show_activity(self.seat, AgentActivity::Thinking);
        Ok(())
    }

    fn update_tool(
        &self,
        notes: &mut Notes,
        call_id: String,
        new_kind: Option<ToolKind>,
        new_title: Option<String>,
        new_status: Option<ToolStatus>,
    ) -> Result<(), RepositoryError> {
        notes.open_text = None;
        let entry = notes.tools.entry(call_id).or_insert_with(|| {
            let content = EntryContent::Tool {
                kind: ToolKind::Other,
                title: String::new(),
                status: ToolStatus::Running,
            };
            Entry::new(self.task_id, content)
        });
        let EntryContent::Tool {
            kind,
            title,
            status,
        } = &mut entry.content
        else {
            return Ok(());
        };
        if let Some(new_kind) = new_kind {
            *kind = new_kind;
        }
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
        self.runner.show_activity(self.seat, activity);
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
        self.runner.events.entry_changed(self.seat, entry);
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
            let desk = desks.get_mut(&self.seat)?;
            if desk.cancel.is_cancelled() {
                return None;
            }
            let id = self
                .runner
                .next_permission_id
                .fetch_add(1, Ordering::Relaxed);
            desk.permissions
                .push((PendingPermission { id, question }, reply));
            self.runner.events.agent_changed(&desk.snapshot(self.seat));
        }
        // Cancelling the task drops the sender.
        answer.await.ok()
    }
}

/// Collects the handoff note without showing the exchange to the user.
struct HandoffListener {
    session_id: String,
    cancel: CancellationToken,
    note: Mutex<String>,
}

impl HandoffListener {
    fn note(&self) -> MutexGuard<'_, String> {
        self.note.lock().expect("a handoff update panicked")
    }
}

impl TurnObserver for HandoffListener {
    fn on_update(&self, update: TurnUpdate) {
        match update {
            // A chat that could not be resumed knows nothing worth noting.
            TurnUpdate::ChatOpened { session_id } if session_id != self.session_id => {
                self.cancel.cancel();
            }
            TurnUpdate::Text(chunk) => self.note().push_str(&chunk),
            // Whatever came before a tool call was not the final note.
            TurnUpdate::Tool { .. } => self.note().clear(),
            TurnUpdate::ChatOpened { .. } | TurnUpdate::ContextMeasured(_) => {}
        }
    }

    async fn ask_permission(&self, question: PermissionQuestion) -> Option<String> {
        question.reject_option()
    }
}
