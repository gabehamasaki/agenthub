use agenthub_lib::{
    application::{
        create_agent::create_agent,
        create_project::create_project,
        team_choice::TeamChoice,
        work_items::{
            WorkItemDraft, WorkItemEdit, WorkItemsError, create_work_item, edit_work_item,
        },
    },
    domain::{
        agent::{Agent, AgentProfile, Provider},
        project::Project,
        repositories::WorkItemRepository,
        work_item::{WorkItemKind, WorkItemStatus},
    },
    infrastructure::sqlite::SqliteDatabase,
};
use tempfile::TempDir;

fn profile(name: &str) -> AgentProfile {
    AgentProfile {
        name: name.into(),
        role_title: "Dev".into(),
        area: None,
        instructions: String::new(),
        outfit: None,
        provider: Provider::Claude,
        model: None,
        voice: None,
    }
}

fn project(db: &SqliteDatabase, directory: &TempDir, name: &str) -> Project {
    let path = directory.path().join(name);
    std::fs::create_dir(&path).unwrap();
    create_project(db, db, name, path, TeamChoice::New { name: name.into() }).unwrap()
}

fn setup() -> (TempDir, SqliteDatabase, Project, Agent) {
    let directory = tempfile::tempdir().unwrap();
    let db = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
    let project = project(&db, &directory, "AgentHub");
    let agent = create_agent(&db, &db, project.team_id(), profile("Zeca"), None).unwrap();
    (directory, db, project, agent)
}

fn draft(kind: WorkItemKind, title: &str) -> WorkItemDraft {
    WorkItemDraft {
        kind,
        title: title.into(),
        description: String::new(),
        parent_id: None,
        assignee_id: None,
    }
}

#[test]
fn numbers_the_items_of_each_project_and_keeps_the_tree() {
    let (directory, db, project, agent) = setup();
    let epic =
        create_work_item(&db, project.id(), None, draft(WorkItemKind::Epic, "Login")).unwrap();
    let story = create_work_item(
        &db,
        project.id(),
        Some(agent.id()),
        WorkItemDraft {
            parent_id: Some(epic.id()),
            assignee_id: Some(agent.id()),
            ..draft(WorkItemKind::Story, "Login with Google")
        },
    )
    .unwrap();
    let other = project_with_item(&db, &directory);

    assert_eq!((epic.number(), story.number(), other), (1, 2, 1));
    assert_eq!(
        db.work_items_of(project.id()).unwrap(),
        [epic.clone(), story.clone()]
    );
    assert_eq!(
        db.find_work_item_by_number(project.id(), 2).unwrap(),
        Some(story.clone())
    );
    assert_eq!(story.parent_id(), Some(epic.id()));
    assert_eq!(story.reporter_id(), Some(agent.id()));
}

fn project_with_item(db: &SqliteDatabase, directory: &TempDir) -> u32 {
    let other = project(db, directory, "Loja");
    create_work_item(db, other.id(), None, draft(WorkItemKind::Bug, "Crash"))
        .unwrap()
        .number()
}

#[test]
fn edits_and_moves_a_card() {
    let (_directory, db, project, agent) = setup();
    let task =
        create_work_item(&db, project.id(), None, draft(WorkItemKind::Task, "Docs")).unwrap();
    let edited = edit_work_item(
        &db,
        task.id(),
        WorkItemEdit {
            title: "README".into(),
            description: "Install steps".into(),
            status: WorkItemStatus::ReadyToDeploy,
            assignee_id: Some(agent.id()),
        },
    )
    .unwrap();

    assert_eq!(db.find_work_item(task.id()).unwrap(), Some(edited.clone()));
    assert_eq!(
        (edited.title(), edited.status(), edited.assignee_id()),
        ("README", WorkItemStatus::ReadyToDeploy, Some(agent.id()))
    );
}

#[test]
fn refuses_parents_and_assignees_from_other_projects() {
    let (directory, db, project, _agent) = setup();
    let other = self::project(&db, &directory, "Loja");
    let stranger = create_agent(&db, &db, other.team_id(), profile("Lia"), None).unwrap();
    let foreign_epic =
        create_work_item(&db, other.id(), None, draft(WorkItemKind::Epic, "Shop")).unwrap();

    let under_foreign = create_work_item(
        &db,
        project.id(),
        None,
        WorkItemDraft {
            parent_id: Some(foreign_epic.id()),
            ..draft(WorkItemKind::Story, "Cart")
        },
    );
    let to_stranger = create_work_item(
        &db,
        project.id(),
        None,
        WorkItemDraft {
            assignee_id: Some(stranger.id()),
            ..draft(WorkItemKind::Task, "Cart")
        },
    );

    assert!(matches!(under_foreign, Err(WorkItemsError::ParentNotFound)));
    assert!(matches!(
        to_stranger,
        Err(WorkItemsError::AssigneeOutsideProject)
    ));
    assert!(db.work_items_of(project.id()).unwrap().is_empty());
}
