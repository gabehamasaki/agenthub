use std::{
    sync::{Arc, LazyLock, Mutex},
    time::Duration,
};

use agenthub_lib::{
    application::{
        approvals::ApprovalRequest,
        change_team::change_team,
        create_agent::create_agent,
        create_ceo::create_ceo,
        create_project::create_project,
        describe_project::describe_project,
        hub::Delegation,
        meetings::{Meetings, MeetingsError},
        ports::{
            AgentActivity, AgentRuntime, LiveAgent, OfficeEvents, PermissionKind, PermissionOption,
            PermissionQuestion, RuntimeError, TurnObserver, TurnOutcome, TurnRequest, TurnUpdate,
        },
        prompts::save_prompt,
        task_runner::{TaskRunner, TaskRunnerError},
        team_choice::TeamChoice,
        update_agent::update_agent,
        work_items::{WorkItemDraft, create_work_item},
    },
    domain::team::TeamId,
    domain::{
        agent::{Agent, AgentProfile, Provider},
        attachment::Attachment,
        chat::ContextUsage,
        comment::Comment,
        conversation::{
            Entry, EntryContent, FileChange, PlanStep, StepStatus, ToolKind, ToolStatus,
        },
        meeting::{MeetingId, MeetingTaskKind, Speaker},
        memory::{Memory, MemoryPush},
        project::{Permissions, Project, ProjectId},
        repositories::{
            ChatRepository, ConversationRepository, MeetingRepository, MemoryRepository,
            TaskRepository, WorkItemRepository,
        },
        seat::Seat,
        task::{Task, TaskFailure, TaskId, TaskStatus},
        work_item::{WorkItem, WorkItemId, WorkItemKind, WorkItemStatus},
    },
    domain::{repositories::UsageRepository, usage::TokenSpend},
    infrastructure::sqlite::SqliteDatabase,
    orchestration::{
        peer_collab::{PeerError, PeerRepository},
        workflow_engine::{AutonomyMode, RunStatus, WorkRunRepository, WorkflowSettings},
    },
};
use tempfile::TempDir;
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;

/// Prompt, session id and role instructions of a turn.
type ReceivedTurn = (String, Option<String>, String);

/// Acts according to the prompt instead of calling a model.
#[derive(Clone)]
struct ScriptedRuntime {
    requests: Arc<Mutex<Vec<ReceivedTurn>>>,
    /// "wait" prompts finish only when the test adds a permit.
    gate: Arc<Semaphore>,
    handoff: Arc<Mutex<Handoff>>,
    /// Where each turn ran.
    directories: Arc<Mutex<Vec<std::path::PathBuf>>>,
}

/// How the agent reacts when asked for a handoff note.
#[derive(Clone, Copy, Default)]
enum Handoff {
    #[default]
    Write,
    TryTools,
    Crash,
    LoseChat,
    Stall,
}

impl ScriptedRuntime {
    async fn write_handoff(
        &self,
        session_id: String,
        cancel: CancellationToken,
        observer: Arc<impl TurnObserver>,
    ) -> Result<TurnOutcome, RuntimeError> {
        let handoff = *self.handoff.lock().unwrap();
        let session_id = match handoff {
            Handoff::LoseChat => "chat-2".into(),
            _ => session_id,
        };
        observer.on_update(TurnUpdate::ChatOpened { session_id });
        match handoff {
            Handoff::Crash => return Err(RuntimeError::Unexpected("exit status 1".into())),
            Handoff::Stall => {
                cancel.cancelled().await;
                return Ok(TurnOutcome::Cancelled);
            }
            Handoff::TryTools => {
                observer.on_update(TurnUpdate::Text("Vou abrir o arquivo.".into()));
                observer.on_update(TurnUpdate::Tool {
                    call_id: "call".into(),
                    kind: None,
                    title: None,
                    status: None,
                    changes: None,
                });
                let answer = observer.ask_permission(permission_question()).await;
                assert_eq!(answer.as_deref(), Some("no"));
            }
            Handoff::Write | Handoff::LoseChat => {}
        }
        observer.on_update(TurnUpdate::Text("Falta ".into()));
        observer.on_update(TurnUpdate::Text("o cupom.\n".into()));
        Ok(TurnOutcome::Completed)
    }
}

static CHANGE: LazyLock<FileChange> = LazyLock::new(|| FileChange {
    path: "/project/src/lib.rs".into(),
    old_text: Some("old".into()),
    new_text: "new".into(),
});

fn is_handoff(prompt: &str) -> bool {
    prompt.starts_with("This chat is about to be replaced")
}

fn permission_question() -> PermissionQuestion {
    let option = |id: &str, kind| PermissionOption {
        id: id.into(),
        label: id.into(),
        kind,
    };
    PermissionQuestion {
        tool_kind: ToolKind::Execute,
        title: "mkdir docs".into(),
        detail: None,
        changes: Vec::new(),
        paths: Vec::new(),
        options: vec![
            option("yes", PermissionKind::AllowOnce),
            option("no", PermissionKind::RejectOnce),
        ],
    }
}

impl AgentRuntime for ScriptedRuntime {
    async fn run_turn(
        &self,
        request: TurnRequest,
        cancel: CancellationToken,
        observer: Arc<impl TurnObserver>,
    ) -> Result<TurnOutcome, RuntimeError> {
        self.requests.lock().unwrap().push((
            request.prompt.clone(),
            request.session_id.clone(),
            request.role_instructions,
        ));
        self.directories
            .lock()
            .unwrap()
            .push(request.directory.clone());
        // The agent leaves a file where it works, and a gate may ask for another.
        if request.prompt.contains("Os gates falharam") {
            std::fs::write(request.directory.join("ok.txt"), "x").unwrap();
        } else if request.prompt.contains("faça") && request.prompt.contains("Ao terminar, leia") {
            std::fs::write(request.directory.join("change.txt"), "x").unwrap();
        }
        if request.prompt.contains("pede a sua ajuda") {
            std::fs::write(request.directory.join("helped.txt"), "x").unwrap();
            observer.on_update(TurnUpdate::Text("Feito.".into()));
            observer.on_update(TurnUpdate::TokensSpent(vec![TokenSpend {
                model: "peer-model".into(),
                input_tokens: 50,
                output_tokens: 10,
                cache_read_tokens: 0,
                cache_write_tokens: 0,
            }]));
            return Ok(TurnOutcome::Completed);
        }
        if request.prompt.contains(") pergunta:") {
            observer.on_update(TurnUpdate::Text("O cupom fica em checkout.rs.".into()));
            observer.on_update(TurnUpdate::TokensSpent(vec![TokenSpend {
                model: "peer-model".into(),
                input_tokens: 100,
                output_tokens: 20,
                cache_read_tokens: 0,
                cache_write_tokens: 0,
            }]));
            return Ok(TurnOutcome::Completed);
        }
        let resumed = request.prompt.contains("limite de uso voltou");
        // Delegated work comes after a line that tells who passed it on.
        // A task from a colleague ends with how to report, after the task itself.
        let task = request
            .prompt
            .split_once("\n\nAo terminar, leia a skill")
            .map_or(request.prompt.as_str(), |(task, _)| task);
        let script = task.rsplit("\n\n").next().unwrap_or_default();
        if is_handoff(&request.prompt) {
            let session_id = request.session_id.expect("a handoff needs a chat");
            return self.write_handoff(session_id, cancel, observer).await;
        }
        let session_id = match script {
            "lose chat" => "chat-2".to_owned(),
            _ => request.session_id.unwrap_or("chat-1".into()),
        };
        observer.on_update(TurnUpdate::ChatOpened { session_id });
        let tool = |status| TurnUpdate::Tool {
            call_id: "call".into(),
            kind: (status == ToolStatus::Running).then_some(ToolKind::Execute),
            title: (status == ToolStatus::Running).then(|| "cargo test".into()),
            status: Some(status),
            changes: (status == ToolStatus::Running).then(|| vec![CHANGE.clone()]),
        };
        match script {
            "wait" => {
                observer.on_update(tool(ToolStatus::Running));
                tokio::select! {
                    permit = self.gate.acquire() => { permit.unwrap().forget(); }
                    () = cancel.cancelled() => return Ok(TurnOutcome::Cancelled),
                }
                Ok(TurnOutcome::Completed)
            }
            "ask" => {
                let answer = observer.ask_permission(permission_question()).await;
                let Some(answer) = answer else {
                    return Ok(TurnOutcome::Cancelled);
                };
                observer.on_update(TurnUpdate::Text(format!("answer: {answer}")));
                Ok(TurnOutcome::Completed)
            }
            "force push" => {
                let question = PermissionQuestion {
                    title: "Run git push --force".into(),
                    detail: Some("git push --force origin main".into()),
                    ..permission_question()
                };
                let answer = observer.ask_permission(question).await;
                observer.on_update(TurnUpdate::Text(format!("answer: {answer:?}")));
                Ok(TurnOutcome::Completed)
            }
            "crash" => Err(RuntimeError::Unexpected("exit status 1".into())),
            // Spends a lot, then waits to be stopped.
            "spend" => {
                observer.on_update(TurnUpdate::TokensSpent(vec![TokenSpend {
                    model: "claude-opus-5-5".into(),
                    input_tokens: 1_000_000,
                    output_tokens: 0,
                    cache_read_tokens: 0,
                    cache_write_tokens: 0,
                }]));
                cancel.cancelled().await;
                Ok(TurnOutcome::Cancelled)
            }
            // The plan runs out until the agent is told that the limit came back.
            "limit" if !resumed => Err(RuntimeError::UsageLimit(
                "HTTP 429 RESOURCE_EXHAUSTED".into(),
            )),
            "plan" => {
                let step = |text: &str, status| PlanStep {
                    text: text.into(),
                    status,
                };
                observer.on_update(TurnUpdate::Plan(vec![
                    step("Ler", StepStatus::InProgress),
                    step("Testar", StepStatus::Pending),
                ]));
                observer.on_update(TurnUpdate::Text("Lendo.".into()));
                observer.on_update(TurnUpdate::Plan(vec![
                    step("Ler", StepStatus::Completed),
                    step("Testar", StepStatus::InProgress),
                ]));
                Ok(TurnOutcome::Completed)
            }
            // The chat overflows in the middle of the work: it only goes on in a new chat.
            "overflow" if !request.prompt.contains("foi trocado") => {
                observer.on_update(TurnUpdate::ContextMeasured(ContextUsage {
                    used_tokens: 400_001,
                    ..USAGE
                }));
                cancel.cancelled().await;
                Ok(TurnOutcome::Cancelled)
            }
            "half full chat" => {
                observer.on_update(TurnUpdate::ContextMeasured(ContextUsage {
                    used_tokens: 250_000,
                    ..USAGE
                }));
                Ok(TurnOutcome::Completed)
            }
            "fill chat" | "fill chat and refuse" => {
                observer.on_update(TurnUpdate::ContextMeasured(ContextUsage {
                    used_tokens: 400_001,
                    ..USAGE
                }));
                Ok(match script {
                    "fill chat" => TurnOutcome::Completed,
                    _ => TurnOutcome::Refused,
                })
            }
            _ => {
                observer.on_update(TurnUpdate::Text("Vou ".into()));
                observer.on_update(TurnUpdate::Text("testar.".into()));
                observer.on_update(tool(ToolStatus::Running));
                observer.on_update(tool(ToolStatus::Completed));
                observer.on_update(TurnUpdate::Text("Passou.".into()));
                observer.on_update(TurnUpdate::ContextMeasured(USAGE));
                Ok(TurnOutcome::Completed)
            }
        }
    }
}

