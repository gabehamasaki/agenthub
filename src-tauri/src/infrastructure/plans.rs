//! Reads plan limits and logs in through the CLIs. See `docs/acp-findings.md`.

use std::{
    collections::HashMap,
    io,
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
    time::Duration,
};

use agent_client_protocol::{
    AcpAgent, AcpAgentConfig, Agent, Client, Error,
    schema::ProtocolVersion,
    v1::{ConnectionTo, schema as acp},
};
use serde::Deserialize;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, ChildStdout, Command},
    sync::{Mutex, mpsc, oneshot},
    time::{sleep, timeout},
};
use tokio_util::task::AbortOnDropHandle;

use super::{
    acp::{find_program, runtime_error},
    process::windowless,
};
use crate::{
    application::ports::{LoginError, PlanAccounts, PlanLimit, PlanWindow, RuntimeError},
    domain::agent::Provider,
};

const READ_TIMEOUT: Duration = Duration::from_secs(30);
const QUOTA_REFRESH_TIME: Duration = Duration::from_secs(2);
const LOGIN_LINK_TIMEOUT: Duration = Duration::from_secs(20);
const LOGIN_CODE_TIMEOUT: Duration = Duration::from_secs(60);
const COMPLAINT_GRACE_PERIOD: Duration = Duration::from_secs(3);

/// Clones share the open login and the connection to Claude.
#[derive(Clone)]
pub struct CliPlans {
    claude: PathBuf,
    antigravity: PathBuf,
    /// CLIs that printed a login link and now wait for the code.
    logins: Arc<Mutex<HashMap<Provider, LoginProcess>>>,
    claude_feed: Arc<Mutex<Option<ClaudeFeed>>>,
}

type ClaudeQuota = Option<acp::QuotaStatusResponse>;

/// A Claude that stays open to be asked about its limits: starting one takes seconds, and the app
/// asks every few seconds. Dropping it ends the process.
struct ClaudeFeed {
    questions: mpsc::Sender<oneshot::Sender<ClaudeQuota>>,
    connection: AbortOnDropHandle<Result<(), RuntimeError>>,
}

impl ClaudeFeed {
    fn open(program: PathBuf) -> Self {
        let (questions, received) = mpsc::channel(1);
        let connection = async move {
            Client
                .v1()
                .name("agenthub")
                .connect_with(
                    AcpAgent::new(AcpAgentConfig::new(program)),
                    async |connection: ConnectionTo<Agent>| {
                        answer_claude_questions(&connection, received).await
                    },
                )
                .await
                .map_err(runtime_error)
        };
        Self {
            questions,
            connection: AbortOnDropHandle::new(tokio::spawn(connection)),
        }
    }

    /// `None` when logged out.
    async fn read(&mut self) -> Result<ClaudeQuota, RuntimeError> {
        let (reply, answer) = oneshot::channel();
        // When the connection ended, the reply is dropped and the result below says why.
        let _ = self.questions.send(reply).await;
        if let Ok(quota) = answer.await {
            return Ok(quota);
        }
        match (&mut self.connection).await {
            Ok(Err(error)) => Err(error),
            Ok(Ok(())) | Err(_) => Err(RuntimeError::Unexpected("Claude closed".into())),
        }
    }
}

/// Ends the whole process group when dropped: Claude's adapter runs the login in a second
/// process, which would outlive the first one.
struct LoginProcess(Child);

impl Drop for LoginProcess {
    fn drop(&mut self) {
        // `id` is `None` once the process was waited for, so its number is never reused here.
        let Some(id) = self.0.id() else {
            return;
        };
        if let Err(error) = end_process_tree(id) {
            eprintln!("could not end a login: {error}");
        }
    }
}

/// The login was started as the leader of its own process group.
#[cfg(unix)]
pub(crate) fn end_process_tree(id: u32) -> io::Result<()> {
    use rustix::process::{Pid, Signal, kill_process_group};

    let Some(group) = Pid::from_raw(id.cast_signed()) else {
        return Ok(());
    };
    kill_process_group(group, Signal::KILL)?;
    Ok(())
}

#[cfg(windows)]
pub(crate) fn end_process_tree(id: u32) -> io::Result<()> {
    let status = windowless("taskkill")
        .args(["/F", "/T", "/PID", &id.to_string()])
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!("taskkill ended with {status}")));
    }
    Ok(())
}

impl Default for CliPlans {
    fn default() -> Self {
        Self::new("claude-agent-acp".into(), "agy".into())
    }
}

impl CliPlans {
    pub fn new(claude: PathBuf, antigravity: PathBuf) -> Self {
        Self {
            claude,
            antigravity,
            logins: Arc::default(),
            claude_feed: Arc::default(),
        }
    }

