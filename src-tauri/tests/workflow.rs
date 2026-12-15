use std::{collections::HashMap, fs};

use agenthub_lib::{
    application::work_items::{WorkItemDraft, create_work_item},
    domain::{
        repositories::WorkItemRepository,
        work_item::{WorkItem, WorkItemKind, WorkItemStatus},
    },
    orchestration::{
        dependency_graph::{
            AddDependencyError, Dependency, DependencyError, DependencyGraph, DependencyRepository,
            add_dependency,
        },
        merge_queue::{MergeOutcome, MergeSettings, advance_merge_queue},
        scheduler::ExecutionScheduler,
        verification_runner::Gate,
        workflow_engine::{
            AutonomyMode, NewRun, Reopen, RunStatus, WorkRun, WorkRunRepository, WorkflowEngine,
            WorkflowSettings,
        },
    },
};

mod common;
use common::{git, manager, setup};

const NOW: i64 = 1_000_000;

fn another_item(setup: &common::Setup) -> WorkItem {
    create_work_item(
        &setup.db,
        setup.project.id(),
        None,
        WorkItemDraft {
            kind: WorkItemKind::Task,
            title: "Other".into(),
            description: String::new(),
            parent_id: None,
            assignee_id: None,
        },
    )
    .unwrap()
}

fn start(setup: &common::Setup, item: &WorkItem, mode: AutonomyMode) -> WorkRun {
    setup.db.set_autonomy(item.id(), mode).unwrap();
    let workspaces = manager();
    let engine = WorkflowEngine {
        repository: &setup.db,
        workspaces: &workspaces,
    };
    engine
        .start_run(
            setup.project.path(),
            NewRun {
                project_id: setup.project.id(),
                work_item_id: item.id(),
                agent_id: setup.agent.id(),
            },
            NOW,
        )
        .unwrap()
}

fn gate(command: &str) -> Gate {
    Gate {
        name: "check".into(),
        command: command.into(),
        timeout_secs: 30,
        required: true,
    }
}

/// Portable: the same text runs under `sh` and under `cmd`.
const ALWAYS_PASSES: &str = "node -e \"process.exit(0)\"";
const ALWAYS_FAILS: &str = "node -e \"process.exit(1)\"";

fn settings<'a>(setup: &'a common::Setup, gates: Vec<Gate>) -> MergeSettings<'a> {
    MergeSettings {
        project_id: setup.project.id(),
        project_root: setup.project.path(),
        gates,
        env: Vec::new(),
    }
}

fn commit_in(run: &WorkRun, file: &str, content: &str) {
    let worktree = run.worktree_path.as_ref().unwrap();
    fs::write(worktree.join(file), content).unwrap();
    git(worktree, &["add", "--all"]);
    git(worktree, &["commit", "--quiet", "-m", "work"]);
}

#[test]
fn a_dependency_that_closes_a_cycle_is_refused_and_a_blocked_card_waits() {
    let setup = setup();
    let (first, second) = (setup.item.clone(), another_item(&setup));
    let project = setup.project.id();
    let edge = Dependency {
        item: second.id(),
        depends_on: first.id(),
    };
    add_dependency(&setup.db, project, edge).unwrap();

    let back = Dependency {
        item: first.id(),
        depends_on: second.id(),
    };
    let refused = add_dependency(&setup.db, project, back).unwrap_err();
    assert!(matches!(
        refused,
        AddDependencyError::Refused(DependencyError::Cycle)
    ));

    let graph = DependencyGraph::new(&setup.db.dependencies_of_project(project).unwrap());
    let statuses = HashMap::from([
        (first.id(), WorkItemStatus::InProgress),
        (second.id(), WorkItemStatus::Todo),
    ]);
    assert_eq!(graph.blockers(second.id(), &statuses), vec![first.id()]);
    let cards = [
        (first.id(), WorkItemStatus::Todo),
        (second.id(), WorkItemStatus::Todo),
    ];
    let scheduler = ExecutionScheduler {
        max_concurrent_runs: 2,
    };
    assert_eq!(scheduler.next_to_start(&graph, &cards, 0), vec![first.id()]);
}