const USAGE: ContextUsage = ContextUsage {
    used_tokens: 48_399,
    window_tokens: 1_000_000,
};

#[derive(Clone, Default)]
struct RecordedEvents(
    Arc<Mutex<Vec<LiveAgent>>>,
    Arc<Mutex<Vec<Option<ContextUsage>>>>,
);

impl OfficeEvents for RecordedEvents {
    fn task_changed(&self, _: &Task) {}
    fn entry_changed(&self, _: Seat, _: &Entry) {}
    fn context_changed(&self, _: Seat, context: Option<ContextUsage>) {
        self.1.lock().unwrap().push(context);
    }
    fn session_cost_changed(&self, _: Seat, _: u64) {}
    fn project_changed(&self, _: &Project) {}
    fn proposal_changed(&self, _: ProjectId) {}
    fn agent_changed(&self, agent: &LiveAgent) {
        self.0.lock().unwrap().push(agent.clone());
    }
    fn comment_added(&self, _: &Comment) {}
    fn attachment_changed(&self, _: &Attachment) {}
    fn approval_requested(&self, _: &ApprovalRequest) {}
    fn work_item_changed(&self, _: &WorkItem) {}
    fn team_changed(&self, _: TeamId) {}
}

struct Office {
    _directory: TempDir,
    db: Arc<SqliteDatabase>,
    runtime: ScriptedRuntime,
    events: RecordedEvents,
    runner: Arc<TaskRunner<SqliteDatabase, ScriptedRuntime, RecordedEvents>>,
    project: Project,
    other_project: Project,
    zeca: Agent,
    duda: Agent,
}

fn profile(name: &str) -> AgentProfile {
    AgentProfile {
        name: name.into(),
        role_title: "Dev".into(),
        area: None,
        gender: None,
        instructions: "Escreva testes.".into(),
        outfit: None,
        provider: Provider::Claude,
        model: None,
        voice: None,
    }
}

impl Office {
    fn open() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let db = Arc::new(SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap());
        let open_project = |name: &str, team| {
            let path = directory.path().join(name);
            std::fs::create_dir(&path).unwrap();
            create_project(&*db, &*db, name, path, team).unwrap()
        };
        let new_team = TeamChoice::New {
            name: "Produto".into(),
        };
        let project = open_project("AgentHub", new_team);
        let other_project = open_project("Shop", TeamChoice::Existing(project.team_id()));
        let hire = |name| create_agent(&*db, &*db, project.team_id(), profile(name), None).unwrap();
        let (zeca, duda) = (hire("Zeca"), hire("Duda"));
        let runtime = ScriptedRuntime {
            requests: Arc::default(),
            gate: Arc::new(Semaphore::new(0)),
            handoff: Arc::default(),
            directories: Arc::default(),
        };
        let events = RecordedEvents::default();
        let runner = TaskRunner::new(Arc::clone(&db), runtime.clone(), events.clone());
        // Most tests are about asking, which a new project skips.
        for asking in [&project, &other_project] {
            runner
                .set_permissions(asking.id(), Permissions::Ask)
                .unwrap();
        }
        Self {
            _directory: directory,
            db,
            runtime,
            events,
            runner: Arc::new(runner),
            project,
            other_project,
            zeca,
            duda,
        }
    }

    fn seat(&self, agent: &Agent) -> Seat {
        Seat::of(agent, &self.project)
    }

    fn assign(&self, agent: &Agent, prompt: &str) -> TaskId {
        self.runner
            .assign_task(self.seat(agent), prompt)
            .unwrap()
            .id()
    }

    fn card(&self) -> WorkItemId {
        let draft = WorkItemDraft {
            kind: WorkItemKind::Task,
            title: "Task".into(),
            description: String::new(),
            parent_id: None,
            assignee_id: None,
        };
        create_work_item(&*self.db, self.project.id(), None, draft)
            .unwrap()
            .id()
    }

    fn status(&self, id: TaskId) -> TaskStatus {
        self.db.find_task(id).unwrap().unwrap().status().clone()
    }

    fn prompts(&self) -> Vec<String> {
        let requests = self.runtime.requests.lock().unwrap();
        requests.iter().map(|(prompt, ..)| prompt.clone()).collect()
    }

    fn contents(&self, agent: &Agent) -> Vec<EntryContent> {
        let entries = self.db.entries_of(self.seat(agent)).unwrap();
        entries.into_iter().map(|entry| entry.content).collect()
    }

    async fn until(&self, what: &str, condition: impl Fn() -> bool) {
        for _ in 0..500 {
            if condition() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("timed out waiting until {what}");
    }

    async fn until_idle(&self) {
        self.until("everyone is idle", || {
            // Whoever swapped a full chat rests, which is not work.
            (self.runner.working_agents().iter())
                .all(|live| live.activity == AgentActivity::Resting)
        })
        .await;
    }
}

#[tokio::test]
async fn keeps_one_list_of_steps_that_each_update_replaces() {
    let office = Office::open();
    let task = office.assign(&office.zeca, "plan");
    office.until_idle().await;

    assert_eq!(office.status(task), TaskStatus::Done);
    let step = |text: &str, status| PlanStep {
        text: text.into(),
        status,
    };
    assert_eq!(
        office.contents(&office.zeca),
        [
            EntryContent::Plan(vec![
                step("Ler", StepStatus::Completed),
                step("Testar", StepStatus::InProgress),
            ]),
            EntryContent::Text("Lendo.".into()),
        ]
    );
}

#[tokio::test]
async fn records_the_conversation_in_order() {
    let office = Office::open();
    let task = office.assign(&office.zeca, "test it");
    office.until_idle().await;

    assert_eq!(office.status(task), TaskStatus::Done);
    assert_eq!(
        office.contents(&office.zeca),
        [
            EntryContent::Text("Vou testar.".into()),
            EntryContent::Tool {
                kind: ToolKind::Execute,
                title: "cargo test".into(),
                status: ToolStatus::Completed,
                changes: vec![CHANGE.clone()],
            },
            EntryContent::Text("Passou.".into()),
        ]
    );
    let activities: Vec<_> = {
        let events = office.events.0.lock().unwrap();
        events.iter().map(|live| live.activity.clone()).collect()
    };
    let using_tool = AgentActivity::UsingTool {
        kind: ToolKind::Execute,
        title: "cargo test".into(),
    };
    assert_eq!(
        activities,
        [
            AgentActivity::Thinking,
            using_tool,
            AgentActivity::Thinking,
            AgentActivity::Idle
        ]
    );
}

#[tokio::test]
async fn one_agent_works_in_order_while_others_work_in_parallel() {
    let office = Office::open();
    let first = office.assign(&office.zeca, "wait");
    let second = office.assign(&office.zeca, "second");
    let other = office.assign(&office.duda, "other");
    office
        .until("Duda finishes", || office.status(other) == TaskStatus::Done)
        .await;

    assert_eq!(office.status(first), TaskStatus::Running);
    assert_eq!(office.status(second), TaskStatus::Queued);
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
    assert_eq!(office.status(second), TaskStatus::Done);
    let zeca: Vec<_> = office
        .prompts()
        .into_iter()
        .filter(|p| p != "other")
        .collect();
    assert_eq!(zeca, ["wait", "second"]);
}

