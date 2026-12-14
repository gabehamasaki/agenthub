use std::{sync::Arc, time::Duration};

use agenthub_lib::{
    application::{
        create_project::create_project,
        hire_team::{HireTeamError, NewMember, hire_team},
        ports::{
            AgentRuntime, LoginError, PermissionKind, PermissionOption, PermissionQuestion,
            PlanAccounts, PlanLimit, RuntimeError, TurnObserver, TurnOutcome, TurnRequest,
            TurnUpdate,
        },
        team_choice::TeamChoice,
        team_scout::{ProposeTeamError, TeamScout},
    },
    domain::{
        agent::{AgentError, Outfit, Provider},
        conversation::ToolKind,
        project::Project,
        repositories::AgentRepository,
    },
    infrastructure::sqlite::SqliteDatabase,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio_util::sync::CancellationToken;

/// Answers with a fixed text, or works until cancelled when there is none.
struct FakeRuntime {
    answer: Option<String>,
    /// Whether the prompt must offer Antigravity.
    expects_antigravity: bool,
}

impl AgentRuntime for FakeRuntime {
    async fn run_turn(
        &self,
        request: TurnRequest,
        cancel: CancellationToken,
        observer: Arc<impl TurnObserver>,
    ) -> Result<TurnOutcome, RuntimeError> {
        assert_eq!(
            request.prompt.contains("antigravity"),
            self.expects_antigravity
        );
        let Some(answer) = &self.answer else {
            cancel.cancelled().await;
            return Ok(TurnOutcome::Cancelled);
        };
        observer.on_update(TurnUpdate::Text("Vou ler {tudo}.".into()));
        observer.on_update(TurnUpdate::Tool {
            call_id: "call".into(),
            kind: None,
            title: None,
            status: None,
        });
        let option = |id: &str, kind| PermissionOption {
            id: id.into(),
            label: id.into(),
            kind,
        };
        let question = PermissionQuestion {
            tool_kind: ToolKind::Delete,
            title: "rm -rf src".into(),
            detail: None,
            options: vec![
                option("yes", PermissionKind::AllowOnce),
                option("no", PermissionKind::RejectOnce),
            ],
        };
        assert_eq!(
            observer.ask_permission(question).await.as_deref(),
            Some("no")
        );
        let (start, end) = answer.split_at(answer.len() / 2);
        observer.on_update(TurnUpdate::Text(start.into()));
        observer.on_update(TurnUpdate::Text(end.into()));
        Ok(TurnOutcome::Completed)
    }
}

struct FakeAccounts {
    logged_in: bool,
}

impl PlanAccounts for FakeAccounts {
    async fn limits(&self, _: Provider) -> Result<Vec<PlanLimit>, RuntimeError> {
        match self.logged_in {
            true => Ok(Vec::new()),
            false => Err(RuntimeError::LoginRequired),
        }
    }

    async fn start_login(&self, _: Provider) -> Result<String, RuntimeError> {
        unreachable!("scanning never logs in")
    }

    async fn finish_login(&self, _: Provider, _: &str) -> Result<(), LoginError> {
        unreachable!("scanning never logs in")
    }
}

fn setup() -> (TempDir, SqliteDatabase, Project) {
    let directory = tempfile::tempdir().unwrap();
    let db = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
    let team = TeamChoice::New {
        name: "Produto".into(),
    };
    let project = create_project(&db, &db, "Loja", directory.path().into(), team).unwrap();
    (directory, db, project)
}

fn scout(answer: Option<String>, antigravity: bool) -> TeamScout<FakeRuntime, FakeAccounts> {
    let runtime = FakeRuntime {
        answer,
        expects_antigravity: antigravity,
    };
    let accounts = FakeAccounts {
        logged_in: antigravity,
    };
    TeamScout::new(runtime, accounts)
}

fn agent(key: &str, reports_to: Option<&str>) -> Value {
    json!({
        "key": key, "role": format!("Cargo {key}"), "instructions": "Rode pnpm test.",
        "outfit": "dev", "cli": "claude", "reportsTo": reports_to, "reason": "Há testes.",
    })
}

fn team(agents: &[Value]) -> String {
    json!({ "agents": agents }).to_string()
}

#[tokio::test]
async fn proposes_and_hires_a_team_listed_in_any_order() {
    let (_directory, db, project) = setup();
    let mut qa = agent("qa", Some("lead"));
    qa["outfit"] = "qa".into();
    qa["cli"] = "antigravity".into();
    let answer = team(&[qa, agent("lead", None), agent("dev", Some("qa"))]);
    let scout = scout(Some(format!("Aqui está:\n```json\n{answer}\n```")), true);

    let candidates = scout
        .propose_team(&db, project.id(), Provider::Claude)
        .await
        .unwrap();
    assert_eq!(db.list_by_team(project.team_id()).unwrap(), []);
    assert_eq!(candidates[0].reason, "Há testes.");
    let members: Vec<NewMember> = candidates.into_iter().map(|c| c.member).collect();
    hire_team(&db, &db, project.team_id(), members.clone()).unwrap();

    let hired = db.list_by_team(project.team_id()).unwrap();
    let profiles: Vec<_> = hired.iter().map(|agent| agent.profile().clone()).collect();
    let proposed: Vec<_> = members.into_iter().map(|member| member.profile).collect();
    assert_eq!(profiles, proposed);
    assert_eq!(profiles[0].outfit, Outfit::Qa);
    assert_eq!(profiles[0].provider, Provider::Antigravity);
    assert_ne!(profiles[0].name, profiles[1].name);
    let managers: Vec<_> = hired.iter().map(|agent| agent.reports_to()).collect();
    assert_eq!(managers, [Some(hired[1].id()), None, Some(hired[0].id())]);
}

#[tokio::test]
async fn rejects_answers_that_are_not_a_valid_team() {
    let (_directory, db, project) = setup();
    let mut unavailable_cli = agent("lead", None);
    unavailable_cli["cli"] = "antigravity".into();
    let mut without_role = agent("lead", None);
    without_role["role"] = " ".into();
    for answer in [
        "Não consegui ler o projeto.".into(),
        "} quebrado {".into(),
        team(&[]),
        team(&[agent("dev", Some("ghost"))]),
        team(&[agent("a", Some("b")), agent("b", Some("a"))]),
        team(&[agent("a", None), agent("a", None)]),
        team(&[unavailable_cli]),
        team(&[without_role]),
    ] {
        let result = scout(Some(answer.clone()), false)
            .propose_team(&db, project.id(), Provider::Claude)
            .await;
        assert!(
            matches!(result, Err(ProposeTeamError::InvalidAnswer(_))),
            "{answer}: {result:?}"
        );
    }
}

#[tokio::test]
async fn cancels_a_scan_and_can_start_again() {
    let (_directory, db, project) = setup();
    let scout = scout(None, true);
    let propose = || scout.propose_team(&db, project.id(), Provider::Claude);
    let stop = async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(matches!(
            propose().await,
            Err(ProposeTeamError::AlreadyScanning)
        ));
        scout.cancel(project.id());
    };
    let (result, ()) = tokio::join!(propose(), stop);
    assert!(matches!(result, Err(ProposeTeamError::Cancelled)));

    let close_app = async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        scout.shut_down().await;
    };
    let (result, ()) = tokio::join!(propose(), close_app);
    assert!(matches!(result, Err(ProposeTeamError::Cancelled)));
}

#[tokio::test]
async fn hires_nobody_when_someone_is_invalid() {
    let (_directory, db, project) = setup();
    let answer = team(&[agent("lead", None), agent("dev", Some("lead"))]);
    let candidates = scout(Some(answer), true)
        .propose_team(&db, project.id(), Provider::Claude)
        .await
        .unwrap();
    let mut members: Vec<NewMember> = candidates.into_iter().map(|c| c.member).collect();
    members[1].profile.name = " ".into();

    let result = hire_team(&db, &db, project.team_id(), members);
    assert!(matches!(
        result,
        Err(HireTeamError::Invalid(AgentError::BlankName))
    ));
    assert_eq!(db.list_by_team(project.team_id()).unwrap(), []);
}
