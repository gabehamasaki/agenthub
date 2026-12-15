//! Talks to a fake agent (`tests/fixtures/fake-agent.mjs`) over real pipes. Needs Node.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use agent_client_protocol::AcpAgentConfig;
use agenthub_lib::{
    application::ports::{
        AgentRuntime, PermissionQuestion, RuntimeError, TurnObserver, TurnOutcome, TurnRequest,
        TurnUpdate,
    },
    domain::{
        agent::{AgentId, ModelChoice, Provider},
        chat::ContextUsage,
        conversation::{FileChange, PlanStep, StepStatus, ToolKind, ToolStatus},
        project::ProjectId,
        seat::Seat,
    },
    infrastructure::acp::AcpRuntime,
};
use tempfile::TempDir;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

#[derive(Default)]
struct Recorder {
    updates: Mutex<Vec<TurnUpdate>>,
    questions: Mutex<Vec<PermissionQuestion>>,
    cancel_on_text: Option<CancellationToken>,
}

impl TurnObserver for Recorder {
    fn on_update(&self, update: TurnUpdate) {
        if let (TurnUpdate::Text(_), Some(cancel)) = (&update, &self.cancel_on_text) {
            cancel.cancel();
        }
        self.updates.lock().unwrap().push(update);
    }

    async fn ask_permission(&self, question: PermissionQuestion) -> Option<String> {
        self.questions.lock().unwrap().push(question);
        Some("no".into())
    }
}

struct Setup {
    directory: TempDir,
    config: AcpAgentConfig,
}

impl Setup {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-agent.mjs");
        let log = directory.path().join("log").display().to_string();
        let config = AcpAgentConfig::new("node")
            .arg(script.display().to_string())
            .env("FAKE_AGENT_LOG", log);
        Self { directory, config }
    }

    fn request(&self, prompt: &str) -> TurnRequest {
        TurnRequest {
            seat: Seat {
                project_id: ProjectId(Uuid::new_v4()),
                agent_id: AgentId(Uuid::new_v4()),
            },
            provider: Provider::Claude,
            model: None,
            directory: self.directory.path().into(),
            role_instructions: "You are Zeca".into(),
            session_id: None,
            prompt: prompt.into(),
        }
    }

    async fn run(
        &self,
        request: TurnRequest,
        recorder: Recorder,
    ) -> (Result<TurnOutcome, RuntimeError>, Arc<Recorder>) {
        let recorder = Arc::new(recorder);
        let cancel = recorder.cancel_on_text.clone().unwrap_or_default();
        let launcher = env!("CARGO_BIN_EXE_agenthub").into();
        let outcome = AcpRuntime::new(self.config.clone(), self.config.clone(), launcher)
            .run_turn(request, cancel, Arc::clone(&recorder))
            .await;
        (outcome, recorder)
    }

    fn log(&self) -> String {
        fs::read_to_string(self.directory.path().join("log")).unwrap()
    }

    fn assert_process_ended(&self) {
        let log = self.log();
        let pid = log.lines().next().unwrap().strip_prefix("pid ").unwrap();
        // A killed process may remain as a zombie until it is reaped; that one has no command line.
        let command = fs::read(PathBuf::from("/proc").join(pid).join("cmdline"));
        assert!(
            command.unwrap_or_default().is_empty(),
            "agent still running"
        );
    }
}

#[tokio::test]
async fn reports_the_turn_in_manual_mode_and_ends_the_process() {
    let setup = Setup::new();
    let (outcome, recorder) = setup.run(setup.request("hello"), Recorder::default()).await;

    assert_eq!(outcome.unwrap(), TurnOutcome::Completed);
    let tool = |title: Option<&str>, status| TurnUpdate::Tool {
        call_id: "call".into(),
        kind: title.map(|_| ToolKind::Search),
        title: title.map(Into::into),
        status: Some(status),
        changes: None,
    };
    assert_eq!(
        *recorder.updates.lock().unwrap(),
        [
            TurnUpdate::ChatOpened {
                session_id: "fresh".into()
            },
            tool(Some("ls"), ToolStatus::Running),
            tool(None, ToolStatus::Completed),
            TurnUpdate::Text("done in fresh".into()),
            TurnUpdate::ContextMeasured(ContextUsage {
                used_tokens: 250,
                window_tokens: 1000
            }),
        ]
    );
    assert!(setup.log().contains("mode default"));
    setup.assert_process_ended();
}

