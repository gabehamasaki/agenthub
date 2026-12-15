use agenthub_lib::{
    application::{
        create_agent::create_agent, create_project::create_project, team_choice::TeamChoice,
    },
    domain::{
        agent::{AgentProfile, Provider},
        chat::{Chat, ContextUsage},
        conversation::{
            Entry, EntryContent, FileChange, PlanStep, StepStatus, ToolKind, ToolStatus,
        },
        repositories::{ChatRepository, ConversationRepository, TaskRepository},
        seat::Seat,
        task::{Task, TaskFailure},
    },
    infrastructure::sqlite::SqliteDatabase,
};
use tempfile::TempDir;

fn setup() -> (TempDir, SqliteDatabase, Seat) {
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
    let profile = AgentProfile {
        name: "Zeca".into(),
        role_title: "Dev".into(),
        area: None,
        gender: None,
        instructions: String::new(),
        outfit: None,
        provider: Provider::Claude,
        model: None,
        voice: None,
    };
    let agent = create_agent(&db, &db, project.team_id(), profile, None).unwrap();
    let seat = Seat::of(&agent, &project);
    (directory, db, seat)
}

#[test]
fn keeps_every_task_status_and_the_queue_order() {
    let (_directory, db, seat) = setup();
    let mut tasks: Vec<Task> = (0..9)
        .map(|n| Task::assign(seat, &format!("task {n}")).unwrap())
        .collect();
    tasks[0].start().unwrap();
    tasks[0].complete().unwrap();
    tasks[1].cancel().unwrap();
    let failures = [
        TaskFailure::Interrupted,
        TaskFailure::Refused,
        TaskFailure::LimitReached,
        TaskFailure::ProgramNotFound,
        TaskFailure::LoginRequired,
        TaskFailure::ModelUnavailable("opus".into()),
        TaskFailure::Unexpected("socket closed".into()),
    ];
    for (task, failure) in tasks[2..8].iter_mut().zip(failures) {
        task.fail(failure).unwrap();
    }
    for task in &tasks {
        db.save_task(task).unwrap();
    }

    assert_eq!(db.tasks_of(seat).unwrap(), tasks);
    assert_eq!(
        db.queued_tasks_of(seat.agent_id).unwrap().last(),
        tasks.last()
    );
    assert_eq!(db.unfinished_tasks().unwrap(), tasks[8..]);
}

#[test]
fn saves_the_steps_of_an_agent_and_updates_them_in_place() {
    let (_directory, db, seat) = setup();
    let task = Task::assign(seat, "Fix the build").unwrap();
    db.save_task(&task).unwrap();
    let steps = |status| {
        EntryContent::Plan(vec![PlanStep {
            text: "Ler o código".into(),
            status,
        }])
    };
    let mut plan = Entry::new(task.id(), steps(StepStatus::InProgress));
    db.save_entry(&plan).unwrap();
    db.save_entry(&Entry::new(task.id(), EntryContent::Text("Lendo".into())))
        .unwrap();
    plan.content = steps(StepStatus::Completed);
    db.save_entry(&plan).unwrap();

    let contents: Vec<_> = db
        .entries_of(seat)
        .unwrap()
        .into_iter()
        .map(|e| e.content)
        .collect();
    assert_eq!(
        contents,
        [
            steps(StepStatus::Completed),
            EntryContent::Text("Lendo".into())
        ]
    );
}

#[test]
fn updating_an_entry_keeps_its_place_in_the_conversation() {
    let (_directory, db, seat) = setup();
    let task = Task::assign(seat, "Fix the build").unwrap();
    db.save_task(&task).unwrap();
    let tool = |status| EntryContent::Tool {
        kind: ToolKind::Execute,
        title: "cargo build".into(),
        status,
        changes: vec![FileChange {
            path: "/project/Cargo.toml".into(),
            old_text: None,
            new_text: "[package]".into(),
        }],
    };
    let mut entries = vec![
        Entry::new(task.id(), EntryContent::ChatLost),
        Entry::new(task.id(), tool(ToolStatus::Running)),
        Entry::new(task.id(), EntryContent::Text("Pronto".into())),
    ];
    for entry in &entries {
        db.save_entry(entry).unwrap();
    }
    entries[1].content = tool(ToolStatus::Completed);
    db.save_entry(&entries[1]).unwrap();

    assert_eq!(db.entries_of(seat).unwrap(), entries);
}

#[test]
fn a_new_chat_replaces_the_previous_one() {
    let (_directory, db, seat) = setup();
    let mut chat = Chat {
        seat,
        provider: Provider::Claude,
        session_id: "first".into(),
        context: Some(ContextUsage {
            used_tokens: 48_399,
            window_tokens: 1_000_000,
        }),
    };
    db.save_chat(&chat).unwrap();
    assert_eq!(db.chat_of(seat).unwrap(), Some(chat.clone()));

    chat.session_id = "second".into();
    chat.context = None;
    db.save_chat(&chat).unwrap();
    assert_eq!(db.chat_of(seat).unwrap(), Some(chat));
}

#[test]
fn finds_the_latest_handoff_of_each_agent() {
    let (_directory, db, seat) = setup();
    assert_eq!(db.latest_handoff(seat).unwrap(), None);
    let task = Task::assign(seat, "Fix the build").unwrap();
    db.save_task(&task).unwrap();
    for content in [
        EntryContent::Handoff("first".into()),
        EntryContent::Handoff("second".into()),
        EntryContent::Text("Pronto".into()),
    ] {
        db.save_entry(&Entry::new(task.id(), content)).unwrap();
    }

    assert_eq!(db.latest_handoff(seat).unwrap().as_deref(), Some("second"));
}

#[test]
fn current_chats_leave_out_a_cli_the_agent_no_longer_uses() {
    let (_directory, db, seat) = setup();
    let mut chat = Chat {
        seat,
        provider: Provider::Antigravity,
        session_id: "old".into(),
        context: None,
    };
    db.save_chat(&chat).unwrap();
    assert_eq!(db.current_chats().unwrap(), []);

    chat.provider = Provider::Claude;
    db.save_chat(&chat).unwrap();
    assert_eq!(db.current_chats().unwrap(), [chat]);

    db.delete_chat(seat).unwrap();
    assert_eq!(db.current_chats().unwrap(), []);
}
