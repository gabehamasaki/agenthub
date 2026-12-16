use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use super::{
    hub::{Delegation, PeerAnswer, describe_skills},
    meetings::{AssignTask, Meetings, MeetingsError},
    permissions::{denied_command, goes_ahead},
    ports::{
        AgentActivity, AgentRuntime, LiveAgent, OfficeEvents, PendingPermission,
        PermissionQuestion, RuntimeError, TurnObserver, TurnOutcome, TurnRequest, TurnUpdate,
    },
    prompts::{self, name_requested_skills, render},
    task_workspace, usage_limit,
};
use crate::context::memory_hygiene::{MemoryPushRepository, memory_block};
use crate::domain::{
    agent::{Agent, AgentId, Provider},
    chat::Chat,
    conversation::{Entry, EntryContent, FileChange, PlanStep, ToolKind, ToolStatus},
    meeting::{Meeting, MeetingMessage, MeetingTaskKind, Speaker},
    project::{Permissions, Project, ProjectBrief, ProjectId},
    repositories::{
        AgentRepository, ChatRepository, ConversationRepository, MeetingRepository,
        MemoryRepository, ProjectRepository, ProjectSkillRepository, PromptRepository,
        RepositoryError, TaskRepository, UsageRepository, WorkItemRepository,
    },
    seat::Seat,
    task::{Origin, Task, TaskError, TaskFailure, TaskId, TaskStatus},
    usage::TokenSpend,
    work_item::{WorkItemId, WorkItemKind, WorkItemStatus},
};
use crate::infrastructure::git_changes::read_changed_files;
use crate::orchestration::peer_collab::{
    CallChain, PeerError, PeerInteraction, PeerRepository, check_budget, team_directory,
};
use crate::orchestration::sandbox::{SandboxPolicy, SandboxRepository, cap_effort};
use crate::orchestration::{
    verification_runner::GateRepository,
    workflow_engine::{WorkRunRepository, WorkflowError, WorkflowSettings},
    workspace_manager::WorkspaceManager,
};

/// The individual note where each agent keeps what they are doing, so a new chat can pick it up.
/// What a director answers in a meeting when it has nothing to add.
fn is_pass(text: &str) -> bool {
    text.trim()
        .trim_end_matches('.')
        .eq_ignore_ascii_case("passo")
}

const CURRENT_STATE_TITLE: &str = "Estado atual";

