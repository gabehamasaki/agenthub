use std::sync::{Arc, Mutex};

use agenthub_lib::{
    application::dag_proposal::DagProposalRepository,
    application::{
        approvals::{ApprovalAnswer, ApprovalRequest, Approvals},
        create_agent::create_agent,
        create_ceo::create_ceo,
        create_project::create_project,
        hire_team::{HireTeamError, hire_team},
        hub::{Delegation, Hub, HubError, PeerAnswer, TOOL_NAMES},
        ports::{
            Effort, LiveAgent, LoginError, Model, ModelCatalog, OfficeEvents, PlanAccounts,
            PlanLimit, RuntimeError,
        },
        prompts::{PromptError, list_prompts, reset_prompt, save_prompt},
        task_runner::TaskRunnerError,
        team_choice::TeamChoice,
    },
    domain::repositories::WorkItemRepository as _,
    domain::team::TeamId,
    domain::{
        agent::{Agent, AgentError, AgentId, AgentProfile, ModelChoice, Provider},
        attachment::Attachment,
        chat::ContextUsage,
        comment::Comment,
        conversation::Entry,
        hiring::{Candidate, NewMember},
        plugin::Plugin,
        project::{Project, ProjectId},
        repositories::{
            AgentRepository, MemoryRepository, PluginRepository, ProjectRepository,
            ProposalRepository, TaskRepository,
        },
        seat::Seat,
        task::Task,
        work_item::{WorkItem, WorkItemId},
    },
    infrastructure::sqlite::SqliteDatabase,
};
use serde_json::{Value, json};
use tempfile::TempDir;

struct FakeAccounts {
    has_antigravity: bool,
}

impl PlanAccounts for FakeAccounts {
    async fn limits(&self, _: Provider) -> Result<Vec<PlanLimit>, RuntimeError> {
        match self.has_antigravity {
            true => Ok(Vec::new()),
            false => Err(RuntimeError::LoginRequired),
        }
    }

    async fn start_login(&self, _: Provider) -> Result<String, RuntimeError> {
        unreachable!("agents never log in")
    }

    async fn finish_login(&self, _: Provider, _: &str) -> Result<(), LoginError> {
        unreachable!("agents never log in")
    }
}

struct FakeModels;

impl ModelCatalog for FakeModels {
    async fn list(&self, provider: Provider) -> Result<Vec<Model>, RuntimeError> {
        let effort = |id: &str| Effort {
            id: id.into(),
            name: id.into(),
        };
        match provider {
            Provider::Claude => Ok(vec![Model {
                id: "opus".into(),
                name: "Opus".into(),
                efforts: vec![effort("low"), effort("high")],
            }]),
            Provider::Antigravity => Err(RuntimeError::Unexpected("no answer".into())),
        }
    }
}

#[derive(Clone, Default)]
struct RecordedEvents(Arc<Mutex<Vec<&'static str>>>);

impl OfficeEvents for RecordedEvents {
    fn task_changed(&self, _: &Task) {}
    fn entry_changed(&self, _: Seat, _: &Entry) {}
    fn agent_changed(&self, _: &LiveAgent) {}
    fn context_changed(&self, _: Seat, _: Option<ContextUsage>) {}
    fn session_cost_changed(&self, _: Seat, _: u64) {}
    fn project_changed(&self, _: &Project) {
        self.0.lock().unwrap().push("project");
    }
    fn proposal_changed(&self, _: ProjectId) {
        self.0.lock().unwrap().push("proposal");
    }
    fn comment_added(&self, _: &Comment) {}
    fn attachment_changed(&self, _: &Attachment) {}
    fn approval_requested(&self, _: &ApprovalRequest) {}
    fn work_item_changed(&self, _: &WorkItem) {
        self.0.lock().unwrap().push("work item");
    }
    fn team_changed(&self, _: TeamId) {
        self.0.lock().unwrap().push("team");
    }
}

impl Delegation for RecordedEvents {
    fn delegate_task(
        &self,
        _: Seat,
        _: AgentId,
        _: &str,
        card: Option<WorkItemId>,
    ) -> Result<(), TaskRunnerError> {
        // The real runner refuses a card-less task outside a meeting round.
        if card.is_none() {
            return Err(TaskRunnerError::CardRequired);
        }
        self.0.lock().unwrap().push("delegation");
        Ok(())
    }

    fn report_back(&self, _: Seat, _: &str) -> Result<(), TaskRunnerError> {
        Ok(())
    }

    fn ask_ceo(&self, _: Seat, _: &str) -> Result<(), TaskRunnerError> {
        self.0.lock().unwrap().push("ask ceo");
        Ok(())
    }

    fn ask_peer<'a>(&'a self, _: Seat, _: AgentId, _: &'a str) -> PeerAnswer<'a> {
        self.0.lock().unwrap().push("ask peer");
        Box::pin(async { Ok("ok".to_owned()) })
    }

    fn handoff_assist<'a>(&'a self, _: Seat, _: AgentId, _: &'a str) -> PeerAnswer<'a> {
        self.0.lock().unwrap().push("handoff assist");
        Box::pin(async { Ok("ok".to_owned()) })
    }
}

struct Office {
    directory: TempDir,
    db: Arc<SqliteDatabase>,
    hub: Hub<SqliteDatabase, FakeAccounts, FakeModels, RecordedEvents>,
    approvals: Arc<Approvals>,
    events: RecordedEvents,
    project: Project,
    ceo: Agent,
    zeca: Agent,
}

impl Office {
    fn open(has_antigravity: bool) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let db = Arc::new(SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap());
        let team = TeamChoice::New {
            name: "Produto".into(),
        };
        let path = directory.path().join("shop");
        std::fs::create_dir(&path).unwrap();
        let project = create_project(&*db, &*db, "Loja", path, team).unwrap();
        let ceo = create_ceo(&*db, "Bento".into(), Provider::Claude, None).unwrap();
        let profile = AgentProfile {
            name: "Zeca".into(),
            role_title: "Dev".into(),
            area: None,
            gender: None,
            instructions: "Escreva testes.".into(),
            outfit: None,
            provider: Provider::Claude,
            model: None,
            voice: None,
        };
        let zeca = create_agent(&*db, &*db, project.team_id(), profile, None).unwrap();
        let events = RecordedEvents::default();
        let approvals = Arc::new(Approvals::default());
        let accounts = FakeAccounts { has_antigravity };
        let hub = Hub::new(
            Arc::clone(&db),
            accounts,
            FakeModels,
            events.clone(),
            Box::new(events.clone()),
            Arc::clone(&approvals),
        );
        Self {
            directory,
            db,
            hub,
            approvals,
            events,
            project,
            ceo,
            zeca,
        }
    }

    async fn call(&self, agent: &Agent, tool: &str, input: Value) -> Result<String, HubError> {
        let seat = Seat {
            project_id: self.project.id(),
            agent_id: agent.id(),
        };
        self.hub.call(seat, tool, input).await
    }

    fn proposal(&self) -> Vec<Candidate> {
        self.db.proposal_of(self.project.id()).unwrap().candidates
    }

    fn seat_of(&self, agent: &Agent) -> Seat {
        Seat::of(agent, &self.project)
    }

    fn members(&self) -> Vec<NewMember> {
        self.proposal().into_iter().map(|c| c.member).collect()
    }

    fn team(&self) -> Vec<Agent> {
        self.db.list_by_team(self.project.team_id()).unwrap()
    }
}

