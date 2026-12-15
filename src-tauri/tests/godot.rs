use std::path::Path;

use agenthub_lib::{
    application::{
        create_project::create_project,
        godot::{GodotError, godot_status, set_godot_executable},
        team_choice::TeamChoice,
    },
    infrastructure::sqlite::SqliteDatabase,
};

fn working_godot(_: &Path) -> Result<String, String> {
    Ok("4.3.stable.official".into())
}

fn broken_godot(_: &Path) -> Result<String, String> {
    Err("not found".into())
}

#[test]
fn saves_only_a_path_that_runs_as_godot_and_reports_when_it_stops_working() {
    let directory = tempfile::tempdir().unwrap();
    let db = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
    let path = directory.path().join("game");
    std::fs::create_dir(&path).unwrap();
    let project = create_project(
        &db,
        &db,
        "Game",
        path,
        TeamChoice::New {
            name: "Game".into(),
        },
    )
    .unwrap();

    assert_eq!(
        godot_status(&db, working_godot, project.id())
            .unwrap()
            .executable_path,
        None
    );

    let rejected = set_godot_executable(&db, broken_godot, project.id(), "/nope/godot");
    assert!(matches!(rejected, Err(GodotError::NotGodot(_))));
    assert_eq!(
        godot_status(&db, working_godot, project.id())
            .unwrap()
            .executable_path,
        None
    );

    let saved = set_godot_executable(&db, working_godot, project.id(), " /bin/godot ").unwrap();
    assert_eq!(saved.executable_path.as_deref(), Some("/bin/godot"));
    assert_eq!(saved.version.as_deref(), Some("4.3.stable.official"));

    let broken = godot_status(&db, broken_godot, project.id()).unwrap();
    assert_eq!(broken.executable_path.as_deref(), Some("/bin/godot"));
    assert_eq!(broken.problem.as_deref(), Some("not found"));

    let forgotten = set_godot_executable(&db, working_godot, project.id(), "  ").unwrap();
    assert_eq!(forgotten.executable_path, None);
}