pub trait WorkStore:
    ProjectRepository
    + AgentRepository
    + TaskRepository
    + ConversationRepository
    + ChatRepository
    + PromptRepository
    + ProjectSkillRepository
    + MemoryRepository
    + UsageRepository
    + WorkItemRepository
    + MeetingRepository
    + SandboxRepository
    + MemoryPushRepository
    + PeerRepository
    + WorkRunRepository
    + WorkflowSettings
    + GateRepository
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
        + ProjectSkillRepository
        + MemoryRepository
        + UsageRepository
        + WorkItemRepository
        + MeetingRepository
        + SandboxRepository
        + MemoryPushRepository
        + PeerRepository
        + WorkRunRepository
        + WorkflowSettings
        + GateRepository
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
    #[error("only whoever is working on a task can delegate part of it")]
    NotWorking,
    #[error(
        "plan it on the board first: create the card with create_work_item and pass its number \
         in item"
    )]
    CardRequired,
    #[error("this person does not report to you")]
    NotSubordinate,
    #[error("this work was already passed on {MAX_DELEGATIONS} times, so do it yourself")]
    TooManyDelegations,
    #[error("the agent is working: wait for it to finish or stop its task")]
    Busy,
    #[error("permission request was already answered or cancelled")]
    PermissionNotFound,
    #[error("the agent did not write a commit message")]
    NoCommitMessage,
    #[error(transparent)]
    Peer(#[from] PeerError),
    #[error("{0} did not answer")]
    NoPeerAnswer(String),
    #[error("the owner did not let {0} help")]
    AssistRefused(String),
    #[error(transparent)]
    Runtime(#[from] RuntimeError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs().cast_signed())
}

fn workflow_failure(error: WorkflowError) -> TaskRunnerError {
    match error {
        WorkflowError::Storage(error) => TaskRunnerError::Repository(error),
        error => TaskRunnerError::Runtime(RuntimeError::Unexpected(error.to_string())),
    }
}

/// From the task that the user assigned. Keeps a request from spreading, and spending, without end.
const MAX_DELEGATIONS: usize = 2;

/// Gives each agent one task at a time per project, in the order they were assigned.
pub struct TaskRunner<S, R, E> {
    store: Arc<S>,
    runtime: R,
    events: E,
    floor: Mutex<Floor>,
    next_permission_id: AtomicU64,
    closing: AtomicBool,
    /// Tasks that the app put back in the queue when it opened, with the agent to be told.
    recovered: Mutex<HashSet<TaskId>>,
    workspaces: WorkspaceManager,
    /// One writer at a time in the worktree of a run: a colleague's help waits for the one before.
    assists: Mutex<HashMap<Uuid, Arc<tokio::sync::Mutex<()>>>>,
}

mod handoff;

#[derive(Default)]
struct Floor {
    /// Seats where an agent is working. A seat without a desk is idle.
    desks: HashMap<Seat, Desk>,
    /// The project whose queue each agent empties first.
    focus: HashMap<AgentId, ProjectId>,
    /// Queued tasks that the user asked to run before the rest of the queue.
    urgent: HashSet<TaskId>,
    /// Agents that swapped their full chat and rest until the next one starts.
    resting: HashSet<Seat>,
}

impl Floor {
    /// Working, and not only waiting for the user's permission, in some project.
    fn is_busy(&self, agent_id: AgentId) -> bool {
        self.desks
            .iter()
            .any(|(seat, desk)| seat.agent_id == agent_id && desk.permissions.is_empty())
    }
}

fn rest_of(seat: Seat) -> LiveAgent {
    LiveAgent {
        seat,
        activity: AgentActivity::Resting,
        permissions: Vec::new(),
    }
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
            floor: Mutex::default(),
            next_permission_id: AtomicU64::default(),
            closing: AtomicBool::default(),
            recovered: Mutex::default(),
            workspaces: WorkspaceManager::default(),
            assists: Mutex::default(),
        }
    }

    /// Takes up the tasks that a previous run left open, because the app closed to update or
    /// crashed: they go back to the queue and their agents start again. Tasks that the user
    /// stopped are already cancelled, so they stay stopped. Call once, inside a Tokio runtime.
    pub fn recover_tasks(self: &Arc<Self>) -> Result<usize, TaskRunnerError> {
        let mut agents = Vec::new();
        let mut waiting = Vec::new();
        let mut recovered = self.recovered.lock().expect("a recovery panicked");
        for mut task in self.store.unfinished_tasks()? {
            match task.status() {
                TaskStatus::Running => task.recover()?,
                TaskStatus::Queued => {}
                TaskStatus::Waiting => {
                    waiting.push(task.id());
                    continue;
                }
                _ => continue,
            }
            self.save_task(&task)?;
            recovered.insert(task.id());
            agents.push(task.seat().agent_id);
        }
        let count = recovered.len();
        drop(recovered);
        agents.dedup();
        for agent_id in agents {
            self.wake(agent_id)?;
        }
        // Whoever delegated may have lost the wake-up that the last result would have given.
        for task_id in waiting {
            self.resume_if_answered(task_id)?;
        }
        Ok(count)
    }

    pub fn recovered_count(&self) -> usize {
        self.recovered.lock().expect("a recovery panicked").len()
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
        self.wake(seat.agent_id)?;
        Ok(task)
    }

    /// Asks the agent for the message of a commit with `changes`, without opening a chat or a task:
    /// it answers once, with no tools, and nothing of it is kept.
    pub async fn write_commit_message(
        &self,
        seat: Seat,
        changes: &str,
    ) -> Result<String, TaskRunnerError> {
        let agent = AgentRepository::find(&*self.store, seat.agent_id)?
            .ok_or(TaskRunnerError::AgentNotFound)?;
        let project = ProjectRepository::find(&*self.store, seat.project_id)?
            .ok_or(TaskRunnerError::ProjectNotFound)?;
        if !agent.works_on(&project) {
            return Err(TaskRunnerError::AgentOutsideProject);
        }
        let request = TurnRequest {
            seat,
            provider: agent.profile().provider,
            model: agent.profile().model.clone(),
            directory: project.path().to_owned(),
            role_instructions: COMMIT_MESSAGE_INSTRUCTIONS.to_owned(),
            session_id: None,
            prompt: format!("Changes to commit:\n\n{changes}"),
        };
        let listener = Arc::new(TextListener::default());
        let outcome = self
            .runtime
            .run_turn(request, CancellationToken::new(), Arc::clone(&listener))
            .await?;
        let message = clean_commit_message(&listener.text());
        if outcome != TurnOutcome::Completed || message.is_empty() {
            return Err(TaskRunnerError::NoCommitMessage);
        }
        Ok(message)
    }

    /// What `seat` asks of a colleague, answered in a short session of its own that reads and
    /// writes nothing and leaves no chat. It costs the task that asked: the spend is recorded
    /// under it, so the cycle report and the cost cap see it.
    pub async fn ask_peer(
        &self,
        seat: Seat,
        peer_id: AgentId,
        question: &str,
    ) -> Result<String, TaskRunnerError> {
        let question = question.trim();
        if question.is_empty() {
            return Err(PeerError::BlankQuestion.into());
        }
        let task_id = self
            .floor()
            .desks
            .get(&seat)
            .filter(|desk| !desk.cancel.is_cancelled())
            .map(|desk| desk.task_id)
            .ok_or(TaskRunnerError::NotWorking)?;
        let asker = AgentRepository::find(&*self.store, seat.agent_id)?
            .ok_or(TaskRunnerError::AgentNotFound)?;
        let peer =
            AgentRepository::find(&*self.store, peer_id)?.ok_or(TaskRunnerError::AgentNotFound)?;
        let project = ProjectRepository::find(&*self.store, seat.project_id)?
            .ok_or(TaskRunnerError::ProjectNotFound)?;
        if !peer.works_on(&project) {
            return Err(TaskRunnerError::AgentOutsideProject);
        }
        CallChain::started_by(asker.id()).ask(&peer)?;
        check_budget(self.store.peer_calls_of_task(task_id)?)?;

        let peer_seat = Seat::of(&peer, &project);
        let role = self.role_instructions(&peer, &project, None)?;
        let request = TurnRequest {
            seat: peer_seat,
            provider: peer.profile().provider,
            model: peer.profile().model.clone(),
            directory: project.path().to_owned(),
            role_instructions: format!("{role}\n\n{PEER_INSTRUCTIONS}"),
            session_id: None,
            prompt: format!(
                "{} ({}) pergunta:\n\n{question}",
                asker.profile().name,
                asker.profile().role_title
            ),
        };
        let listener = Arc::new(TextListener::default());
        let outcome = self
            .runtime
            .run_turn(request, CancellationToken::new(), Arc::clone(&listener))
            .await;
        // The session ran, so it is paid for even when it ends without an answer.
        let spends = listener.spends();
        if !spends.is_empty() {
            self.store.record_spend(peer_seat, task_id, &spends)?;
        }
        let answer = listener.text().trim().to_owned();
        if outcome? != TurnOutcome::Completed || answer.is_empty() {
            return Err(TaskRunnerError::NoPeerAnswer(peer.profile().name.clone()));
        }
        self.store.record_peer_interaction(&PeerInteraction {
            run_id: None,
            task_id: Some(task_id),
            from: asker.id(),
            to: peer.id(),
            question: question.to_owned(),
            answer: answer.clone(),
        })?;
        Ok(shorten_result(&answer))
    }

    /// Puts the question on the desk of the seat and waits for the user's answer. `None` when the
    /// task is cancelled meanwhile.
    async fn ask_owner(
        self: &Arc<Self>,
        seat: Seat,
        question: PermissionQuestion,
    ) -> Option<String> {
        let (reply, answer) = oneshot::channel();
        {
            let mut floor = self.floor();
            let desk = floor.desks.get_mut(&seat)?;
            if desk.cancel.is_cancelled() {
                return None;
            }
            let id = self.next_permission_id.fetch_add(1, Ordering::Relaxed);
            desk.permissions
                .push((PendingPermission { id, question }, reply));
            self.events.agent_changed(&desk.snapshot(seat));
        }
        // While it waits, the agent may work on another project.
        if let Err(error) = self.wake(seat.agent_id) {
            eprintln!(
                "agent {} could not take other work: {error}",
                seat.agent_id.0
            );
        }
        // Cancelling the task drops the sender.
        answer.await.ok()
    }

    /// Cancels also what was delegated from the task.
    pub fn cancel_task(self: &Arc<Self>, task_id: TaskId) -> Result<(), TaskRunnerError> {
        self.close_task(task_id)?;
        for delegated in self.store.tasks_delegated_from(task_id)? {
            if delegated.is_open() {
                self.cancel_task(delegated.id())?;
            }
        }
        match self
            .store
            .find_task(task_id)?
            .and_then(|task| task.origin())
        {
            Some(origin) => self.resume_if_answered(origin.task_id),
            None => Ok(()),
        }
    }

    /// Runs a queued task before the others of the queue, stopping what its agent is doing in the
    /// project meanwhile, so that the message is read right away.
    pub fn send_now(self: &Arc<Self>, task_id: TaskId) -> Result<(), TaskRunnerError> {
        let task = self
            .store
            .find_task(task_id)?
            .ok_or(TaskRunnerError::TaskNotFound)?;
        if *task.status() != TaskStatus::Queued {
            return Err(TaskError::InvalidTransition.into());
        }
        let seat = task.seat();
        let running = {
            let mut floor = self.floor();
            floor.urgent.insert(task_id);
            floor.desks.get(&seat).map(|desk| desk.task_id)
        };
        match running {
            Some(running) => self.cancel_task(running),
            None => self.wake(seat.agent_id),
        }
    }

    /// Stops every agent in every project: what is queued or waiting is cancelled first, so that
    /// no agent that finishes meanwhile starts another task.
    pub fn cancel_all(&self) -> Result<(), TaskRunnerError> {
        let mut open: Vec<_> = self
            .store
            .unfinished_tasks()?
            .into_iter()
            .filter(Task::is_open)
            .collect();
        open.sort_by_key(|task| *task.status() == TaskStatus::Running);
        for task in open {
            self.close_task(task.id())?;
        }
        Ok(())
    }

    fn close_task(&self, task_id: TaskId) -> Result<(), TaskRunnerError> {
        // Holding the desks keeps the agent from starting this task meanwhile.
        let mut floor = self.floor();
        if let Some(desk) = floor
            .desks
            .values_mut()
            .find(|desk| desk.task_id == task_id)
        {
            desk.cancel.cancel();
            desk.permissions.clear();
            return Ok(());
        }
        let mut task = self
            .store
            .find_task(task_id)?
            .ok_or(TaskRunnerError::TaskNotFound)?;
        task.cancel()?;
        self.save_task(&task)?;
        Ok(self.move_card_with(&task)?)
    }

    /// Queues part of the task that the agent is working on for someone who answers to them.
    fn pass_on(
        self: &Arc<Self>,
        seat: Seat,
        to: AgentId,
        description: &str,
        card: Option<WorkItemId>,
    ) -> Result<Task, TaskRunnerError> {
        let working_on = self
            .floor()
            .desks
            .get(&seat)
            .filter(|desk| !desk.cancel.is_cancelled())
            .map(|desk| desk.task_id)
            .ok_or(TaskRunnerError::NotWorking)?;
        let task = self
            .store
            .find_task(working_on)?
            .ok_or(TaskRunnerError::TaskNotFound)?;
        if self.delegations_before(&task)? >= MAX_DELEGATIONS {
            return Err(TaskRunnerError::TooManyDelegations);
        }
        let find =
            |id| AgentRepository::find(&*self.store, id)?.ok_or(TaskRunnerError::AgentNotFound);
        if !find(to)?.answers_to(&find(seat.agent_id)?) {
            return Err(TaskRunnerError::NotSubordinate);
        }
        let delegated = task.delegate(to, description)?.for_work_item(card);
        self.save_task(&delegated)?;
        self.wake(to)?;
        Ok(delegated)
    }

    /// Whether the task that the agent is working on is one that the CEO runs for a meeting.
    fn is_in_meeting(&self, seat: Seat) -> Result<bool, TaskRunnerError> {
        let Some(working_on) = self
            .floor()
            .desks
            .get(&seat)
            .filter(|desk| !desk.cancel.is_cancelled())
            .map(|desk| desk.task_id)
        else {
            return Ok(false);
        };
        Ok(self.store.meeting_of_task(working_on)?.is_some())
    }

    /// Queues a request for the CEO under the task that the agent is working on, so the agent
    /// reads the answer as the result of it.
    fn ask_ceo(self: &Arc<Self>, seat: Seat, request: &str) -> Result<(), TaskRunnerError> {
        let working_on = self
            .floor()
            .desks
            .get(&seat)
            .filter(|desk| !desk.cancel.is_cancelled())
            .map(|desk| desk.task_id)
            .ok_or(TaskRunnerError::NotWorking)?;
        let task = self
            .store
            .find_task(working_on)?
            .ok_or(TaskRunnerError::TaskNotFound)?;
        let ceo = self
            .store
            .find_ceo()?
            .ok_or(TaskRunnerError::AgentNotFound)?;
        let asked = task.delegate(ceo.id(), request)?;
        self.save_task(&asked)?;
        self.wake(ceo.id())
    }

    fn report_back(&self, seat: Seat, report: &str) -> Result<(), TaskRunnerError> {
        let working_on = self
            .floor()
            .desks
            .get(&seat)
            .filter(|desk| !desk.cancel.is_cancelled())
            .map(|desk| desk.task_id)
            .ok_or(TaskRunnerError::NotWorking)?;
        let mut task = self
            .store
            .find_task(working_on)?
            .ok_or(TaskRunnerError::TaskNotFound)?;
        task.write_report(report)?;
        self.store.save_task(&task)?;
        Ok(())
    }

    fn delegations_before(&self, task: &Task) -> Result<usize, TaskRunnerError> {
        let mut count = 0;
        let mut origin = task.origin();
        while let Some(Origin { task_id, .. }) = origin {
            count += 1;
            origin = self
                .store
                .find_task(task_id)?
                .and_then(|task| task.origin());
        }
        Ok(count)
    }

    /// Whoever delegated reads the results once everything passed on is closed.
    fn resume_if_answered(self: &Arc<Self>, task_id: TaskId) -> Result<(), TaskRunnerError> {
        let agent_id = {
            // Two results may arrive together, and only one of them wakes the agent.
            let _floor = self.floor();
            let Some(mut task) = self.store.find_task(task_id)? else {
                return Ok(());
            };
            let delegated = self.store.tasks_delegated_from(task_id)?;
            if *task.status() != TaskStatus::Waiting || delegated.iter().any(Task::is_open) {
                return Ok(());
            }
            task.resume()?;
            self.save_task(&task)?;
            task.seat().agent_id
        };
        self.wake(agent_id)
    }

    pub fn set_cycle_cost_cap(
        &self,
        project_id: ProjectId,
        micros: Option<u64>,
    ) -> Result<Project, TaskRunnerError> {
        let mut project = ProjectRepository::find(&*self.store, project_id)?
            .ok_or(TaskRunnerError::ProjectNotFound)?;
        project.set_cycle_cost_cap(micros);
        ProjectRepository::save(&*self.store, &project)?;
        self.events.project_changed(&project);
        Ok(project)
    }

    pub fn set_ceo_updates(
        &self,
        project_id: ProjectId,
        on: bool,
    ) -> Result<Project, TaskRunnerError> {
        let mut project = ProjectRepository::find(&*self.store, project_id)?
            .ok_or(TaskRunnerError::ProjectNotFound)?;
        project.set_ceo_updates(on);
        ProjectRepository::save(&*self.store, &project)?;
        self.events.project_changed(&project);
        Ok(project)
    }

    pub fn set_idle_renewal_percent(
        &self,
        project_id: ProjectId,
        percent: u8,
    ) -> Result<Project, TaskRunnerError> {
        let mut project = ProjectRepository::find(&*self.store, project_id)?
            .ok_or(TaskRunnerError::ProjectNotFound)?;
        project.set_idle_renewal_percent(percent);
        ProjectRepository::save(&*self.store, &project)?;
        self.events.project_changed(&project);
        Ok(project)
    }

    pub fn set_resumes_after_limit(
        &self,
        project_id: ProjectId,
        resumes: bool,
    ) -> Result<Project, TaskRunnerError> {
        let mut project = ProjectRepository::find(&*self.store, project_id)?
            .ok_or(TaskRunnerError::ProjectNotFound)?;
        project.set_resumes_after_limit(resumes);
        ProjectRepository::save(&*self.store, &project)?;
        self.events.project_changed(&project);
        Ok(project)
    }

    /// A cycle that spent its limit stops, and says so where the user reads it, before going over.
    /// The user raises the limit and asks again to go on.
    fn stop_cycle_over_budget(
        self: &Arc<Self>,
        seat: Seat,
        task_id: TaskId,
    ) -> Result<(), TaskRunnerError> {
        let Some(cap) = ProjectRepository::find(&*self.store, seat.project_id)?
            .and_then(|project| project.cycle_cost_cap())
        else {
            return Ok(());
        };
        let Some(mut root) = self.store.find_task(task_id)? else {
            return Ok(());
        };
        while let Some(delegator) = root
            .origin()
            .map(|origin| self.store.find_task(origin.task_id))
            .transpose()?
            .flatten()
        {
            root = delegator;
        }
        if !root.is_open() {
            return Ok(());
        }
        let spent = self.cycle_cost(&root)?;
        if spent < cap {
            return Ok(());
        }
        let notice = Entry::new(
            root.id(),
            EntryContent::Text(format!(
                "Parei o ciclo: ele já custou cerca de {} (estimado), no limite de {} do projeto. \
                 Continue com o botão abaixo, que sobe o limite em 50%, ou ajuste o limite nos detalhes do projeto.",
                format_dollars(spent),
                format_dollars(cap),
            )),
        );
        self.store.save_entry(&notice)?;
        self.events.entry_changed(root.seat(), &notice);
        self.cancel_task(root.id())
    }

    /// What the task and everything passed on from it spent, estimated.
    fn cycle_cost(&self, task: &Task) -> Result<u64, RepositoryError> {
        let mut micros: u64 = self
            .store
            .spends_of_task(task.id())?
            .iter()
            .filter_map(TokenSpend::estimated_cost_micros)
            .sum();
        for child in self.store.tasks_delegated_from(task.id())? {
            micros += self.cycle_cost(&child)?;
        }
        Ok(micros)
    }

    /// Also answers what is being asked right now, when the new permissions let it go ahead.
    pub fn set_permissions(
        &self,
        project_id: ProjectId,
        permissions: Permissions,
    ) -> Result<Project, TaskRunnerError> {
        let mut project = ProjectRepository::find(&*self.store, project_id)?
            .ok_or(TaskRunnerError::ProjectNotFound)?;
        project.set_permissions(permissions);
        ProjectRepository::save(&*self.store, &project)?;
        self.events.project_changed(&project);
        if permissions == Permissions::Ask {
            return Ok(project);
        }
        let pending: Vec<_> = self
            .working_agents()
            .into_iter()
            .filter(|live| live.seat.project_id == project_id)
            .flat_map(|live| {
                live.permissions
                    .into_iter()
                    .map(move |asked| (live.seat, asked))
            })
            .collect();
        for (seat, PendingPermission { id, question }) in pending {
            let Some(option) = question
                .allow_option()
                .filter(|_| goes_ahead(permissions, project.path(), &question))
            else {
                continue;
            };
            match self.answer_permission(seat, id, option.to_owned()) {
                // The user or a cancellation got there first.
                Ok(()) | Err(TaskRunnerError::PermissionNotFound) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(project)
    }

    pub fn answer_permission(
        &self,
        seat: Seat,
        permission_id: u64,
        option_id: String,
    ) -> Result<(), TaskRunnerError> {
        let mut floor = self.floor();
        let desk = floor
            .desks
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
        let floor = self.floor();
        let resting = floor
            .resting
            .iter()
            .filter(|seat| !floor.desks.contains_key(seat))
            .map(|seat| rest_of(*seat));
        floor
            .desks
            .iter()
            .map(|(seat, desk)| desk.snapshot(*seat))
            .chain(resting)
            .collect()
    }

    /// Cancels the running tasks and waits for the agents' processes to end.
    pub async fn shut_down(&self) {
        self.closing.store(true, Ordering::Relaxed);
        for desk in self.floor().desks.values_mut() {
            desk.cancel.cancel();
            desk.permissions.clear();
        }
        while !self.floor().desks.is_empty() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// Starts the agent's next task, if it is free to take one.
    fn wake(self: &Arc<Self>, agent_id: AgentId) -> Result<(), TaskRunnerError> {
        if let Some(first) = self.take_next_task(agent_id, None)? {
            tokio::spawn(Arc::clone(self).work_through_queue(first));
        }
        Ok(())
    }

    async fn work_through_queue(self: Arc<Self>, first: Started) {
        let mut next = Some(first);
        while let Some(started) = next {
            let seat = started.task.seat();
            let finished = self.work_on(started).await;
            next = finished
                .and_then(|()| self.take_next_task(seat.agent_id, Some(seat)))
                .unwrap_or_else(|error| {
                    eprintln!("agent {} stopped working: {error}", seat.agent_id.0);
                    self.leave_desk(&mut self.floor(), seat);
                    None
                });
        }
    }

    /// An agent works on one project at a time: it empties that queue first, and takes another
    /// project's task only while its own wait for the user's permission or are done. It never
    /// leaves a task halfway, so once a permission is answered it finishes what it took meanwhile.
    /// `finished` is the seat whose task the caller has just finished.
    fn take_next_task(
        &self,
        agent_id: AgentId,
        finished: Option<Seat>,
    ) -> Result<Option<Started>, TaskRunnerError> {
        let mut floor = self.floor();
        if let Some(seat) = finished {
            floor.desks.remove(&seat);
        }
        let next = match self.closing.load(Ordering::Relaxed) || floor.is_busy(agent_id) {
            true => None,
            false => self.choose_task(&floor, agent_id)?,
        };
        let Some(mut task) = next else {
            if let Some(seat) = finished {
                self.leave_desk(&mut floor, seat);
            }
            return Ok(None);
        };
        let seat = task.seat();
        if let Some(previous) = finished.filter(|previous| *previous != seat) {
            self.leave_desk(&mut floor, previous);
        }
        let keeps_focus = floor.focus.get(&agent_id).is_some_and(|focus| {
            floor.desks.contains_key(&Seat {
                project_id: *focus,
                agent_id,
            })
        });
        if !keeps_focus {
            floor.focus.insert(agent_id, seat.project_id);
        }
        task.start()?;
        floor.urgent.remove(&task.id());
        self.save_task(&task)?;
        self.note_tester(&task)?;
        floor.resting.remove(&seat);
        let desk = Desk::new(task.id());
        self.events.agent_changed(&desk.snapshot(seat));
        let cancel = desk.cancel.clone();
        floor.desks.insert(seat, desk);
        Ok(Some(Started { task, cancel }))
    }

    /// The oldest task of the focused project, or else the oldest one of a project without a
    /// task of this agent in progress.
    fn choose_task(
        &self,
        floor: &Floor,
        agent_id: AgentId,
    ) -> Result<Option<Task>, TaskRunnerError> {
        let queued = self.store.queued_tasks_of(agent_id)?;
        let mut free: Vec<_> = queued
            .into_iter()
            .filter(|task| !floor.desks.contains_key(&task.seat()))
            .collect();
        let focus = floor.focus.get(&agent_id).copied();
        let urgent = free
            .iter()
            .position(|task| floor.urgent.contains(&task.id()));
        let focused = free
            .iter()
            .position(|task| Some(task.seat().project_id) == focus);
        let Some(index) = urgent.or(focused).or((!free.is_empty()).then_some(0)) else {
            return Ok(None);
        };
        Ok(Some(free.remove(index)))
    }

    async fn work_on(self: &Arc<Self>, started: Started) -> Result<(), TaskRunnerError> {
        let Started { mut task, cancel } = started;
        let seat = task.seat();
        let agent = AgentRepository::find(&*self.store, seat.agent_id)?
            .ok_or(TaskRunnerError::AgentNotFound)?;
        let project = ProjectRepository::find(&*self.store, seat.project_id)?
            .ok_or(TaskRunnerError::ProjectNotFound)?;
        let answered = self.store.tasks_delegated_from(task.id())?;
        let mut limit_hits = 0;
        let mut compacted = false;
        let mut may_compact = true;
        let mut run = None;
        let mut fixes = 0;
        let mut gate_feedback: Option<String> = None;
        let outcome = loop {
            // Read again each time: the turn before may have opened the chat that this one resumes.
            let chat = self
                .store
                .chat_of(seat)?
                .filter(|chat| chat.provider == agent.profile().provider);
            let mut prompt = match (gate_feedback.take(), answered.is_empty()) {
                (Some(feedback), _) => format!(
                    "Os gates falharam depois do seu trabalho. Corrija o que quebrou e termine de \
                     novo.\n\n{feedback}"
                ),
                (None, true) => self.first_prompt(&task, &agent)?,
                (None, false) => self.describe_results(&task, &answered)?,
            };
            if limit_hits > 0 {
                prompt = format!(
                    "O limite de uso voltou depois de uma pausa. Veja o que já foi feito e \
                     continue de onde parou, sem refazer o que está pronto.\n\n{prompt}"
                );
            }
            if compacted {
                prompt = format!(
                    "O seu chat encheu e foi trocado por um novo no meio desta tarefa. Leia a \
                     nota que você deixou, veja o que já foi feito e continue de onde parou, \
                     sem refazer o que está pronto.\n\n{prompt}"
                );
            }
            run = match task_workspace::run_for_task(
                &*self.store,
                &self.workspaces,
                &project,
                &task,
                unix_now(),
            ) {
                Ok(run) => run,
                Err(error) => {
                    let reason = format!("could not open a workspace for the card: {error}");
                    break Err(RuntimeError::Unexpected(reason));
                }
            };
            if let Some(note) = run
                .as_ref()
                .map(|run| self.store.take_pending_note(run.id))
                .transpose()?
                .flatten()
            {
                prompt = format!("{note}\n\n{prompt}");
            }
            let mut request = self.turn_request(&agent, &project, chat.as_ref(), &prompt)?;
            self.cap_effort_of_card(&task, &mut request)?;
            if let Some(worktree) = run.as_ref().and_then(|run| run.worktree_path.clone()) {
                request.directory = worktree;
            }
            let turn_cancel = cancel.child_token();
            let recorder = Arc::new(TurnRecorder {
                runner: Arc::clone(self),
                seat,
                provider: agent.profile().provider,
                task_id: task.id(),
                cancel: turn_cancel.clone(),
                compacts: may_compact,
                overflowed: AtomicBool::new(false),
                notes: Mutex::new(Notes {
                    chat,
                    ..Notes::default()
                }),
            });
            let outcome = self
                .runtime
                .run_turn(request, turn_cancel, Arc::clone(&recorder))
                .await;
            recorder.finish()?;
            // The chat went past its limit: the turn was stopped so the agent can write its note.
            let overflowed = recorder.overflowed.load(Ordering::Relaxed);
            if overflowed && !cancel.is_cancelled() && matches!(outcome, Ok(TurnOutcome::Cancelled))
            {
                compacted = self
                    .renew_chat_if_full(&agent, &project, task.id(), cancel.clone())
                    .await?;
                may_compact = compacted;
                continue;
            }
            let Err(RuntimeError::UsageLimit(error)) = &outcome else {
                let finished = matches!(outcome, Ok(TurnOutcome::Completed))
                    && !cancel.is_cancelled()
                    && !self.has_passed_on(&task, answered.len())?;
                let Some(run) = run.as_ref().filter(|_| finished) else {
                    break outcome;
                };
                let step = task_workspace::finish_run(
                    &*self.store,
                    &self.workspaces,
                    &project,
                    run,
                    &mut fixes,
                    unix_now(),
                )
                .await;
                match step {
                    Ok(task_workspace::Finish::Fix(feedback)) => {
                        gate_feedback = Some(feedback);
                        continue;
                    }
                    Ok(task_workspace::Finish::Done) => break outcome,
                    Err(error) => break Err(RuntimeError::Unexpected(error.to_string())),
                }
            };
            // Read again: the user may have changed the setting while the turn ran.
            let resumes = ProjectRepository::find(&*self.store, seat.project_id)?
                .is_none_or(|project| project.resumes_after_limit());
            if !resumes {
                break Ok(TurnOutcome::LimitReached);
            }
            if cancel.is_cancelled() || !self.wait_for_limit(seat, error, limit_hits, &cancel).await
            {
                break Ok(TurnOutcome::Cancelled);
            }
            limit_hits += 1;
        };
        // The task stays as it was, to be recovered when the app opens again.
        if self.closing.load(Ordering::Relaxed) && matches!(outcome, Ok(TurnOutcome::Cancelled)) {
            return Ok(());
        }
        let completed = matches!(outcome, Ok(TurnOutcome::Completed));
        match outcome {
            Ok(TurnOutcome::Completed) if self.has_passed_on(&task, answered.len())? => {
                task.wait()?
            }
            Ok(TurnOutcome::Completed) => task.complete()?,
            Ok(TurnOutcome::Cancelled) => task.cancel()?,
            Ok(TurnOutcome::Refused) => task.fail(TaskFailure::Refused)?,
            Ok(TurnOutcome::LimitReached) => task.fail(TaskFailure::LimitReached)?,
            Err(error) => task.fail(error.into())?,
        }
        self.save_task(&task)?;
        if let Some(run) = &run {
            task_workspace::close_run(&*self.store, &self.workspaces, run, &task)
                .map_err(workflow_failure)?;
        }
        self.move_card_with(&task)?;
        self.ask_qa_to_check(&task)?;
        self.record_meeting_round(&task)?;
        match task.origin() {
            // Everyone may have answered before this turn ended.
            _ if task.is_open() => self.resume_if_answered(task.id())?,
            Some(origin) => self.resume_if_answered(origin.task_id)?,
            None => {}
        }
        if !completed {
            return Ok(());
        }
        self.renew_chat_if_full(&agent, &project, task.id(), cancel)
            .await
            .map(|_| ())
    }

    /// Whoever takes from the queue a task about a card in testing, who is not the one that built
    /// it, is now testing it. While the task waits in the queue, nobody is.
    fn note_tester(&self, task: &Task) -> Result<(), RepositoryError> {
        let Some(mut card) = task
            .work_item()
            .map(|id| self.store.find_work_item(id))
            .transpose()?
            .flatten()
        else {
            return Ok(());
        };
        let tester = task.seat().agent_id;
        if card.status() != WorkItemStatus::Testing || card.assignee_id() == Some(tester) {
            return Ok(());
        }
        card.test_by(tester);
        self.store.save_work_item(&card)?;
        self.events.work_item_changed(&card);
        Ok(())
    }

    /// A card that reached testing goes to a QA of the team on its own, as one more task of whoever
    /// gave the card, who then hears from both. Without a QA it waits for whoever gave it.
    fn ask_qa_to_check(self: &Arc<Self>, task: &Task) -> Result<(), TaskRunnerError> {
        let (Some(origin), Some(card_id)) = (task.origin(), task.work_item()) else {
            return Ok(());
        };
        let Some(card) = self.store.find_work_item(card_id)? else {
            return Ok(());
        };
        if *task.status() != TaskStatus::Done || card.status() != WorkItemStatus::Testing {
            return Ok(());
        }
        let Some(delegator_task) = self.store.find_task(origin.task_id)?.filter(Task::is_open)
        else {
            return Ok(());
        };
        let Some(project) = ProjectRepository::find(&*self.store, task.seat().project_id)? else {
            return Ok(());
        };
        let floor = self.floor();
        let qa = self
            .store
            .list_by_team(project.team_id())?
            .into_iter()
            .filter(|agent| {
                agent.id() != task.seat().agent_id
                    && agent.profile().role_title.to_lowercase().contains("qa")
            })
            .min_by_key(|agent| floor.desks.contains_key(&Seat::of(agent, &project)));
        drop(floor);
        let Some(qa) = qa else {
            return Ok(());
        };
        let report = task.report().unwrap_or("(nenhum)");
        let developer = self.describe_agent(task.seat().agent_id)?;
        let card_line = self.describe_card(task)?;
        let description = render(
            &*self.store,
            prompts::QA_CHECK,
            &[
                ("developer", &developer),
                ("card", &card_line),
                ("report", report),
            ],
        )?;
        let check = delegator_task
            .delegate(qa.id(), &description)?
            .for_work_item(Some(card_id));
        self.save_task(&check)?;
        self.wake(qa.id())
    }

    /// The card follows its task: done work goes to be checked by whoever gave it, and work that
    /// did not get done goes back to the start, since nobody is on it. A task that is waiting
    /// for the people it passed work to leaves the card where it is.
    fn move_card_with(&self, task: &Task) -> Result<(), RepositoryError> {
        let status = match task.status() {
            TaskStatus::Done => WorkItemStatus::Testing,
            TaskStatus::Failed(_) | TaskStatus::Cancelled => WorkItemStatus::Todo,
            _ => return Ok(()),
        };
        let Some(mut card) = task
            .work_item()
            .map(|id| self.store.find_work_item(id))
            .transpose()?
            .flatten()
        else {
            return Ok(());
        };
        // Whoever gave the card may have moved it on already.
        if card.status() != WorkItemStatus::InProgress {
            return Ok(());
        }
        card.move_to(status);
        self.store.save_work_item(&card)?;
        self.events.work_item_changed(&card);
        Ok(())
    }

    /// The plan has no usage left, which comes back by itself: the task keeps its desk and asks
    /// again when the CLI says that the limit resets, or after longer and longer pauses when it
    /// does not say. `false` when the task was cancelled meanwhile.
    async fn wait_for_limit(
        &self,
        seat: Seat,
        error: &str,
        attempt: usize,
        cancel: &CancellationToken,
    ) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let wait = usage_limit::wait_time(error, now.as_secs(), attempt);
        let retry_at_ms = u64::try_from((now + wait).as_millis()).unwrap_or(u64::MAX);
        self.show_activity(seat, AgentActivity::WaitingForLimit { retry_at_ms });
        tokio::select! {
            () = tokio::time::sleep(wait) => {}
            () = cancel.cancelled() => return false,
        }
        self.show_activity(seat, AgentActivity::Thinking);
        true
    }

    fn has_passed_on(&self, task: &Task, before: usize) -> Result<bool, RepositoryError> {
        Ok(self.store.tasks_delegated_from(task.id())?.len() > before)
    }

    /// What the agent starts the task with: the notes that matter to it, then the task.
    fn first_prompt(&self, task: &Task, agent: &Agent) -> Result<String, RepositoryError> {
        let prompt = self.task_prompt(task, agent)?;
        let notes = self
            .pushed_notes(task, agent, &prompt)
            .unwrap_or_else(|error| {
                eprintln!("could not read the notes for the task: {error}");
                String::new()
            });
        if notes.is_empty() {
            return Ok(prompt);
        }
        Ok(format!("{notes}\n\n{prompt}"))
    }

    /// Notes about the files of the task, handed over without the agent having to ask. A failure
    /// to read them costs the agent only the notes, never the task.
    fn pushed_notes(
        &self,
        task: &Task,
        agent: &Agent,
        prompt: &str,
    ) -> Result<String, RepositoryError> {
        let Some(project) = ProjectRepository::find(&*self.store, task.seat().project_id)? else {
            return Ok(String::new());
        };
        let changed: Vec<String> = read_changed_files(project.path())
            .ok()
            .flatten()
            .unwrap_or_default()
            .into_iter()
            .map(|file| file.path)
            .collect();
        memory_block(&*self.store, &project, agent.id(), prompt, &changed)
    }

    fn task_prompt(&self, task: &Task, agent: &Agent) -> Result<String, RepositoryError> {
        let project_skills = self.store.project_skills_of(task.seat().project_id)?;
        let mut prompt = name_requested_skills(task.description(), agent.is_ceo(), &project_skills);
        if self
            .recovered
            .lock()
            .expect("a recovery panicked")
            .contains(&task.id())
        {
            prompt = format!(
                "O AgentHub foi fechado enquanto você trabalhava nesta tarefa e acabou de abrir \
                 de novo. Veja o que já foi feito e continue de onde parou, sem refazer o que \
                 está pronto.\n\n{prompt}"
            );
        }
        let Some(origin) = task.origin() else {
            return Ok(prompt);
        };
        let delegator = self.describe_agent(origin.delegator_id)?;
        let card = self.describe_card(task)?;
        render(
            &*self.store,
            prompts::DELEGATION,
            &[
                ("delegator", &delegator),
                ("card", &card),
                ("task", &prompt),
            ],
        )
    }

    /// The card that the task carries out, as a line of the request. Empty when it has none.
    fn describe_card(&self, task: &Task) -> Result<String, RepositoryError> {
        let Some(card) = task
            .work_item()
            .map(|id| self.store.find_work_item(id))
            .transpose()?
            .flatten()
        else {
            return Ok(String::new());
        };
        let kind = match card.kind() {
            WorkItemKind::Epic => "épico",
            WorkItemKind::Story => "história",
            WorkItemKind::Task => "task",
            WorkItemKind::Subtask => "subtask",
            WorkItemKind::Bug => "bug",
        };
        Ok(format!(
            "Card #{} ({kind}): {}",
            card.number(),
            card.title()
        ))
    }

    /// When a task of a meeting ends it goes into the meeting at once: a director's speech is
    /// shown and the next one gets the turn; the CEO's summary closes the round and the next one
    /// begins; the minutes become the draft for the owner to approve.
    fn record_meeting_round(self: &Arc<Self>, task: &Task) -> Result<(), TaskRunnerError> {
        if *task.status() != TaskStatus::Done {
            return Ok(());
        }
        let Some((meeting_id, kind)) = self.store.meeting_of_task(task.id())? else {
            return Ok(());
        };
        let Some(mut meeting) = self.store.find_meeting(meeting_id)? else {
            return Ok(());
        };
        match kind {
            MeetingTaskKind::Minutes => Ok(self.record_minutes(&mut meeting, task)?),
            MeetingTaskKind::Order => self.record_order(&meeting, task),
            MeetingTaskKind::Speech => self.record_speech(&meeting, task),
            MeetingTaskKind::Round => {
                self.record_meeting_message(&meeting, task.seat().agent_id, task)?;
                // A meeting that ended meanwhile has no next round.
                if meeting.start_next_round().is_ok() {
                    self.store.save_meeting(&meeting)?;
                }
                Ok(())
            }
        }
    }

    fn record_order(
        self: &Arc<Self>,
        meeting: &Meeting,
        task: &Task,
    ) -> Result<(), TaskRunnerError> {
        let answer = self.answer_of(task)?.unwrap_or_default();
        let meetings = Meetings {
            store: &*self.store,
            tasks: self,
        };
        Self::ignore_closed_meeting(meetings.start_round(meeting.id(), &answer))
    }

    /// A meeting that ended meanwhile has no one else to speak.
    fn ignore_closed_meeting(result: Result<(), MeetingsError>) -> Result<(), TaskRunnerError> {
        match result {
            Err(MeetingsError::Task(error)) => Err(error),
            Err(MeetingsError::Repository(error)) => Err(error.into()),
            Ok(()) | Err(_) => Ok(()),
        }
    }

    fn record_speech(
        self: &Arc<Self>,
        meeting: &Meeting,
        task: &Task,
    ) -> Result<(), TaskRunnerError> {
        let speaker = task.seat().agent_id;
        if let Some(speech) = self.speech_of(task)?.filter(|text| !is_pass(text)) {
            self.store.append_meeting_message(&MeetingMessage {
                meeting_id: meeting.id(),
                speaker: Speaker::Agent(speaker),
                round: meeting.round(),
                body: speech,
            })?;
        }
        let meetings = Meetings {
            store: &*self.store,
            tasks: self,
        };
        Self::ignore_closed_meeting(meetings.give_turn(meeting.id(), Some(speaker)))
    }

    /// What the director said: the longest thing it wrote, because some close with a short
    /// "delivered" after the real speech.
    fn speech_of(&self, task: &Task) -> Result<Option<String>, RepositoryError> {
        let mut texts: Vec<String> = task.report().map(str::to_owned).into_iter().collect();
        texts.extend(
            self.store
                .entries_of(task.seat())?
                .into_iter()
                .filter(|entry| entry.task_id == task.id())
                .filter_map(|entry| match entry.content {
                    EntryContent::Text(text) => Some(text),
                    _ => None,
                }),
        );
        Ok(texts
            .into_iter()
            .map(|text| text.trim().to_owned())
            .max_by_key(|text| text.chars().count())
            .filter(|text| !text.is_empty()))
    }

    fn record_minutes(&self, meeting: &mut Meeting, task: &Task) -> Result<(), RepositoryError> {
        let Some(minutes) = self.answer_of(task)? else {
            return Ok(());
        };
        // A meeting that ended meanwhile keeps the minutes that were approved.
        if meeting.propose_minutes(&minutes).is_ok() {
            self.store.save_meeting(meeting)?;
            self.record_meeting_message(meeting, task.seat().agent_id, task)?;
        }
        Ok(())
    }

    fn record_meeting_message(
        &self,
        meeting: &Meeting,
        speaker: AgentId,
        task: &Task,
    ) -> Result<(), RepositoryError> {
        let Some(body) = self.answer_of(task)? else {
            return Ok(());
        };
        self.store.append_meeting_message(&MeetingMessage {
            meeting_id: meeting.id(),
            speaker: Speaker::Agent(speaker),
            round: meeting.round(),
            body,
        })
    }

    /// What the agent reported for the task, or else the last thing it wrote in it.
    fn answer_of(&self, task: &Task) -> Result<Option<String>, RepositoryError> {
        if let Some(report) = task.report() {
            return Ok(Some(report.to_owned()));
        }
        Ok(self
            .store
            .entries_of(task.seat())?
            .into_iter()
            .rev()
            .filter(|entry| entry.task_id == task.id())
            .find_map(|entry| match entry.content {
                EntryContent::Text(text) => Some(text),
                _ => None,
            }))
    }

    /// What everyone answered, for whoever delegated to go on from there.
    fn describe_results(&self, task: &Task, answered: &[Task]) -> Result<String, RepositoryError> {
        let mut results = Vec::new();
        for delegated in answered {
            let answer = self.answer_of(delegated)?;
            let outcome = match delegated.status() {
                TaskStatus::Done => "terminou",
                TaskStatus::Cancelled => "teve a tarefa cancelada pelo dono",
                _ => "não conseguiu terminar",
            };
            results.push(format!(
                "## {} {outcome}\n\nTarefa: {}\n\nRelatório:\n{}",
                self.describe_agent(delegated.seat().agent_id)?,
                delegated.description(),
                answer.as_deref().map_or("(nenhuma)".into(), shorten_result),
            ));
        }
        Ok(format!(
            "Quem recebeu tarefas suas já respondeu.\n\n{}\n\nO pedido original era:\n{}\n\n\
             Confira os resultados. Se faltar algo, passe de novo a quem pode resolver; senão, \
             responda a quem fez o pedido.",
            results.join("\n\n"),
            task.description(),
        ))
    }

    fn describe_agent(&self, id: AgentId) -> Result<String, RepositoryError> {
        let agent = AgentRepository::find(&*self.store, id)?;
        Ok(agent.map_or_else(
            || "Alguém que saiu do time".into(),
            |agent| format!("{} ({})", agent.profile().name, agent.profile().role_title),
        ))
    }

    /// Trades a chat that got too long for a note that the next one starts from.
    /// When the agent cannot write the note, it keeps the chat and tries again after its next task.
    async fn renew_chat_if_full(
        &self,
        agent: &Agent,
        project: &Project,
        task_id: TaskId,
        cancel: CancellationToken,
    ) -> Result<bool, TaskRunnerError> {
        let seat = Seat::of(agent, project);
        let full_chat = self.store.chat_of(seat)?.filter(Chat::is_full);
        let Some(chat) = full_chat else {
            return Ok(false);
        };
        self.renew_chat(agent, project, task_id, cancel, chat).await
    }

    /// Renews the heavy chats of the agents that have nothing to do. Without a project, each one
    /// goes by its project's setting and the agents of every project are looked at; with one, the
    /// user asked for it, so any chat of that project is renewed. It spends tokens only on the notes.
    pub async fn renew_idle_chats(
        self: &Arc<Self>,
        project_id: Option<ProjectId>,
    ) -> Result<usize, TaskRunnerError> {
        let mut renewed = 0;
        for chat in self.store.current_chats()? {
            let wanted = project_id.is_none_or(|id| id == chat.seat.project_id);
            if wanted && self.renew_idle_chat(chat, project_id.is_some()).await? {
                renewed += 1;
            }
        }
        Ok(renewed)
    }

    /// Renews one agent's chat now, whatever its size. False when the agent is not idle.
    pub async fn renew_agent_chat(self: &Arc<Self>, seat: Seat) -> Result<bool, TaskRunnerError> {
        match self.store.chat_of(seat)? {
            Some(chat) => self.renew_idle_chat(chat, true).await,
            None => Ok(false),
        }
    }

    async fn renew_idle_chat(
        self: &Arc<Self>,
        chat: Chat,
        asked: bool,
    ) -> Result<bool, TaskRunnerError> {
        let seat = chat.seat;
        let (Some(agent), Some(project)) = (
            AgentRepository::find(&*self.store, seat.agent_id)?,
            ProjectRepository::find(&*self.store, seat.project_id)?,
        ) else {
            return Ok(false);
        };
        let wanted = asked || chat.passes_share_of_limit(project.idle_renewal_percent());
        let Some(last_task) = self.store.tasks_of(seat)?.pop().filter(|_| wanted) else {
            return Ok(false);
        };
        // Queued, running and waiting tasks cover meetings and pending approvals too.
        let has_open_task = (self.store.unfinished_tasks()?.iter())
            .any(|task| task.seat().agent_id == seat.agent_id);
        if has_open_task || chat.provider != agent.profile().provider {
            return Ok(false);
        }
        // The seat is taken while the note is written, so a new task waits for the new chat.
        let cancel = {
            let mut floor = self.floor();
            if self.closing.load(Ordering::Relaxed)
                || floor.is_busy(seat.agent_id)
                || floor.desks.contains_key(&seat)
            {
                return Ok(false);
            }
            let desk = Desk::new(last_task.id());
            let cancel = desk.cancel.clone();
            floor.desks.insert(seat, desk);
            cancel
        };
        let renewed = self
            .renew_chat(&agent, &project, last_task.id(), cancel, chat)
            .await;
        if matches!(renewed, Ok(true)) {
            self.store.archive_chat(seat)?;
            self.events.chat_archived(seat);
        }
        self.leave_desk(&mut self.floor(), seat);
        self.wake(seat.agent_id)?;
        renewed
    }

    async fn renew_chat(
        &self,
        agent: &Agent,
        project: &Project,
        task_id: TaskId,
        cancel: CancellationToken,
        chat: Chat,
    ) -> Result<bool, TaskRunnerError> {
        let seat = Seat::of(agent, project);
        self.show_activity(seat, AgentActivity::WritingHandoff);
        let prompt = render(&*self.store, prompts::HANDOFF, &[])?;
        let request = self.turn_request(agent, project, Some(&chat), &prompt)?;
        let listener = Arc::new(HandoffListener {
            session_id: chat.session_id,
            cancel: cancel.clone(),
            note: Mutex::default(),
            spends: Mutex::default(),
        });
        let outcome = self
            .runtime
            .run_turn(request, cancel.clone(), Arc::clone(&listener))
            .await;
        let spends =
            std::mem::take(&mut *listener.spends.lock().expect("a handoff update panicked"));
        self.store.record_spend(seat, task_id, &spends)?;
        let note = listener.note().trim().to_owned();
        if !matches!(outcome, Ok(TurnOutcome::Completed))
            || cancel.is_cancelled()
            || note.is_empty()
        {
            eprintln!("agent {} kept its chat: {outcome:?}", agent.id().0);
            self.show_activity(seat, AgentActivity::Thinking);
            return Ok(false);
        }

        let entry = Entry::new(task_id, EntryContent::Handoff(note));
        self.store.save_entry(&entry)?;
        self.store.delete_chat(seat)?;
        self.events.entry_changed(seat, &entry);
        self.events.context_changed(seat, None);
        self.floor().resting.insert(seat);
        Ok(true)
    }

    /// Wipes what the agent and the user said so far, so that the next task starts a new chat.
    pub fn clear_chat(&self, seat: Seat) -> Result<(), TaskRunnerError> {
        let mut floor = self.floor();
        if floor.desks.contains_key(&seat) {
            return Err(TaskRunnerError::Busy);
        }
        self.store.clear_history(seat)?;
        floor.resting.remove(&seat);
        self.events.context_changed(seat, None);
        self.events.agent_changed(&LiveAgent {
            seat,
            activity: AgentActivity::Idle,
            permissions: Vec::new(),
        });
        Ok(())
    }

    /// The card may cap the effort that its agent asks of the CLI.
    fn cap_effort_of_card(
        &self,
        task: &Task,
        request: &mut TurnRequest,
    ) -> Result<(), RepositoryError> {
        let Some(card) = task.work_item() else {
            return Ok(());
        };
        let max = self.store.max_effort(card)?;
        if let Some(choice) = request.model.as_mut() {
            choice.effort = cap_effort(choice.effort.take(), max.as_deref());
        }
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
        let project_skills = self.store.project_skills_of(project.id())?;
        let brief = project.brief().map(describe_brief).unwrap_or_default();
        let role_title = match &profile.area {
            Some(area) => format!("{}, da área {area},", profile.role_title),
            None => profile.role_title.clone(),
        };
        let role = render(
            &*self.store,
            prompt,
            &[
                ("name", &profile.name),
                ("role", &role_title),
                ("project", project.name()),
                ("brief", &brief),
                ("skills", &describe_skills(agent.is_ceo(), &project_skills)),
                ("instructions", &profile.instructions),
            ],
        )?;
        let company = render(&*self.store, prompts::COMPANY, &[])?;
        let directory = team_directory(&self.store.list_by_team(project.team_id())?, agent.id());
        let company = match directory.is_empty() {
            true => company,
            false => format!("{company}\n\n{directory}"),
        };
        let Some(note) = handoff else {
            return Ok(format!("{role}\n\n{company}"));
        };
        let memory = self.describe_memory(agent, project)?;
        let continuation = render(
            &*self.store,
            prompts::CONTINUATION,
            &[("note", note), ("memory", &memory)],
        )?;
        Ok(format!("{role}\n\n{company}\n\n{continuation}"))
    }

    /// What a new chat knows from the start: the agent's own current state and which notes exist.
    fn describe_memory(&self, agent: &Agent, project: &Project) -> Result<String, RepositoryError> {
        let notes = self.store.memories_of(project.id())?;
        let visible = notes
            .iter()
            .filter(|note| note.owner_id().is_none() || note.owner_id() == Some(agent.id()));
        let titles: Vec<&str> = visible.clone().map(|note| note.title()).collect();
        let current_state = visible
            .filter(|note| note.owner_id().is_some() && note.title() == CURRENT_STATE_TITLE)
            .map(|note| format!("Seu \"{CURRENT_STATE_TITLE}\":\n{}", note.body()))
            .next();
        if titles.is_empty() {
            return Ok(String::new());
        }
        let state = current_state
            .map(|state| format!("{state}\n\n"))
            .unwrap_or_default();
        Ok(format!(
            "{state}Notas na memória (use `recall` com o título): {}",
            titles.join("; ")
        ))
    }

    fn save_task(&self, task: &Task) -> Result<(), TaskRunnerError> {
        self.store.save_task(task)?;
        self.events.task_changed(task);
        Ok(())
    }

    fn leave_desk(&self, floor: &mut Floor, seat: Seat) {
        floor.desks.remove(&seat);
        let left = match floor.resting.contains(&seat) {
            true => rest_of(seat),
            false => LiveAgent {
                seat,
                activity: AgentActivity::Idle,
                permissions: Vec::new(),
            },
        };
        self.events.agent_changed(&left);
    }

    fn show_activity(&self, seat: Seat, activity: AgentActivity) {
        let mut floor = self.floor();
        let Some(desk) = floor.desks.get_mut(&seat) else {
            return;
        };
        if desk.activity == activity {
            return;
        }
        desk.activity = activity;
        self.events.agent_changed(&desk.snapshot(seat));
    }

    fn floor(&self) -> MutexGuard<'_, Floor> {
        self.floor.lock().expect("a desk operation panicked")
    }
}