fn person(key: &str, reports_to: Option<&str>) -> Value {
    json!({
        "key": key, "role": format!("Cargo {key}"), "instructions": "Rode pnpm test.",
        "cli": "claude", "reportsTo": reports_to, "reason": "Há testes.",
    })
}

fn refusal(result: Result<String, HubError>) -> String {
    match result {
        Err(HubError::Refused(reason)) => reason,
        other => panic!("expected a refusal: {other:?}"),
    }
}

#[tokio::test]
async fn only_the_ceo_gets_the_tools_and_skills_that_change_the_company() {
    let office = Office::open(true);
    let names = |agent: &Agent| -> Vec<_> {
        let seat = Seat {
            project_id: office.project.id(),
            agent_id: agent.id(),
        };
        let tools = office.hub.tools(seat).unwrap();
        tools.into_iter().map(|tool| tool.name).collect()
    };
    let for_the_ceo: Vec<_> = TOOL_NAMES
        .iter()
        .filter(|name| !["report_back", "request_staff"].contains(name))
        .filter(|name| !name.starts_with("godot_"))
        .collect();
    assert_eq!(names(&office.ceo).iter().collect::<Vec<_>>(), for_the_ceo);
    assert!(names(&office.ceo).contains(&"update_team_member"));
    assert_eq!(
        names(&office.zeca),
        [
            "view_project",
            "list_files",
            "find_files",
            "use_skill",
            "remember",
            "recall",
            "forget",
            "ask_approval",
            "list_work_items",
            "create_work_item",
            "comment_work_item",
            "attach_document",
            "update_work_item",
            "report_back"
        ]
    );

    let hire = json!({ "agents": [person("qa", None)] });
    refusal(office.call(&office.zeca, "request_hire", hire).await);
    let onboarding = json!({ "name": "onboarding" });
    refusal(
        office
            .call(&office.zeca, "use_skill", onboarding.clone())
            .await,
    );
    let readme = json!({ "name": "readme" });
    assert!(office.call(&office.zeca, "use_skill", readme).await.is_ok());
    assert!(
        office
            .call(&office.ceo, "use_skill", onboarding)
            .await
            .unwrap()
            .contains("request_hire")
    );
}

#[tokio::test]
async fn work_is_passed_only_to_who_reports_to_the_agent() {
    let office = Office::open(true);
    let card = json!({ "kind": "task", "title": "Testes" });
    office
        .call(&office.ceo, "create_work_item", card)
        .await
        .unwrap();
    let task = json!({ "to": "Zeca", "task": "Rode os testes.", "item": 1 });
    let answer = office
        .call(&office.ceo, "delegate_task", task.clone())
        .await;
    assert!(answer.unwrap().starts_with("Zeca has the task."));
    refusal(office.call(&office.zeca, "delegate_task", task).await);
    let stranger = json!({ "to": "Bento", "task": "Rode os testes.", "item": 1 });
    refusal(office.call(&office.ceo, "delegate_task", stranger).await);
    assert_eq!(
        *office.events.0.lock().unwrap(),
        ["work item", "work item", "delegation"]
    );
}

#[tokio::test]
async fn only_a_leader_asks_the_ceo_for_more_people() {
    let office = Office::open(true);
    let request = json!({ "role": "QA", "reason": "Ninguém testa o que o time entrega." });
    refusal(
        office
            .call(&office.zeca, "request_staff", request.clone())
            .await,
    );
    refusal(
        office
            .call(&office.ceo, "request_staff", request.clone())
            .await,
    );

    let profile = AgentProfile {
        name: "Lia".into(),
        role_title: "Dev".into(),
        area: None,
        gender: None,
        instructions: String::new(),
        outfit: None,
        provider: Provider::Claude,
        model: None,
        voice: None,
    };
    create_agent(
        &*office.db,
        &*office.db,
        office.project.team_id(),
        profile,
        Some(office.zeca.id()),
    )
    .unwrap();
    let seat = office.seat_of(&office.zeca);
    let tools = office.hub.tools(seat).unwrap();
    assert!(tools.iter().any(|tool| tool.name == "request_staff"));
    let answer = office.call(&office.zeca, "request_staff", request).await;
    assert!(answer.unwrap().starts_with("The CEO has your request."));
    let blank = json!({ "role": " ", "reason": "x" });
    refusal(office.call(&office.zeca, "request_staff", blank).await);
    assert_eq!(*office.events.0.lock().unwrap(), ["ask ceo"]);
}

