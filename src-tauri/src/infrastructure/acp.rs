//! Runs agents through the Agent Client Protocol. See `docs/acp-findings.md` for the
//! behaviors of each CLI that this module depends on.

use std::{
    env,
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
    time::Duration,
};

use agent_client_protocol::{
    AcpAgent, AcpAgentConfig, Agent, Client, Error, ErrorCode, on_receive_notification,
    on_receive_request,
    schema::ProtocolVersion,
    v1::{ConnectionTo, schema as acp},
};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use super::{
    hub_server::{HubDoor, HubPass, is_hub_tool},
    process::windowless,
};
use crate::{
    application::ports::{
        AgentRuntime, PermissionKind, PermissionOption, PermissionQuestion, RuntimeError,
        TurnObserver, TurnOutcome, TurnRequest, TurnUpdate,
    },
    domain::{
        agent::{ModelChoice, Provider},
        chat::ContextUsage,
        conversation::{FileChange, PlanStep, StepStatus, ToolKind, ToolStatus},
        usage::TokenSpend,
    },
};

/// Both CLIs name their "ask before acting" mode like this. Claude may start in another one.
const MANUAL_MODE: &str = "default";
/// Tells a refused model from the other errors of a turn. Not a code of the protocol.
const MODEL_UNAVAILABLE: i32 = -1;
const CANCEL_GRACE_PERIOD: Duration = Duration::from_secs(5);

/// Starts one process per turn and resumes the agent's chat in it, so idle agents use no memory.
pub struct AcpRuntime {
    claude: AcpAgentConfig,
    antigravity: AcpAgentConfig,
    launcher: PathBuf,
    /// Without it, the agents do not get the tools of the app.
    hub: Option<HubDoor>,
}

impl AcpRuntime {
    /// `launcher` is this app, or whatever answers to `run-in` the same way.
    pub fn new(claude: AcpAgentConfig, antigravity: AcpAgentConfig, launcher: PathBuf) -> Self {
        Self {
            claude,
            antigravity,
            launcher,
            hub: None,
        }
    }

    pub fn installed(launcher: PathBuf) -> Self {
        Self::new(
            // The process ends with the turn and would take background commands with it.
            AcpAgentConfig::new("claude-agent-acp")
                .env("CLAUDE_CODE_DISABLE_BACKGROUND_TASKS", "1"),
            AcpAgentConfig::new("agy").arg("acp"),
            launcher,
        )
    }

    pub fn with_hub(mut self, hub: HubDoor) -> Self {
        self.hub = Some(hub);
        self
    }
}

