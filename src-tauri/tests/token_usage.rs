use agenthub_lib::{
    application::{
        create_agent::create_agent, create_project::create_project, team_choice::TeamChoice,
    },
    domain::{
        agent::{AgentProfile, Provider},
        repositories::{TaskRepository, UsageRepository},
        seat::Seat,
        task::Task,
        usage::TokenSpend,
    },
    infrastructure::sqlite::SqliteDatabase,
};

fn profile(name: &str) -> AgentProfile {
    AgentProfile {
        name: name.into(),
        role_title: "Dev".into(),
        instructions: String::new(),
        outfit: None,
        provider: Provider::Claude,
        model: None,
        voice: None,
        area: None,
        gender: None,
    }
}

fn spend(model: &str, input: u64, output: u64) -> TokenSpend {
    TokenSpend {
        model: model.into(),
        input_tokens: input,
        output_tokens: output,
        cache_read_tokens: 0,
        cache_write_tokens: 0,
    }
}

#[test]
fn sums_the_turns_of_each_day_agent_and_model() {
    let directory = tempfile::tempdir().unwrap();
    let db = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
    let path = directory.path().join("AgentHub");
    std::fs::create_dir(&path).unwrap();
    let project = create_project(
        &db,
        &db,
        "AgentHub",
        path,
        TeamChoice::New {
            name: "Time".into(),
        },
    )
    .unwrap();
    let agent = create_agent(&db, &db, project.team_id(), profile("Zeca"), None).unwrap();
    let seat = Seat::of(&agent, &project);
    let task = Task::assign(seat, "Rode os testes").unwrap();
    db.save_task(&task).unwrap();

    db.record_spend(
        seat,
        task.id(),
        &[
            spend("claude-opus-5-5", 10, 20),
            spend("claude-haiku-5-5", 1, 2),
        ],
    )
    .unwrap();
    db.record_spend(seat, task.id(), &[spend("claude-opus-5-5", 5, 5)])
        .unwrap();

    let spends = db.daily_spends(Some(7), -180).unwrap();

    let summed: Vec<_> = spends
        .iter()
        .map(|daily| {
            (
                daily.agent_name.as_str(),
                daily.project_name.as_str(),
                &daily.spend,
            )
        })
        .collect();
    assert_eq!(
        summed,
        [
            ("Zeca", "AgentHub", &spend("claude-haiku-5-5", 1, 2)),
            ("Zeca", "AgentHub", &spend("claude-opus-5-5", 15, 25)),
        ]
    );
    assert_eq!(spends[0].day.len(), "2026-12-15".len());
    assert_eq!(db.daily_spends(None, 0).unwrap().len(), 2);
    assert_eq!(
        db.spends_of_task(task.id()).unwrap(),
        [
            spend("claude-haiku-5-5", 1, 2),
            spend("claude-opus-5-5", 15, 25)
        ]
    );
}
