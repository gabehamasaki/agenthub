//! The whole way of a tool call: a fake CLI starts `agenthub mcp`, which reaches the running app.

use std::{fs, path::Path, sync::Arc};

use agent_client_protocol::AcpAgentConfig;
use agenthub_lib::{
    application::{
        approvals::ApprovalRequest,
        create_ceo::create_ceo,
        create_project::create_project,
        hub::{Delegation, Hub, PeerAnswer},
        ports::{
            AgentRuntime, LiveAgent, OfficeEvents, PermissionQuestion, TurnObserver, TurnOutcome,
            TurnRequest, TurnUpdate,
        },
        task_runner::TaskRunnerError,
        team_choice::TeamChoice,
    },
    domain::team::TeamId,
    domain::{
        agent::{AgentId, Provider},
        attachment::Attachment,
        chat::ContextUsage,
        comment::Comment,
        conversation::Entry,
        project::{Project, ProjectId},
        seat::Seat,
        task::Task,
        work_item::{WorkItem, WorkItemId},
    },
    infrastructure::{
        acp::AcpRuntime,
        hub_server::{self, HubDoor},
        models::{CachedModels, CliModels},
        plans::CliPlans,
        sqlite::SqliteDatabase,
    },
};
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

struct Silence;

impl OfficeEvents for Silence {
    fn task_changed(&self, _: &Task) {}
    fn entry_changed(&self, _: Seat, _: &Entry) {}
    fn agent_changed(&self, _: &LiveAgent) {}
    fn context_changed(&self, _: Seat, _: Option<ContextUsage>) {}
    fn session_cost_changed(&self, _: Seat, _: u64) {}
    fn project_changed(&self, _: &Project) {}
    fn proposal_changed(&self, _: ProjectId) {}
    fn comment_added(&self, _: &Comment) {}
    fn attachment_changed(&self, _: &Attachment) {}
    fn approval_requested(&self, _: &ApprovalRequest) {}
    fn work_item_changed(&self, _: &WorkItem) {}
    fn team_changed(&self, _: TeamId) {}
}

impl Delegation for Silence {
    fn delegate_task(
        &self,
        _: Seat,
        _: AgentId,
        _: &str,
        _: Option<WorkItemId>,
    ) -> Result<(), TaskRunnerError> {
        Ok(())
    }

    fn report_back(&self, _: Seat, _: &str) -> Result<(), TaskRunnerError> {
        Ok(())
    }

    fn ask_ceo(&self, _: Seat, _: &str) -> Result<(), TaskRunnerError> {
        Ok(())
    }

    fn ask_peer<'a>(&'a self, _: Seat, _: AgentId, _: &'a str) -> PeerAnswer<'a> {
        Box::pin(async { Ok(String::new()) })
    }

    fn handoff_assist<'a>(&'a self, _: Seat, _: AgentId, _: &'a str) -> PeerAnswer<'a> {
        Box::pin(async { Ok(String::new()) })
    }
}

impl TurnObserver for Silence {
    fn on_update(&self, _: TurnUpdate) {}
    async fn ask_permission(&self, _: PermissionQuestion) -> Option<String> {
        None
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_reaches_the_app_only_during_its_turn() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("shop");
    fs::create_dir(&project_path).unwrap();
    fs::write(project_path.join("index.ts"), "").unwrap();
    let db = Arc::new(SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap());
    let team = TeamChoice::New {
        name: "Produto".into(),
    };
    let project = create_project(&*db, &*db, "Loja", project_path.clone(), team).unwrap();
    let ceo = create_ceo(&*db, "Bento".into(), Provider::Claude, None).unwrap();

    let program = env!("CARGO_BIN_EXE_agenthub");
    let (door, listener) = HubDoor::listen(program.into()).unwrap();
    let models = CachedModels::new(CliModels::default(), Arc::clone(&db));
    let hub = Hub::new(
        db,
        CliPlans::default(),
        models,
        Silence,
        Box::new(Silence),
        Arc::default(),
    );
    tokio::spawn(hub_server::serve(listener, door.clone(), Arc::new(hub)));

    let log = directory.path().join("log");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-agent.mjs");
    let fake = AcpAgentConfig::new("node")
        .arg(script.display().to_string())
        .env("FAKE_AGENT_LOG", log.display().to_string());
    let runtime = AcpRuntime::new(fake.clone(), fake, program.into()).with_hub(door);
    for session_id in [None, Some("old".to_owned())] {
        let request = TurnRequest {
            seat: Seat {
                project_id: project.id(),
                agent_id: ceo.id(),
            },
            provider: Provider::Claude,
            model: None,
            directory: project_path.clone(),
            role_instructions: String::new(),
            session_id,
            prompt: "hub list_files".into(),
        };
        let outcome = runtime
            .run_turn(request, CancellationToken::new(), Arc::new(Silence))
            .await;
        assert_eq!(outcome.unwrap(), TurnOutcome::Completed);
    }

    let log = fs::read_to_string(log).unwrap();
    let answers = "hub 1 -32601\nhub 2 2025-11-25\nhub 3 18\nhub 4 \
                   {\"content\":[{\"type\":\"text\",\"text\":\"index.ts\"}],\"isError\":false}";
    assert_eq!(log.matches(answers).count(), 2, "{log}");

    let variables = log.lines().find_map(|line| line.strip_prefix("server "));
    let variables: serde_json::Map<_, _> = serde_json::from_str(variables.unwrap()).unwrap();
    let late = Command::new(program)
        .arg("mcp")
        .envs(
            variables
                .iter()
                .map(|(name, value)| (name, value.as_str().unwrap())),
        )
        .stdin(fs::File::open(write_question(directory.path())).unwrap())
        .output()
        .await
        .unwrap();
    assert!(late.stdout.is_empty(), "the pass outlived the turn");
}

fn write_question(directory: &Path) -> std::path::PathBuf {
    let path = directory.join("question");
    let question = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}\n";
    fs::write(&path, question).unwrap();
    path
}