impl AgentRuntime for AcpRuntime {
    async fn run_turn(
        &self,
        request: TurnRequest,
        cancel: CancellationToken,
        observer: Arc<impl TurnObserver>,
    ) -> Result<TurnOutcome, RuntimeError> {
        let config = match request.provider {
            Provider::Claude => &self.claude,
            Provider::Antigravity => &self.antigravity,
        };
        let Some(program) = find_program(config.command()) else {
            let program = config.command().display().to_string();
            return Err(RuntimeError::ProgramNotFound(program));
        };
        // Antigravity describes files relative to the directory its process started in, not to
        // the session's one. The ACP crate cannot set that directory, so `run-in` does it.
        let started = match request.provider {
            Provider::Claude => AcpAgentConfig::new(program),
            Provider::Antigravity => AcpAgentConfig::new(&self.launcher)
                .arg("run-in")
                .arg(request.directory.display().to_string())
                .arg(program.display().to_string()),
        };
        let config = started
            .args(config.arguments().to_vec())
            .envs(config.environment().clone());

        let usage_model = usage_model(&request);
        let hub_pass = self.hub.as_ref().map(|hub| hub.let_in(request.seat));
        let mcp_servers: Vec<_> = hub_pass.iter().map(HubPass::mcp_server).collect();
        let updates = Arc::clone(&observer);
        let permissions = Arc::clone(&observer);
        let outcome = Client
            .v1()
            .name("agenthub")
            .on_receive_notification(
                async move |notification: acp::SessionNotification, _connection| {
                    if let acp::SessionUpdate::UsageUpdate(usage) = &notification.update
                        && let Some(micros) = session_cost_micros(usage)
                    {
                        updates.on_update(TurnUpdate::SessionCost(micros));
                    }
                    if let Some(update) = turn_update(notification.update) {
                        updates.on_update(update);
                    }
                    Ok(())
                },
                on_receive_notification!(),
            )
            .on_receive_request(
                async move |request: acp::RequestPermissionRequest, responder, connection| {
                    if let Some(option) = hub_tool_approval(&request) {
                        return responder.respond(permission_response(Some(option)));
                    }
                    let observer = Arc::clone(&permissions);
                    // Waiting here would block the updates that arrive meanwhile.
                    connection.spawn(async move {
                        let answer = observer.ask_permission(permission_question(request)).await;
                        responder.respond(permission_response(answer))
                    })
                },
                on_receive_request!(),
            )
            .connect_with(
                AcpAgent::new(config),
                async move |connection: ConnectionTo<Agent>| {
                    tokio::select! {
                        () = cancel.cancelled() => Ok(TurnOutcome::Cancelled),
                        session = open_session(&connection, &request, mcp_servers) => {
                            let session_id = session?;
                            observer.on_update(TurnUpdate::ChatOpened {
                                session_id: session_id.to_string(),
                            });
                            let Some(response) =
                                prompt(&connection, session_id, request.prompt, &cancel).await?
                            else {
                                return Ok(TurnOutcome::Cancelled);
                            };
                            let spends = token_spends(&response, &usage_model);
                            if !spends.is_empty() {
                                observer.on_update(TurnUpdate::TokensSpent(spends));
                            }
                            turn_outcome(response.stop_reason)
                        }
                    }
                },
            )
            .await;
        outcome.map_err(runtime_error)
    }
}

static INSTALL_FOLDERS: OnceLock<Vec<PathBuf>> = OnceLock::new();

/// Where `find_program` looks after the `PATH`, which the app read before any CLI it installs.
pub fn also_look_in(folders: Vec<PathBuf>) {
    INSTALL_FOLDERS.get_or_init(|| folders);
}

/// The full path, since only a shell finds `agy.cmd` when asked for `agy` on Windows. There, the
/// name without an extension is usually a script for the Unix-like shells.
pub(super) fn find_program(program: &Path) -> Option<PathBuf> {
    let extensions = env::var("PATHEXT").unwrap_or_default();
    let mut names: Vec<OsString> = extensions
        .split(';')
        .filter(|extension| !extension.is_empty())
        .map(|extension| {
            let mut name = program.as_os_str().to_owned();
            name.push(extension);
            name
        })
        .collect();
    if names.is_empty() || program.extension().is_some() {
        names.push(program.into());
    }
    let folders = match program.components().count() {
        1 => env::split_paths(&env::var_os("PATH")?)
            .chain(INSTALL_FOLDERS.get().cloned().unwrap_or_default())
            .collect(),
        _ => vec![PathBuf::new()],
    };
    folders
        .iter()
        .flat_map(|folder| names.iter().map(move |name| folder.join(name)))
        .find(|path| path.is_file())
}

/// What `agenthub run-in <directory> <program> [arguments]` does. Returns the program's exit code.
pub fn run_in(mut arguments: impl Iterator<Item = OsString>) -> io::Result<i32> {
    let (Some(directory), Some(program)) = (arguments.next(), arguments.next()) else {
        return Err(io::Error::other(
            "usage: agenthub run-in <directory> <program> [arguments]",
        ));
    };
    let status = windowless(program)
        .args(arguments)
        .current_dir(directory)
        .status()?;
    Ok(status.code().unwrap_or(1))
}