impl<S: WorkStore, R: AgentRuntime, E: OfficeEvents> AssignTask for Arc<TaskRunner<S, R, E>> {
    fn assign_task(&self, seat: Seat, description: &str) -> Result<TaskId, TaskRunnerError> {
        Ok(TaskRunner::assign_task(self, seat, description)?.id())
    }
}

impl<S: WorkStore, R: AgentRuntime, E: OfficeEvents> Delegation for Arc<TaskRunner<S, R, E>> {
    fn delegate_task(
        &self,
        seat: Seat,
        to: AgentId,
        description: &str,
        card: Option<WorkItemId>,
    ) -> Result<(), TaskRunnerError> {
        if card.is_none() && !self.is_in_meeting(seat)? {
            return Err(TaskRunnerError::CardRequired);
        }
        self.pass_on(seat, to, description, card).map(|_| ())
    }

    fn report_back(&self, seat: Seat, report: &str) -> Result<(), TaskRunnerError> {
        TaskRunner::report_back(self, seat, report)
    }

    fn ask_ceo(&self, seat: Seat, request: &str) -> Result<(), TaskRunnerError> {
        TaskRunner::ask_ceo(self, seat, request)
    }

    fn ask_peer<'a>(&'a self, seat: Seat, peer: AgentId, question: &'a str) -> PeerAnswer<'a> {
        Box::pin(TaskRunner::ask_peer(self, seat, peer, question))
    }