#[tokio::test]
async fn continues_the_same_chat_with_the_role_of_the_agent() {
    let office = Office::open();
    office.assign(&office.zeca, "first");
    office.assign(&office.zeca, "second");
    office.until_idle().await;

    let requests = office.runtime.requests.lock().unwrap().clone();
    assert_eq!(requests[0].1, None);
    assert_eq!(requests[1].1.as_deref(), Some("chat-1"));
    assert!(requests[0].2.contains("Você é Zeca, Dev"));
    assert!(requests[0].2.contains("Escreva testes."));
    let chat = office
        .db
        .chat_of(office.seat(&office.zeca))
        .unwrap()
        .unwrap();
    assert_eq!(chat.context, Some(USAGE));
}

#[tokio::test]
async fn tells_the_user_when_the_previous_chat_is_lost() {
    let office = Office::open();
    office.assign(&office.zeca, "first");
    office.assign(&office.zeca, "lose chat");
    office.until_idle().await;

    let losses = office.contents(&office.zeca);
    let losses = losses.iter().filter(|c| **c == EntryContent::ChatLost);
    assert_eq!(losses.count(), 1);
    let chat = office
        .db
        .chat_of(office.seat(&office.zeca))
        .unwrap()
        .unwrap();
    assert_eq!(chat.session_id, "chat-2");
}

#[tokio::test]
async fn switching_cli_starts_a_new_chat() {
    let office = Office::open();
    office.assign(&office.zeca, "first");
    office.until_idle().await;
    let antigravity = AgentProfile {
        provider: Provider::Antigravity,
        ..profile("Zeca")
    };
    update_agent(&*office.db, office.zeca.id(), antigravity, None).unwrap();
    office.assign(&office.zeca, "second");
    office.until_idle().await;

    assert_eq!(office.runtime.requests.lock().unwrap()[1].1, None);
}

#[tokio::test]
async fn the_ceo_works_on_projects_of_any_team() {
    let office = Office::open();
    let ceo = create_ceo(&*office.db, "Cacau".into(), Provider::Claude, None).unwrap();
    let path = office._directory.path().join("Game");
    std::fs::create_dir(&path).unwrap();
    let team = TeamChoice::New {
        name: "Jogos".into(),
    };
    let game = create_project(&*office.db, &*office.db, "Game", path, team).unwrap();

    for project in [&office.project, &game] {
        let seat = Seat::of(&ceo, project);
        let task = office.runner.assign_task(seat, "test it").unwrap();
        office.until_idle().await;
        assert_eq!(office.status(task.id()), TaskStatus::Done);
    }
    let requests = office.runtime.requests.lock().unwrap();
    assert!(requests[1].2.contains("Você é Cacau, CEO da empresa"));
    assert!(matches!(
        office
            .runner
            .assign_task(Seat::of(&office.zeca, &game), "x"),
        Err(TaskRunnerError::AgentOutsideProject)
    ));
}

#[tokio::test]
async fn waits_for_the_answer_to_a_permission() {
    let office = Office::open();
    let task = office.assign(&office.zeca, "ask");
    let pending = || {
        let working = office.runner.working_agents();
        working
            .first()
            .and_then(|live| live.permissions.first().cloned())
    };
    office
        .until("permission is asked", || pending().is_some())
        .await;
    let id = pending().unwrap().id;

    let answer = |option: &str| {
        office
            .runner
            .answer_permission(office.seat(&office.zeca), id, option.into())
    };
    assert!(matches!(
        answer("unknown"),
        Err(TaskRunnerError::PermissionNotFound)
    ));
    answer("no").unwrap();
    assert!(matches!(
        answer("yes"),
        Err(TaskRunnerError::PermissionNotFound)
    ));
    office.until_idle().await;
    assert_eq!(office.status(task), TaskStatus::Done);
    assert_eq!(
        office.contents(&office.zeca),
        [EntryContent::Text("answer: no".into())]
    );
}

#[tokio::test]
async fn cancels_running_waiting_and_queued_tasks() {
    let office = Office::open();
    let running = office.assign(&office.zeca, "wait");
    let queued = office.assign(&office.zeca, "never runs");
    let asking = office.assign(&office.duda, "ask");
    office
        .until("Zeca uses a tool and Duda asks", || {
            !office.contents(&office.zeca).is_empty()
                && office
                    .runner
                    .working_agents()
                    .iter()
                    .any(|live| !live.permissions.is_empty())
        })
        .await;
    for task in [queued, running, asking] {
        office.runner.cancel_task(task).unwrap();
    }
    office.until_idle().await;

    for task in [queued, running, asking] {
        assert_eq!(office.status(task), TaskStatus::Cancelled);
    }
    assert!(!office.prompts().contains(&"never runs".into()));
    assert_eq!(
        office.contents(&office.zeca),
        [EntryContent::Tool {
            kind: ToolKind::Execute,
            title: "cargo test".into(),
            status: ToolStatus::Failed,
            changes: vec![CHANGE.clone()],
        }]
    );
    assert!(matches!(
        office.runner.cancel_task(running),
        Err(TaskRunnerError::Invalid(_))
    ));
}

#[tokio::test]
async fn a_message_sent_now_goes_before_the_queue() {
    let office = Office::open();
    let running = office.assign(&office.zeca, "wait");
    let next = office.assign(&office.zeca, "next");
    let urgent = office.assign(&office.zeca, "urgent");
    office
        .until("Zeca uses a tool", || {
            !office.contents(&office.zeca).is_empty()
        })
        .await;
    office.runner.send_now(urgent).unwrap();
    office.until_idle().await;

    assert_eq!(office.status(running), TaskStatus::Cancelled);
    assert_eq!(office.status(urgent), TaskStatus::Done);
    assert_eq!(office.status(next), TaskStatus::Done);
    assert_eq!(office.prompts(), ["wait", "urgent", "next"]);
    assert!(matches!(
        office.runner.send_now(urgent),
        Err(TaskRunnerError::Invalid(_))
    ));
}

#[tokio::test]
async fn stopping_everything_cancels_every_open_task() {
    let office = Office::open();
    let running = office.assign(&office.zeca, "wait");
    let queued = office.assign(&office.zeca, "never runs");
    let asking = office.assign(&office.duda, "ask");
    office
        .until("Zeca uses a tool and Duda asks", || {
            !office.contents(&office.zeca).is_empty()
                && office
                    .runner
                    .working_agents()
                    .iter()
                    .any(|live| !live.permissions.is_empty())
        })
        .await;
    office.runner.cancel_all().unwrap();
    office.until_idle().await;

    for task in [queued, running, asking] {
        assert_eq!(office.status(task), TaskStatus::Cancelled);
    }
    assert!(!office.prompts().contains(&"never runs".into()));
}

#[tokio::test]
async fn a_crash_fails_the_task_and_the_queue_goes_on() {
    let office = Office::open();
    let crashed = office.assign(&office.zeca, "crash");
    let next = office.assign(&office.zeca, "next");
    office.until_idle().await;

    assert_eq!(
        office.status(crashed),
        TaskStatus::Failed(TaskFailure::Unexpected("exit status 1".into()))
    );
    assert_eq!(office.status(next), TaskStatus::Done);
}

fn is_waiting_for_limit(office: &Office) -> bool {
    let last = office.events.0.lock().unwrap().last().cloned();
    last.is_some_and(|live| matches!(live.activity, AgentActivity::WaitingForLimit { .. }))
}

#[tokio::test(start_paused = true)]
async fn a_spent_plan_makes_the_task_wait_and_go_on_by_itself() {
    let office = Office::open();
    let task = office.assign(&office.zeca, "limit");
    office
        .until("the agent waits for the limit", || {
            is_waiting_for_limit(&office)
        })
        .await;

    assert_eq!(office.status(task), TaskStatus::Running);
    // Not yet: the first pause is two minutes.
    tokio::time::advance(Duration::from_secs(60)).await;
    assert_eq!(office.prompts().len(), 1);

    tokio::time::advance(Duration::from_secs(120)).await;
    office.until_idle().await;
    assert_eq!(office.status(task), TaskStatus::Done);
    let prompts = office.prompts();
    assert_eq!(prompts.len(), 2);
    assert!(prompts[1].contains("limite de uso voltou") && prompts[1].ends_with("limit"));
}

