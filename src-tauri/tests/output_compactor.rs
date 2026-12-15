use agenthub_lib::orchestration::output_compactor::{
    CompactOptions, CompactedOutput, LogProfile, compact_gate_output,
};

const CARGO_TEST_FAILURES: &str = include_str!("fixtures/gates/cargo_test_failures.txt");
const CARGO_COMPILE_ERRORS: &str = include_str!("fixtures/gates/cargo_compile_errors.txt");
const CARGO_REPEATED: &str = include_str!("fixtures/gates/cargo_repeated_errors.txt");
const TSC_ERRORS: &str = include_str!("fixtures/gates/tsc_errors.txt");
const GODOT_FAILURE: &str = include_str!("fixtures/gates/godot_headless_failure.txt");
const LOG: &str = ".agenthub/logs/gates/run/test-attempt-1.log";

fn compact(profile: LogProfile, exit_code: i32, output: &str) -> CompactedOutput {
    compact_gate_output(
        exit_code,
        1500,
        output,
        "",
        &CompactOptions::new(profile),
        Some(LOG),
    )
}

#[test]
fn a_cargo_test_failure_keeps_the_panics_and_the_count() {
    let out = compact(LogProfile::Cargo, 101, CARGO_TEST_FAILURES);
    assert!(out.summary.contains("---- tests::breaks stdout ----"));
    assert!(out.summary.contains("sum was wrong"));
    assert!(out.summary.contains("index out of bounds"));
    assert!(
        out.summary
            .contains("test result: FAILED. 1 passed; 2 failed")
    );
    assert!(!out.summary.contains("\u{1b}"));
    assert!(!out.summary.contains("Compiling"));
    assert!(out.summary.ends_with(&format!("Full log: {LOG}")));
}

#[test]
fn compiler_errors_are_shown_once_each_with_their_location() {
    let out = compact(LogProfile::Cargo, 101, CARGO_COMPILE_ERRORS);
    assert!(out.summary.contains("error[E0308]: mismatched types"));
    assert!(out.summary.contains("src/lib.rs"));
    assert!(out.compacted_bytes <= out.raw_bytes);
}

#[test]
fn the_same_error_in_twelve_places_is_shown_once_with_a_count() {
    let out = compact(LogProfile::Cargo, 101, CARGO_REPEATED);
    assert_eq!(
        out.summary.matches("expected `i32`, found `&str`").count(),
        1
    );
    assert!(out.summary.contains("(+11 identical)"), "{}", out.summary);
}

#[test]
fn tsc_keeps_the_diagnostics_and_drops_the_colors() {
    let out = compact(LogProfile::NodeTs, 2, TSC_ERRORS);
    assert!(out.summary.contains("a.ts:1:7 - error TS2322"));
    assert!(out.summary.contains("Property 'foo' does not exist"));
    assert!(!out.summary.contains("\u{1b}"));
}

#[test]
fn godot_drops_the_loading_noise_and_keeps_script_errors_and_the_summary() {
    let out = compact(LogProfile::Godot, 1, GODOT_FAILURE);
    assert!(!out.summary.contains("Loading resource"));
    assert!(out.summary.contains("SCRIPT ERROR: Parse Error"));
    assert!(
        out.summary
            .contains("at: GDScript::reload (res://scripts/player.gd:14)")
    );
    assert!(
        out.summary
            .contains("test_walk ... FAILED: expected 5, got 3")
    );
    assert!(out.summary.contains("Tests: 3 run, 2 passed, 1 failed"));
}

#[test]
fn a_pass_is_one_line_and_a_summary() {
    let output = "running 2 tests\n\u{1b}[32mok\u{1b}[0m\ntest result: ok. 2 passed; 0 failed; 0 ignored\n\
                  running 3 tests\ntest result: ok. 3 passed; 0 failed; 0 ignored\n";
    let out = compact(LogProfile::Cargo, 0, output);
    assert_eq!(out.summary, "PASS (1500ms)\n5 passed, 0 failed");
}

#[test]
fn progress_bars_keep_only_their_last_state() {
    let output = "downloading 10%\rdownloading 60%\rdownloading 100%\nERROR boom\n";
    let out = compact(LogProfile::Generic, 1, output);
    assert!(out.summary.contains("downloading 100%"));
    assert!(!out.summary.contains("60%"));
}

#[test]
fn what_comes_back_never_passes_the_limit_and_points_to_the_full_log() {
    let noisy: String = (0..5_000)
        .map(|n| format!("error: thing {n} went wrong badly\n"))
        .collect();
    let out = compact(LogProfile::Generic, 1, &noisy);
    assert!(out.summary.len() <= 8_192);
    assert!(out.truncated);
    assert!(out.summary.ends_with(&format!("Full log: {LOG}")));
    assert!(out.raw_bytes > 100_000);

    let tight = CompactOptions {
        max_bytes: 300,
        ..CompactOptions::new(LogProfile::Generic)
    };
    let out = compact_gate_output(1, 1, &noisy, "", &tight, Some(LOG));
    assert!(out.summary.len() <= 300);
}

#[test]
fn without_a_known_failure_shape_the_tail_is_kept() {
    let output: String = (0..100).map(|n| format!("line {n}\n")).collect();
    let out = compact(LogProfile::Generic, 3, &output);
    assert!(out.summary.contains("line 99"));
    assert!(!out.summary.contains("line 10\n"));
}

#[test]
fn the_profile_follows_the_command() {
    assert_eq!(LogProfile::detect("cargo test --all"), LogProfile::Cargo);
    assert_eq!(LogProfile::detect("pnpm tsc --noEmit"), LogProfile::NodeTs);
    assert_eq!(
        LogProfile::detect("godot --headless -s tests.gd"),
        LogProfile::Godot
    );
    assert_eq!(LogProfile::detect("make check"), LogProfile::Generic);
}