async fn open_session(
    connection: &ConnectionTo<Agent>,
    request: &TurnRequest,
    mcp_servers: Vec<acp::McpServer>,
) -> Result<acp::SessionId, Error> {
    connection
        .send_request(
            acp::InitializeRequest::new(ProtocolVersion::V1).client_info(acp::Implementation::new(
                "agenthub",
                env!("CARGO_PKG_VERSION"),
            )),
        )
        .block_task()
        .await?;

    let resumed = match &request.session_id {
        Some(session_id) => {
            resume_session(connection, request, session_id, mcp_servers.clone()).await
        }
        None => None,
    };
    let (session_id, options) = match resumed {
        Some(session) => session,
        None => new_session(connection, request, mcp_servers).await?,
    };
    connection
        .send_request(acp::SetSessionModeRequest::new(
            session_id.clone(),
            MANUAL_MODE,
        ))
        .block_task()
        .await?;
    choose_model(connection, request, &session_id, options).await?;
    Ok(session_id)
}

/// A resumed chat does not keep the choice: Antigravity goes back to its default model and
/// Claude stays with the last one used, so every turn sets it again.
async fn choose_model(
    connection: &ConnectionTo<Agent>,
    request: &TurnRequest,
    session_id: &acp::SessionId,
    options: ConfigOptions,
) -> Result<(), Error> {
    let Some(ModelChoice { model, effort }) = &request.model else {
        return restore_default_model(connection, request, session_id, &options).await;
    };
    let category = acp::SessionConfigOptionCategory::Model;
    let options = set_option(connection, session_id, &options, &category, model).await?;
    let Some(effort) = effort else {
        return Ok(());
    };
    let category = acp::SessionConfigOptionCategory::ThoughtLevel;
    set_option(connection, session_id, &options, &category, effort).await?;
    Ok(())
}

/// Only Claude needs it, and only in a resumed chat.
async fn restore_default_model(
    connection: &ConnectionTo<Agent>,
    request: &TurnRequest,
    session_id: &acp::SessionId,
    options: &ConfigOptions,
) -> Result<(), Error> {
    if request.provider != Provider::Claude || request.session_id.is_none() {
        return Ok(());
    }
    let of_new_chats = connection
        .send_request(acp::SessionOptionsRequest::new(request.directory.clone()))
        .block_task()
        .await?
        .config_options
        .unwrap_or_default();
    let category = acp::SessionConfigOptionCategory::Model;
    let default = find_select(&of_new_chats, &category).map(|(_, select)| &select.current_value);
    let current = find_select(options, &category).map(|(_, select)| &select.current_value);
    let Some(default) = default.filter(|default| Some(*default) != current) else {
        return Ok(());
    };
    set_option(connection, session_id, options, &category, &default.0).await?;
    Ok(())
}

pub(super) type ConfigOptions = Vec<acp::SessionConfigOption>;

/// Returns the options that are valid after the change: the levels depend on the model.
pub(super) async fn set_option(
    connection: &ConnectionTo<Agent>,
    session_id: &acp::SessionId,
    options: &ConfigOptions,
    category: &acp::SessionConfigOptionCategory,
    value: &str,
) -> Result<ConfigOptions, Error> {
    let unavailable = || Error::new(MODEL_UNAVAILABLE, value);
    let (id, _) = find_select(options, category).ok_or_else(unavailable)?;
    let request = acp::SetSessionConfigOptionRequest::new(session_id.clone(), id.clone(), value);
    let response = connection.send_request(request).block_task().await;
    match response {
        Ok(response) => Ok(response.config_options),
        Err(error) if error.code == ErrorCode::INVALID_PARAMS => Err(unavailable()),
        Err(error) => Err(error),
    }
}

pub(super) fn find_select<'a>(
    options: &'a ConfigOptions,
    category: &acp::SessionConfigOptionCategory,
) -> Option<(&'a acp::SessionConfigId, &'a acp::SessionConfigSelect)> {
    options.iter().find_map(|option| match &option.kind {
        acp::SessionConfigKind::Select(select) if option.category.as_ref() == Some(category) => {
            Some((&option.id, select))
        }
        _ => None,
    })
}