#[test]
fn ask_makes_no_worktree_and_leaves_the_card_where_it_is() {
    let setup = setup();
    let run = start(&setup, &setup.item, AutonomyMode::Ask);
    assert_eq!(run.worktree_path, None);
    assert_eq!(run.branch_name, None);
    assert!(
        !setup.project.path().join(".ah").exists(),
        "no worktree folder"
    );

    let workspaces = manager();
    let engine = WorkflowEngine {
        repository: &setup.db,
        workspaces: &workspaces,
    };
    engine.finish_ask(run.id).unwrap();

    let found = setup.db.find_run(run.id).unwrap().unwrap();
    assert_eq!(found.status, RunStatus::Completed);
    let card = setup.db.find_work_item(setup.item.id()).unwrap().unwrap();
    assert_eq!(card.status(), setup.item.status());
}

#[test]
fn a_failed_run_reopens_in_the_same_worktree_or_in_a_new_one() {
    let setup = setup();
    let run = start(&setup, &setup.item, AutonomyMode::Supervised);
    let old_path = run.worktree_path.clone().unwrap();
    fs::write(old_path.join("wip.txt"), "half done").unwrap();
    setup.db.set_fix_attempts(run.id, 3).unwrap();
    setup.db.set_run_status(run.id, RunStatus::Failed).unwrap();

    let workspaces = manager();
    let engine = WorkflowEngine {
        repository: &setup.db,
        workspaces: &workspaces,
    };
    let same = engine
        .reopen(setup.project.path(), run.id, Reopen::SameWorktree, NOW)
        .unwrap();
    assert_eq!(same.status, RunStatus::Running);
    assert_eq!(same.fix_attempts, 0);
    assert_eq!(same.worktree_path.as_ref(), Some(&old_path));
    assert!(old_path.join("wip.txt").exists());

    assert!(
        engine
            .reopen(setup.project.path(), run.id, Reopen::SameWorktree, NOW)
            .is_err(),
        "only a failed run reopens"
    );

    setup.db.set_run_status(run.id, RunStatus::Failed).unwrap();
    let fresh = engine
        .reopen(setup.project.path(), run.id, Reopen::FreshWorktree, NOW)
        .unwrap();
    assert!(
        !fresh
            .worktree_path
            .as_ref()
            .unwrap()
            .join("wip.txt")
            .exists()
    );
    assert_eq!(fresh.status, RunStatus::Running);
}

#[test]
fn a_run_that_went_quiet_fails_and_one_that_is_active_does_not() {
    let setup = setup();
    let quiet = start(&setup, &setup.item, AutonomyMode::Supervised);
    let busy = start(&setup, &another_item(&setup), AutonomyMode::Supervised);
    setup.db.touch_run(busy.id, NOW + 500).unwrap();

    let workspaces = manager();
    let engine = WorkflowEngine {
        repository: &setup.db,
        workspaces: &workspaces,
    };
    let stalled = engine
        .fail_stalled_runs(setup.project.id(), NOW + 600, 300)
        .unwrap();
    assert_eq!(stalled.len(), 1);
    assert_eq!(stalled[0].id, quiet.id);
    let status = |run: &WorkRun| setup.db.find_run(run.id).unwrap().unwrap().status;
    assert_eq!(status(&quiet), RunStatus::Failed);
    assert_eq!(status(&busy), RunStatus::Running);
}

#[test]
fn a_verified_autonomous_run_merges_by_itself_only_when_the_project_opted_in() {
    let setup = setup();
    let run = start(&setup, &setup.item, AutonomyMode::Autonomous);
    let workspaces = manager();
    let engine = WorkflowEngine {
        repository: &setup.db,
        workspaces: &workspaces,
    };

    // Off by default: a person decides.
    assert!(!setup.db.auto_merge_enabled(setup.project.id()).unwrap());
    let routed = engine.route_verified_run(run.id, NOW).unwrap();
    assert_eq!(routed, RunStatus::AwaitingReview);

    setup
        .db
        .set_auto_merge_enabled(setup.project.id(), true)
        .unwrap();
    let routed = engine.route_verified_run(run.id, NOW).unwrap();
    assert_eq!(routed, RunStatus::MergeQueued);
}