#[tokio::test]
async fn whoever_is_not_the_ceo_reports_back_in_a_fixed_format() {
    let office = Office::open(true);
    let names = |agent| {
        let seat = office.seat_of(agent);
        let tools = office.hub.tools(seat).unwrap();
        tools.iter().map(|tool| tool.name).collect::<Vec<_>>()
    };
    assert!(names(&office.zeca).contains(&"report_back"));
    assert!(!names(&office.ceo).contains(&"report_back"));

    let report = json!({ "done": "Testes passam.", "risks": "Nenhum" });
    let saved = office.call(&office.zeca, "report_back", report).await;
    assert!(saved.unwrap().starts_with("Report saved."));
    refusal(
        office
            .call(&office.zeca, "report_back", json!({ "done": " " }))
            .await,
    );
}

#[tokio::test]
async fn closing_an_epic_asks_for_a_retrospective() {
    let office = Office::open(true);
    let epic = json!({ "kind": "epic", "title": "Loja" });
    office
        .call(&office.ceo, "create_work_item", epic)
        .await
        .unwrap();
    let mut last = String::new();
    for stage in ["in_progress", "testing", "ready_to_deploy", "done"] {
        let step = json!({ "number": 1, "status": stage });
        last = office
            .call(&office.ceo, "update_work_item", step)
            .await
            .unwrap();
        assert_eq!(last.contains("Retro: Loja"), stage == "done", "{last}");
    }
    assert!(last.contains("remember"));
}

#[tokio::test]
async fn a_rejected_card_goes_back_to_who_had_it() {
    let office = Office::open(true);
    let card = json!({ "kind": "task", "title": "Testes" });
    office
        .call(&office.ceo, "create_work_item", card)
        .await
        .unwrap();
    let task = json!({ "to": "Zeca", "task": "Rode os testes.", "item": 1 });
    office
        .call(&office.ceo, "delegate_task", task)
        .await
        .unwrap();
    let testing = json!({ "number": 1, "status": "testing" });
    office
        .call(&office.zeca, "update_work_item", testing)
        .await
        .unwrap();
    let before = office.events.0.lock().unwrap().len();

    let rejected = json!({ "number": 1, "status": "in_progress", "reason": "falta um teste" });
    let answer = office
        .call(&office.ceo, "update_work_item", rejected)
        .await
        .unwrap();
    assert!(answer.contains("sent back"), "{answer}");
    let events = office.events.0.lock().unwrap();
    assert_eq!(events[before..], ["work item", "delegation"]);
}

