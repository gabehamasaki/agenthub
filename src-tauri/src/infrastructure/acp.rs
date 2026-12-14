//! Runs agents through the Agent Client Protocol. See `docs/acp-findings.md` for the
//! behaviors of each CLI that this module depends on.

use std::{env, path::Path, sync::Arc, time::Duration};

use agent_client_protocol::{
    AcpAgent, AcpAgentConfig, Agent, Client, Error, ErrorCode, on_receive_notification,
    on_receive_request,
    schema::ProtocolVersion,
    v1::{ConnectionTo, schema as acp},
};
use serde_json::{Value, json};
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::{
    application::ports::{
        AgentRuntime, PermissionKind, PermissionOption, PermissionQuestion, RuntimeError,
        TurnObserver, TurnOutcome, TurnRequest, TurnUpdate,
    },
    domain::{
        agent::Provider,
        chat::ContextUsage,
        conversation::{ToolKind, ToolStatus},
    },
};

/// Both CLIs name their "ask before acting" mode like this. Claude may start in another one.
const MANUAL_MODE: &str = "default";
const CANCEL_GRACE_PERIOD: Duration = Duration::from_secs(5);

/// Starts one process per turn and resumes the agent's chat in it, so idle agents use no memory.
pub struct AcpRuntime {
    claude: AcpAgentConfig,
    antigravity: AcpAgentConfig,
}

impl Default for AcpRuntime {
    fn default() -> Self {
        Self::new(
            // The process ends with the turn and would take background commands with it.
            AcpAgentConfig::new("claude-agent-acp")
                .env("CLAUDE_CODE_DISABLE_BACKGROUND_TASKS", "1"),
            AcpAgentConfig::new("agy").arg("acp"),
        )
    }
}

impl AcpRuntime {
    pub fn new(claude: AcpAgentConfig, antigravity: AcpAgentConfig) -> Self {
        Self {
            claude,
            antigravity,
        }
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
        if !is_installed(config.command()) {
            let program = config.command().display().to_string();
            return Err(RuntimeError::ProgramNotFound(program));
        }
        let config = match request.provider {
            Provider::Claude => config.clone(),
            Provider::Antigravity => started_in(config, &request.directory),
        };

        let updates = Arc::clone(&observer);
        let permissions = Arc::clone(&observer);
        let outcome = Client
            .v1()
            .name("agenthub")
            .on_receive_notification(
                async move |notification: acp::SessionNotification, _connection| {
                    if let Some(update) = turn_update(notification.update) {
                        updates.on_update(update);
                    }
                    Ok(())
                },
                on_receive_notification!(),
            )
            .on_receive_request(
                async move |request: acp::RequestPermissionRequest, responder, connection| {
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
                        session = open_session(&connection, &request) => {
                            let session_id = session?;
                            observer.on_update(TurnUpdate::ChatOpened {
                                session_id: session_id.to_string(),
                            });
                            prompt(&connection, session_id, request.prompt, &cancel).await
                        }
                    }
                },
            )
            .await;
        outcome.map_err(runtime_error)
    }
}

pub(super) fn is_installed(program: &Path) -> bool {
    if program.components().count() > 1 {
        return program.is_file();
    }
    env::var_os("PATH")
        .is_some_and(|path| env::split_paths(&path).any(|dir| dir.join(program).is_file()))
}

/// Antigravity describes files relative to the directory its process started in, not to the
/// session's one. The ACP crate cannot set that directory, so `env` does it.
fn started_in(config: &AcpAgentConfig, directory: &Path) -> AcpAgentConfig {
    AcpAgentConfig::new("env")
        .arg("-C")
        .arg(directory.display().to_string())
        .arg(config.command().display().to_string())
        .args(config.arguments().to_vec())
        .envs(config.environment().clone())
}

async fn open_session(
    connection: &ConnectionTo<Agent>,
    request: &TurnRequest,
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
        Some(session_id) => resume_session(connection, request, session_id).await,
        None => None,
    };
    let session_id = match resumed {
        Some(session_id) => session_id,
        None => new_session(connection, request).await?,
    };
    connection
        .send_request(acp::SetSessionModeRequest::new(
            session_id.clone(),
            MANUAL_MODE,
        ))
        .block_task()
        .await?;
    Ok(session_id)
}

/// `None` when the CLI no longer has this chat. Each CLI reports that with a different code,
/// so any error counts; if the agent is really broken, opening a new chat fails too.
async fn resume_session(
    connection: &ConnectionTo<Agent>,
    request: &TurnRequest,
    session_id: &str,
) -> Option<acp::SessionId> {
    let session_id = acp::SessionId::from(session_id.to_owned());
    let mut resume = acp::ResumeSessionRequest::new(session_id.clone(), request.directory.clone());
    (resume.system_prompt, resume.meta) = role_prompt(request);
    let response = connection.send_request(resume).block_task().await;
    match response {
        Ok(_) => Some(session_id),
        Err(error) => {
            eprintln!("could not resume chat {session_id}: {error}");
            None
        }
    }
}

async fn new_session(
    connection: &ConnectionTo<Agent>,
    request: &TurnRequest,
) -> Result<acp::SessionId, Error> {
    let mut new = acp::NewSessionRequest::new(request.directory.clone());
    (new.system_prompt, new.meta) = role_prompt(request);
    Ok(connection.send_request(new).block_task().await?.session_id)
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
) -> Result<TurnOutcome, Error> {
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
                return Ok(TurnOutcome::Cancelled);
            };
            response?
        }
    };
    match response.stop_reason {
        acp::StopReason::EndTurn => Ok(TurnOutcome::Completed),
        acp::StopReason::Cancelled => Ok(TurnOutcome::Cancelled),
        acp::StopReason::Refusal => Ok(TurnOutcome::Refused),
        acp::StopReason::MaxTokens | acp::StopReason::MaxTurnRequests => {
            Ok(TurnOutcome::LimitReached)
        }
        other => Err(Error::internal_error().data(format!("unknown stop reason: {other:?}"))),
    }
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
        }),
        acp::SessionUpdate::ToolCallUpdate(call) => Some(TurnUpdate::Tool {
            call_id: call.tool_call_id.to_string(),
            kind: call.fields.kind.map(tool_kind),
            title: call.fields.title,
            status: call.fields.status.map(tool_status),
        }),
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
    let detail = match error.data {
        Some(Value::String(data)) => data,
        Some(data) => format!("{}: {data}", error.message),
        None => error.message,
    };
    RuntimeError::Unexpected(detail)
}
