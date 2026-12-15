use std::{path::Path, process::Command, time::Duration};

use agenthub_lib::{
    application::{
        commit_changes::{CommitError, CommitScope, commit_changes},
        create_agent::create_agent,
        create_project::create_project,
        team_choice::TeamChoice,
        work_items::{WorkItemDraft, create_work_item},
    },
    domain::{
        agent::{Agent, AgentProfile, Provider},
        project::Project,
        work_item::{WorkItem, WorkItemKind},
    },
    infrastructure::sqlite::SqliteDatabase,
    orchestration::{
        workflow_engine::{RunStatus, WorkRun, WorkRunRepository},
        workspace_manager::{CleanupOutcome, WorkspaceManager, shared_env, worktrees_disk_usage},
    },
};
use tempfile::TempDir;
use uuid::Uuid;

fn git(folder: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

struct Setup {
    _directory: TempDir,
    db: SqliteDatabase,
    project: Project,
    agent: Agent,
    item: WorkItem,
}

fn setup() -> Setup {
    let directory = tempfile::tempdir().unwrap();
    let db = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
    let path = directory.path().join("app");
    std::fs::create_dir(&path).unwrap();
    git(&path, &["init", "--quiet"]);
    std::fs::write(path.join("a.txt"), "one").unwrap();
    std::fs::write(path.join("export_presets.cfg"), "mine").unwrap();
    git(&path, &["add", "--all"]);
    git(&path, &["commit", "--quiet", "-m", "first"]);
    let project = create_project(
        &db,
        &db,
        "app",
        path,
        TeamChoice::New { name: "app".into() },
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
    let item = create_work_item(
        &db,
        project.id(),
        None,
        WorkItemDraft {
            kind: WorkItemKind::Task,
            title: "Task".into(),
            description: String::new(),
            parent_id: None,
            assignee_id: None,
        },
    )
    .unwrap();
    Setup {
        _directory: directory,
        db,
        project,
        agent,
        item,
    }
}

fn manager() -> WorkspaceManager {
    WorkspaceManager::with_first_delay(Duration::from_millis(1))
}

/// A run with its worktree provisioned and saved.
fn start_run(setup: &Setup) -> WorkRun {
    let id = Uuid::new_v4();
    let workspace = manager().provision(setup.project.path(), id).unwrap();
    let run = WorkRun {
        id,
        project_id: setup.project.id(),
        work_item_id: setup.item.id(),
        agent_id: setup.agent.id(),
        variant_label: None,
        branch_name: Some(workspace.branch),
        base_commit: Some(workspace.base_commit),
        worktree_path: Some(workspace.path),
        status: RunStatus::Running,
        fix_attempts: 0,
    };
    setup.db.save_run(&run).unwrap();
    run
}

#[test]
fn two_runs_do_not_see_each_others_changes() {
    let setup = setup();
    let first = start_run(&setup);
    let second = start_run(&setup);
    let (first_path, second_path) = (
        first.worktree_path.clone().unwrap(),
        second.worktree_path.clone().unwrap(),
    );

    std::fs::write(first_path.join("only-first.txt"), "x").unwrap();
    std::fs::write(first_path.join("a.txt"), "changed").unwrap();

    assert!(!second_path.join("only-first.txt").exists());
    assert_eq!(
        std::fs::read_to_string(second_path.join("a.txt")).unwrap(),
        "one"
    );
    assert_eq!(
        std::fs::read_to_string(setup.project.path().join("a.txt")).unwrap(),
        "one"
    );
    assert_eq!(git(setup.project.path(), &["status", "--porcelain"]), "");
    assert!(first_path.to_string_lossy().contains(".ah"));
    assert!(worktrees_disk_usage(setup.project.path()) > 0);
}

#[test]
fn cleanup_removes_the_worktree_and_forgives_one_deleted_by_hand() {
    let setup = setup();
    let run = start_run(&setup);
    let path = run.worktree_path.clone().unwrap();

    let outcome = manager()
        .cleanup_run(&setup.db, setup.project.path(), &run)
        .unwrap();
    assert_eq!(outcome, CleanupOutcome::Removed);
    assert!(!path.exists());
    assert_eq!(
        setup.db.find_run(run.id).unwrap().unwrap().worktree_path,
        None
    );

    let other = start_run(&setup);
    std::fs::remove_dir_all(other.worktree_path.as_ref().unwrap()).unwrap();
    let outcome = manager().cleanup(setup.project.path(), other.worktree_path.as_ref().unwrap());
    assert_eq!(outcome.unwrap(), CleanupOutcome::Removed);
    assert!(!git(setup.project.path(), &["worktree", "list"]).contains("run-"));
}

#[test]
fn the_next_boot_cleans_what_was_left_pending() {
    let setup = setup();
    let run = start_run(&setup);
    setup.db.mark_cleanup_pending(run.id).unwrap();

    assert_eq!(manager().sweep_pending_cleanups(&setup.db).unwrap(), 1);

    assert!(!run.worktree_path.as_ref().unwrap().exists());
    assert!(setup.db.runs_pending_cleanup().unwrap().is_empty());
}

#[test]
fn a_checkpoint_puts_the_files_back_and_leaves_a_note_for_the_next_turn() {
    let setup = setup();
    let run = start_run(&setup);
    let path = run.worktree_path.clone().unwrap();
    std::fs::write(path.join("a.txt"), "before").unwrap();
    std::fs::write(path.join("kept.txt"), "kept").unwrap();
    let checkpoint = manager()
        .checkpoint(&setup.db, &run, "before the turn")
        .unwrap();
    assert_eq!(checkpoint.step_index, 0);
    // The checkpoint changes neither the working tree nor the index.
    assert_eq!(git(&path, &["diff", "--cached", "--name-only"]), "");

    std::fs::write(path.join("a.txt"), "after").unwrap();
    std::fs::write(path.join("created-later.txt"), "x").unwrap();
    std::fs::remove_file(path.join("kept.txt")).unwrap();
    manager().restore(&setup.db, &run, &checkpoint).unwrap();

    assert_eq!(
        std::fs::read_to_string(path.join("a.txt")).unwrap(),
        "before"
    );
    assert_eq!(
        std::fs::read_to_string(path.join("kept.txt")).unwrap(),
        "kept"
    );
    assert!(!path.join("created-later.txt").exists());
    assert_eq!(git(&path, &["diff", "--cached", "--name-only"]), "");
    let note = setup.db.take_pending_note(run.id).unwrap().unwrap();
    assert!(note.contains("<checkpoint_restored>"));
    assert_eq!(setup.db.take_pending_note(run.id).unwrap(), None);

    let second = manager().checkpoint(&setup.db, &run, "next").unwrap();
    assert_eq!(second.step_index, 1);
    assert_eq!(setup.db.list_checkpoints(run.id).unwrap().len(), 2);
}

#[test]
fn a_tracked_protected_file_blocks_the_commit_in_a_worktree_and_in_the_project() {
    let setup = setup();
    setup
        .db
        .set_protected_paths(
            setup.project.id(),
            &["*.cfg".to_owned(), "secrets/".to_owned()],
        )
        .unwrap();
    let run = start_run(&setup);
    let path = run.worktree_path.clone().unwrap();
    std::fs::write(path.join("export_presets.cfg"), "agent edit").unwrap();
    std::fs::write(path.join("a.txt"), "ok").unwrap();

    let error = commit_changes(
        &setup.db,
        setup.project.id(),
        setup.project.path(),
        CommitScope::Run(run.id),
        "feat: x",
    )
    .unwrap_err();
    assert!(matches!(error, CommitError::ProtectedFiles(files) if files == ["export_presets.cfg"]));

    std::fs::write(
        setup.project.path().join("export_presets.cfg"),
        "owner edit",
    )
    .unwrap();
    std::fs::write(setup.project.path().join("a.txt"), "two").unwrap();
    let error = commit_changes(
        &setup.db,
        setup.project.id(),
        setup.project.path(),
        CommitScope::Files(vec!["a.txt".into(), "export_presets.cfg".into()]),
        "feat: x",
    )
    .unwrap_err();
    assert!(matches!(error, CommitError::ProtectedFiles(_)));
    assert_eq!(
        git(setup.project.path(), &["log", "--oneline"])
            .lines()
            .count(),
        1
    );

    // An untracked file that matches a pattern is not guarded: nothing of it is versioned.
    std::fs::create_dir(setup.project.path().join("secrets")).unwrap();
    std::fs::write(setup.project.path().join("secrets/key.txt"), "k").unwrap();
    commit_changes(
        &setup.db,
        setup.project.id(),
        setup.project.path(),
        CommitScope::Files(vec!["a.txt".into(), "secrets/key.txt".into()]),
        "feat: y",
    )
    .unwrap();
    assert_eq!(
        git(setup.project.path(), &["status", "--porcelain"]),
        "M export_presets.cfg"
    );
}

#[test]
fn committing_needs_a_scope_and_a_worktree_commits_only_its_own_changes() {
    let setup = setup();
    std::fs::write(setup.project.path().join("a.txt"), "owner work").unwrap();

    let none = commit_changes(
        &setup.db,
        setup.project.id(),
        setup.project.path(),
        CommitScope::Files(vec![]),
        "feat: x",
    );
    assert!(matches!(none, Err(CommitError::NoFilesChosen)));
    for bad in ["../outside", "/etc/passwd", "-rf", "C:\\x"] {
        let result = commit_changes(
            &setup.db,
            setup.project.id(),
            setup.project.path(),
            CommitScope::Files(vec![bad.into()]),
            "feat: x",
        );
        assert!(matches!(result, Err(CommitError::InvalidPath(_))), "{bad}");
    }

    let run = start_run(&setup);
    let path = run.worktree_path.clone().unwrap();
    std::fs::write(path.join("new.txt"), "agent").unwrap();
    commit_changes(
        &setup.db,
        setup.project.id(),
        setup.project.path(),
        CommitScope::Run(run.id),
        "feat: agent",
    )
    .unwrap();

    assert_eq!(
        git(&path, &["show", "--name-only", "--format=", "HEAD"]),
        "new.txt"
    );
    assert_eq!(
        git(setup.project.path(), &["status", "--porcelain"]),
        "M a.txt"
    );
}

#[test]
fn shares_the_cargo_target_only_with_rust_projects() {
    let directory = tempfile::tempdir().unwrap();
    assert!(shared_env(directory.path()).is_empty());
    std::fs::write(directory.path().join("Cargo.toml"), "").unwrap();
    let env = shared_env(directory.path());
    assert_eq!(env[0].0, "CARGO_TARGET_DIR");
}
