use std::{path::Path, time::Duration};

use agenthub_lib::{
    application::{
        create_project::create_project,
        godot::{
            GodotError, SceneRequest, godot_status, import_assets, run_scene, run_tests,
            scene_tree, set_godot_executable,
        },
        ports::{GodotOutput, GodotRun, GodotRunner},
        team_choice::TeamChoice,
    },
    domain::{
        plugin::Plugin,
        project::Project,
        repositories::{GodotSettingsRepository, PluginRepository},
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

/// Fails the scenes that have `broken` in the name, and logs an error for `noisy` ones.
struct FakeGodot;

impl GodotRunner for FakeGodot {
    fn run(&self, run: &GodotRun) -> Result<GodotOutput, String> {
        let (exit_code, log) = match run.arguments[0].as_str() {
            scene if scene.contains("broken") => {
                (Some(1), "ERROR: boom\n   at: a (res://a.gd:1)\n")
            }
            scene if scene.contains("noisy") => (Some(0), "SCRIPT ERROR: hidden\n"),
            _ => (Some(0), "all fine\n"),
        };
        Ok(GodotOutput {
            exit_code,
            timed_out: false,
            took: Duration::from_millis(1500),
            log: log.into(),
        })
    }
}

fn godot_game(
    plugin_on: bool,
    executable: Option<&str>,
) -> (tempfile::TempDir, SqliteDatabase, Project) {
    let directory = tempfile::tempdir().unwrap();
    let db = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
    let path = directory.path().join("game");
    std::fs::create_dir_all(path.join("tests/nested")).unwrap();
    std::fs::write(path.join("project.godot"), "").unwrap();
    for scene in [
        "tests/ok.tscn",
        "tests/broken.tscn",
        "tests/nested/noisy.tscn",
    ] {
        std::fs::write(path.join(scene), "").unwrap();
    }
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
    db.set_plugin_enabled(project.id(), Plugin::Godot, plugin_on)
        .unwrap();
    db.set_godot_executable(project.id(), executable).unwrap();
    (directory, db, project)
}

#[test]
fn the_godot_tools_refuse_until_the_plugin_is_on_and_the_path_is_saved() {
    let request = SceneRequest {
        scene: "tests/ok.tscn",
        frames: None,
        timeout_seconds: None,
    };

    let (_dir, db, project) = godot_game(false, Some("/bin/godot"));
    assert!(
        run_scene(&db, &FakeGodot, &project, &request)
            .unwrap_err()
            .contains("plugin is off")
    );

    let (_dir, db, project) = godot_game(true, None);
    assert!(
        run_scene(&db, &FakeGodot, &project, &request)
            .unwrap_err()
            .contains("where Godot is")
    );
}

#[test]
fn runs_a_scene_and_summarizes_what_went_wrong() {
    let (_dir, db, project) = godot_game(true, Some("/bin/godot"));
    let run = |scene| {
        let request = SceneRequest {
            scene,
            frames: None,
            timeout_seconds: None,
        };
        run_scene(&db, &FakeGodot, &project, &request).unwrap()
    };

    assert_eq!(run("tests/ok.tscn"), "res://tests/ok.tscn: ok in 1.5s");
    let broken = run("res://tests/broken.tscn");
    assert!(broken.contains("FAILED, exit code 1"), "{broken}");
    assert!(
        broken.contains("ERROR: boom | at: a (res://a.gd:1)"),
        "{broken}"
    );
    assert!(run("tests/noisy.tscn").contains("exit 0 but 1 error(s)"));
}

#[test]
fn runs_every_scene_of_the_tests_folder() {
    let (_dir, db, project) = godot_game(true, Some("/bin/godot"));
    let report = run_tests(&db, &FakeGodot, &project, None, None, None).unwrap();

    assert!(report.starts_with("1 of 3 scenes passed."), "{report}");
    assert!(report.contains("res://tests/nested/noisy.tscn: FAILED"));
    assert!(report.contains("res://tests/ok.tscn: ok"));
    assert!(
        run_tests(&db, &FakeGodot, &project, Some("nothing"), None, None)
            .unwrap_err()
            .contains("no .tscn")
    );
}

#[cfg(unix)]
#[test]
fn the_real_runner_reads_the_log_and_kills_a_godot_that_does_not_quit() {
    use agenthub_lib::infrastructure::godot::GodotProcess;
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let script = directory.path().join("godot");
    std::fs::write(&script, "#!/bin/sh\necho \"ERROR: out\"\necho \"WARNING: err\" >&2\nif [ \"$4\" = res://hang.tscn ]; then exec sleep 30; fi\nexit 3\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let run = |scene: &str, timeout| GodotRun {
        executable: script.clone(),
        project_directory: directory.path().to_path_buf(),
        arguments: vec![scene.into(), "--quit-after".into(), "5".into()],
        timeout,
    };

    let done = GodotProcess
        .run(&run("res://a.tscn", Duration::from_secs(10)))
        .unwrap();
    assert_eq!(done.exit_code, Some(3));
    assert!(done.log.contains("ERROR: out") && done.log.contains("WARNING: err"));

    let hung = GodotProcess
        .run(&run("res://hang.tscn", Duration::from_millis(300)))
        .unwrap();
    assert!(hung.timed_out);
    assert_eq!(hung.exit_code, None);
}

#[test]
fn reads_the_tree_of_a_scene_without_running_godot() {
    let (_dir, db, project) = godot_game(true, None);
    let scene = project.path().join("tests/ok.tscn");
    std::fs::write(
        &scene,
        "[gd_scene format=3]\n\n[node name=\"Main\" type=\"Node2D\"]\n\n[node name=\"Hero\" type=\"Sprite2D\" parent=\".\"]\nz_index = 2\n",
    )
    .unwrap();

    let tree = scene_tree(&db, &project, "tests/ok.tscn", None).unwrap();
    assert!(
        tree.contains("2 nodes") && tree.contains("  Hero (Sprite2D)"),
        "{tree}"
    );
    let hero = scene_tree(&db, &project, "res://tests/ok.tscn", Some("Hero")).unwrap();
    assert!(hero.contains("z_index = 2"), "{hero}");
    assert!(scene_tree(&db, &project, "tests/ok.png", None).is_err());

    let (_dir, db, project) = godot_game(false, None);
    assert!(
        scene_tree(&db, &project, "tests/ok.tscn", None)
            .unwrap_err()
            .contains("plugin is off")
    );
}

#[test]
fn imports_the_assets_and_reports_the_errors_of_the_import() {
    struct ImportingGodot;
    impl GodotRunner for ImportingGodot {
        fn run(&self, run: &GodotRun) -> Result<GodotOutput, String> {
            assert_eq!(run.arguments, ["--import"]);
            Ok(GodotOutput {
                exit_code: Some(0),
                timed_out: false,
                took: Duration::from_secs(4),
                log: "ERROR: Failed loading resource: res://a.png\n".into(),
            })
        }
    }

    let (_dir, db, project) = godot_game(true, Some("/bin/godot"));
    let report = import_assets(&db, &ImportingGodot, &project, None).unwrap();
    assert!(
        report.starts_with("import: FAILED, exit 0 but 1 error(s)"),
        "{report}"
    );
    assert!(report.contains("Failed loading resource: res://a.png"));
}