    fn handoff_assist<'a>(&'a self, seat: Seat, peer: AgentId, task: &'a str) -> PeerAnswer<'a> {
        Box::pin(TaskRunner::handoff_assist(self, seat, peer, task))
    }
}

/// `US$ 1,20`, as the user reads it.
fn format_dollars(micros: u64) -> String {
    format!("US$ {:.2}", micros as f64 / 1_000_000.0).replace('.', ",")
}

/// What whoever passed work on reads of each result, so that a long answer does not grow the
/// context of everyone who comes after it.
const MAX_RESULT_CHARS: usize = 3_000;

fn shorten_result(text: &str) -> String {
    let text = text.trim();
    if text.chars().count() <= MAX_RESULT_CHARS {
        return text.to_owned();
    }
    let cut: String = text.chars().take(MAX_RESULT_CHARS).collect();
    format!("{cut}\n[…cortado: o resto está na conversa de quem fez]")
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
            RuntimeError::UsageLimit(_) => Self::LimitReached,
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
    /// Whether a chat over its limit stops the turn. Off after a note that could not be written.
    compacts: bool,
    /// Set when this turn was stopped because the chat got full.
    overflowed: AtomicBool,
    notes: Mutex<Notes>,
}

/// One update of a tool call. Absent fields keep their value.
struct ToolFields {
    kind: Option<ToolKind>,
    title: Option<String>,
    status: Option<ToolStatus>,
    changes: Option<Vec<FileChange>>,
}

