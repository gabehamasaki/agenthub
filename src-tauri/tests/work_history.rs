use agenthub_lib::{
    application::{create_agent::create_agent, create_project::create_project},
    domain::{
        agent::{Agent, AgentProfile, Outfit, Provider},
        chat::{Chat, ContextLimit, ContextUsage},
        conversation::{Entry, EntryContent, ToolStatus},
        repositories::{ChatRepository, ConversationRepository, TaskRepository},
        task::{Task, TaskFailure},
    },
    infrastructure::sqlite::SqliteDatabase,
};
use tempfile::TempDir;

fn setup() -> (TempDir, SqliteDatabase, Agent) {
    let directory = tempfile::tempdir().unwrap();
    let db = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
    let project = create_project(&db, "AgentHub", directory.path().into()).unwrap();
    let profile = AgentProfile {
        name: "Zeca".into(),
        role_title: "Dev".into(),
        instructions: String::new(),
        outfit: Outfit::Dev,
        provider: Provider::Claude,
        context_limit: ContextLimit::new(120_000).unwrap(),
    };
    let agent = create_agent(&db, &db, project.id(), profile, None).unwrap();
    (directory, db, agent)
}

#[test]
fn keeps_every_task_status_and_the_queue_order() {
    let (_directory, db, agent) = setup();
    let mut tasks: Vec<Task> = (0..9)
        .map(|n| Task::assign(agent.id(), &format!("task {n}")).unwrap())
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
        TaskFailure::Unexpected("socket closed".into()),
    ];
    for (task, failure) in tasks[2..8].iter_mut().zip(failures) {
        task.fail(failure).unwrap();
    }
    for task in &tasks {
        db.save_task(task).unwrap();
    }

    assert_eq!(db.tasks_of(agent.id()).unwrap(), tasks);
    assert_eq!(
        db.next_queued_task(agent.id()).unwrap().as_ref(),
        tasks.last()
    );
    assert_eq!(db.unfinished_tasks().unwrap(), tasks[8..]);
}

#[test]
fn updating_an_entry_keeps_its_place_in_the_conversation() {
    let (_directory, db, agent) = setup();
    let task = Task::assign(agent.id(), "Fix the build").unwrap();
    db.save_task(&task).unwrap();
    let tool = |status| EntryContent::Tool {
        title: "cargo build".into(),
        status,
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

    assert_eq!(db.entries_of(agent.id()).unwrap(), entries);
}

#[test]
fn a_new_chat_replaces_the_previous_one() {
    let (_directory, db, agent) = setup();
    let mut chat = Chat {
        agent_id: agent.id(),
        provider: Provider::Claude,
        session_id: "first".into(),
        context: Some(ContextUsage {
            used_tokens: 48_399,
            window_tokens: 1_000_000,
        }),
    };
    db.save_chat(&chat).unwrap();
    assert_eq!(db.chat_of(agent.id()).unwrap(), Some(chat.clone()));

    chat.session_id = "second".into();
    chat.context = None;
    db.save_chat(&chat).unwrap();
    assert_eq!(db.chat_of(agent.id()).unwrap(), Some(chat));
}

#[test]
fn finds_the_latest_handoff_of_each_agent() {
    let (_directory, db, agent) = setup();
    assert_eq!(db.latest_handoff(agent.id()).unwrap(), None);
    let task = Task::assign(agent.id(), "Fix the build").unwrap();
    db.save_task(&task).unwrap();
    for content in [
        EntryContent::Handoff("first".into()),
        EntryContent::Handoff("second".into()),
        EntryContent::Text("Pronto".into()),
    ] {
        db.save_entry(&Entry::new(task.id(), content)).unwrap();
    }

    assert_eq!(
        db.latest_handoff(agent.id()).unwrap().as_deref(),
        Some("second")
    );
}

#[test]
fn current_chats_leave_out_a_cli_the_agent_no_longer_uses() {
    let (_directory, db, agent) = setup();
    let mut chat = Chat {
        agent_id: agent.id(),
        provider: Provider::Antigravity,
        session_id: "old".into(),
        context: None,
    };
    db.save_chat(&chat).unwrap();
    assert_eq!(db.current_chats().unwrap(), []);

    chat.provider = Provider::Claude;
    db.save_chat(&chat).unwrap();
    assert_eq!(db.current_chats().unwrap(), [chat]);

    db.delete_chat(agent.id()).unwrap();
    assert_eq!(db.current_chats().unwrap(), []);
}
