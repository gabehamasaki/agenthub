use std::{
    fs,
    future::Future,
    io::{self, Read},
    path::{Path, PathBuf},
    process::Stdio,
    thread,
    time::{Duration, Instant},
};

use uuid::Uuid;

use super::{
    output_compactor::{CompactOptions, LogProfile, compact_gate_output},
    workflow_engine::{AutonomyMode, RunStatus, WorkRun, WorkRunRepository},
    workspace_manager::{WorkspaceError, ignore_locally},
};
use crate::{
    domain::{project::ProjectId, repositories::RepositoryError},
    infrastructure::{plans::end_process_tree, process::windowless},
};

/// What goes back to the agent in one turn, whatever the number of failed gates.
const FEEDBACK_MAX_BYTES: usize = 8_192;
const MIN_GATE_FEEDBACK_BYTES: usize = 1_024;
const LOGS_FOLDER: &str = ".agenthub/logs/gates";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    pub name: String,
    pub command: String,
    pub timeout_secs: u32,
    /// A gate that is not required is reported but does not stop the run.
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateExecution {
    pub run_id: Uuid,
    pub gate_name: String,
    pub attempt: u32,
    pub exit_code: i32,
    pub duration_ms: i64,
    pub raw_bytes: i64,
    pub compacted_bytes: i64,
    /// What the agent was told.
    pub summary: String,
    pub full_log_path: Option<String>,
}

pub trait GateRepository {
    fn project_gates(&self, project_id: ProjectId) -> Result<Vec<Gate>, RepositoryError>;
    /// Replaces the gates of the project.
    fn save_project_gates(
        &self,
        project_id: ProjectId,
        gates: &[Gate],
    ) -> Result<(), RepositoryError>;
    fn record_execution(&self, execution: &GateExecution) -> Result<(), RepositoryError>;
    /// Oldest first.
    fn list_executions(&self, run_id: Uuid) -> Result<Vec<GateExecution>, RepositoryError>;
}