#[derive(Default)]
struct Notes {
    chat: Option<Chat>,
    /// Text still being streamed. A tool call closes it, so later text starts a new entry.
    open_text: Option<Entry>,
    tools: HashMap<String, Entry>,
    /// The list of steps of this turn: updates change it where it first appeared.
    plan: Option<Entry>,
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
                changes,
            } => self.update_tool(
                notes,
                call_id,
                ToolFields {
                    kind,
                    title,
                    status,
                    changes,
                },
            ),
            TurnUpdate::Plan(steps) => self.update_plan(notes, steps),
            TurnUpdate::ContextMeasured(usage) => {
                let Some(chat) = &mut notes.chat else {
                    return Ok(());
                };
                chat.context = Some(usage);
                self.runner.store.save_chat(chat)?;
                self.runner.events.context_changed(self.seat, chat.context);
                if self.compacts && chat.is_full() {
                    self.overflowed.store(true, Ordering::Relaxed);
                    self.cancel.cancel();
                }
                Ok(())
            }
            TurnUpdate::TokensSpent(spends) => {
                self.runner
                    .store
                    .record_spend(self.seat, self.task_id, &spends)?;
                self.runner
                    .stop_cycle_over_budget(self.seat, self.task_id)
                    .map_err(|error| match error {
                        TaskRunnerError::Repository(error) => error,
                        other => RepositoryError(Box::new(other)),
                    })
            }
            TurnUpdate::SessionCost(micros) => {
                self.runner.events.session_cost_changed(self.seat, micros);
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
        self.runner.floor().resting.remove(&self.seat);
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

    fn update_plan(&self, notes: &mut Notes, steps: Vec<PlanStep>) -> Result<(), RepositoryError> {
        let entry = notes
            .plan
            .get_or_insert_with(|| Entry::new(self.task_id, EntryContent::Plan(Vec::new())));
        entry.content = EntryContent::Plan(steps);
        notes.open_text = None;
        self.save_entry(entry)
    }

    fn update_tool(
        &self,
        notes: &mut Notes,
        call_id: String,
        update: ToolFields,
    ) -> Result<(), RepositoryError> {
        notes.open_text = None;
        let entry = notes.tools.entry(call_id).or_insert_with(|| {
            let content = EntryContent::Tool {
                kind: ToolKind::Other,
                title: String::new(),
                status: ToolStatus::Running,
                changes: Vec::new(),
            };
            Entry::new(self.task_id, content)
        });
        let EntryContent::Tool {
            kind,
            title,
            status,
            changes,
        } = &mut entry.content
        else {
            return Ok(());
        };
        if let Some(new_kind) = update.kind {
            *kind = new_kind;
        }
        if let Some(new_title) = update.title {
            *title = new_title;
        }
        if let Some(new_status) = update.status {
            *status = new_status;
        }
        if let Some(new_changes) = update.changes {
            *changes = new_changes;
        }
        let activity = match status {
            ToolStatus::Running => AgentActivity::UsingTool {
                kind: *kind,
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

    /// Whether the project's sandbox forbids this command. When the rules cannot be read, the
    /// default ones apply: a guardrail that fails open guards nothing.
    fn refuses_by_sandbox(&self, question: &PermissionQuestion) -> bool {
        let policy = SandboxRepository::denied_commands(&*self.runner.store, self.seat.project_id)
            .unwrap_or_else(|error| {
                eprintln!("could not read the project's sandbox rules: {error}");
                SandboxPolicy::default()
            });
        denied_command(&policy, question).is_some()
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
        if self.refuses_by_sandbox(&question) {
            return question.reject_option();
        }
        let project = ProjectRepository::find(&*self.runner.store, self.seat.project_id);
        let permissions = match project {
            Ok(Some(project)) => Some((project.permissions(), project.path().to_owned())),
            Ok(None) => None,
            // Asking is always safe.
            Err(error) => {
                eprintln!("could not read the project's permissions: {error}");
                None
            }
        };
        if let Some((permissions, path)) = permissions
            && let Some(option) = question
                .allow_option()
                .filter(|_| goes_ahead(permissions, &path, &question))
        {
            return Some(option.to_owned());
        }
        self.runner.ask_owner(self.seat, question).await
    }
}

/// Collects the handoff note without showing the exchange to the user.
/// What a colleague is told when someone asks them something in the middle of the asker's task.
const PEER_INSTRUCTIONS: &str = "Um colega está no meio de uma tarefa e te fez uma pergunta. \
Responda em poucas linhas, só com o que você sabe do seu trabalho e do que pode ler no projeto. \
Não altere arquivos, não rode comandos que mudem algo e não use as ferramentas de equipe: é \
uma consulta, não uma tarefa.";

const COMMIT_MESSAGE_INSTRUCTIONS: &str = "You write git commit messages. Answer with the message \
only, with no tools, no code fence and no explanation. First line: a Conventional Commits title \
(feat, fix, chore, docs, refactor, style, test, ci or perf, optionally with a scope) of at most 72 \
characters, in English, in the imperative mood. Then a blank line and a short body, in English, \
saying what changed and why, in a few lines or bullets. Skip the body when the title says it all.";

/// Models like to wrap the answer in a code fence, which git would keep.
fn clean_commit_message(text: &str) -> String {
    let lines: Vec<&str> = text
        .trim()
        .lines()
        .filter(|line| !line.trim_start().starts_with("```"))
        .collect();
    lines.join("\n").trim().to_owned()
}

/// Gathers what an agent says in one turn, and refuses whatever it asks to do.
#[derive(Default)]
struct TextListener {
    text: Mutex<String>,
    spends: Mutex<Vec<TokenSpend>>,
}

impl TextListener {
    fn text(&self) -> String {
        self.text.lock().expect("a text update panicked").clone()
    }

    fn spends(&self) -> Vec<TokenSpend> {
        self.spends.lock().expect("a text update panicked").clone()
    }
}

impl TurnObserver for TextListener {
    fn on_update(&self, update: TurnUpdate) {
        match update {
            TurnUpdate::Text(chunk) => self
                .text
                .lock()
                .expect("a text update panicked")
                .push_str(&chunk),
            // Whatever came before a tool call was not the answer.
            TurnUpdate::Tool { .. } => self.text.lock().expect("a text update panicked").clear(),
            TurnUpdate::TokensSpent(spends) => {
                *self.spends.lock().expect("a text update panicked") = spends;
            }
            TurnUpdate::ChatOpened { .. }
            | TurnUpdate::ContextMeasured(_)
            | TurnUpdate::SessionCost(_)
            | TurnUpdate::Plan(_) => {}
        }
    }

    async fn ask_permission(&self, question: PermissionQuestion) -> Option<String> {
        question.reject_option()
    }
}

struct HandoffListener {
    session_id: String,
    cancel: CancellationToken,
    note: Mutex<String>,
    spends: Mutex<Vec<TokenSpend>>,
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
            TurnUpdate::TokensSpent(spends) => {
                *self.spends.lock().expect("a handoff update panicked") = spends;
            }
            TurnUpdate::ChatOpened { .. }
            | TurnUpdate::ContextMeasured(_)
            | TurnUpdate::SessionCost(_)
            | TurnUpdate::Plan(_) => {}
        }
    }

    async fn ask_permission(&self, question: PermissionQuestion) -> Option<String> {
        question.reject_option()
    }
}

#[cfg(test)]
mod commit_message_tests {
    use super::clean_commit_message;

    #[test]
    fn drops_code_fences_and_blank_edges() {
        let text = "\n```\nfeat(review): add push\n\n- why\n```\n";
        assert_eq!(
            clean_commit_message(text),
            "feat(review): add push\n\n- why"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_result_is_cut_and_a_short_one_is_kept() {
        assert_eq!(shorten_result("  Feito.  "), "Feito.");
        let long = "á".repeat(MAX_RESULT_CHARS + 10);
        let cut = shorten_result(&long);
        assert!(cut.starts_with(&"á".repeat(MAX_RESULT_CHARS)));
        assert!(cut.ends_with("quem fez]"));
    }
}
