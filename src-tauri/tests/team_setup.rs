use std::path::PathBuf;

use agenthub_lib::{
    application::{
        change_team::{ChangeTeamError, change_team},
        create_agent::{CreateAgentError, create_agent},
        create_ceo::{CreateCeoError, create_ceo},
        create_project::{CreateProjectError, create_project},
        team_choice::{TeamChoice, TeamChoiceError},
        update_agent::{UpdateAgentError, update_agent},
    },
    domain::{
        agent::{AgentError, AgentId, AgentProfile, ModelChoice, Provider},
        outfit::Outfit,
        project::Project,
        repositories::{AgentRepository, ProjectRepository, TaskRepository, TeamRepository},
        seat::Seat,
        task::Task,
        team::TeamId,
        voice::Voice,
    },
    infrastructure::sqlite::SqliteDatabase,
};
use tempfile::TempDir;
use uuid::Uuid;

struct Setup {
    directory: TempDir,
    database: SqliteDatabase,
}

impl Setup {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let database = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
        Self {
            directory,
            database,
        }
    }

    fn reopen(self) -> Self {
        let Self {
            directory,
            database,
        } = self;
        drop(database);
        let database = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
        Self {
            directory,
            database,
        }
    }

    fn project(&self) -> Project {
        self.create_project(
            "AgentHub",
            self.directory.path().into(),
            new_team("Produto"),
        )
        .unwrap()
    }

    fn create_project(
        &self,
        name: &str,
        path: PathBuf,
        team: TeamChoice,
    ) -> Result<Project, CreateProjectError> {
        create_project(&self.database, &self.database, name, path, team)
    }

    /// A second project in its own directory.
    fn other_project(&self, team: TeamChoice) -> Project {
        let path = self.directory.path().join("shop");
        std::fs::create_dir(&path).unwrap();
        self.create_project("Shop", path, team).unwrap()
    }

    fn change_team(&self, project: &Project, team: TeamChoice) -> Result<Project, ChangeTeamError> {
        let db = &self.database;
        change_team(db, db, db, project.id(), team)
    }
}

fn new_team(name: &str) -> TeamChoice {
    TeamChoice::New { name: name.into() }
}

fn profile(name: &str, outfit: &str, provider: Provider) -> AgentProfile {
    AgentProfile {
        name: name.into(),
        role_title: format!("Cargo de {name}"),
        area: Some("Engenharia".into()),
        gender: None,
        instructions: "Revise com atenção".into(),
        outfit: Outfit::parse(outfit),
        provider,
        model: Some(ModelChoice {
            model: "opus".into(),
            effort: Some("high".into()),
        }),
        voice: Some(Voice::JeffLow),
    }
}

#[test]
fn projects_and_org_chart_survive_a_restart() {
    let setup = Setup::new();
    let db = &setup.database;
    let project = setup.project();
    let mut team = Vec::new();
    for (name, outfit, provider) in [
        ("Lia", "michael", Provider::Claude),
        ("Zeca", "dwight", Provider::Antigravity),
        ("Quinho", "angela", Provider::Claude),
        ("Duda", "phoebe", Provider::Antigravity),
    ] {
        let manager = team
            .first()
            .map(|lead: &agenthub_lib::domain::agent::Agent| lead.id());
        let agent = create_agent(
            db,
            db,
            project.team_id(),
            profile(name, outfit, provider),
            manager,
        );
        team.push(agent.unwrap());
    }

    let setup = setup.reopen();
    assert_eq!(setup.database.list().unwrap(), vec![project.clone()]);
    assert_eq!(
        setup.database.list_by_team(project.team_id()).unwrap(),
        team
    );
}

#[test]
fn rejects_missing_and_repeated_directories() {
    let setup = Setup::new();
    setup.project();
    assert!(matches!(
        setup.create_project("Copy", setup.directory.path().into(), new_team("Cópia")),
        Err(CreateProjectError::DirectoryInUse)
    ));
    assert!(matches!(
        setup.create_project(
            "Ghost",
            setup.directory.path().join("ghost"),
            new_team("Fantasma")
        ),
        Err(CreateProjectError::DirectoryNotFound)
    ));
    // Refused projects must not leave their new teams behind.
    assert_eq!(setup.database.list_teams().unwrap().len(), 1);
}

#[test]
fn rejects_agents_for_unknown_teams_and_unknown_agents() {
    let setup = Setup::new();
    let dev = profile("Zeca", "dwight", Provider::Claude);
    assert!(matches!(
        create_agent(
            &setup.database,
            &setup.database,
            TeamId(Uuid::new_v4()),
            dev.clone(),
            None
        ),
        Err(CreateAgentError::TeamNotFound)
    ));
    assert!(matches!(
        update_agent(&setup.database, AgentId(Uuid::new_v4()), dev, None),
        Err(UpdateAgentError::AgentNotFound)
    ));
}

