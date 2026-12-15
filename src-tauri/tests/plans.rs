//! Talks to a fake CLI (`tests/fixtures/fake-plan-cli.mjs`) over real pipes. Needs Node.

use std::{
    fs,
    path::{Path, PathBuf},
};

use agenthub_lib::{
    application::ports::{
        LoginError, Model, ModelCatalog, PlanAccounts, PlanLimit, PlanWindow, RuntimeError,
    },
    domain::agent::Provider,
    infrastructure::{
        models::{CachedModels, CliModels},
        plans::CliPlans,
        sqlite::SqliteDatabase,
    },
};
use tempfile::TempDir;

fn setup(logged_out: bool) -> (TempDir, CliPlans) {
    let directory = tempfile::tempdir().unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-plan-cli.mjs");
    let program = directory.path().join("cli.mjs");
    // A link, since Linux may refuse to run a file that was just written.
    #[cfg(unix)]
    std::os::unix::fs::symlink(fixture, program).unwrap();
    #[cfg(windows)]
    fs::copy(fixture, program).unwrap();
    // Like the npm shims of the CLIs, found by the name without the extension.
    // On Windows, `cargo test` may make PATH too long for `cmd` to find Node: run the test's
    // executable directly.
    let shim = "@node \"%~dp0cli.mjs\" %*\r\n";
    fs::write(directory.path().join("cli.cmd"), shim).unwrap();
    if logged_out {
        fs::write(directory.path().join("logged-out"), "").unwrap();
    }
    let program = cli(directory.path());
    (directory, CliPlans::new(program.clone(), program))
}

fn cli(directory: &Path) -> PathBuf {
    match cfg!(windows) {
        true => directory.join("cli"),
        false => directory.join("cli.mjs"),
    }
}

fn limit(group: Option<&str>, window: PlanWindow, used: f64, resets_at: Option<&str>) -> PlanLimit {
    PlanLimit {
        group: group.map(Into::into),
        window,
        used_percent: used,
        resets_at: resets_at.map(Into::into),
    }
}

#[tokio::test]
async fn reads_the_limits_of_both_clis() {
    let (_directory, plans) = setup(false);

    let reset = Some("2026-12-14T18:20:00.000Z");
    assert_eq!(
        plans.limits(Provider::Claude).await.unwrap(),
        [
            limit(None, PlanWindow::FiveHours, 42.2, reset),
            limit(None, PlanWindow::Weekly, 0.0, reset),
            limit(Some("Opus"), PlanWindow::Weekly, 7.0, reset),
        ]
    );
    let reset = Some("2026-12-20T13:55:25Z");
    assert_eq!(
        plans.limits(Provider::Antigravity).await.unwrap(),
        [
            limit(Some("Gemini Models"), PlanWindow::Weekly, 75.0, reset),
            limit(Some("Gemini Models"), PlanWindow::FiveHours, 0.0, None),
            limit(
                Some("Claude and GPT models"),
                PlanWindow::Weekly,
                100.0,
                reset
            ),
        ]
    );
}

#[tokio::test]
async fn logs_in_with_the_link_and_the_code() {
    for provider in [Provider::Claude, Provider::Antigravity] {
        let (_directory, plans) = setup(true);
        assert!(matches!(
            plans.limits(provider).await,
            Err(RuntimeError::LoginRequired)
        ));

        let link = plans.start_login(provider).await.unwrap();
        assert!(link.starts_with("https://example.com/login"), "{link}");
        plans.finish_login(provider, " good-code\n").await.unwrap();
        assert!(!plans.limits(provider).await.unwrap().is_empty());
    }
}

#[tokio::test]
async fn a_rejected_code_needs_a_new_link() {
    let (_directory, plans) = setup(true);
    for code in ["wrong", "incomplete"] {
        plans.start_login(Provider::Claude).await.unwrap();
        let rejected = plans.finish_login(Provider::Claude, code).await;
        assert!(matches!(rejected, Err(LoginError::Rejected)));
    }
    assert!(matches!(
        plans.finish_login(Provider::Claude, "good-code").await,
        Err(LoginError::NotStarted)
    ));
}