#[tokio::test]
async fn sends_the_role_in_the_format_of_each_cli() {
    let setup = Setup::new();
    setup
        .run(setup.request("hello"), Recorder::default())
        .await
        .0
        .unwrap();
    let antigravity = TurnRequest {
        provider: Provider::Antigravity,
        ..setup.request("hello")
    };
    setup.run(antigravity, Recorder::default()).await.0.unwrap();

    let log = setup.log();
    let roles: Vec<_> = log
        .lines()
        .filter(|line| line.starts_with("new "))
        .collect();
    assert_eq!(
        roles,
        [
            r#"new {"mode":"append","content":[{"type":"text","text":"You are Zeca"}]}"#,
            r#"new {"antigravity":{"systemPrompt":{"append":"You are Zeca"}}}"#,
        ]
    );
    let directory = setup.directory.path().canonicalize().unwrap();
    let mut started_in = log
        .lines()
        .filter_map(|line| line.strip_prefix("started in "))
        .map(|folder| Path::new(folder).canonicalize().unwrap());
    assert!(started_in.any(|folder| folder == directory), "{log}");
}

#[tokio::test]
async fn resumes_a_chat_or_opens_a_new_one_when_it_is_gone() {
    let setup = Setup::new();
    for (requested, opened) in [("known", "known"), ("missing", "fresh")] {
        let request = TurnRequest {
            session_id: Some(requested.into()),
            ..setup.request("hello")
        };
        let (outcome, recorder) = setup.run(request, Recorder::default()).await;
        assert_eq!(outcome.unwrap(), TurnOutcome::Completed);
        assert_eq!(
            recorder.updates.lock().unwrap()[0],
            TurnUpdate::ChatOpened {
                session_id: opened.into()
            }
        );
    }
}

fn choice(model: &str, effort: Option<&str>) -> Option<ModelChoice> {
    Some(ModelChoice {
        model: model.into(),
        effort: effort.map(Into::into),
    })
}

#[tokio::test]
async fn uses_the_chosen_model_and_effort_in_every_turn() {
    for (session_id, model, expected) in [
        (None, None, vec![]),
        (None, choice("big", None), vec!["set model big"]),
        (
            Some("known"),
            choice("big", Some("high")),
            vec!["set model big", "set effort high"],
        ),
        // The resumed chat used the big model, and the user went back to the default one.
        (Some("known"), None, vec!["set model small"]),
    ] {
        let setup = Setup::new();
        let request = TurnRequest {
            session_id: session_id.map(Into::into),
            model,
            ..setup.request("hello")
        };
        let (outcome, _) = setup.run(request, Recorder::default()).await;
        assert_eq!(outcome.unwrap(), TurnOutcome::Completed);
        let log = setup.log();
        let set: Vec<_> = log
            .lines()
            .filter(|line| line.starts_with("set "))
            .collect();
        assert_eq!(set, expected);
    }
}

#[tokio::test]
async fn refuses_to_work_with_a_model_or_effort_that_is_gone() {
    for (model, missing) in [
        (choice("retired", None), "retired"),
        (choice("big", Some("extreme")), "extreme"),
        (choice("small", Some("low")), "low"),
    ] {
        let setup = Setup::new();
        let request = TurnRequest {
            model,
            ..setup.request("hello")
        };
        let (outcome, recorder) = setup.run(request, Recorder::default()).await;
        assert!(
            matches!(&outcome, Err(RuntimeError::ModelUnavailable(name)) if name == missing),
            "{outcome:?}"
        );
        assert!(recorder.updates.lock().unwrap().is_empty());
    }
}

#[tokio::test]
async fn forwards_permission_questions_and_answers() {
    let setup = Setup::new();
    let request = setup.request("permission");
    let (outcome, recorder) = setup.run(request, Recorder::default()).await;

    assert_eq!(outcome.unwrap(), TurnOutcome::Completed);
    let questions = recorder.questions.lock().unwrap();
    assert_eq!(questions[0].title, "Terminal");
    assert_eq!(questions[0].detail.as_deref(), Some("mkdir docs"));
    let ids: Vec<_> = questions[0].options.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, ["yes", "no"]);
    let answer = TurnUpdate::Text(r#"{"outcome":"selected","optionId":"no"}"#.into());
    assert!(recorder.updates.lock().unwrap().contains(&answer));
}