    /// Ends every process left open.
    pub async fn shut_down(&self) {
        self.logins.lock().await.clear();
        self.close_claude_feed().await;
    }

    async fn close_claude_feed(&self) {
        let Some(feed) = self.claude_feed.lock().await.take() else {
            return;
        };
        feed.connection.abort();
        let _ = feed.connection.await;
    }

    /// Claude keeps the numbers it gave for about a minute, so right after the plan was spent a
    /// connection that is already open answers with old ones. A new connection gets the current
    /// ones, at the cost of a few seconds.
    pub async fn fresh_limits(&self, provider: Provider) -> Result<Vec<PlanLimit>, RuntimeError> {
        if provider == Provider::Claude {
            self.close_claude_feed().await;
        }
        self.limits(provider).await
    }

    async fn claude_limits(&self, program: &Path) -> Result<Vec<PlanLimit>, RuntimeError> {
        let mut open_feed = self.claude_feed.lock().await;
        let mut feed = open_feed
            .take()
            .filter(|feed| !feed.connection.is_finished())
            .unwrap_or_else(|| ClaudeFeed::open(program.into()));
        // A feed that fails, or that is given up on, is not put back: the next reading opens another.
        let Some(quota) = feed.read().await? else {
            return Err(RuntimeError::LoginRequired);
        };
        *open_feed = Some(feed);
        Ok(quota.pools.into_iter().flat_map(claude_pool).collect())
    }

    fn installed_program(&self, provider: Provider) -> Result<PathBuf, RuntimeError> {
        let program = match provider {
            Provider::Claude => &self.claude,
            Provider::Antigravity => &self.antigravity,
        };
        find_program(program)
            .ok_or_else(|| RuntimeError::ProgramNotFound(program.display().to_string()))
    }
}

impl PlanAccounts for CliPlans {
    async fn limits(&self, provider: Provider) -> Result<Vec<PlanLimit>, RuntimeError> {
        let program = self.installed_program(provider)?;
        let reading = async {
            match provider {
                Provider::Claude => self.claude_limits(&program).await,
                Provider::Antigravity => antigravity_limits(&program).await,
            }
        };
        timeout(READ_TIMEOUT, reading)
            .await
            .map_err(|_| RuntimeError::Unexpected("the CLI did not answer in time".into()))?
    }

    async fn start_login(&self, provider: Provider) -> Result<String, RuntimeError> {
        let program = self.installed_program(provider)?;
        let arguments: &[&str] = match provider {
            Provider::Claude => &["--cli", "auth", "login", "--claudeai"],
            Provider::Antigravity => &["acp", "--login"],
        };
        let mut command = Command::from(windowless(program));
        command
            .args(arguments)
            // The app opens the link itself: the CLIs cannot find the browser on WSL.
            .env("BROWSER", "true")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(unix)]
        command.process_group(0);
        let mut child = command.spawn().map(LoginProcess).map_err(unexpected)?;
        let mut output = BufReader::new(child.0.stdout.take().expect("stdout is piped"));
        let link = timeout(LOGIN_LINK_TIMEOUT, read_link(&mut output))
            .await
            .map_err(|_| RuntimeError::Unexpected("the CLI did not print a login link".into()))??;
        child.0.stdout = Some(output.into_inner());
        self.logins.lock().await.insert(provider, child);
        Ok(link)
    }

    async fn finish_login(&self, provider: Provider, code: &str) -> Result<(), LoginError> {
        let mut child = self
            .logins
            .lock()
            .await
            .remove(&provider)
            .ok_or(LoginError::NotStarted)?;
        let mut stdin = child.0.stdin.take().expect("stdin is piped");
        let mut errors = BufReader::new(child.0.stderr.take().expect("stderr is piped"));
        stdin
            .write_all(format!("{}\n", code.trim()).as_bytes())
            .await
            .map_err(|_| LoginError::Rejected)?;
        // Claude does not end on an incomplete code: it complains and asks again.
        let complaint = async {
            let _ = errors.read_line(&mut String::new()).await;
            sleep(COMPLAINT_GRACE_PERIOD).await;
        };
        let accepted = tokio::select! {
            status = child.0.wait() => status.is_ok_and(|status| status.success()),
            () = complaint => false,
            () = sleep(LOGIN_CODE_TIMEOUT) => false,
        };
        match accepted {
            true => Ok(()),
            false => Err(LoginError::Rejected),
        }
    }
}

