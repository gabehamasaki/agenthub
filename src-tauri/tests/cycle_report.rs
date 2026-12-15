use agenthub_lib::{
    application::{
        create_agent::create_agent, create_project::create_project, cycle_report::cycle_report,
        team_choice::TeamChoice,
    },
    domain::{
        agent::{AgentProfile, Provider},
        conversation::{Entry, EntryContent},
        repositories::{ConversationRepository, TaskRepository},
        seat::Seat,
        task::Task,
    },
    infrastructure::sqlite::SqliteDatabase,
};

fn profile(name: &str) -> AgentProfile {
    AgentProfile {
        name: name.into(),
        role_title: "Dev".into(),
        area: None,
        gender: None,
        instructions: String::new(),
        outfit: None,
        provider: Provider::Claude,
        model: None,
        voice: None,
    }
}

#[test]
fn reports_the_whole_cycle_from_any_of_its_tasks() {
    let directory = tempfile::tempdir().unwrap();
    let db = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
    let project = create_project(
        &db,
        &db,
        "AgentHub",
        directory.path().into(),
        TeamChoice::New {
            name: "Produto".into(),
        },
    )
    .unwrap();
    let lead = create_agent(&db, &db, project.team_id(), profile("Zeca"), None).unwrap();
    let dev = create_agent(&db, &db, project.team_id(), profile("Bia"), Some(lead.id())).unwrap();

    let mut root = Task::assign(Seat::of(&lead, &project), "Ship it").unwrap();
    root.start().unwrap();
    let delegated = root.delegate(dev.id(), "Write the tests").unwrap();
    let unrelated = Task::assign(Seat::of(&dev, &project), "Other request").unwrap();
    for task in [&root, &delegated, &unrelated] {
        db.save_task(task).unwrap();
    }
    let answer = Entry::new(delegated.id(), EntryContent::Text("Done".into()));
    db.save_entry(&answer).unwrap();
    db.save_entry(&Entry::new(
        unrelated.id(),
        EntryContent::Text("Other".into()),
    ))
    .unwrap();

    let report = cycle_report(&db, delegated.id()).unwrap();

    let tasks: Vec<_> = report.iter().map(|reported| reported.task.id()).collect();
    assert_eq!(tasks, [root.id(), delegated.id()]);
    assert_eq!(report[1].agent.as_ref().unwrap().profile().name, "Bia");
    assert_eq!(report[1].entries, [answer]);
    assert!(report[0].entries.is_empty());
}