#[tokio::test]
async fn work_is_planned_on_the_board_before_it_is_passed_on() {
    let office = Office::open(true);
    let unplanned = json!({ "to": "Zeca", "task": "Rode os testes." });
    let reason = refusal(office.call(&office.ceo, "delegate_task", unplanned).await);
    assert!(reason.contains("create_work_item"));
    assert!(office.events.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_ceo_describes_the_project() {
    let office = Office::open(true);
    let description = json!({ "kind": "Loja online", "scope": "Vende café.", "tags": ["React"] });
    office
        .call(&office.ceo, "describe_project", description)
        .await
        .unwrap();

    let project = ProjectRepository::find(&*office.db, office.project.id())
        .unwrap()
        .unwrap();
    let brief = project.brief().unwrap();
    assert_eq!(
        (brief.kind(), brief.scope()),
        ("Loja online", "Vende café.")
    );
    assert_eq!(brief.tags(), ["react"]);
    let view = office.call(&office.zeca, "view_project", json!({})).await;
    assert!(view.unwrap().contains("Vende café."));

    let blank = json!({ "kind": " ", "scope": "", "tags": [] });
    refusal(office.call(&office.ceo, "describe_project", blank).await);
    assert_eq!(*office.events.0.lock().unwrap(), ["project"]);
}

#[tokio::test]
async fn lists_the_files_without_the_terminal() {
    let office = Office::open(true);
    let list = || office.call(&office.zeca, "list_files", json!({}));
    assert_eq!(list().await.unwrap(), "The folder is empty.");
    std::fs::write(office.directory.path().join("shop/index.ts"), "").unwrap();
    assert_eq!(list().await.unwrap(), "index.ts");
}

#[tokio::test]
async fn lists_one_folder_and_finds_files_by_name_or_text() {
    let office = Office::open(true);
    let shop = office.directory.path().join("shop");
    std::fs::create_dir_all(shop.join("src")).unwrap();
    std::fs::write(shop.join("README.md"), "Coffee shop\n").unwrap();
    std::fs::write(
        shop.join("src/cart.ts"),
        "const total = 0;\nexport const Total = 1;\n",
    )
    .unwrap();
    let call = |tool: &'static str, arguments| office.call(&office.zeca, tool, arguments);

    let listed = call("list_files", json!({ "folder": "src" }))
        .await
        .unwrap();
    assert_eq!(listed, "src/cart.ts");
    for outside in ["..", "/etc", "src/../.."] {
        refusal(call("list_files", json!({ "folder": outside })).await);
    }
    refusal(call("list_files", json!({ "folder": "missing" })).await);

    let by_name = call("find_files", json!({ "name": "CART" })).await.unwrap();
    assert_eq!(by_name, "src/cart.ts");
    let by_text = call("find_files", json!({ "text": "total" }))
        .await
        .unwrap();
    assert_eq!(
        by_text,
        "src/cart.ts:1: const total = 0;\nsrc/cart.ts:2: export const Total = 1;"
    );
    let nothing = call("find_files", json!({ "text": "tea" })).await.unwrap();
    assert_eq!(nothing, "Nothing found.");
    refusal(call("find_files", json!({ "name": " " })).await);
}

#[tokio::test]
async fn what_an_agent_remembers_reaches_the_others_and_is_replaced_by_title() {
    let office = Office::open(true);
    let empty = office
        .call(&office.zeca, "recall", json!({}))
        .await
        .unwrap();
    assert_eq!(empty, "Nothing was remembered about this project yet.");

    let note = |text: &str| json!({ "title": "Deploy", "text": text });
    office
        .call(&office.zeca, "remember", note("Rode make ship."))
        .await
        .unwrap();
    office
        .call(&office.zeca, "remember", note("Rode pnpm ship."))
        .await
        .unwrap();

    let list = office.call(&office.ceo, "recall", json!({})).await.unwrap();
    assert_eq!(list, "Project:\n- Deploy");
    let text = json!({ "title": "deploy" });
    assert_eq!(
        office
            .call(&office.ceo, "recall", text.clone())
            .await
            .unwrap(),
        "Rode pnpm ship."
    );

    office
        .call(&office.zeca, "recall", text.clone())
        .await
        .unwrap();
    let memories = office.db.memories_of(office.project.id()).unwrap();
    assert_eq!(memories[0].usage().recall_count, 2);
    assert!(memories[0].usage().last_recalled_at.is_some());
    assert_eq!(memories[0].author_id(), Some(office.zeca.id()));

    let blank = json!({ "title": " ", "text": "x" });
    refusal(office.call(&office.zeca, "remember", blank).await);
    office
        .call(&office.ceo, "forget", text.clone())
        .await
        .unwrap();
    refusal(office.call(&office.ceo, "forget", text).await);
}

#[tokio::test]
async fn an_agent_keeps_notes_for_themselves_next_to_the_project_ones() {
    let office = Office::open(true);
    let shared = json!({ "title": "Deploy", "text": "Rode make ship." });
    let own = json!({ "title": "Deploy", "text": "Só a minha parte.", "scope": "me" });
    office.call(&office.zeca, "remember", shared).await.unwrap();
    office.call(&office.zeca, "remember", own).await.unwrap();

    // Same title, two notes: the agent's own comes first, and the others only see the project's.
    let title = json!({ "title": "Deploy" });
    assert_eq!(
        office
            .call(&office.zeca, "recall", title.clone())
            .await
            .unwrap(),
        "Só a minha parte."
    );
    let project = json!({ "title": "Deploy", "scope": "project" });
    assert_eq!(
        office.call(&office.zeca, "recall", project).await.unwrap(),
        "Rode make ship."
    );
    assert_eq!(
        office
            .call(&office.ceo, "recall", title.clone())
            .await
            .unwrap(),
        "Rode make ship."
    );

    let secret = json!({ "title": "Segredo", "text": "x", "scope": "me" });
    office.call(&office.zeca, "remember", secret).await.unwrap();
    let list = office
        .call(&office.zeca, "recall", json!({}))
        .await
        .unwrap();
    assert_eq!(list, "Project:\n- Deploy\n\nYours:\n- Deploy\n- Segredo");
    assert_eq!(
        office.call(&office.ceo, "recall", json!({})).await.unwrap(),
        "Project:\n- Deploy"
    );
    refusal(
        office
            .call(&office.ceo, "recall", json!({ "title": "Segredo" }))
            .await,
    );

    // Forgetting without a scope takes the agent's own note and leaves the project's.
    office
        .call(&office.zeca, "forget", title.clone())
        .await
        .unwrap();
    assert_eq!(
        office.call(&office.zeca, "recall", title).await.unwrap(),
        "Rode make ship."
    );
}

#[tokio::test]
async fn recall_shows_where_a_note_leads_and_who_cites_it() {
    let office = Office::open(true);
    let note = |title: &str, text: &str| json!({ "title": title, "text": text });
    let remember = |agent, input| office.call(agent, "remember", input);
    remember(&office.zeca, note("Mapa", "Veja [[Deploy]] e [[Voz]]."))
        .await
        .unwrap();
    remember(&office.zeca, note("Deploy", "Rode make ship."))
        .await
        .unwrap();
    remember(&office.ceo, note("Release", "Antes, leia [[Deploy]]."))
        .await
        .unwrap();
    let own = json!({ "title": "Voz", "text": "Só minha", "scope": "me" });
    remember(&office.ceo, own).await.unwrap();

    let recall = |agent, title: &str| office.call(agent, "recall", json!({ "title": title }));
    let deploy = recall(&office.zeca, "Deploy").await.unwrap();
    assert_eq!(deploy, "Rode make ship.\n\nCited by: Mapa, Release");
    // Voz is only the CEO's: for Zeca the link leads nowhere yet.
    let map = recall(&office.zeca, "Mapa").await.unwrap();
    assert_eq!(
        map,
        "Veja [[Deploy]] e [[Voz]].\n\nLinks to: Deploy, Voz (no note yet)"
    );
}

#[tokio::test]
async fn only_the_ceo_gets_the_skill_that_studies_a_project() {
    let office = Office::open(true);
    let study = json!({ "name": "study" });
    refusal(office.call(&office.zeca, "use_skill", study.clone()).await);
    let steps = office.call(&office.ceo, "use_skill", study).await.unwrap();
    assert!(steps.contains("Mapa do projeto") && steps.contains("create_skill"));
}

#[tokio::test]
async fn the_ceo_teaches_a_skill_that_the_whole_project_can_use() {
    let office = Office::open(true);
    let skill = json!({
        "name": "release", "description": "Publicar uma versão.", "steps": "1. Rode make ship.",
    });
    refusal(
        office
            .call(&office.zeca, "create_skill", skill.clone())
            .await,
    );
    office
        .call(&office.ceo, "create_skill", skill)
        .await
        .unwrap();

    let read = json!({ "name": "release" });
    let steps = office
        .call(&office.zeca, "use_skill", read.clone())
        .await
        .unwrap();
    assert_eq!(steps, "1. Rode make ship.");
    let tools = office.hub.tools(office.seat_of(&office.zeca)).unwrap();
    let use_skill = tools.iter().find(|tool| tool.name == "use_skill").unwrap();
    assert!(
        use_skill
            .description
            .contains("release: Publicar uma versão.")
    );

    let taken = json!({ "name": "readme", "description": "x", "steps": "y" });
    refusal(office.call(&office.ceo, "create_skill", taken).await);
    let invalid = json!({ "name": "Two Words", "description": "x", "steps": "y" });
    refusal(office.call(&office.ceo, "create_skill", invalid).await);

    refusal(
        office
            .call(&office.zeca, "delete_skill", read.clone())
            .await,
    );
    office
        .call(&office.ceo, "delete_skill", read.clone())
        .await
        .unwrap();
    refusal(office.call(&office.zeca, "use_skill", read).await);
}

#[tokio::test]
async fn a_proposal_hires_only_after_the_approval() {
    let office = Office::open(true);
    let mut qa = person("qa", Some("lead"));
    qa["cli"] = "antigravity".into();
    qa["area"] = "Qualidade".into();
    // In any order, with people from the team and the CEO by name.
    let agents = [
        qa,
        person("lead", Some("Bento")),
        person("dev", Some("Zeca")),
    ];
    office
        .call(&office.ceo, "request_hire", json!({ "agents": agents }))
        .await
        .unwrap();

    assert_eq!(office.team(), std::slice::from_ref(&office.zeca));
    assert_eq!(office.proposal()[0].reason, "Há testes.");
    assert_eq!(*office.events.0.lock().unwrap(), ["proposal"]);
    let members = office.members();
    hire_team(&*office.db, office.project.id(), None, members.clone()).unwrap();

    let team = office.team();
    let hired = &team[1..];
    let profiles: Vec<_> = hired.iter().map(|agent| agent.profile().clone()).collect();
    let proposed: Vec<_> = members.into_iter().map(|member| member.profile).collect();
    // Hiring picks a gender from the name when the proposal has none.
    assert!(profiles.iter().all(|profile| profile.gender.is_some()));
    let without_gender: Vec<_> = profiles
        .iter()
        .map(|profile| AgentProfile {
            gender: None,
            ..profile.clone()
        })
        .collect();
    assert_eq!(without_gender, proposed);
    assert_eq!(profiles[0].provider, Provider::Antigravity);
    assert_eq!(profiles[0].area.as_deref(), Some("Qualidade"));
    let managers: Vec<_> = hired.iter().map(|agent| agent.reports_to()).collect();
    assert_eq!(
        managers,
        [Some(hired[1].id()), None, Some(office.zeca.id())]
    );
    let mut names: Vec<_> = team.iter().map(|agent| &agent.profile().name).collect();
    names.push(&office.ceo.profile().name);
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 5);
    assert_eq!(office.proposal(), []);
}

#[tokio::test]
async fn a_new_team_takes_over_only_this_project() {
    let office = Office::open(true);
    let team = TeamChoice::Existing(office.project.team_id());
    let path = office.directory.path().join("blog");
    std::fs::create_dir(&path).unwrap();
    let blog = create_project(&*office.db, &*office.db, "Blog", path, team).unwrap();
    let view = office.call(&office.ceo, "view_project", json!({})).await;
    let view: Value = serde_json::from_str(&view.unwrap()).unwrap();
    assert_eq!(view["teamAlsoWorksOn"], json!(["Blog"]));

    let from_the_old_team = json!({ "newTeam": "Loja", "agents": [person("dev", Some("Zeca"))] });
    let refused = refusal(
        office
            .call(&office.ceo, "request_hire", from_the_old_team)
            .await,
    );
    assert!(refused.contains("Zeca"), "{refused}");
    let input = json!({ "newTeam": " Loja ", "agents": [person("lead", None), person("dev", Some("lead"))] });
    office
        .call(&office.ceo, "request_hire", input)
        .await
        .unwrap();
    let proposal = office.db.proposal_of(office.project.id()).unwrap();
    assert_eq!(proposal.new_team.as_deref(), Some("Loja"));

    let busy = office
        .db
        .save_task(&Task::assign(office.seat_of(&office.zeca), "test").unwrap());
    busy.unwrap();
    let members = office.members();
    let result = hire_team(
        &*office.db,
        office.project.id(),
        Some("Loja"),
        members.clone(),
    );
    assert!(matches!(result, Err(HireTeamError::TeamIsWorking)));
    let mut task = office
        .db
        .tasks_of(office.seat_of(&office.zeca))
        .unwrap()
        .remove(0);
    task.cancel().unwrap();
    office.db.save_task(&task).unwrap();
    hire_team(&*office.db, office.project.id(), Some("Loja"), members).unwrap();

    let project = ProjectRepository::find(&*office.db, office.project.id())
        .unwrap()
        .unwrap();
    assert_ne!(project.team_id(), office.project.team_id());
    let names: Vec<_> = office.db.list_by_team(project.team_id()).unwrap();
    assert_eq!(names.len(), 2);
    assert_eq!(names[1].reports_to(), Some(names[0].id()));
    let blog = ProjectRepository::find(&*office.db, blog.id())
        .unwrap()
        .unwrap();
    assert_eq!(blog.team_id(), office.project.team_id());
    assert_eq!(office.proposal(), []);
}

#[tokio::test]
async fn the_ceo_chooses_the_model_and_effort_of_each_candidate() {
    let office = Office::open(true);
    let view = office
        .call(&office.ceo, "view_project", json!({}))
        .await
        .unwrap();
    let view: Value = serde_json::from_str(&view).unwrap();
    assert_eq!(
        view["availableClis"],
        json!([
            { "cli": "claude", "models": [{ "id": "opus", "name": "Opus", "efforts": ["low", "high"] }] },
            {
                "cli": "antigravity",
                "models": [],
                "modelsError": "no answer. Leave model out for this CLI",
            },
        ])
    );

    let with = |model: Value, effort: Value| {
        let mut someone = person("dev", None);
        someone["model"] = model;
        someone["effort"] = effort;
        json!({ "agents": [someone] })
    };
    let unknown = with(json!("sonnet"), Value::Null);
    assert_eq!(
        refusal(office.call(&office.ceo, "request_hire", unknown).await),
        "claude has no model sonnet"
    );
    let no_level = with(json!("opus"), json!("max"));
    assert_eq!(
        refusal(office.call(&office.ceo, "request_hire", no_level).await),
        "opus has no effort max"
    );
    let effort_alone = with(Value::Null, json!("low"));
    assert_eq!(
        refusal(office.call(&office.ceo, "request_hire", effort_alone).await),
        "an effort needs a model"
    );

    let chosen = with(json!("opus"), json!("high"));
    office
        .call(&office.ceo, "request_hire", chosen)
        .await
        .unwrap();
    assert_eq!(
        office.members()[0].profile.model,
        Some(ModelChoice {
            model: "opus".into(),
            effort: Some("high".into()),
        })
    );
}

#[tokio::test]
async fn a_refused_proposal_tells_why_and_keeps_the_open_one() {
    let office = Office::open(false);
    let open = json!({ "agents": [person("qa", None)] });
    office
        .call(&office.ceo, "request_hire", open)
        .await
        .unwrap();
    let before = office.proposal();

    let mut unavailable_cli = person("lead", None);
    unavailable_cli["cli"] = "antigravity".into();
    let mut without_role = person("lead", None);
    without_role["role"] = " ".into();
    for (agents, reason) in [
        (vec![], "nobody"),
        (vec![person("dev", Some("ghost"))], "ghost"),
        (vec![person("a", Some("b")), person("b", Some("a"))], ""),
        (vec![person("a", None), person("a", None)], "repeated key"),
        (vec![unavailable_cli], "unavailable CLI"),
        (vec![without_role], ""),
        (vec![json!({ "key": "a" })], "missing field"),
    ] {
        let input = json!({ "agents": agents });
        let refused = refusal(office.call(&office.ceo, "request_hire", input).await);
        assert!(refused.contains(reason), "{refused}");
    }
    assert_eq!(office.proposal(), before);
}

#[tokio::test]
async fn hires_nobody_when_someone_is_invalid() {
    let office = Office::open(true);
    let agents = [person("lead", None), person("dev", Some("lead"))];
    office
        .call(&office.ceo, "request_hire", json!({ "agents": agents }))
        .await
        .unwrap();
    let mut members = office.members();
    members[1].profile.name = " ".into();

    let result = hire_team(&*office.db, office.project.id(), None, members);
    assert!(matches!(
        result,
        Err(HireTeamError::Invalid(AgentError::BlankName))
    ));
    assert_eq!(office.team(), std::slice::from_ref(&office.zeca));
    assert_eq!(office.proposal().len(), 2);
}

#[tokio::test]
async fn an_edited_skill_reaches_the_agent_until_it_is_reset() {
    let office = Office::open(true);
    let read = || office.call(&office.zeca, "use_skill", json!({ "name": "readme" }));
    let default = read().await.unwrap();
    save_prompt(&*office.db, "readme", "Escreva uma linha.").unwrap();
    assert_eq!(read().await.unwrap(), "Escreva uma linha.");
    let edited: Vec<_> = list_prompts(&*office.db)
        .unwrap()
        .into_iter()
        .filter(|current| current.is_edited)
        .map(|current| current.prompt.id)
        .collect();
    assert_eq!(edited, ["readme"]);

    reset_prompt(&*office.db, "readme").unwrap();
    assert_eq!(read().await.unwrap(), default);
    // Saving the default is the same as never editing.
    save_prompt(&*office.db, "readme", &default).unwrap();
    assert!(
        list_prompts(&*office.db)
            .unwrap()
            .iter()
            .all(|p| !p.is_edited)
    );

    assert!(matches!(
        save_prompt(&*office.db, "readme", " "),
        Err(PromptError::Blank)
    ));
    assert!(matches!(
        save_prompt(&*office.db, "ghost", "x"),
        Err(PromptError::NotFound(_))
    ));
}

#[tokio::test]
async fn managers_plan_on_the_board_and_pass_cards_on() {
    let office = Office::open(true);
    let epic = json!({ "kind": "epic", "title": "Checkout" });
    assert_eq!(
        office
            .call(&office.ceo, "create_work_item", epic)
            .await
            .unwrap(),
        "Created card #1."
    );
    let story = json!({
        "kind": "story",
        "title": "Pagar com Pix",
        "description": "QR code na tela.",
        "parent": 1,
    });
    office
        .call(&office.ceo, "create_work_item", story)
        .await
        .unwrap();
    let to_the_ceo = json!({ "kind": "task", "title": "Revisar", "assignee": "Bento" });
    refusal(
        office
            .call(&office.zeca, "create_work_item", to_the_ceo)
            .await,
    );
    let orphan = json!({ "kind": "subtask", "title": "Testes" });
    refusal(office.call(&office.zeca, "create_work_item", orphan).await);

    let task = json!({ "to": "Zeca", "task": "Implemente o Pix.", "item": 2 });
    office
        .call(&office.ceo, "delegate_task", task)
        .await
        .unwrap();
    let card = office
        .call(&office.zeca, "list_work_items", json!({ "number": 2 }))
        .await
        .unwrap();
    assert!(card.contains("\"status\": \"in_progress\""), "{card}");
    assert!(card.contains("\"reporter\": \"Bento\""), "{card}");

    let skipped = json!({ "number": 2, "status": "done" });
    refusal(office.call(&office.zeca, "update_work_item", skipped).await);
    let unexplained = json!({ "number": 2, "status": "testing" });
    office
        .call(&office.zeca, "update_work_item", unexplained)
        .await
        .unwrap();
    let rejected = json!({ "number": 2, "status": "in_progress" });
    refusal(
        office
            .call(&office.zeca, "update_work_item", rejected)
            .await,
    );
    let rejected = json!({ "number": 2, "status": "in_progress", "reason": "falta o teste" });
    office
        .call(&office.zeca, "update_work_item", rejected)
        .await
        .unwrap();
    let card = office
        .call(&office.zeca, "list_work_items", json!({ "number": 2 }))
        .await
        .unwrap();
    assert!(card.contains("Devolvido de testing"), "{card}");
    assert!(card.contains("falta o teste"), "{card}");
    for stage in ["testing", "ready_to_deploy", "done"] {
        let step = json!({ "number": 2, "status": stage });
        office
            .call(&office.zeca, "update_work_item", step)
            .await
            .unwrap();
    }
    let epic_of_the_ceo = json!({ "number": 1, "status": "done" });
    refusal(
        office
            .call(&office.zeca, "update_work_item", epic_of_the_ceo)
            .await,
    );
    let board = office
        .call(&office.zeca, "list_work_items", json!({}))
        .await
        .unwrap();
    assert!(board.contains("\"status\": \"done\""), "{board}");
    assert_eq!(
        *office.events.0.lock().unwrap(),
        [
            "work item",
            "work item",
            "work item",
            "delegation",
            "work item",
            "work item",
            "work item",
            "work item",
            "work item"
        ]
    );
}

#[tokio::test]
async fn the_ceo_reorganizes_the_chart_and_managers_only_their_branch() {
    let office = Office::open(true);
    let profile = |name: &str| AgentProfile {
        name: name.into(),
        role_title: "Dev".into(),
        area: None,
        gender: None,
        instructions: String::new(),
        outfit: None,
        provider: Provider::Claude,
        model: None,
        voice: None,
    };
    let team_id = office.project.team_id();
    let lead = create_agent(&*office.db, &*office.db, team_id, profile("Lia"), None).unwrap();
    let dev = create_agent(
        &*office.db,
        &*office.db,
        team_id,
        profile("Davi"),
        Some(lead.id()),
    )
    .unwrap();

    let moved =
        json!({ "name": "Zeca", "reportsTo": "Lia", "area": "Engenharia", "role": "Dev backend" });
    let answer = office
        .call(&office.ceo, "update_team_member", moved)
        .await
        .unwrap();
    assert!(answer.contains("reporting to Lia"));
    let zeca = AgentRepository::find(&*office.db, office.zeca.id())
        .unwrap()
        .unwrap();
    assert_eq!(zeca.reports_to(), Some(lead.id()));
    assert_eq!(zeca.profile().area.as_deref(), Some("Engenharia"));
    assert_eq!(zeca.profile().role_title, "Dev backend");

    let cycle = json!({ "name": "Lia", "reportsTo": "Davi" });
    refusal(office.call(&office.ceo, "update_team_member", cycle).await);

    let beside = json!({ "name": "Davi", "reportsTo": "Zeca" });
    office
        .call(&lead, "update_team_member", beside)
        .await
        .unwrap();
    let outsider = json!({ "name": "Lia", "reportsTo": "Zeca" });
    refusal(
        office
            .call(&dev, "update_team_member", outsider.clone())
            .await,
    );
    refusal(office.call(&lead, "update_team_member", outsider).await);
    let to_top = json!({ "name": "Davi", "reportsTo": "Bento" });
    refusal(office.call(&lead, "update_team_member", to_top).await);
    let top = json!({ "name": "Davi", "reportsTo": "Bento" });
    office
        .call(&office.ceo, "update_team_member", top)
        .await
        .unwrap();
}

#[tokio::test]
async fn the_ceo_switches_the_model_of_someone_within_what_the_cli_lists() {
    let office = Office::open(true);
    let switch = |input: Value| office.call(&office.ceo, "update_team_member", input);
    let zeca = || {
        AgentRepository::find(&*office.db, office.zeca.id())
            .unwrap()
            .unwrap()
    };

    switch(json!({ "name": "Zeca", "model": "opus", "effort": "high" }))
        .await
        .unwrap();
    let choice = zeca().profile().model.clone().unwrap();
    assert_eq!(
        (choice.model.as_str(), choice.effort.as_deref()),
        ("opus", Some("high"))
    );

    refusal(switch(json!({ "name": "Zeca", "model": "nope" })).await);
    refusal(switch(json!({ "name": "Zeca", "effort": "max" })).await);
    refusal(switch(json!({ "name": "Zeca", "cli": "cursor" })).await);
    refusal(switch(json!({ "name": "Zeca", "cli": "antigravity", "model": "gemini" })).await);

    switch(json!({ "name": "Zeca", "cli": "antigravity" }))
        .await
        .unwrap();
    assert_eq!(zeca().profile().provider, Provider::Antigravity);
    assert_eq!(zeca().profile().model, None);
}

#[tokio::test]
async fn a_card_assigned_to_someone_else_puts_them_to_work() {
    let office = Office::open(true);
    let own = json!({ "kind": "task", "title": "Meu", "assignee": "Bento" });
    office
        .call(&office.ceo, "create_work_item", own)
        .await
        .unwrap();
    let theirs = json!({ "kind": "task", "title": "Testes", "assignee": "Zeca" });
    office
        .call(&office.ceo, "create_work_item", theirs)
        .await
        .unwrap();

    assert_eq!(
        *office.events.0.lock().unwrap(),
        ["work item", "work item", "delegation", "work item"]
    );
    let list = office
        .call(&office.ceo, "list_work_items", json!({ "number": 2 }))
        .await;
    assert!(list.unwrap().contains("in_progress"));
}

#[tokio::test]
async fn an_agent_waits_for_the_owner_and_gets_the_answer_with_the_comment() {
    let office = Office::open(true);
    std::fs::write(office.project.path().join("hero.png"), b"pixels").unwrap();
    let input = json!({ "title": "Hero design", "files": ["hero.png"] });
    let asking = office.call(&office.zeca, "ask_approval", input);
    let answering = async {
        let request = loop {
            if let Some(request) = office.approvals.pending().pop() {
                break request;
            }
            tokio::task::yield_now().await;
        };
        assert_eq!(request.title, "Hero design");
        assert_eq!(request.seat, office.seat_of(&office.zeca));
        assert!(request.files[0].ends_with("hero.png"));
        let answer = ApprovalAnswer {
            approved: false,
            comment: "Make it blue".into(),
        };
        assert!(office.approvals.answer(request.id, answer));
    };
    let (answer, ()) = tokio::join!(asking, answering);
    let answer = answer.unwrap();
    assert!(answer.starts_with("NOT APPROVED."), "{answer}");
    assert!(answer.contains("Make it blue"));
}

#[tokio::test]
async fn an_approval_without_a_title_or_with_a_missing_file_is_refused() {
    let office = Office::open(true);
    let blank = json!({ "title": " " });
    assert!(matches!(
        office.call(&office.zeca, "ask_approval", blank).await,
        Err(HubError::Refused(_))
    ));
    let missing = json!({ "title": "Hero", "files": ["nope.png"] });
    assert!(matches!(
        office.call(&office.zeca, "ask_approval", missing).await,
        Err(HubError::Refused(_))
    ));
    assert!(office.approvals.pending().is_empty());
}

struct NoGodot;

impl agenthub_lib::application::ports::GodotRunner for NoGodot {
    fn run(
        &self,
        _: &agenthub_lib::application::ports::GodotRun,
    ) -> Result<agenthub_lib::application::ports::GodotOutput, String> {
        Err("not run in this test".into())
    }
}

#[tokio::test]
async fn the_godot_tools_exist_only_while_the_plugin_is_on() {
    let office = Office::open(true);
    let hub = Hub::new(
        Arc::clone(&office.db),
        FakeAccounts {
            has_antigravity: true,
        },
        FakeModels,
        office.events.clone(),
        Box::new(office.events.clone()),
        Arc::clone(&office.approvals),
    )
    .with_godot(Arc::new(NoGodot));
    let seat = Seat {
        project_id: office.project.id(),
        agent_id: office.zeca.id(),
    };
    let godot_tools = |hub: &Hub<_, _, _, _>| -> Vec<&'static str> {
        hub.tools(seat)
            .unwrap()
            .into_iter()
            .map(|tool| tool.name)
            .filter(|name| name.starts_with("godot_"))
            .collect()
    };

    assert!(godot_tools(&hub).is_empty());
    office
        .db
        .set_plugin_enabled(office.project.id(), Plugin::Godot, true)
        .unwrap();
    assert_eq!(
        godot_tools(&hub),
        [
            "godot_run_scene",
            "godot_run_tests",
            "godot_import",
            "godot_scene_tree"
        ]
    );
    assert!(godot_tools(&office.hub).is_empty());
}