/// `None` when the CLI no longer has this chat. Each CLI reports that with a different code,
/// so any error counts; if the agent is really broken, opening a new chat fails too.
async fn resume_session(
    connection: &ConnectionTo<Agent>,
    request: &TurnRequest,
    session_id: &str,
    mcp_servers: Vec<acp::McpServer>,
) -> Option<(acp::SessionId, ConfigOptions)> {
    let session_id = acp::SessionId::from(session_id.to_owned());
    let mut resume = acp::ResumeSessionRequest::new(session_id.clone(), request.directory.clone())
        .mcp_servers(mcp_servers);
    (resume.system_prompt, resume.meta) = role_prompt(request);
    let response = connection.send_request(resume).block_task().await;
    match response {
        Ok(resumed) => Some((session_id, resumed.config_options.unwrap_or_default())),
        Err(error) => {
            eprintln!("could not resume chat {session_id}: {error}");
            None
        }
    }
}

async fn new_session(
    connection: &ConnectionTo<Agent>,
    request: &TurnRequest,
    mcp_servers: Vec<acp::McpServer>,
) -> Result<(acp::SessionId, ConfigOptions), Error> {
    let mut new = acp::NewSessionRequest::new(request.directory.clone()).mcp_servers(mcp_servers);
    (new.system_prompt, new.meta) = role_prompt(request);
    let opened = connection.send_request(new).block_task().await?;
    Ok((opened.session_id, opened.config_options.unwrap_or_default()))
}

/// Antigravity silently ignores the standard field and only reads its own extension.
fn role_prompt(request: &TurnRequest) -> (Option<acp::SystemPrompt>, Option<acp::Meta>) {
    let instructions = request.role_instructions.clone();
    match request.provider {
        Provider::Claude => {
            let content = vec![acp::ContentBlock::Text(acp::TextContent::new(instructions))];
            (Some(acp::SystemPrompt::new(content)), None)
        }
        Provider::Antigravity => {
            let extension = json!({ "systemPrompt": { "append": instructions } });
            let meta = acp::Meta::from_iter([("antigravity".to_owned(), extension)]);
            (None, Some(meta))
        }
    }
}

async fn prompt(
    connection: &ConnectionTo<Agent>,
    session_id: acp::SessionId,
    text: String,
    cancel: &CancellationToken,
) -> Result<Option<acp::PromptResponse>, Error> {
    let content = vec![acp::ContentBlock::Text(acp::TextContent::new(text))];
    let response = connection
        .send_request(acp::PromptRequest::new(session_id.clone(), content))
        .block_task();
    tokio::pin!(response);

    let response = tokio::select! {
        response = &mut response => response?,
        () = cancel.cancelled() => {
            connection.send_notification(acp::CancelNotification::new(session_id))?;
            // Returning drops the connection, which kills an agent that ignores the request.
            let Ok(response) = timeout(CANCEL_GRACE_PERIOD, response).await else {
                return Ok(None);
            };
            response?
        }
    };
    Ok(Some(response))
}

fn turn_outcome(stop_reason: acp::StopReason) -> Result<TurnOutcome, Error> {
    match stop_reason {
        acp::StopReason::EndTurn => Ok(TurnOutcome::Completed),
        acp::StopReason::Cancelled => Ok(TurnOutcome::Cancelled),
        acp::StopReason::Refusal => Ok(TurnOutcome::Refused),
        acp::StopReason::MaxTokens | acp::StopReason::MaxTurnRequests => {
            Ok(TurnOutcome::LimitReached)
        }
        other => Err(Error::internal_error().data(format!("unknown stop reason: {other:?}"))),
    }
}

/// The model that a turn's usage belongs to when the CLI does not name it.
fn usage_model(request: &TurnRequest) -> String {
    if let Some(ModelChoice { model, .. }) = &request.model {
        return model.clone();
    }
    match request.provider {
        Provider::Claude => "claude-default".into(),
        Provider::Antigravity => "antigravity-default".into(),
    }
}