#[tokio::test]
async fn reports_a_missing_cli() {
    let plans = CliPlans::new("/nowhere/claude".into(), "/nowhere/agy".into());
    assert!(matches!(
        plans.limits(Provider::Claude).await,
        Err(RuntimeError::ProgramNotFound(_))
    ));
}

#[cfg(unix)]
#[tokio::test]
async fn keeps_one_claude_open_and_replaces_it_when_it_dies() {
    let (directory, plans) = setup(false);
    let pids = || fs::read_to_string(directory.path().join("pids")).unwrap();
    let is_running = |pid: &str| {
        fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|command| !command.is_empty())
    };
    plans.limits(Provider::Claude).await.unwrap();
    plans.clone().limits(Provider::Claude).await.unwrap();
    assert_eq!(pids().lines().count(), 1);

    let killed = std::process::Command::new("kill")
        .arg(pids().trim())
        .status();
    assert!(killed.unwrap().success());
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    plans.limits(Provider::Claude).await.unwrap();
    assert_eq!(pids().lines().count(), 2);

    plans.shut_down().await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert!(!is_running(pids().lines().last().unwrap()));
}

#[tokio::test]
async fn lists_the_models_of_both_clis_with_their_efforts() {
    let (directory, _) = setup(false);
    let program = cli(directory.path());
    let models = CliModels::new(program.clone(), program);
    let summary = async |provider| -> Vec<String> {
        let models = models.list(provider).await.unwrap();
        let describe = |model: Model| {
            let efforts: Vec<_> = model.efforts.into_iter().map(|effort| effort.id).collect();
            format!("{}|{}|{}", model.id, model.name, efforts.join(","))
        };
        models.into_iter().map(describe).collect()
    };
    assert_eq!(
        summary(Provider::Claude).await,
        ["opus|OPUS|low,max", "haiku|HAIKU|"]
    );
    assert_eq!(
        summary(Provider::Antigravity).await,
        [
            "gemini-neon|Gemini Neon|low,high",
            "gemini-maestro|Gemini Maestro (Argon)|"
        ]
    );
}

#[tokio::test]
async fn keeps_the_models_and_asks_the_cli_again_only_to_see_changes() {
    let (directory, _) = setup(false);
    let program = cli(directory.path());
    let db = std::sync::Arc::new(SqliteDatabase::open(&directory.path().join("db")).unwrap());
    let models = CachedModels::new(CliModels::new(program.clone(), program), db.clone());
    let ids = |models: Vec<Model>| -> Vec<String> { models.into_iter().map(|m| m.id).collect() };

    let listed = ModelCatalog::list(&models, Provider::Claude).await.unwrap();
    assert_eq!(ids(listed), ["opus", "haiku"]);
    assert_eq!(models.refresh(Provider::Claude).await.unwrap(), None);

    db.keep_models(Provider::Claude, &[]).unwrap();
    let changed = models.refresh(Provider::Claude).await.unwrap().unwrap();
    assert_eq!(ids(changed), ["opus", "haiku"]);

    let missing = directory.path().join("no-such-cli");
    let offline = CachedModels::new(CliModels::new(missing.clone(), missing), db);
    let kept = ModelCatalog::list(&offline, Provider::Claude)
        .await
        .unwrap();
    assert_eq!(ids(kept), ["opus", "haiku"]);
    assert!(matches!(
        ModelCatalog::list(&offline, Provider::Antigravity).await,
        Err(RuntimeError::ProgramNotFound(_))
    ));
}

#[cfg(unix)]
#[tokio::test]
async fn an_unfinished_login_leaves_no_process_behind() {
    let (directory, plans) = setup(true);
    let helper_is_running = || {
        let pid = fs::read_to_string(directory.path().join("helper-pid")).unwrap();
        // A killed process may remain as a zombie, which has no command line.
        fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|command| !command.is_empty())
    };
    plans.start_login(Provider::Claude).await.unwrap();
    assert!(helper_is_running());
    plans.shut_down().await;
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    assert!(!helper_is_running());

    plans.start_login(Provider::Claude).await.unwrap();
    assert!(helper_is_running());
    let rejected = plans.finish_login(Provider::Claude, "incomplete").await;
    assert!(rejected.is_err());
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    assert!(!helper_is_running());
}