#[tokio::test]
async fn the_ceo_proposes_a_graph_that_creates_nothing_until_approved() {
    let office = Office::open(true);
    let names = |agent| {
        let seat = office.seat_of(agent);
        let tools = office.hub.tools(seat).unwrap();
        tools.iter().map(|tool| tool.name).collect::<Vec<_>>()
    };
    assert!(names(&office.ceo).contains(&"propose_dag"));
    assert!(!names(&office.zeca).contains(&"propose_dag"));

    let nodes = json!({ "nodes": [
        { "key": "a", "kind": "task", "title": "Primeiro", "assignee": "Zeca" },
        { "key": "b", "kind": "task", "title": "Segundo", "dependsOn": ["a"] },
    ]});
    office
        .call(&office.ceo, "propose_dag", nodes)
        .await
        .unwrap();
    let proposal = office
        .db
        .dag_proposal_of(office.project.id())
        .unwrap()
        .unwrap();
    assert_eq!(proposal.nodes.len(), 2);
    assert!(proposal.nodes[0].assignee_id.is_some());
    assert!(
        office
            .db
            .work_items_of(office.project.id())
            .unwrap()
            .is_empty()
    );

    let cycle = json!({ "nodes": [
        { "key": "a", "kind": "task", "title": "A", "dependsOn": ["b"] },
        { "key": "b", "kind": "task", "title": "B", "dependsOn": ["a"] },
    ]});
    refusal(office.call(&office.ceo, "propose_dag", cycle).await);
    let still = office.db.dag_proposal_of(office.project.id()).unwrap();
    assert_eq!(
        still.unwrap().nodes.len(),
        2,
        "a refused graph keeps the open one"
    );
}

#[tokio::test]
async fn an_invalid_report_comes_back_as_structured_problems() {
    let office = Office::open(true);
    let bad = json!({ "verificationStatus": "great", "filesTouched": [" "] });
    let Err(error) = office.call(&office.zeca, "report_back", bad).await else {
        panic!("the report should be refused");
    };
    let message = error.to_string();
    let parsed: serde_json::Value = serde_json::from_str(&message).unwrap();
    assert_eq!(parsed["error"], "invalid_report");
    let fields: Vec<_> = parsed["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|problem| problem["field"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(fields, ["done", "verificationStatus", "filesTouched"]);

    let good = json!({
        "summary": "Testes passam.",
        "filesTouched": ["src/a.rs"],
        "verificationStatus": "passed",
    });
    let saved = office.call(&office.zeca, "report_back", good).await;
    assert!(saved.unwrap().starts_with("Report saved."));
}