/// Claude's adapter splits the turn by model in `_meta.quota`, subagents included. Other CLIs
/// may only send the protocol's `usage`, which is charged to the agent's own model.
fn token_spends(response: &acp::PromptResponse, usage_model: &str) -> Vec<TokenSpend> {
    let quota = response
        .meta
        .as_ref()
        .and_then(|meta| meta.get("quota"))
        .and_then(|quota| QuotaMeta::deserialize(quota).ok());
    if let Some(quota) = quota.filter(|quota| !quota.model_usage.is_empty()) {
        return quota
            .model_usage
            .into_iter()
            .map(|usage| TokenSpend {
                model: usage.model,
                input_tokens: usage.token_count.input_tokens,
                output_tokens: usage.token_count.output_tokens,
                cache_read_tokens: usage.token_count.cached_input_tokens,
                cache_write_tokens: usage.token_count.cached_write_tokens,
            })
            .collect();
    }
    let Some(usage) = &response.usage else {
        return Vec::new();
    };
    vec![TokenSpend {
        model: usage_model.to_owned(),
        input_tokens: usage.input_tokens,
        // Reasoning is billed as output, and the protocol counts it apart.
        output_tokens: usage.output_tokens + usage.thought_tokens.unwrap_or(0),
        cache_read_tokens: usage.cached_read_tokens.unwrap_or(0),
        cache_write_tokens: usage.cached_write_tokens.unwrap_or(0),
    }]
}

#[derive(Deserialize)]
struct QuotaMeta {
    #[serde(default)]
    model_usage: Vec<ModelUsageMeta>,
}

