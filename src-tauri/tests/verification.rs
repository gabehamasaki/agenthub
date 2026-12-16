use std::{cell::Cell, fs};

use agenthub_lib::orchestration::{
    verification_runner::{Gate, GateRepository, Verification, VerificationOutcome, verify_run},
    workflow_engine::{AutonomyMode, RunStatus, WorkRunRepository},
};

mod common;
use common::{setup, start_run};

fn gate(name: &str, command: &str, required: bool) -> Gate {
    Gate {
        name: name.into(),
        command: command.into(),
        timeout_secs: 30,
        required,
    }
}

/// Portable: the same text runs under `sh` and under `cmd`.
const NEEDS_OK_FILE: &str = "node -e \"process.exit(require('fs').existsSync('ok.txt')?0:1)\"";

fn verification<'a>(
    setup: &'a common::Setup,
    run: &'a agenthub_lib::orchestration::workflow_engine::WorkRun,
    gates: Vec<Gate>,
    max_fix_attempts: u32,
) -> Verification<'a> {
    Verification {
        run,
        autonomy: AutonomyMode::Supervised,
        project_root: setup.project.path(),
        gates,
        max_fix_attempts,
        env: Vec::new(),
    }
}

#[tokio::test]
async fn a_failing_gate_is_fixed_by_the_agent_and_passes_on_the_next_try() {
    let setup = setup();
    let run = start_run(&setup);
    let folder = run.worktree_path.clone().unwrap();
    let told = Cell::new(String::new());

    let outcome = verify_run(
        &setup.db,
        verification(&setup, &run, vec![gate("check", NEEDS_OK_FILE, true)], 3),
        |feedback| {
            told.set(feedback);
            fs::write(folder.join("ok.txt"), "fixed").unwrap();
            async { Ok(()) }
        },
    )
    .await
    .unwrap();

    assert_eq!(outcome, VerificationOutcome::Passed);
    assert!(told.take().contains("Gate \"check\" failed"));
    let found = setup.db.find_run(run.id).unwrap().unwrap();
    assert_eq!(found.fix_attempts, 1);
    assert_eq!(found.status, RunStatus::Verifying);
    let executions = setup.db.list_executions(run.id).unwrap();
    assert_eq!(
        executions
            .iter()
            .map(|e| (e.attempt, e.exit_code))
            .collect::<Vec<_>>(),
        [(1, 1), (2, 0)]
    );
}

#[tokio::test]
async fn the_run_fails_when_the_fixes_run_out_and_the_log_stays_on_disk() {
    let setup = setup();
    let run = start_run(&setup);
    let noisy = "node -e \"for (let i = 0; i < 20000; i++) console.error('error: thing ' + i + ' broke'); process.exitCode = 1\"";
    let calls = Cell::new(0);

    let outcome = verify_run(
        &setup.db,
        verification(&setup, &run, vec![gate("lint", noisy, true)], 2),
        |feedback| {
            calls.set(calls.get() + 1);
            assert!(feedback.len() <= 8_192, "{}", feedback.len());
            async { Ok(()) }
        },
    )
    .await
    .unwrap();

    let VerificationOutcome::Failed { feedback } = outcome else {
        panic!("{outcome:?}")
    };
    assert_eq!(calls.get(), 2);
    assert!(feedback.len() <= 8_192);
    let found = setup.db.find_run(run.id).unwrap().unwrap();
    assert_eq!((found.status, found.fix_attempts), (RunStatus::Failed, 2));

    let executions = setup.db.list_executions(run.id).unwrap();
    assert_eq!(executions.len(), 3);
    let last = executions.last().unwrap();
    assert!(last.raw_bytes > 400_000 && last.compacted_bytes <= 8_192);
    let log = last.full_log_path.clone().unwrap();
    assert!(log.contains("lint-attempt-3.log") && feedback.contains(&log));
    assert!(
        fs::read_to_string(&log)
            .unwrap()
            .contains("thing 19999 broke")
    );
    // The logs never show up as the agent's changes.
    assert_eq!(
        common::git(setup.project.path(), &["status", "--porcelain"]),
        ""
    );
}

#[tokio::test]
async fn ask_mode_runs_no_gates() {
    let setup = setup();
    let run = start_run(&setup);
    let mut verification = verification(&setup, &run, vec![gate("check", NEEDS_OK_FILE, true)], 3);
    verification.autonomy = AutonomyMode::Ask;

    let outcome = verify_run(&setup.db, verification, |_| async { Ok(()) })
        .await
        .unwrap();

    assert_eq!(outcome, VerificationOutcome::Skipped);
    assert!(setup.db.list_executions(run.id).unwrap().is_empty());
}

#[tokio::test]
async fn a_gate_that_is_not_required_is_reported_but_lets_the_run_pass() {
    let setup = setup();
    let run = start_run(&setup);

    let outcome = verify_run(
        &setup.db,
        verification(
            &setup,
            &run,
            vec![gate("optional", NEEDS_OK_FILE, false)],
            3,
        ),
        |_| async { panic!("nothing to fix") },
    )
    .await
    .unwrap();

    assert_eq!(outcome, VerificationOutcome::Passed);
    assert_eq!(setup.db.list_executions(run.id).unwrap()[0].exit_code, 1);
}

#[tokio::test]
async fn a_gate_past_its_timeout_is_stopped_and_fails() {
    let setup = setup();
    let run = start_run(&setup);
    let mut slow = gate("slow", "node -e \"setTimeout(() => {}, 60000)\"", true);
    slow.timeout_secs = 1;

    let outcome = verify_run(
        &setup.db,
        verification(&setup, &run, vec![slow], 0),
        |_| async { Ok(()) },
    )
    .await
    .unwrap();

    let VerificationOutcome::Failed { feedback } = outcome else {
        panic!("{outcome:?}")
    };
    assert!(feedback.contains("stopped after 1s"));
    assert_eq!(setup.db.list_executions(run.id).unwrap()[0].exit_code, -1);
}

#[test]
fn the_gates_of_a_project_are_saved_in_order() {
    let setup = setup();
    let gates = vec![
        gate("typecheck", "pnpm tsc --noEmit", true),
        gate("test", "cargo test", false),
    ];
    setup
        .db
        .save_project_gates(setup.project.id(), &gates)
        .unwrap();
    assert_eq!(setup.db.project_gates(setup.project.id()).unwrap(), gates);
    setup
        .db
        .save_project_gates(setup.project.id(), &gates[1..])
        .unwrap();
    assert_eq!(
        setup.db.project_gates(setup.project.id()).unwrap(),
        gates[1..]
    );
}
