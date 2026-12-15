use agenthub_lib::{
    application::{
        create_project::create_project,
        plugins::{detect_plugins, list_plugins, set_plugin_enabled},
        team_choice::TeamChoice,
    },
    domain::{
        plugin::Plugin,
        project_skill::ProjectSkill,
        repositories::{PluginRepository, ProjectSkillRepository},
    },
    infrastructure::sqlite::SqliteDatabase,
};

#[test]
fn a_project_starts_with_every_plugin_off_and_keeps_what_was_turned_on() {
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
        list_plugins(&db, project.id()).unwrap(),
        vec![(Plugin::Godot, false)]
    );

    db.set_plugin_enabled(project.id(), Plugin::Godot, true)
        .unwrap();
    db.set_plugin_enabled(project.id(), Plugin::Godot, true)
        .unwrap();
    assert_eq!(
        list_plugins(&db, project.id()).unwrap(),
        vec![(Plugin::Godot, true)]
    );

    db.set_plugin_enabled(project.id(), Plugin::Godot, false)
        .unwrap();
    assert_eq!(
        list_plugins(&db, project.id()).unwrap(),
        vec![(Plugin::Godot, false)]
    );
}

#[test]
fn turns_a_found_plugin_on_once_and_keeps_it_off_after_the_owner_turns_it_off() {
    let directory = tempfile::tempdir().unwrap();
    let db = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
    let path = directory.path().join("game");
    std::fs::create_dir(&path).unwrap();
    let project = create_project(
        &db,
        &db,
        "Game",
        path.clone(),
        TeamChoice::New {
            name: "Game".into(),
        },
    )
    .unwrap();

    assert!(detect_plugins(&db, project.id(), &path).unwrap().is_empty());
    assert_eq!(
        list_plugins(&db, project.id()).unwrap(),
        vec![(Plugin::Godot, false)]
    );

    std::fs::write(path.join("project.godot"), "").unwrap();
    assert_eq!(
        detect_plugins(&db, project.id(), &path).unwrap(),
        vec![Plugin::Godot]
    );
    assert_eq!(
        list_plugins(&db, project.id()).unwrap(),
        vec![(Plugin::Godot, true)]
    );

    db.acknowledge_detection(project.id(), Plugin::Godot)
        .unwrap();
    db.set_plugin_enabled(project.id(), Plugin::Godot, false)
        .unwrap();
    assert!(detect_plugins(&db, project.id(), &path).unwrap().is_empty());
    assert_eq!(
        list_plugins(&db, project.id()).unwrap(),
        vec![(Plugin::Godot, false)]
    );
}

#[test]
fn the_skill_of_a_plugin_exists_only_while_it_is_on_and_keeps_what_the_owner_wrote() {
    let directory = tempfile::tempdir().unwrap();
    let db = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
    let path = directory.path().join("game");
    std::fs::create_dir(&path).unwrap();
    let project = create_project(
        &db,
        &db,
        "Game",
        path.clone(),
        TeamChoice::New {
            name: "Game".into(),
        },
    )
    .unwrap();
    let skill = || db.find_project_skill(project.id(), "godot").unwrap();

    assert!(skill().is_none());
    set_plugin_enabled(&db, project.id(), Plugin::Godot, true).unwrap();
    assert!(skill().unwrap().steps().contains("godot_scene_tree"));

    let custom = ProjectSkill::new(project.id(), "godot", "Do dono", "Passos do dono").unwrap();
    db.save_project_skill(&custom).unwrap();
    set_plugin_enabled(&db, project.id(), Plugin::Godot, true).unwrap();
    assert_eq!(skill().unwrap().steps(), "Passos do dono");

    set_plugin_enabled(&db, project.id(), Plugin::Godot, false).unwrap();
    assert!(skill().is_none());

    std::fs::write(path.join("project.godot"), "").unwrap();
    detect_plugins(&db, project.id(), &path).unwrap();
    assert!(skill().is_some());

    db.delete_project_skill(project.id(), "godot").unwrap();
    detect_plugins(&db, project.id(), &path).unwrap();
    assert!(skill().is_some());
}