#[derive(Debug, thiserror::Error)]
pub enum VerificationError {
    #[error(transparent)]
    Storage(#[from] RepositoryError),
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    #[error("could not use the logs folder: {0}")]
    Logs(#[from] io::Error),
    #[error("the agent could not fix the failure: {0}")]
    Fix(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerificationOutcome {
    /// The mode `Ask` reads and never writes: there is nothing to verify.
    Skipped,
    Passed,
    /// The fixes ran out. `feedback` is what the last try told the agent.
    Failed {
        feedback: String,
    },
}

pub struct Verification<'a> {
    pub run: &'a WorkRun,
    pub autonomy: AutonomyMode,
    /// Where the logs go. The gates run in the run's worktree.
    pub project_root: &'a Path,
    pub gates: Vec<Gate>,
    pub max_fix_attempts: u32,
    pub env: Vec<(String, String)>,
}

/// Runs the gates, and while a required one fails tells the agent to fix it, up to
/// `max_fix_attempts` times; then the run is `Failed`. `fix` hands the compacted failure to the
/// agent and returns once its turn is over.
pub async fn verify_run<R, Fix, Done>(
    repository: &R,
    verification: Verification<'_>,
    mut fix: Fix,
) -> Result<VerificationOutcome, VerificationError>
where
    R: WorkRunRepository + GateRepository,
    Fix: FnMut(String) -> Done,
    Done: Future<Output = Result<(), String>>,
{
    let run = verification.run;
    if verification.autonomy == AutonomyMode::Ask || verification.gates.is_empty() {
        return Ok(match verification.autonomy {
            AutonomyMode::Ask => VerificationOutcome::Skipped,
            _ => VerificationOutcome::Passed,
        });
    }
    let folder = run
        .worktree_path
        .clone()
        .ok_or(WorkspaceError::NoWorkspace)?;
    let logs = verification
        .project_root
        .join(LOGS_FOLDER)
        .join(run.id.to_string());
    ignore_locally(verification.project_root, ".agenthub/logs/")?;
    fs::create_dir_all(&logs)?;

    repository.set_run_status(run.id, RunStatus::Verifying)?;
    let mut fixes = 0;
    loop {
        let attempt = fixes + 1;
        let results = run_gates(
            verification.gates.clone(),
            folder.clone(),
            logs.clone(),
            verification.env.clone(),
            attempt,
        )
        .await;
        let feedback = record_results(repository, run.id, results)?;
        let Some(feedback) = feedback else {
            return Ok(VerificationOutcome::Passed);
        };
        if fixes >= verification.max_fix_attempts {
            repository.set_run_status(run.id, RunStatus::Failed)?;
            return Ok(VerificationOutcome::Failed { feedback });
        }
        fixes += 1;
        repository.set_fix_attempts(run.id, fixes)?;
        repository.set_run_status(run.id, RunStatus::Running)?;
        if let Err(error) = fix(feedback).await {
            repository.set_run_status(run.id, RunStatus::Failed)?;
            return Err(VerificationError::Fix(error));
        }
        repository.set_run_status(run.id, RunStatus::Verifying)?;
    }
}

/// Saves what each gate did, and returns what the agent must be told when a required one failed.
fn record_results<R: GateRepository>(
    repository: &R,
    run_id: Uuid,
    results: Vec<GateResult>,
) -> Result<Option<String>, VerificationError> {
    let failed = results
        .iter()
        .filter(|result| result.blocks_the_run())
        .count();
    let share = (FEEDBACK_MAX_BYTES / failed.max(1)).max(MIN_GATE_FEEDBACK_BYTES);
    let mut feedback = Vec::new();
    for result in results {
        let heading = format!("Gate \"{}\" failed:\n", result.gate.name);
        let options = CompactOptions {
            // The heading and the blank line between gates count in what the agent receives.
            max_bytes: share.saturating_sub(heading.len() + 2),
            ..CompactOptions::new(LogProfile::detect(&result.gate.command))
        };
        let log_path = result
            .log_path
            .as_ref()
            .map(|path| path.to_string_lossy().into_owned());
        let compacted = compact_gate_output(
            result.exit_code,
            result.duration_ms,
            &result.stdout,
            &result.stderr,
            &options,
            log_path.as_deref(),
        );
        repository.record_execution(&GateExecution {
            run_id,
            gate_name: result.gate.name.clone(),
            attempt: result.attempt,
            exit_code: result.exit_code,
            duration_ms: result.duration_ms.cast_signed(),
            raw_bytes: compacted.raw_bytes.cast_signed() as i64,
            compacted_bytes: compacted.compacted_bytes.cast_signed() as i64,
            summary: compacted.summary.clone(),
            full_log_path: log_path,
        })?;
        if result.blocks_the_run() {
            feedback.push(format!("{heading}{}", compacted.summary));
        }
    }
    Ok((!feedback.is_empty()).then(|| feedback.join("\n\n")))
}

struct GateResult {
    gate: Gate,
    attempt: u32,
    exit_code: i32,
    duration_ms: u64,
    stdout: String,
    stderr: String,
    log_path: Option<PathBuf>,
}

impl GateResult {
    fn blocks_the_run(&self) -> bool {
        self.gate.required && self.exit_code != 0
    }
}

/// Every gate runs, so that one try tells the agent everything that is broken.
async fn run_gates(
    gates: Vec<Gate>,
    folder: PathBuf,
    logs: PathBuf,
    env: Vec<(String, String)>,
    attempt: u32,
) -> Vec<GateResult> {
    let work = move || {
        gates
            .into_iter()
            .map(|gate| run_gate(gate, &folder, &logs, &env, attempt))
            .collect()
    };
    tokio::task::spawn_blocking(work)
        .await
        .expect("a gate panicked")
}

fn run_gate(
    gate: Gate,
    folder: &Path,
    logs: &Path,
    env: &[(String, String)],
    attempt: u32,
) -> GateResult {
    let started = Instant::now();
    let (exit_code, stdout, stderr) = match execute(&gate, folder, env) {
        Ok(output) => output,
        Err(error) => (
            -1,
            String::new(),
            format!("could not start the gate: {error}"),
        ),
    };
    let duration_ms = started.elapsed().as_millis() as u64;
    let file = logs.join(format!("{}-attempt-{attempt}.log", file_safe(&gate.name)));
    let log = format!(
        "$ {}\n\n--- stdout ---\n{stdout}\n--- stderr ---\n{stderr}\n",
        gate.command
    );
    let log_path = fs::write(&file, log).ok().map(|()| file);
    GateResult {
        gate,
        attempt,
        exit_code,
        duration_ms,
        stdout,
        stderr,
        log_path,
    }
}

fn file_safe(name: &str) -> String {
    name.chars()
        .map(|character| {
            if character.is_alphanumeric() || character == '-' {
                character
            } else {
                '_'
            }
        })
        .collect()
}

/// A gate that outlives its timeout is killed with everything it started, and fails with -1.
fn execute(
    gate: &Gate,
    folder: &Path,
    env: &[(String, String)],
) -> io::Result<(i32, String, String)> {
    let mut command = shell(&gate.command);
    command
        .current_dir(folder)
        .envs(env.iter().map(|(key, value)| (key, value)))
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = command.spawn()?;
    let stdout = read_in_background(child.stdout.take());
    let stderr = read_in_background(child.stderr.take());

    let deadline = Instant::now() + Duration::from_secs(u64::from(gate.timeout_secs));
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            timed_out = true;
            let _ = end_process_tree(child.id());
            break child.wait()?;
        }
        thread::sleep(Duration::from_millis(25));
    };
    let stdout = stdout.join().unwrap_or_default();
    let mut stderr = stderr.join().unwrap_or_default();
    if timed_out {
        stderr.push_str(&format!(
            "\nerror: the gate was stopped after {}s\n",
            gate.timeout_secs
        ));
        return Ok((-1, stdout, stderr));
    }
    Ok((status.code().unwrap_or(-1), stdout, stderr))
}

fn read_in_background(pipe: Option<impl Read + Send + 'static>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

#[cfg(windows)]
fn shell(command: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;

    let mut shell = windowless("cmd");
    shell.arg("/C").raw_arg(command);
    shell
}

#[cfg(not(windows))]
fn shell(command: &str) -> std::process::Command {
    let mut shell = windowless("sh");
    shell.arg("-c").arg(command);
    shell
}
