#![allow(dead_code)]

use std::{path::Path, process::Command, time::Duration};

use agenthub_lib::{
    application::{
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
        workspace_manager::WorkspaceManager,
    },
};
use tempfile::TempDir;
use uuid::Uuid;

pub fn git(folder: &Path, args: &[&str]) -> String {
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

pub struct Setup {
    pub _directory: TempDir,
    pub db: SqliteDatabase,
    pub project: Project,
    pub agent: Agent,
    pub item: WorkItem,
}

pub fn setup() -> Setup {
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

pub fn manager() -> WorkspaceManager {
    WorkspaceManager::with_first_delay(Duration::from_millis(1))
}

/// A run with its worktree provisioned and saved.
pub fn start_run(setup: &Setup) -> WorkRun {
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