#[test]
fn a_rejected_update_changes_nothing() {
    let setup = Setup::new();
    let db = &setup.database;
    let project = setup.project();
    let lead_profile = profile("Lia", "michael", Provider::Claude);
    let lead = create_agent(db, db, project.team_id(), lead_profile, None).unwrap();
    let dev_profile = profile("Zeca", "dwight", Provider::Claude);
    let dev = create_agent(db, db, project.team_id(), dev_profile, Some(lead.id())).unwrap();

    let renamed = profile("Outro nome", "michael", Provider::Claude);
    assert!(matches!(
        update_agent(db, lead.id(), renamed, Some(dev.id())),
        Err(UpdateAgentError::Invalid(AgentError::ReportingCycle))
    ));
    assert_eq!(AgentRepository::find(db, lead.id()).unwrap(), Some(lead));
}

#[test]
fn the_company_has_a_single_ceo_outside_every_team() {
    let setup = Setup::new();
    let db = &setup.database;
    let project = setup.project();
    assert_eq!(db.find_ceo().unwrap(), None);
    assert!(matches!(
        create_ceo(db, "  ".into(), Provider::Claude, None),
        Err(CreateCeoError::Invalid(AgentError::BlankName))
    ));
    let ceo = create_ceo(db, "Cacau".into(), Provider::Antigravity, None).unwrap();
    assert!(matches!(
        create_ceo(db, "Bento".into(), Provider::Claude, None),
        Err(CreateCeoError::AlreadyExists)
    ));

    let chosen = profile("Cacau II", "dwight", Provider::Claude);
    let changed = update_agent(db, ceo.id(), chosen, None).unwrap();
    assert_eq!(changed.profile().role_title, "CEO");
    let setup = setup.reopen();
    assert_eq!(setup.database.find_ceo().unwrap(), Some(changed));
    assert_eq!(setup.database.list_by_team(project.team_id()).unwrap(), []);
}

#[test]
fn two_projects_share_the_same_team() {
    let setup = Setup::new();
    let first = setup.project();
    let second = setup.other_project(TeamChoice::Existing(first.team_id()));

    assert_eq!(second.team_id(), first.team_id());
    let teams = setup.database.list_teams().unwrap();
    assert_eq!(teams.len(), 1);
    assert_eq!(teams[0].name(), "Produto");
}

#[test]
fn rejects_unknown_and_unnamed_teams() {
    let setup = Setup::new();
    let path = || setup.directory.path().to_owned();
    let unknown = TeamChoice::Existing(TeamId(Uuid::new_v4()));
    assert!(matches!(
        setup.create_project("AgentHub", path(), unknown),
        Err(CreateProjectError::Team(TeamChoiceError::TeamNotFound))
    ));
    assert!(matches!(
        setup.create_project("AgentHub", path(), new_team("  ")),
        Err(CreateProjectError::Team(TeamChoiceError::Invalid(_)))
    ));
    assert_eq!(setup.database.list().unwrap(), []);
}

#[test]
fn changes_the_team_only_when_no_task_is_open_in_that_project() {
    let setup = Setup::new();
    let db = &setup.database;
    let project = setup.project();
    let other = setup.other_project(TeamChoice::Existing(project.team_id()));
    let dev = profile("Zeca", "dwight", Provider::Claude);
    let zeca = create_agent(db, db, project.team_id(), dev, None).unwrap();
    let mut task = Task::assign(Seat::of(&zeca, &project), "Fix the build").unwrap();
    db.save_task(&task).unwrap();

    assert!(matches!(
        setup.change_team(&project, new_team("Design")),
        Err(ChangeTeamError::TeamIsWorking)
    ));
    assert_eq!(db.list_teams().unwrap().len(), 1);
    setup.change_team(&other, new_team("Design")).unwrap();

    task.cancel().unwrap();
    db.save_task(&task).unwrap();
    let design = db.list_teams().unwrap()[1].clone();
    setup
        .change_team(&project, TeamChoice::Existing(design.id()))
        .unwrap();
    let saved = ProjectRepository::find(db, project.id()).unwrap().unwrap();
    assert_eq!(saved.team_id(), design.id());
    // The conversation waits for the team to come back.
    assert_eq!(db.tasks_of(Seat::of(&zeca, &project)).unwrap(), [task]);
}