#[derive(Deserialize)]
struct ModelUsageMeta {
    model: String,
    token_count: TokenCountMeta,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TokenCountMeta {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    /// Cache reads.
    #[serde(default)]
    cached_input_tokens: u64,
    #[serde(default)]
    cached_write_tokens: u64,
}

/// `None` when the CLI reports no cost, or one in a unit that is not dollars.
fn session_cost_micros(usage: &acp::UsageUpdate) -> Option<u64> {
    let cost = usage.cost.as_ref()?;
    if cost.currency != "USD" || !cost.amount.is_finite() || cost.amount < 0.0 {
        return None;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Some((cost.amount * 1_000_000.0).round() as u64)
}

fn turn_update(update: acp::SessionUpdate) -> Option<TurnUpdate> {
    match update {
        acp::SessionUpdate::AgentMessageChunk(chunk) => match chunk.content {
            acp::ContentBlock::Text(text) => Some(TurnUpdate::Text(text.text)),
            _ => None,
        },
        acp::SessionUpdate::ToolCall(call) => Some(TurnUpdate::Tool {
            call_id: call.tool_call_id.to_string(),
            kind: Some(tool_kind(call.kind)),
            title: Some(call.title),
            status: Some(tool_status(call.status)),
            changes: file_changes(&call.content),
        }),
        acp::SessionUpdate::ToolCallUpdate(call) => Some(TurnUpdate::Tool {
            call_id: call.tool_call_id.to_string(),
            kind: call.fields.kind.map(tool_kind),
            title: call.fields.title,
            status: call.fields.status.map(tool_status),
            changes: call.fields.content.as_deref().and_then(file_changes),
        }),
        acp::SessionUpdate::Plan(plan) => Some(TurnUpdate::Plan(
            plan.entries
                .into_iter()
                .map(|entry| PlanStep {
                    text: entry.content,
                    status: match entry.status {
                        acp::PlanEntryStatus::InProgress => StepStatus::InProgress,
                        acp::PlanEntryStatus::Completed => StepStatus::Completed,
                        _ => StepStatus::Pending,
                    },
                })
                .collect(),
        )),
        // Antigravity reports zero tokens right after opening a chat.
        acp::SessionUpdate::UsageUpdate(usage) if usage.used > 0 => {
            Some(TurnUpdate::ContextMeasured(ContextUsage {
                used_tokens: usage.used,
                window_tokens: usage.size,
            }))
        }
        _ => None,
    }
}

/// `None` when the content shows no change, so that a later update keeps the earlier diff.
fn file_changes(content: &[acp::ToolCallContent]) -> Option<Vec<FileChange>> {
    let changes: Vec<_> = content
        .iter()
        .filter_map(|content| match content {
            acp::ToolCallContent::Diff(diff) => Some(FileChange {
                path: diff.path.display().to_string(),
                old_text: diff.old_text.clone(),
                new_text: diff.new_text.clone(),
            }),
            _ => None,
        })
        .collect();
    (!changes.is_empty()).then_some(changes)
}

fn tool_kind(kind: acp::ToolKind) -> ToolKind {
    match kind {
        acp::ToolKind::Read => ToolKind::Read,
        acp::ToolKind::Edit => ToolKind::Edit,
        acp::ToolKind::Delete => ToolKind::Delete,
        acp::ToolKind::Move => ToolKind::Move,
        acp::ToolKind::Search => ToolKind::Search,
        acp::ToolKind::Execute => ToolKind::Execute,
        acp::ToolKind::Fetch => ToolKind::Fetch,
        _ => ToolKind::Other,
    }
}

fn tool_status(status: acp::ToolCallStatus) -> ToolStatus {
    match status {
        acp::ToolCallStatus::Completed => ToolStatus::Completed,
        acp::ToolCallStatus::Failed => ToolStatus::Failed,
        _ => ToolStatus::Running,
    }
}

/// The app's own tools need no permission: what they do is shown to the user, who decides there.
fn hub_tool_approval(request: &acp::RequestPermissionRequest) -> Option<String> {
    if !is_hub_tool_call(&request.tool_call) {
        return None;
    }
    request
        .options
        .iter()
        .find(|option| option.kind == acp::PermissionOptionKind::AllowOnce)
        .map(|option| option.option_id.to_string())
}

/// Each CLI tells the name in another place: Claude in its extension, and Antigravity in the input
/// of the call, since its name is always `call_mcp_tool`. The field of the protocol is also read.
fn is_hub_tool_call(call: &acp::ToolCallUpdate) -> bool {
    let claude = || {
        let claude = call.meta.as_ref()?.get("claudeCode")?;
        claude.get("toolName")?.as_str().map(str::to_owned)
    };
    let antigravity = || {
        let input = call.fields.raw_input.as_ref()?;
        let server = input.get("ServerName")?.as_str()?;
        let tool = input.get("ToolName")?.as_str()?;
        Some(format!("mcp_{server}_{tool}"))
    };
    [call.fields.name.clone(), claude(), antigravity()]
        .into_iter()
        .flatten()
        .any(|name| is_hub_tool(&name))
}

fn permission_question(request: acp::RequestPermissionRequest) -> PermissionQuestion {
    let fields = request.tool_call.fields;
    let options = request.options.into_iter().filter_map(|option| {
        Some(PermissionOption {
            id: option.option_id.to_string(),
            label: option.name,
            kind: permission_kind(option.kind)?,
        })
    });
    PermissionQuestion {
        tool_kind: fields.kind.map_or(ToolKind::Other, tool_kind),
        title: fields.title.unwrap_or_default(),
        detail: fields.raw_input.as_ref().and_then(describe_input),
        changes: fields
            .content
            .as_deref()
            .and_then(file_changes)
            .unwrap_or_default(),
        paths: fields
            .locations
            .unwrap_or_default()
            .into_iter()
            .map(|location| location.path.display().to_string())
            .collect(),
        options: options.collect(),
    }
}

fn permission_kind(kind: acp::PermissionOptionKind) -> Option<PermissionKind> {
    match kind {
        acp::PermissionOptionKind::AllowOnce => Some(PermissionKind::AllowOnce),
        acp::PermissionOptionKind::AllowAlways => Some(PermissionKind::AllowAlways),
        acp::PermissionOptionKind::RejectOnce => Some(PermissionKind::RejectOnce),
        acp::PermissionOptionKind::RejectAlways => Some(PermissionKind::RejectAlways),
        _ => None,
    }
}

fn describe_input(input: &Value) -> Option<String> {
    if let Some(command) = input.get("command").and_then(Value::as_str) {
        return Some(command.to_owned());
    }
    serde_json::to_string_pretty(input).ok()
}

fn permission_response(answer: Option<String>) -> acp::RequestPermissionResponse {
    acp::RequestPermissionResponse::new(match answer {
        Some(option_id) => {
            acp::RequestPermissionOutcome::Selected(acp::SelectedPermissionOutcome::new(option_id))
        }
        None => acp::RequestPermissionOutcome::Cancelled,
    })
}

pub(super) fn runtime_error(error: Error) -> RuntimeError {
    if error.code == ErrorCode::AUTH_REQUIRED {
        return RuntimeError::LoginRequired;
    }
    if error.code == ErrorCode::from(MODEL_UNAVAILABLE) {
        return RuntimeError::ModelUnavailable(error.message);
    }
    let detail = match error.data {
        Some(Value::String(data)) => data,
        Some(data) => format!("{}: {data}", error.message),
        None => error.message,
    };
    match is_usage_limit(&detail) {
        true => RuntimeError::UsageLimit(detail),
        false => RuntimeError::Unexpected(detail),
    }
}

/// Neither CLI has an error code for it: Antigravity passes on the API's HTTP 429
/// `RESOURCE_EXHAUSTED` when the plan's quota for a model runs out.
fn is_usage_limit(detail: &str) -> bool {
    let detail = detail.to_lowercase();
    [
        "resource_exhausted",
        "http 429",
        "quota",
        "rate limit",
        "usage limit",
        // Claude: `You've hit your 5-hour limit`, with `"errorKind":"rate_limit"` in its JSON.
        "rate_limit",
        "hit your",
    ]
    .iter()
    .any(|sign| detail.contains(sign))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_a_spent_plan_from_other_errors() {
        let quota = Error::internal_error().data("HTTP 429 RESOURCE_EXHAUSTED: quota exceeded");
        assert!(matches!(runtime_error(quota), RuntimeError::UsageLimit(_)));
        let five_hour = Error::internal_error().data(
            r#"You've hit your 5-hour limit · resets 3:30pm: {"errorKind":"rate_limit","rateLimit":{"status":"rejected"}}"#,
        );
        assert!(matches!(
            runtime_error(five_hour),
            RuntimeError::UsageLimit(_)
        ));
        let crash = Error::internal_error().data("socket closed");
        assert!(matches!(runtime_error(crash), RuntimeError::Unexpected(_)));
    }

    fn response(value: Value) -> acp::PromptResponse {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn splits_claude_turns_by_model() {
        let response = response(json!({
            "stopReason": "end_turn",
            "usage": { "totalTokens": 30, "inputTokens": 10, "outputTokens": 20 },
            "_meta": { "quota": {
                "token_count": { "inputTokens": 10, "outputTokens": 20 },
                "model_usage": [
                    { "model": "claude-opus-4-5", "token_count": {
                        "totalTokens": 1111, "inputTokens": 10, "outputTokens": 20,
                        "cachedInputTokens": 1000, "cachedWriteTokens": 81,
                        "reasoningOutputTokens": 0 } },
                    { "model": "claude-haiku-4-5", "token_count": {
                        "inputTokens": 5, "outputTokens": 7 } }
                ]
            } }
        }));

        let spends = token_spends(&response, "unused");

        assert_eq!(
            spends,
            vec![
                TokenSpend {
                    model: "claude-opus-4-5".into(),
                    input_tokens: 10,
                    output_tokens: 20,
                    cache_read_tokens: 1000,
                    cache_write_tokens: 81,
                },
                TokenSpend {
                    model: "claude-haiku-4-5".into(),
                    input_tokens: 5,
                    output_tokens: 7,
                    cache_read_tokens: 0,
                    cache_write_tokens: 0,
                },
            ]
        );
    }

    #[test]
    fn charges_the_protocol_usage_to_the_agents_model() {
        let response = response(json!({
            "stopReason": "end_turn",
            "usage": { "totalTokens": 50, "inputTokens": 10, "outputTokens": 20,
                       "thoughtTokens": 5, "cachedReadTokens": 15 }
        }));

        let spends = token_spends(&response, "gemini-3-pro");

        assert_eq!(
            spends,
            vec![TokenSpend {
                model: "gemini-3-pro".into(),
                input_tokens: 10,
                output_tokens: 25,
                cache_read_tokens: 15,
                cache_write_tokens: 0,
            }]
        );
    }

    #[test]
    fn a_turn_without_usage_spends_nothing() {
        let response = response(json!({ "stopReason": "end_turn" }));
        assert!(token_spends(&response, "any").is_empty());
    }
}