#[tokio::test(start_paused = true)]
async fn a_spent_plan_stops_the_task_when_the_project_does_not_resume() {
    let office = Office::open();
    office
        .runner
        .set_resumes_after_limit(office.project.id(), false)
        .unwrap();
    let task = office.assign(&office.zeca, "limit");
    office.until_idle().await;

    assert_eq!(
        office.status(task),
        TaskStatus::Failed(TaskFailure::LimitReached)
    );
    assert_eq!(office.prompts().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn cancelling_a_task_that_waits_for_the_limit_stops_it() {
    let office = Office::open();
    let task = office.assign(&office.zeca, "limit");
    office
        .until("the agent waits for the limit", || {
            is_waiting_for_limit(&office)
        })
        .await;

    office.runner.cancel_task(task).unwrap();
    office.until_idle().await;

    assert_eq!(office.status(task), TaskStatus::Cancelled);
    assert_eq!(office.prompts().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn closing_the_app_while_waiting_keeps_the_task_to_be_recovered() {
    let office = Office::open();
    let task = office.assign(&office.zeca, "limit");
    office
        .until("the agent waits for the limit", || {
            is_waiting_for_limit(&office)
        })
        .await;

    office.runner.shut_down().await;

    assert_eq!(office.status(task), TaskStatus::Running);
}

#[tokio::test]
async fn tasks_left_by_a_previous_run_start_again() {
    let office = Office::open();
    let mut running = Task::assign(office.seat(&office.zeca), "running").unwrap();
    running.start().unwrap();
    let queued = Task::assign(office.seat(&office.zeca), "queued").unwrap();
    let mut stopped = Task::assign(office.seat(&office.zeca), "stopped").unwrap();
    stopped.cancel().unwrap();
    for task in [&running, &queued, &stopped] {
        office.db.save_task(task).unwrap();
    }
    assert_eq!(office.runner.recover_tasks().unwrap(), 2);
    office.until_idle().await;

    for task in [&running, &queued] {
        assert_eq!(office.status(task.id()), TaskStatus::Done);
    }
    assert_eq!(office.status(stopped.id()), TaskStatus::Cancelled);
    let prompts = office.prompts();
    assert!(
        prompts
            .iter()
            .any(|prompt| prompt.contains("foi fechado") && prompt.ends_with("running"))
    );
    assert!(
        prompts.contains(&"queued".to_owned()) || prompts.iter().any(|p| p.ends_with("queued"))
    );
    assert!(!prompts.iter().any(|prompt| prompt.ends_with("stopped")));
    assert_eq!(office.runner.recovered_count(), 2);
}

#[tokio::test]
async fn shutting_down_stops_the_agents_without_starting_queued_tasks() {
    let office = Office::open();
    let running = office.assign(&office.zeca, "wait");
    let queued = office.assign(&office.zeca, "queued");
    office.runner.shut_down().await;

    // The app closing is not the user stopping: the task is taken up again on the next run.
    assert_eq!(office.status(running), TaskStatus::Running);
    assert_eq!(office.status(queued), TaskStatus::Queued);
    assert!(office.runner.working_agents().is_empty());
}

fn note() -> EntryContent {
    EntryContent::Handoff("Falta o cupom.".into())
}

#[tokio::test]
async fn a_full_chat_is_replaced_by_a_note_before_the_next_task() {
    let office = Office::open();
    let task = office.assign(&office.zeca, "fill chat");
    office.assign(&office.zeca, "next");
    office.assign(&office.zeca, "last");
    office.until_idle().await;

    assert_eq!(office.status(task), TaskStatus::Done);
    let requests = office.runtime.requests.lock().unwrap().clone();
    let [_, handoff, next, last] = requests.as_slice() else {
        panic!("unexpected turns: {requests:?}");
    };
    assert!(is_handoff(&handoff.0));
    assert_eq!(handoff.1.as_deref(), Some("chat-1"));
    assert!(!handoff.2.contains("Falta o cupom."));
    assert_eq!((next.0.as_str(), next.1.as_deref()), ("next", None));
    assert!(next.2.starts_with("Você é Zeca, Dev"));
    assert!(next.2.ends_with("Falta o cupom."));
    // Resuming rebuilds the instructions, so the note goes along in every turn.
    assert_eq!(last.1.as_deref(), Some("chat-1"));
    assert!(last.2.ends_with("Falta o cupom."));

    let contents = office.contents(&office.zeca);
    assert_eq!(contents[0], note());
    assert!(!contents.contains(&EntryContent::ChatLost));
    let live = office.events.0.lock().unwrap();
    assert!(
        live.iter()
            .any(|live| live.activity == AgentActivity::WritingHandoff)
    );
    let usage: Vec<_> = {
        let contexts = office.events.1.lock().unwrap();
        contexts
            .iter()
            .map(|context| context.map(|context| context.used_tokens))
            .collect()
    };
    assert_eq!(usage, [Some(400_001), None, Some(48_399), Some(48_399)]);
}

#[tokio::test]
async fn a_new_chat_starts_knowing_the_current_state_and_the_notes() {
    let office = Office::open();
    let project = office.project.id();
    let notes = [
        Memory::new(project, "Mapa do projeto", "tudo em src", None).unwrap(),
        Memory::personal(project, office.zeca.id(), "Estado atual", "Falta o login.").unwrap(),
        Memory::personal(project, office.duda.id(), "Segredo", "da Duda").unwrap(),
    ];
    for note in &notes {
        office.db.save_memory(note).unwrap();
    }
    office.assign(&office.zeca, "fill chat");
    office.assign(&office.zeca, "next");
    office.until_idle().await;

    let requests = office.runtime.requests.lock().unwrap().clone();
    let next = requests.iter().find(|turn| turn.0 == "next").unwrap();
    assert!(next.2.contains("Seu \"Estado atual\":\nFalta o login."));
    assert!(next.2.contains("Mapa do projeto"));
    assert!(!next.2.contains("Segredo"));
}

#[tokio::test]
async fn a_handoff_never_bothers_the_user_for_permissions() {
    let office = Office::open();
    *office.runtime.handoff.lock().unwrap() = Handoff::TryTools;
    office.assign(&office.zeca, "fill chat");
    office.until_idle().await;

    assert_eq!(office.contents(&office.zeca), [note()]);
    let live = office.events.0.lock().unwrap();
    assert!(live.iter().all(|live| live.permissions.is_empty()));
}

#[tokio::test]
async fn keeps_the_chat_when_the_note_fails_and_tries_again_later() {
    for failure in [Handoff::Crash, Handoff::LoseChat] {
        let office = Office::open();
        *office.runtime.handoff.lock().unwrap() = failure;
        let task = office.assign(&office.zeca, "fill chat");
        office.until_idle().await;

        assert_eq!(office.status(task), TaskStatus::Done);
        assert_eq!(office.contents(&office.zeca), []);
        let chat = office
            .db
            .chat_of(office.seat(&office.zeca))
            .unwrap()
            .unwrap();
        assert_eq!(chat.session_id, "chat-1");

        *office.runtime.handoff.lock().unwrap() = Handoff::Write;
        office.assign(&office.zeca, "fill chat");
        office.until_idle().await;
        assert_eq!(office.contents(&office.zeca), [note()]);
        assert_eq!(office.db.chat_of(office.seat(&office.zeca)).unwrap(), None);
    }
}

#[tokio::test]
async fn only_a_completed_task_renews_the_chat() {
    let office = Office::open();
    office.assign(&office.zeca, "fill chat and refuse");
    office.until_idle().await;

    assert_eq!(office.prompts(), ["fill chat and refuse"]);
}

#[tokio::test]
async fn the_note_follows_the_agent_to_another_cli() {
    let office = Office::open();
    office.assign(&office.zeca, "fill chat");
    office.until_idle().await;
    let antigravity = AgentProfile {
        provider: Provider::Antigravity,
        ..profile("Zeca")
    };
    update_agent(&*office.db, office.zeca.id(), antigravity, None).unwrap();
    office.assign(&office.zeca, "next");
    office.assign(&office.duda, "other");
    office.until_idle().await;

    let requests = office.runtime.requests.lock().unwrap();
    let role_for = |prompt: &str| &requests.iter().find(|turn| turn.0 == prompt).unwrap().2;
    assert!(role_for("next").contains("Como a empresa funciona"));
    assert!(role_for("next").ends_with("Falta o cupom."));
    assert!(!role_for("other").contains("Falta o cupom."));
}

#[tokio::test]
async fn shutting_down_during_a_handoff_keeps_the_chat() {
    let office = Office::open();
    *office.runtime.handoff.lock().unwrap() = Handoff::Stall;
    let task = office.assign(&office.zeca, "fill chat");
    office
        .until("the handoff starts", || office.prompts().len() == 2)
        .await;
    office.runner.shut_down().await;

    assert_eq!(office.status(task), TaskStatus::Done);
    assert!(
        office
            .db
            .chat_of(office.seat(&office.zeca))
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn one_agent_works_on_one_project_at_a_time_without_mixing_them() {
    let office = Office::open();
    let here = office.seat(&office.zeca);
    let there = Seat::of(&office.zeca, &office.other_project);
    let waiting = office.assign(&office.zeca, "wait");
    let assign_there = |prompt| office.runner.assign_task(there, prompt).unwrap().id();
    let full = assign_there("fill chat");
    assign_there("next");
    office.assign(&office.zeca, "here again");
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(office.status(waiting), TaskStatus::Running);
    assert_eq!(office.status(full), TaskStatus::Queued);

    office.runtime.gate.add_permits(1);
    office.until_idle().await;
    let prompts: Vec<_> = office
        .prompts()
        .into_iter()
        .filter(|prompt| !is_handoff(prompt))
        .collect();
    assert_eq!(prompts, ["wait", "here again", "fill chat", "next"]);
    assert_eq!(office.db.latest_handoff(here).unwrap(), None);
    assert!(office.db.latest_handoff(there).unwrap().is_some());
    let requests = office.runtime.requests.lock().unwrap();
    let role_for = |prompt: &str| &requests.iter().find(|turn| turn.0 == prompt).unwrap().2;
    assert!(role_for("next").contains("projeto \"Shop\""));
    assert!(role_for("next").ends_with("Falta o cupom."));
    assert!(role_for("here again").contains("projeto \"AgentHub\""));
    assert!(!role_for("here again").contains("Falta o cupom."));
}

#[tokio::test]
async fn works_elsewhere_while_waiting_for_a_permission_and_finishes_it_first() {
    let office = Office::open();
    let here = office.seat(&office.zeca);
    let there = Seat::of(&office.zeca, &office.other_project);
    let asking = office.assign(&office.zeca, "ask");
    let permission_id = || {
        let live = office.runner.working_agents();
        let mine = live.iter().find(|live| live.seat == here)?;
        mine.permissions.first().map(|permission| permission.id)
    };
    office.until("it asks", || permission_id().is_some()).await;
    let elsewhere = office.runner.assign_task(there, "wait").unwrap().id();
    let here_next = office.assign(&office.zeca, "here next");
    office
        .until("it works elsewhere", || {
            office.status(elsewhere) == TaskStatus::Running
        })
        .await;

    let id = permission_id().unwrap();
    office
        .runner
        .answer_permission(here, id, "yes".into())
        .unwrap();
    office
        .until("the permission is used", || {
            office.status(asking) == TaskStatus::Done
        })
        .await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(office.status(here_next), TaskStatus::Queued);
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
    assert_eq!(office.prompts(), ["ask", "wait", "here next"]);
}

#[tokio::test]
async fn only_the_team_of_the_project_takes_its_tasks() {
    let office = Office::open();
    let db = &*office.db;
    let design = TeamChoice::New {
        name: "Design".into(),
    };
    change_team(db, db, db, office.project.id(), design).unwrap();

    let seat = office.seat(&office.zeca);
    assert!(matches!(
        office.runner.assign_task(seat, "test it"),
        Err(TaskRunnerError::AgentOutsideProject)
    ));
    assert_eq!(db.tasks_of(seat).unwrap(), []);
}

#[tokio::test]
async fn instructions_carry_the_description_and_the_users_edits() {
    let office = Office::open();
    let tags = ["react".to_owned()];
    let project = office.project.id();
    describe_project(&*office.db, project, "Loja online", "Vende café.", &tags).unwrap();
    office.assign(&office.zeca, "hello");
    office.until_idle().await;
    save_prompt(&*office.db, "role", "Aja como {name}. {unknown}").unwrap();
    office.assign(&office.zeca, "again");
    office.until_idle().await;

    let requests = office.runtime.requests.lock().unwrap();
    let default = &requests[0].2;
    assert!(default.contains("Tipo do projeto: Loja online\nEscopo: Vende café.\nTags: react"));
    assert!(default.contains("Escreva testes."));
    assert!(default.contains("- readme:") && !default.contains("- onboarding:"));
    assert!(requests[1].2.starts_with("Aja como Zeca. {unknown}\n\n"));
    assert!(requests[1].2.contains("Como a empresa funciona"));
}

#[tokio::test]
async fn the_ceo_passes_a_task_on_and_reads_the_result() {
    let office = Office::open();
    let ceo = create_ceo(&*office.db, "Bento".into(), Provider::Claude, None).unwrap();
    let request = office.assign(&ceo, "wait");
    let seat = office.seat(&ceo);
    office
        .until("the CEO starts", || !office.prompts().is_empty())
        .await;
    let stranger = office.runner.delegate_task(
        office.seat(&office.zeca),
        office.duda.id(),
        "x",
        Some(office.card()),
    );
    assert!(matches!(stranger, Err(TaskRunnerError::NotWorking)));
    office
        .runner
        .delegate_task(seat, office.zeca.id(), "test it", Some(office.card()))
        .unwrap();
    office
        .runner
        .delegate_task(seat, office.duda.id(), "crash", Some(office.card()))
        .unwrap();
    office.runtime.gate.add_permits(1);
    office
        .until("the request is done", || {
            office.status(request) == TaskStatus::Done
        })
        .await;

    let results = office.prompts().last().unwrap().clone();
    assert!(results.contains("Zeca (Dev) terminou"), "{results}");
    assert!(results.contains("Passou."), "{results}");
    assert!(results.contains("Duda (Dev) não conseguiu terminar"));
    assert!(results.ends_with("responda a quem fez o pedido."));
}

#[tokio::test]
async fn the_card_follows_the_task_that_carries_it_out() {
    let office = Office::open();
    let ceo = create_ceo(&*office.db, "Bento".into(), Provider::Claude, None).unwrap();
    let request = office.assign(&ceo, "wait");
    let seat = office.seat(&ceo);
    office
        .until("the CEO starts", || !office.prompts().is_empty())
        .await;
    let card = |title: &str| {
        let draft = WorkItemDraft {
            kind: WorkItemKind::Task,
            title: title.into(),
            description: String::new(),
            parent_id: None,
            assignee_id: None,
        };
        let mut item = create_work_item(&*office.db, office.project.id(), None, draft).unwrap();
        item.move_to(WorkItemStatus::InProgress);
        office.db.save_work_item(&item).unwrap();
        item
    };
    let (passes, crashes) = (card("Passes"), card("Crashes"));
    office
        .runner
        .delegate_task(seat, office.zeca.id(), "test it", Some(passes.id()))
        .unwrap();
    office
        .runner
        .delegate_task(seat, office.duda.id(), "crash", Some(crashes.id()))
        .unwrap();
    office.runtime.gate.add_permits(1);
    office
        .until("the request is done", || {
            office.status(request) == TaskStatus::Done
        })
        .await;

    let requests = office.runtime.requests.lock().unwrap();
    let envelope = requests
        .iter()
        .map(|request| request.0.as_str())
        .find(|prompt| prompt.contains("passou esta tarefa para você"))
        .expect("a colleague's request");
    assert!(
        envelope.contains("Card #1 (task): Passes\n\ntest it"),
        "{envelope}"
    );
    assert!(envelope.ends_with("com `report_back`."));
    drop(requests);

    let status = |item: &WorkItem| {
        office
            .db
            .find_work_item(item.id())
            .unwrap()
            .unwrap()
            .status()
    };
    assert_eq!(status(&passes), WorkItemStatus::Testing);
    assert_eq!(status(&crashes), WorkItemStatus::Todo);
}

#[tokio::test]
async fn a_card_in_testing_goes_to_the_qa_before_the_request_is_read() {
    let office = Office::open();
    let qa = create_agent(
        &*office.db,
        &*office.db,
        office.project.team_id(),
        AgentProfile {
            role_title: "QA".into(),
            ..profile("Quinn")
        },
        None,
    )
    .unwrap();
    let ceo = create_ceo(&*office.db, "Bento".into(), Provider::Claude, None).unwrap();
    let request = office.assign(&ceo, "wait");
    office
        .until("the CEO starts", || !office.prompts().is_empty())
        .await;
    let draft = WorkItemDraft {
        kind: WorkItemKind::Task,
        title: "Passes".into(),
        description: String::new(),
        parent_id: None,
        assignee_id: None,
    };
    let mut card = create_work_item(&*office.db, office.project.id(), None, draft).unwrap();
    card.move_to(WorkItemStatus::InProgress);
    office.db.save_work_item(&card).unwrap();
    office
        .runner
        .delegate_task(
            office.seat(&ceo),
            office.zeca.id(),
            "test it",
            Some(card.id()),
        )
        .unwrap();
    office.runtime.gate.add_permits(1);
    office
        .until("the request is done", || {
            office.status(request) == TaskStatus::Done
        })
        .await;

    let checks = office.db.tasks_delegated_from(request).unwrap();
    let assignees: Vec<_> = checks.iter().map(|task| task.seat().agent_id).collect();
    assert_eq!(assignees, [office.zeca.id(), qa.id()]);
    assert!(checks.iter().all(|task| *task.status() == TaskStatus::Done));
    assert!(
        office
            .prompts()
            .iter()
            .any(|prompt| prompt.contains("está em teste"))
    );
    let card = office.db.find_work_item(card.id()).unwrap().unwrap();
    assert_eq!(card.status(), WorkItemStatus::Testing);
}

#[tokio::test]
async fn the_tester_is_linked_to_the_card_only_when_they_take_it() {
    let office = Office::open();
    let ceo = create_ceo(&*office.db, "Bento".into(), Provider::Claude, None).unwrap();
    let request = office.assign(&ceo, "wait");
    office
        .until("the CEO starts", || !office.prompts().is_empty())
        .await;
    let draft = WorkItemDraft {
        kind: WorkItemKind::Task,
        title: "Passes".into(),
        description: String::new(),
        parent_id: None,
        assignee_id: Some(office.zeca.id()),
    };
    let mut card = create_work_item(&*office.db, office.project.id(), None, draft).unwrap();
    card.move_to(WorkItemStatus::Testing);
    office.db.save_work_item(&card).unwrap();
    let tested_by = || {
        office
            .db
            .find_work_item(card.id())
            .unwrap()
            .unwrap()
            .tested_by()
    };
    assert_eq!(tested_by(), None);

    office
        .runner
        .delegate_task(
            office.seat(&ceo),
            office.duda.id(),
            "test it",
            Some(card.id()),
        )
        .unwrap();
    office.runtime.gate.add_permits(1);
    office
        .until("the request is done", || {
            office.status(request) == TaskStatus::Done
        })
        .await;

    assert_eq!(tested_by(), Some(office.duda.id()));
}

#[tokio::test]
async fn a_cycle_that_reaches_its_cost_limit_stops_and_says_so() {
    let office = Office::open();
    office
        .runner
        .set_cycle_cost_cap(office.project.id(), Some(1_000))
        .unwrap();
    let request = office.assign(&office.zeca, "spend");
    office
        .until("the cycle stops", || {
            office.status(request) == TaskStatus::Cancelled
        })
        .await;

    let entries = office.db.entries_of(office.seat(&office.zeca)).unwrap();
    let said = entries.iter().any(|entry| {
        matches!(&entry.content, EntryContent::Text(text) if text.contains("Parei o ciclo"))
    });
    assert!(said);
}

#[tokio::test]
async fn cancelling_a_task_cancels_what_was_passed_on() {
    let office = Office::open();
    let ceo = create_ceo(&*office.db, "Bento".into(), Provider::Claude, None).unwrap();
    let request = office.assign(&ceo, "wait");
    office
        .until("the CEO starts", || !office.prompts().is_empty())
        .await;
    office
        .runner
        .delegate_task(
            office.seat(&ceo),
            office.zeca.id(),
            "ask",
            Some(office.card()),
        )
        .unwrap();
    office.runtime.gate.add_permits(1);
    office
        .until("the CEO waits", || {
            office.status(request) == TaskStatus::Waiting
        })
        .await;
    office.runner.cancel_task(request).unwrap();
    office.until_idle().await;

    assert_eq!(office.status(request), TaskStatus::Cancelled);
    let passed_on = office.db.tasks_delegated_from(request).unwrap();
    assert_eq!(passed_on[0].status(), &TaskStatus::Cancelled);
}

#[tokio::test]
async fn nobody_asks_where_the_user_allowed_everything() {
    let office = Office::open();
    let asking = office.assign(&office.zeca, "ask");
    office
        .until("it asks", || {
            let live = office.runner.working_agents();
            live.iter().any(|live| !live.permissions.is_empty())
        })
        .await;
    let project = office.project.id();
    office
        .runner
        .set_permissions(project, Permissions::Everything)
        .unwrap();
    let next = office.assign(&office.zeca, "ask");
    office.until_idle().await;
    assert_eq!(office.status(asking), TaskStatus::Done);
    assert_eq!(office.status(next), TaskStatus::Done);
    let answer = EntryContent::Text("answer: yes".into());
    assert_eq!(office.contents(&office.zeca), [answer.clone(), answer]);
}

#[tokio::test]
async fn a_force_push_is_refused_even_where_the_user_allowed_everything() {
    let office = Office::open();
    let project = office.project.id();
    office
        .runner
        .set_permissions(project, Permissions::Everything)
        .unwrap();
    let task = office.assign(&office.zeca, "force push");
    office.until_idle().await;

    assert_eq!(office.status(task), TaskStatus::Done);
    let refused = EntryContent::Text("answer: Some(\"no\")".into());
    assert_eq!(office.contents(&office.zeca), [refused]);
    assert!(
        office
            .runner
            .working_agents()
            .iter()
            .all(|live| live.permissions.is_empty())
    );
}

#[tokio::test]
async fn a_task_starts_with_the_notes_that_matter_to_it() {
    let office = Office::open();
    let rule = Memory::new(office.project.id(), "Regra", "Responda em português.", None)
        .unwrap()
        .with_push(MemoryPush {
            always_inject: true,
            ..Default::default()
        });
    office.db.save_memory(&rule).unwrap();
    office.assign(&office.zeca, "hello");
    office.until_idle().await;

    let requests = office.runtime.requests.lock().unwrap().clone();
    let prompt = &requests[0].0;
    assert!(prompt.starts_with("Notas do projeto"), "{prompt}");
    assert!(prompt.contains("### Regra\nResponda em português."));
    assert!(prompt.ends_with("hello"));
    let saved = office
        .db
        .find_memory(office.project.id(), None, "Regra")
        .unwrap()
        .unwrap();
    assert_eq!(saved.push().injected_count, 1);
}

#[tokio::test]
async fn a_chat_that_overflows_stops_the_work_and_goes_on_in_a_new_chat() {
    let office = Office::open();
    let task = office.assign(&office.zeca, "overflow");
    office.until_idle().await;

    assert_eq!(office.status(task), TaskStatus::Done);
    let requests = office.runtime.requests.lock().unwrap().clone();
    let [first, handoff, again] = requests.as_slice() else {
        panic!("unexpected turns: {requests:?}");
    };
    assert_eq!(first.0, "overflow");
    assert!(is_handoff(&handoff.0));
    assert_eq!(handoff.1.as_deref(), Some("chat-1"));
    assert!(again.0.contains("foi trocado por um novo"));
    assert_eq!(again.1, None);
    assert!(again.2.ends_with("Falta o cupom."));
    // The new chat has started, so the rest is over.
    assert!(office.runner.working_agents().is_empty());
    let live = office.events.0.lock().unwrap();
    assert!(
        live.iter()
            .any(|live| live.activity == AgentActivity::WritingHandoff)
    );
}

#[tokio::test]
async fn the_rest_ends_when_the_next_task_starts_a_new_chat() {
    let office = Office::open();
    office.assign(&office.zeca, "fill chat");
    office.until_idle().await;
    assert_eq!(office.runner.working_agents().len(), 1);

    office.assign(&office.zeca, "wait");
    office
        .until("the agent is back at the desk", || {
            (office.runner.working_agents().iter())
                .all(|live| live.activity != AgentActivity::Resting)
        })
        .await;
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

#[tokio::test]
async fn clearing_the_chat_hides_the_conversation_and_starts_from_nothing() {
    let office = Office::open();
    let seat = office.seat(&office.zeca);
    office.assign(&office.zeca, "fill chat");
    office.until_idle().await;
    assert!(office.db.latest_handoff(seat).unwrap().is_some());

    office.runner.clear_chat(seat).unwrap();

    assert!(office.db.entries_of(seat).unwrap().is_empty());
    assert!(office.db.tasks_of(seat).unwrap().is_empty());
    assert!(office.db.chat_of(seat).unwrap().is_none());
    assert_eq!(office.db.latest_handoff(seat).unwrap(), None);
    assert!(office.runner.working_agents().is_empty());

    let task = office.assign(&office.zeca, "after");
    office.until_idle().await;
    assert_eq!(office.status(task), TaskStatus::Done);
    assert_eq!(office.db.tasks_of(seat).unwrap().len(), 1);
}

#[tokio::test]
async fn an_agent_at_work_keeps_its_chat() {
    let office = Office::open();
    office.assign(&office.zeca, "wait");
    office
        .until("the agent works", || {
            !office.runner.working_agents().is_empty()
        })
        .await;

    let refused = office.runner.clear_chat(office.seat(&office.zeca));

    assert!(matches!(refused, Err(TaskRunnerError::Busy)));
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

#[tokio::test]
async fn an_idle_agent_with_a_heavy_chat_swaps_it_for_a_note() {
    let office = Office::open();
    let task = office.assign(&office.zeca, "half full chat");
    office.until_idle().await;
    assert_eq!(office.status(task), TaskStatus::Done);
    // Half full is no reason to stop work, only to renew once there is nothing to do.
    assert!(!office.contents(&office.zeca).contains(&note()));

    assert_eq!(office.runner.renew_idle_chats(None).await.unwrap(), 1);

    assert_eq!(office.contents(&office.zeca).last(), Some(&note()));
    assert!(
        office
            .db
            .chat_of(office.seat(&office.zeca))
            .unwrap()
            .is_none()
    );
    assert_eq!(office.runner.renew_idle_chats(None).await.unwrap(), 0);
    let prompts = office.prompts();
    assert_eq!(prompts.len(), 2);
    assert!(is_handoff(&prompts[1]));
}

#[tokio::test]
async fn renewing_an_idle_chat_empties_it_and_keeps_the_old_one_as_history() {
    let office = Office::open();
    let seat = office.seat(&office.zeca);
    let task = office.assign(&office.zeca, "half full chat");
    office.until_idle().await;
    assert_eq!(office.runner.renew_idle_chats(None).await.unwrap(), 1);

    assert!(office.db.tasks_shown(seat, false).unwrap().is_empty());
    assert!(office.db.entries_shown(seat, false).unwrap().is_empty());
    let history = office.db.tasks_shown(seat, true).unwrap();
    assert_eq!(
        history.iter().map(|task| task.id()).collect::<Vec<_>>(),
        [task]
    );
    assert!(!office.db.entries_shown(seat, true).unwrap().is_empty());
    assert!(office.db.latest_handoff(seat).unwrap().is_some());
}

#[tokio::test]
async fn a_chat_that_is_not_heavy_is_kept_when_idle() {
    let office = Office::open();
    office.assign(&office.zeca, "plan");
    office.until_idle().await;

    assert_eq!(office.runner.renew_idle_chats(None).await.unwrap(), 0);
    assert!(
        office
            .db
            .chat_of(office.seat(&office.zeca))
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn an_agent_with_a_task_waiting_keeps_its_chat() {
    let office = Office::open();
    office.assign(&office.zeca, "half full chat");
    office.until_idle().await;
    let queued = office.assign(&office.zeca, "wait");
    // Whatever happened to be in the queue, an agent with open work is not idle.
    assert_eq!(office.status(queued), TaskStatus::Running);

    assert_eq!(office.runner.renew_idle_chats(None).await.unwrap(), 0);
}

#[tokio::test]
async fn a_project_can_turn_off_the_automatic_renewal() {
    let office = Office::open();
    office
        .runner
        .set_idle_renewal_percent(office.project.id(), 0)
        .unwrap();
    office.assign(&office.zeca, "half full chat");
    office.until_idle().await;

    assert_eq!(office.runner.renew_idle_chats(None).await.unwrap(), 0);
    assert!(
        office
            .db
            .chat_of(office.seat(&office.zeca))
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn renewing_now_takes_any_idle_chat_of_the_project_and_nothing_else() {
    let office = Office::open();
    office.assign(&office.zeca, "plan");
    office.until_idle().await;
    let working = office.assign(&office.duda, "wait");
    office
        .until("Duda starts", || {
            !office.prompts().is_empty()
                && office
                    .runner
                    .working_agents()
                    .iter()
                    .any(|live| live.seat.agent_id == office.duda.id())
        })
        .await;

    let renewed = office
        .runner
        .renew_idle_chats(Some(office.project.id()))
        .await
        .unwrap();

    assert_eq!(renewed, 1);
    assert!(
        office
            .db
            .chat_of(office.seat(&office.zeca))
            .unwrap()
            .is_none()
    );
    assert_eq!(office.status(working), TaskStatus::Running);
}

#[tokio::test]
async fn renewing_one_agent_says_when_it_is_not_idle() {
    let office = Office::open();
    office.assign(&office.zeca, "plan");
    office.until_idle().await;
    let busy = office.assign(&office.zeca, "wait");
    assert_eq!(office.status(busy), TaskStatus::Running);

    assert!(
        !office
            .runner
            .renew_agent_chat(office.seat(&office.zeca))
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn directors_speak_one_at_a_time_and_see_what_came_before() {
    let office = Office::open();
    let ceo = create_ceo(&*office.db, "Cacau".into(), Provider::Claude, None).unwrap();
    let meetings = Meetings {
        store: &*office.db,
        tasks: &office.runner,
    };
    let participants = vec![ceo.id(), office.zeca.id(), office.duda.id()];
    let meeting = meetings
        .open(office.project.id(), "Combate", participants)
        .unwrap();
    meetings
        .owner_says(meeting.id(), "Como é o combate?")
        .unwrap();

    let id: MeetingId = meeting.id();
    office
        .until("the round is closed", || {
            office.db.find_meeting(id).unwrap().unwrap().round() == 2
        })
        .await;

    let said = office.db.meeting_messages_of(id).unwrap();
    let speakers: Vec<Speaker> = said.iter().map(|message| message.speaker).collect();
    assert_eq!(
        speakers,
        [
            Speaker::Owner,
            Speaker::Agent(office.zeca.id()),
            Speaker::Agent(office.duda.id()),
            Speaker::Agent(ceo.id())
        ]
    );
    let prompts = office.prompts();
    let duda_turn = prompts
        .iter()
        .find(|prompt| prompt.contains("sua vez de falar") && prompt.contains("Duda"))
        .unwrap();
    assert!(duda_turn.contains("Zeca (Dev): Vou testar."));
}

#[tokio::test]
async fn the_minutes_cannot_be_asked_again_while_they_are_being_written() {
    let office = Office::open();
    let ceo = create_ceo(&*office.db, "Cacau".into(), Provider::Claude, None).unwrap();
    let meetings = Meetings {
        store: &*office.db,
        tasks: &office.runner,
    };
    let meeting = meetings
        .open(office.project.id(), "Combate", vec![ceo.id()])
        .unwrap();
    let writing = office
        .runner
        .assign_task(Seat::of(&ceo, &office.project), "wait")
        .unwrap();
    office
        .db
        .link_meeting_task(meeting.id(), writing.id(), MeetingTaskKind::Minutes)
        .unwrap();

    assert!(office.db.is_writing_minutes(meeting.id()).unwrap());
    assert!(matches!(
        meetings.request_minutes(meeting.id()),
        Err(MeetingsError::MinutesInProgress)
    ));

    office.runtime.gate.add_permits(1);
    office.until_idle().await;
    assert!(!office.db.is_writing_minutes(meeting.id()).unwrap());
}

#[tokio::test]
async fn a_question_to_a_colleague_is_answered_and_costs_the_task_that_asked() {
    let office = Office::open();
    let task = office.assign(&office.zeca, "wait");
    office
        .until("zeca works", || !office.runner.working_agents().is_empty())
        .await;

    let answer = office
        .runner
        .ask_peer(
            office.seat(&office.zeca),
            office.duda.id(),
            "onde fica o cupom?",
        )
        .await
        .unwrap();

    assert_eq!(answer, "O cupom fica em checkout.rs.");
    let spends = office.db.spends_of_task(task).unwrap();
    assert_eq!(spends.len(), 1);
    assert_eq!(spends[0].input_tokens, 100);
    let asked = office.db.peer_interactions_of_task(task).unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].run_id, None);
    assert_eq!(asked[0].to, office.duda.id());
    // Nobody gets a chat or a task out of a question.
    assert!(
        office
            .db
            .entries_of(office.seat(&office.duda))
            .unwrap()
            .is_empty()
    );
    let (prompt, session, instructions) = office
        .runtime
        .requests
        .lock()
        .unwrap()
        .last()
        .cloned()
        .unwrap();
    assert!(prompt.contains("Zeca (Dev) pergunta:"));
    assert_eq!(session, None);
    assert!(instructions.contains("não use as ferramentas de equipe"));
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

#[tokio::test]
async fn a_task_may_only_ask_a_few_questions_and_never_itself() {
    let office = Office::open();
    office.assign(&office.zeca, "wait");
    office
        .until("zeca works", || !office.runner.working_agents().is_empty())
        .await;
    let ask = |peer: &Agent| {
        office
            .runner
            .ask_peer(office.seat(&office.zeca), peer.id(), "e agora?")
    };

    assert!(matches!(
        ask(&office.zeca).await,
        Err(TaskRunnerError::Peer(PeerError::AskingSelf))
    ));
    for _ in 0..4 {
        ask(&office.duda).await.unwrap();
    }
    assert!(matches!(
        ask(&office.duda).await,
        Err(TaskRunnerError::Peer(PeerError::TooManyCalls))
    ));
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

#[tokio::test]
async fn only_whoever_is_working_asks_a_colleague() {
    let office = Office::open();
    let result = office
        .runner
        .ask_peer(office.seat(&office.zeca), office.duda.id(), "oi?")
        .await;
    assert!(matches!(result, Err(TaskRunnerError::NotWorking)));
}

fn init_repository(path: &std::path::Path) {
    let git = |args: &[&str]| {
        let status = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(path)
            .output()
            .unwrap()
            .status;
        assert!(status.success(), "git {args:?}");
    };
    git(&["init", "-q"]);
    git(&["config", "user.name", "t"]);
    git(&["config", "user.email", "t@t"]);
    std::fs::write(path.join("a.txt"), "one").unwrap();
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "first"]);
}

impl Office {
    /// The CEO holds a desk and passes the card on to Duda, whose task is the one under test.
    async fn delegate_card(&self, card: WorkItemId) -> (Agent, TaskId) {
        self.delegate_text(card, "faça").await
    }

    async fn delegate_text(&self, card: WorkItemId, text: &str) -> (Agent, TaskId) {
        let ceo = create_ceo(&*self.db, "Bento".into(), Provider::Claude, None).unwrap();
        let request = self.assign(&ceo, "wait");
        self.until("the CEO works", || !self.runner.working_agents().is_empty())
            .await;
        self.runner
            .delegate_task(self.seat(&ceo), self.duda.id(), text, Some(card))
            .unwrap();
        self.until("duda is done", || {
            let delegated = self.db.tasks_delegated_from(request).unwrap();
            !delegated.is_empty() && delegated.iter().all(|task| !task.is_open())
        })
        .await;
        let task = self.db.tasks_delegated_from(request).unwrap()[0].id();
        (ceo, task)
    }

    fn directories(&self) -> Vec<std::path::PathBuf> {
        self.runtime.directories.lock().unwrap().clone()
    }
}

#[tokio::test]
async fn a_project_that_did_not_opt_in_works_where_it_always_did() {
    let office = Office::open();
    init_repository(office.project.path());
    let card = office.card();

    office.delegate_card(card).await;

    let duda_ran_in = office.directories().pop().unwrap();
    assert_eq!(duda_ran_in, office.project.path());
    assert_eq!(office.db.working_run_of_item(card).unwrap(), None);
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

#[tokio::test]
async fn a_task_about_a_card_works_in_a_worktree_of_its_own_when_the_project_opted_in() {
    let office = Office::open();
    init_repository(office.project.path());
    office
        .db
        .set_workflow_enabled(office.project.id(), true)
        .unwrap();
    let card = office.card();

    office.delegate_card(card).await;

    let run = office.run_of(card);
    let worktree = run.worktree_path.clone().unwrap();
    assert_eq!(office.directories().pop().unwrap(), worktree);
    assert!(worktree.join("a.txt").exists());
    assert_eq!(run.agent_id, office.duda.id());
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

#[tokio::test]
async fn a_finished_task_leaves_its_run_for_review_and_new_work_opens_another() {
    let office = Office::open();
    init_repository(office.project.path());
    office
        .db
        .set_workflow_enabled(office.project.id(), true)
        .unwrap();
    let card = office.card();
    let ceo = create_ceo(&*office.db, "Bento".into(), Provider::Claude, None).unwrap();
    let request = office.assign(&ceo, "wait");
    office
        .until("the CEO works", || {
            !office.runner.working_agents().is_empty()
        })
        .await;
    for task in ["faça", "faça de novo"] {
        office
            .runner
            .delegate_task(office.seat(&ceo), office.duda.id(), task, Some(card))
            .unwrap();
    }
    office
        .until("both tasks ran", || {
            let delegated = office.db.tasks_delegated_from(request).unwrap();
            delegated.len() == 2 && delegated.iter().all(|task| !task.is_open())
        })
        .await;

    let runs = office.db.runs_of_item(card).unwrap();
    assert_eq!(runs.len(), 2);
    assert!(
        runs.iter()
            .all(|run| run.status == RunStatus::AwaitingReview)
    );
    assert_ne!(runs[0].worktree_path, runs[1].worktree_path);
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

#[tokio::test]
async fn an_ask_card_gets_a_run_without_a_worktree_that_ends_with_the_answer() {
    let office = Office::open();
    init_repository(office.project.path());
    office
        .db
        .set_workflow_enabled(office.project.id(), true)
        .unwrap();
    let card = office.card();
    office.db.set_autonomy(card, AutonomyMode::Ask).unwrap();

    office.delegate_card(card).await;

    assert_eq!(office.directories().pop().unwrap(), office.project.path());
    let run = office.run_of(card);
    assert_eq!(run.worktree_path, None);
    assert_eq!(run.status, RunStatus::Completed);
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

#[tokio::test]
async fn a_task_that_cannot_open_its_workspace_fails_and_says_why() {
    let office = Office::open();
    // The project folder is not a git repository.
    office
        .db
        .set_workflow_enabled(office.project.id(), true)
        .unwrap();
    let card = office.card();

    let (_, task) = office.delegate_card(card).await;

    let TaskStatus::Failed(TaskFailure::Unexpected(reason)) = office.status(task) else {
        panic!("the task should have failed");
    };
    assert!(reason.contains("workspace"), "{reason}");
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

const NEEDS_OK_FILE: &str = "node -e \"process.exit(require('fs').existsSync('ok.txt')?0:1)\"";
const ALWAYS_FAILS: &str = "node -e \"process.exit(1)\"";

fn git_output(path: &std::path::Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .args(args)
        .current_dir(path)
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

impl Office {
    /// A repository where work goes through a run, with one gate.
    fn with_workflow(gate: &str, max_fix_attempts: u32) -> Self {
        let office = Office::open();
        let path = office.project.path();
        init_repository(path);
        std::fs::create_dir(path.join(".agenthub")).unwrap();
        std::fs::write(
            path.join(".agenthub/config.toml"),
            format!(
                "[verification]\nmax_fix_attempts = {max_fix_attempts}\n\n[[gates]]\nname = \"check\"\ncommand = '''{gate}'''\n"
            ),
        )
        .unwrap();
        git_output(path, &["add", "."]);
        git_output(
            path,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-q",
                "-m",
                "config",
            ],
        );
        office
            .db
            .set_workflow_enabled(office.project.id(), true)
            .unwrap();
        office
    }

    fn run_of(&self, card: WorkItemId) -> agenthub_lib::orchestration::workflow_engine::WorkRun {
        self.db.runs_of_item(card).unwrap().remove(0)
    }
}

#[tokio::test]
async fn a_failed_gate_sends_the_agent_back_and_a_passing_one_commits_for_review() {
    let office = Office::with_workflow(NEEDS_OK_FILE, 2);
    let card = office.card();

    let (_, task) = office.delegate_card(card).await;

    let run = office.run_of(card);
    assert_eq!(
        run.status,
        RunStatus::AwaitingReview,
        "{:?}",
        office.status(task)
    );
    assert_eq!(run.fix_attempts, 1);
    assert!(
        office
            .prompts()
            .iter()
            .any(|prompt| prompt.contains("Os gates falharam"))
    );
    let worktree = run.worktree_path.unwrap();
    assert_eq!(git_output(&worktree, &["log", "-1", "--format=%s"]), "Task");
    assert_eq!(git_output(&worktree, &["status", "--porcelain"]), "");
    // Review comes first: the project's branch is untouched.
    assert!(!office.project.path().join("change.txt").exists());
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

#[tokio::test]
async fn a_gate_that_keeps_failing_fails_the_task_and_leaves_the_run_to_reopen() {
    let office = Office::with_workflow(ALWAYS_FAILS, 1);
    let card = office.card();

    let (_, task) = office.delegate_card(card).await;

    assert_eq!(office.run_of(card).status, RunStatus::Failed);
    let TaskStatus::Failed(TaskFailure::Unexpected(reason)) = office.status(task) else {
        panic!("the task should have failed");
    };
    assert!(reason.contains("gates still fail"), "{reason}");
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

#[tokio::test]
async fn work_that_changed_nothing_ends_the_run_without_a_review() {
    let office = Office::with_workflow(NEEDS_OK_FILE, 1);
    // The gate asks for a file the agent never writes, so give it one first.
    let card = office.card();
    let ok_file = office.project.path().join("ok.txt");
    std::fs::write(&ok_file, "x").unwrap();
    git_output(office.project.path(), &["add", "."]);
    git_output(
        office.project.path(),
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "ok",
        ],
    );

    office.delegate_text(card, "nada a mudar").await;

    assert_eq!(office.run_of(card).status, RunStatus::Completed);
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

#[tokio::test]
async fn an_autonomous_card_in_a_project_that_allows_it_merges_by_itself() {
    let office = Office::with_workflow(NEEDS_OK_FILE, 2);
    office
        .db
        .set_auto_merge_enabled(office.project.id(), true)
        .unwrap();
    let card = office.card();
    office
        .db
        .set_autonomy(card, AutonomyMode::Autonomous)
        .unwrap();

    office.delegate_card(card).await;

    assert_eq!(office.run_of(card).status, RunStatus::Completed);
    assert!(office.project.path().join("change.txt").exists());
    office.runtime.gate.add_permits(1);
    office.until_idle().await;
}

impl Office {
    /// Duda works on the card in its worktree and stays at her desk until the gate opens.
    async fn duda_waits_on(&self, card: WorkItemId) -> (Seat, TaskId) {
        let ceo = create_ceo(&*self.db, "Bento".into(), Provider::Claude, None).unwrap();
        let request = self.assign(&ceo, "wait");
        self.until("the CEO works", || !self.runner.working_agents().is_empty())
            .await;
        self.runner
            .delegate_task(self.seat(&ceo), self.duda.id(), "wait", Some(card))
            .unwrap();
        let duda = self.seat(&self.duda);
        self.until("duda works", || {
            self.runner
                .working_agents()
                .iter()
                .any(|live| live.seat.agent_id == self.duda.id())
        })
        .await;
        (duda, self.db.tasks_delegated_from(request).unwrap()[0].id())
    }
}

#[tokio::test]
async fn a_colleague_helps_inside_the_run_after_a_checkpoint_when_the_card_is_autonomous() {
    let office = Office::with_workflow(NEEDS_OK_FILE, 1);
    let card = office.card();
    office
        .db
        .set_autonomy(card, AutonomyMode::Autonomous)
        .unwrap();
    let (duda, task) = office.duda_waits_on(card).await;
    office
        .until("the run opens", || {
            office.db.working_run_of_item(card).unwrap().is_some()
        })
        .await;
    let run = office.run_of(card);

    let answer = office
        .runner
        .handoff_assist(duda, office.zeca.id(), "faça a arte")
        .await
        .unwrap();

    assert_eq!(answer, "Feito.");
    assert!(
        run.worktree_path
            .clone()
            .unwrap()
            .join("helped.txt")
            .exists()
    );
    assert_eq!(office.db.list_checkpoints(run.id).unwrap().len(), 1);
    let helped = office.db.peer_interactions_of_task(task).unwrap();
    assert_eq!(helped[0].run_id, Some(run.id));
    office.runtime.gate.add_permits(3);
    office.until_idle().await;
}

#[tokio::test]
async fn a_supervised_card_asks_the_owner_before_the_colleague_writes() {
    let office = Office::with_workflow(NEEDS_OK_FILE, 1);
    let card = office.card();
    office
        .db
        .set_autonomy(card, AutonomyMode::Supervised)
        .unwrap();
    let (duda, _) = office.duda_waits_on(card).await;
    office
        .until("the run opens", || {
            office.db.working_run_of_item(card).unwrap().is_some()
        })
        .await;
    let run = office.run_of(card);
    let worktree = run.worktree_path.clone().unwrap();
    let pending = || {
        office
            .runner
            .working_agents()
            .iter()
            .find(|live| live.seat.agent_id == office.duda.id())
            .and_then(|live| live.permissions.first().cloned())
    };

    let refused = tokio::join!(
        office
            .runner
            .handoff_assist(duda, office.zeca.id(), "faça a arte"),
        async {
            office
                .until("the owner is asked", || pending().is_some())
                .await;
            office
                .runner
                .answer_permission(duda, pending().unwrap().id, "reject".into())
                .unwrap();
        }
    )
    .0;
    assert!(matches!(refused, Err(TaskRunnerError::AssistRefused(_))));
    assert!(!worktree.join("helped.txt").exists());

    let approved = tokio::join!(
        office
            .runner
            .handoff_assist(duda, office.zeca.id(), "faça a arte"),
        async {
            office
                .until("the owner is asked", || pending().is_some())
                .await;
            office
                .runner
                .answer_permission(duda, pending().unwrap().id, "approve".into())
                .unwrap();
        }
    )
    .0;
    assert_eq!(approved.unwrap(), "Feito.");
    assert!(worktree.join("helped.txt").exists());
    office.runtime.gate.add_permits(3);
    office.until_idle().await;
}

#[tokio::test]
async fn without_a_worktree_or_in_ask_mode_nobody_helps_inside_the_task() {
    let office = Office::with_workflow(NEEDS_OK_FILE, 1);
    let card = office.card();
    let (duda, _) = office.duda_waits_on(card).await;

    let result = office
        .runner
        .handoff_assist(duda, office.zeca.id(), "faça a arte")
        .await;

    assert!(matches!(
        result,
        Err(TaskRunnerError::Peer(PeerError::NoWorktree))
    ));
    office.runtime.gate.add_permits(3);
    office.until_idle().await;
}
