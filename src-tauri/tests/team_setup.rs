use std::path::PathBuf;

use agenthub_lib::{
    application::{
        create_agent::{CreateAgentError, create_agent},
        create_project::{CreateProjectError, create_project},
        update_agent::{UpdateAgentError, update_agent},
    },
    domain::{
        agent::{AgentError, AgentId, AgentProfile, Outfit, Provider},
        chat::ContextLimit,
        project::{Project, ProjectId},
        repositories::{AgentRepository, ProjectRepository},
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
        create_project(&self.database, "AgentHub", self.directory.path().into()).unwrap()
    }
}

fn profile(name: &str, outfit: Outfit, provider: Provider) -> AgentProfile {
    AgentProfile {
        name: name.into(),
        role_title: format!("Cargo de {name}"),
        instructions: "Revise com atenção".into(),
        outfit,
        provider,
        context_limit: ContextLimit::new(90_000).unwrap(),
    }
}

#[test]
fn projects_and_org_chart_survive_a_restart() {
    let setup = Setup::new();
    let db = &setup.database;
    let project = setup.project();
    let mut team = Vec::new();
    for (name, outfit, provider) in [
        ("Lia", Outfit::Leader, Provider::Claude),
        ("Zeca", Outfit::Dev, Provider::Antigravity),
        ("Quinho", Outfit::Qa, Provider::Claude),
        ("Duda", Outfit::Designer, Provider::Antigravity),
    ] {
        let manager = team
            .first()
            .map(|lead: &agenthub_lib::domain::agent::Agent| lead.id());
        let agent = create_agent(
            db,
            db,
            project.id(),
            profile(name, outfit, provider),
            manager,
        );
        team.push(agent.unwrap());
    }

    let setup = setup.reopen();
    assert_eq!(setup.database.list().unwrap(), vec![project.clone()]);
    assert_eq!(setup.database.list_by_project(project.id()).unwrap(), team);
}

#[test]
fn rejects_missing_and_repeated_directories() {
    let setup = Setup::new();
    setup.project();
    assert!(matches!(
        create_project(&setup.database, "Copy", setup.directory.path().into()),
        Err(CreateProjectError::DirectoryInUse)
    ));
    assert!(matches!(
        create_project(&setup.database, "Ghost", PathBuf::from("/does/not/exist")),
        Err(CreateProjectError::DirectoryNotFound)
    ));
}

#[test]
fn rejects_agents_for_unknown_projects_and_unknown_agents() {
    let setup = Setup::new();
    let dev = profile("Zeca", Outfit::Dev, Provider::Claude);
    assert!(matches!(
        create_agent(
            &setup.database,
            &setup.database,
            ProjectId(Uuid::new_v4()),
            dev.clone(),
            None
        ),
        Err(CreateAgentError::ProjectNotFound)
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
    let lead_profile = profile("Lia", Outfit::Leader, Provider::Claude);
    let lead = create_agent(db, db, project.id(), lead_profile, None).unwrap();
    let dev_profile = profile("Zeca", Outfit::Dev, Provider::Claude);
    let dev = create_agent(db, db, project.id(), dev_profile, Some(lead.id())).unwrap();

    let renamed = profile("Outro nome", Outfit::Leader, Provider::Claude);
    assert!(matches!(
        update_agent(db, lead.id(), renamed, Some(dev.id())),
        Err(UpdateAgentError::Invalid(AgentError::ReportingCycle))
    ));
    assert_eq!(AgentRepository::find(db, lead.id()).unwrap(), Some(lead));
}