async fn read_link(output: &mut BufReader<ChildStdout>) -> Result<String, RuntimeError> {
    let mut lines = output.lines();
    while let Some(line) = lines.next_line().await.map_err(unexpected)? {
        if line.trim().starts_with("https://") {
            return Ok(line.trim().to_owned());
        }
    }
    Err(RuntimeError::Unexpected(
        "the CLI ended without a login link".into(),
    ))
}

/// Claude only knows its limits with a chat open, but the chat needs no message.
async fn answer_claude_questions(
    connection: &ConnectionTo<Agent>,
    mut questions: mpsc::Receiver<oneshot::Sender<ClaudeQuota>>,
) -> Result<(), Error> {
    connection
        .send_request(acp::InitializeRequest::new(ProtocolVersion::V1))
        .block_task()
        .await?;
    connection
        .send_request(acp::NewSessionRequest::new(std::env::temp_dir()))
        .block_task()
        .await?;
    // The first answer may be an old one that Claude kept; asking makes it fetch the current one.
    if read_claude_quota(connection).await?.is_some() {
        sleep(QUOTA_REFRESH_TIME).await;
    }
    while let Some(reply) = questions.recv().await {
        // Whoever asked may have given up waiting.
        let _ = reply.send(read_claude_quota(connection).await?);
    }
    Ok(())
}

/// Opening a chat works even when logged out, so this checks the account first.
async fn read_claude_quota(connection: &ConnectionTo<Agent>) -> Result<ClaudeQuota, Error> {
    let auth = connection
        .send_request(acp::AuthStatusRequest::new())
        .block_task()
        .await?;
    if auth.state == acp::AuthState::Unauthenticated {
        return Ok(None);
    }
    connection
        .send_request(acp::QuotaStatusRequest::new())
        .block_task()
        .await
        .map(Some)
}

fn claude_pool(pool: acp::QuotaPool) -> Vec<PlanLimit> {
    let is_whole_plan = &*pool.pool_id.0 == "plan";
    let group = match is_whole_plan {
        true => None,
        false => pool
            .label
            .map(|label| label.trim_end_matches(" weekly").to_owned()),
    };
    let limits = pool.meters.into_iter().filter_map(|meter| {
        let window = match &*meter.meter_id.0 {
            "five_hour" => PlanWindow::FiveHours,
            "seven_day" => PlanWindow::Weekly,
            _ => return None,
        };
        let used_percent = meter.used_percent?;
        // There is one weekly limit per model; the ones never touched are noise.
        (is_whole_plan || used_percent > 0.0).then(|| PlanLimit {
            group: group.clone(),
            window,
            used_percent,
            resets_at: meter.resets_at,
        })
    });
    limits.collect()
}

#[derive(Deserialize)]
struct AntigravityUsage {
    command: AntigravityCommand,
}

#[derive(Deserialize)]
struct AntigravityCommand {
    data: AntigravityQuota,
}

#[derive(Deserialize)]
struct AntigravityQuota {
    groups: Vec<AntigravityGroup>,
}

#[derive(Deserialize)]
struct AntigravityGroup {
    name: String,
    buckets: Vec<AntigravityBucket>,
}

#[derive(Deserialize)]
struct AntigravityBucket {
    window: String,
    remaining_fraction: f64,
    reset_time: Option<String>,
    #[serde(default)]
    disabled: bool,
}

async fn antigravity_limits(program: &PathBuf) -> Result<Vec<PlanLimit>, RuntimeError> {
    let output = Command::from(windowless(program))
        .args(["usage", "--json"])
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .map_err(unexpected)?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        // There is no code for this, only the message.
        return Err(match detail.contains("sign in") {
            true => RuntimeError::LoginRequired,
            false => RuntimeError::Unexpected(detail),
        });
    }
    let usage: AntigravityUsage = serde_json::from_slice(&output.stdout).map_err(unexpected)?;
    let groups = usage.command.data.groups.into_iter();
    Ok(groups.flat_map(antigravity_group).collect())
}

fn antigravity_group(group: AntigravityGroup) -> Vec<PlanLimit> {
    let limits = group.buckets.into_iter().filter_map(|bucket| {
        let window = match bucket.window.as_str() {
            "5h" => PlanWindow::FiveHours,
            "weekly" => PlanWindow::Weekly,
            _ => return None,
        };
        (!bucket.disabled).then(|| PlanLimit {
            group: Some(group.name.clone()),
            window,
            used_percent: (1.0 - bucket.remaining_fraction) * 100.0,
            resets_at: bucket.reset_time,
        })
    });
    limits.collect()
}

fn unexpected(error: impl ToString) -> RuntimeError {
    RuntimeError::Unexpected(error.to_string())
}