#[tokio::test]
async fn the_queue_rebases_runs_the_gates_and_fast_forwards_the_project() {
    let setup = setup();
    let first = start(&setup, &setup.item, AutonomyMode::Supervised);
    let second = start(&setup, &another_item(&setup), AutonomyMode::Supervised);
    commit_in(&first, "first.txt", "1");
    commit_in(&second, "second.txt", "2");
    let workspaces = manager();
    let engine = WorkflowEngine {
        repository: &setup.db,
        workspaces: &workspaces,
    };
    for run in [&first, &second] {
        setup
            .db
            .set_run_status(run.id, RunStatus::AwaitingReview)
            .unwrap();
    }
    engine.approve_merge(first.id, NOW).unwrap();
    engine.approve_merge(second.id, NOW + 1).unwrap();

    let gates = || vec![gate(ALWAYS_PASSES)];
    let outcome = advance_merge_queue(&setup.db, &workspaces, settings(&setup, gates()))
        .await
        .unwrap();
    assert_eq!(outcome, MergeOutcome::Merged);
    let outcome = advance_merge_queue(&setup.db, &workspaces, settings(&setup, gates()))
        .await
        .unwrap();
    assert_eq!(outcome, MergeOutcome::Merged);
    let outcome = advance_merge_queue(&setup.db, &workspaces, settings(&setup, gates()))
        .await
        .unwrap();
    assert_eq!(outcome, MergeOutcome::Idle);

    let root = setup.project.path();
    assert!(root.join("first.txt").exists() && root.join("second.txt").exists());
    assert_eq!(git(root, &["status", "--porcelain"]), "");
    let history = git(root, &["log", "--format=%s"]);
    assert_eq!(history.lines().count(), 3, "linear: {history}");
    let card = setup.db.find_work_item(setup.item.id()).unwrap().unwrap();
    assert_eq!(card.status(), WorkItemStatus::Done);
    assert_eq!(
        setup.db.find_run(first.id).unwrap().unwrap().status,
        RunStatus::Completed
    );
}

#[tokio::test]
async fn a_conflict_pauses_the_run_and_a_gate_that_fails_sends_the_card_back() {
    let setup = setup();
    let workspaces = manager();
    let engine = WorkflowEngine {
        repository: &setup.db,
        workspaces: &workspaces,
    };

    let clash = start(&setup, &setup.item, AutonomyMode::Supervised);
    commit_in(&clash, "a.txt", "from the run");
    let root = setup.project.path();
    fs::write(root.join("a.txt"), "from the project").unwrap();
    git(root, &["commit", "--quiet", "-am", "project moved"]);
    setup
        .db
        .set_run_status(clash.id, RunStatus::AwaitingReview)
        .unwrap();
    engine.approve_merge(clash.id, NOW).unwrap();

    let outcome = advance_merge_queue(&setup.db, &workspaces, settings(&setup, vec![]))
        .await
        .unwrap();
    assert_eq!(
        outcome,
        MergeOutcome::Conflict {
            files: vec!["a.txt".into()]
        }
    );
    assert_eq!(
        setup.db.find_run(clash.id).unwrap().unwrap().status,
        RunStatus::Conflict
    );
    assert_eq!(
        fs::read_to_string(root.join("a.txt")).unwrap(),
        "from the project"
    );

    let other = another_item(&setup);
    let broken = start(&setup, &other, AutonomyMode::Supervised);
    commit_in(&broken, "b.txt", "x");
    let mut card = setup.db.find_work_item(other.id()).unwrap().unwrap();
    card.move_to(WorkItemStatus::ReadyToDeploy);
    setup.db.save_work_item(&card).unwrap();
    setup
        .db
        .set_run_status(broken.id, RunStatus::AwaitingReview)
        .unwrap();
    engine.approve_merge(broken.id, NOW).unwrap();

    let outcome = advance_merge_queue(
        &setup.db,
        &workspaces,
        settings(&setup, vec![gate(ALWAYS_FAILS)]),
    )
    .await
    .unwrap();
    assert!(matches!(outcome, MergeOutcome::GateFailed { .. }));
    assert!(!root.join("b.txt").exists(), "nothing reached the project");
    assert_eq!(
        setup.db.find_run(broken.id).unwrap().unwrap().status,
        RunStatus::Failed
    );
    let card = setup.db.find_work_item(other.id()).unwrap().unwrap();
    assert_eq!(card.status(), WorkItemStatus::InProgress);
}