#[tokio::test]
async fn passes_on_the_files_an_agent_changes_or_asks_to_change() {
    let setup = Setup::new();
    let (outcome, recorder) = setup.run(setup.request("edit"), Recorder::default()).await;
    assert_eq!(outcome.unwrap(), TurnOutcome::Completed);
    let changes: Vec<_> = recorder
        .updates
        .lock()
        .unwrap()
        .iter()
        .filter_map(|update| match update {
            TurnUpdate::Tool { changes, .. } => Some(changes.clone()),
            _ => None,
        })
        .collect();
    let edited = FileChange {
        path: "/project/a.txt".into(),
        old_text: Some("old\n".into()),
        new_text: "new\n".into(),
    };
    // An update without a diff must not erase the one that came before.
    assert_eq!(changes, [Some(vec![edited]), None]);

    let (_, recorder) = setup
        .run(setup.request("permission edit"), Recorder::default())
        .await;
    let questions = recorder.questions.lock().unwrap();
    let created = FileChange {
        path: "/project/b.txt".into(),
        old_text: None,
        new_text: "hi\n".into(),
    };
    assert_eq!(questions[0].changes, [created]);
}

#[tokio::test]
async fn passes_on_the_steps_of_the_agent() {
    let setup = Setup::new();
    let (outcome, recorder) = setup.run(setup.request("plan"), Recorder::default()).await;
    assert_eq!(outcome.unwrap(), TurnOutcome::Completed);
    let step = |text: &str, status| PlanStep {
        text: text.into(),
        status,
    };
    let plans: Vec<_> = recorder
        .updates
        .lock()
        .unwrap()
        .iter()
        .filter_map(|update| match update {
            TurnUpdate::Plan(steps) => Some(steps.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        plans,
        [
            vec![
                step("Ler o código", StepStatus::InProgress),
                step("Escrever o teste", StepStatus::Pending)
            ],
            vec![
                step("Ler o código", StepStatus::Completed),
                step("Escrever o teste", StepStatus::InProgress)
            ],
        ]
    );
}

#[tokio::test]
async fn cancels_cooperative_and_stubborn_agents() {
    for prompt in ["slow", "stubborn"] {
        let setup = Setup::new();
        let recorder = Recorder {
            cancel_on_text: Some(CancellationToken::new()),
            ..Recorder::default()
        };
        let (outcome, _) = setup.run(setup.request(prompt), recorder).await;
        assert_eq!(outcome.unwrap(), TurnOutcome::Cancelled);
        setup.assert_process_ended();
    }
}

#[tokio::test]
async fn explains_why_a_turn_failed() {
    let mut setup = Setup::new();
    let (refused, _) = setup
        .run(setup.request("refuse"), Recorder::default())
        .await;
    assert_eq!(refused.unwrap(), TurnOutcome::Refused);

    let (crashed, _) = setup.run(setup.request("crash"), Recorder::default()).await;
    let crashed = crashed.unwrap_err().to_string();
    assert!(crashed.contains("out of coffee"), "{crashed}");

    setup.config = setup.config.env("FAKE_AGENT_LOGGED_OUT", "1");
    let (logged_out, _) = setup.run(setup.request("hello"), Recorder::default()).await;
    assert!(matches!(logged_out, Err(RuntimeError::LoginRequired)));

    setup.config = AcpAgentConfig::new("not-an-agent");
    let (missing, _) = setup.run(setup.request("hello"), Recorder::default()).await;
    assert!(matches!(missing, Err(RuntimeError::ProgramNotFound(_))));
}

#[tokio::test]
async fn only_the_tools_of_the_hub_skip_the_permission() {
    for (tool, is_allowed) in [
        ("mcp_agenthub_use_skill", true),
        ("input agenthub use_skill", true),
        ("input agenthub rm", false),
        ("input other use_skill", false),
        ("mcp__agenthub__use_skill", true),
        ("mcp_agenthub_rm", false),
        ("mcp_agenthub2_use_skill", false),
        ("use_skill", false),
    ] {
        let setup = Setup::new();
        let request = setup.request(&format!("permission {tool}"));
        let (_, recorder) = setup.run(request, Recorder::default()).await;
        let asked = !recorder.questions.lock().unwrap().is_empty();
        assert_eq!(asked, !is_allowed, "{tool}");
    }
}
