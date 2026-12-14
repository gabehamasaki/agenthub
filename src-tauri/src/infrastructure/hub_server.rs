//! Offers the tools of `application::hub` to the CLIs, as an MCP server.
//!
//! The CLI starts `agenthub mcp`, which only carries bytes between its own pipes and the socket
//! of the running app. Each turn gets a pass that says who is calling and expires with it.

use std::{
    collections::HashMap,
    env, fs,
    io::{self, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::{Path, PathBuf},
    process,
    sync::{Arc, Mutex, MutexGuard},
    thread,
};

use agent_client_protocol::v1::schema as acp;
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net,
};
use uuid::Uuid;

use crate::{
    application::{
        hub::{Hub, HubStore, TOOL_NAMES},
        ports::{ModelCatalog, OfficeEvents, PlanAccounts},
    },
    domain::seat::Seat,
};

const SERVER_NAME: &str = "agenthub";
const SOCKET_VARIABLE: &str = "AGENTHUB_SOCKET";
const PASS_VARIABLE: &str = "AGENTHUB_PASS";
/// Newer clients fall back to the versions with `initialize` when the server is one of them.
const FALLBACK_VERSION: &str = "2025-06-18";

/// Where the agents of this app get in.
#[derive(Clone)]
pub struct HubDoor {
    socket: PathBuf,
    program: PathBuf,
    passes: Arc<Mutex<HashMap<String, Seat>>>,
}

impl HubDoor {
    /// `program` is this app, or whatever answers to `mcp` the same way.
    pub fn new(socket: PathBuf, program: PathBuf) -> Self {
        Self {
            socket,
            program,
            passes: Arc::default(),
        }
    }

    pub(super) fn let_in(&self, seat: Seat) -> HubPass {
        let code = Uuid::new_v4().to_string();
        self.passes().insert(code.clone(), seat);
        HubPass {
            door: self.clone(),
            code,
        }
    }

    pub fn listen(&self) -> io::Result<UnixListener> {
        // Left by an app that was killed and had the same process id.
        if self.socket.exists() {
            fs::remove_file(&self.socket)?;
        }
        let listener = UnixListener::bind(&self.socket)?;
        listener.set_nonblocking(true)?;
        Ok(listener)
    }

    pub fn close(&self) {
        if let Err(error) = fs::remove_file(&self.socket) {
            eprintln!("could not remove {}: {error}", self.socket.display());
        }
    }

    fn passes(&self) -> MutexGuard<'_, HashMap<String, Seat>> {
        self.passes.lock().expect("a pass operation panicked")
    }
}

/// Valid until dropped.
pub(super) struct HubPass {
    door: HubDoor,
    code: String,
}

impl HubPass {
    pub(super) fn mcp_server(&self) -> acp::McpServer {
        let variable = |name: &str, value: String| acp::EnvVariable::new(name, value);
        acp::McpServer::Stdio(
            acp::McpServerStdio::new(SERVER_NAME, &self.door.program)
                .args(vec!["mcp".into()])
                .env(vec![
                    variable(SOCKET_VARIABLE, self.door.socket.display().to_string()),
                    variable(PASS_VARIABLE, self.code.clone()),
                ]),
        )
    }
}

impl Drop for HubPass {
    fn drop(&mut self) {
        self.door.passes().remove(&self.code);
    }
}

/// Claude and Antigravity write the name of the same tool in different ways.
pub(super) fn is_hub_tool(name: &str) -> bool {
    ["mcp__agenthub__", "mcp_agenthub_"]
        .iter()
        .filter_map(|prefix| name.strip_prefix(prefix))
        .any(|tool| TOOL_NAMES.contains(&tool))
}

/// Runs until the app closes.
pub async fn serve<S: HubStore, A, M, E: OfficeEvents>(
    listener: UnixListener,
    door: HubDoor,
    hub: Arc<Hub<S, A, M, E>>,
) -> io::Result<()>
where
    A: PlanAccounts + Send + Sync + 'static,
    M: ModelCatalog + Send + Sync + 'static,
{
    let listener = net::UnixListener::from_std(listener)?;
    loop {
        let (stream, _) = listener.accept().await?;
        let (door, hub) = (door.clone(), Arc::clone(&hub));
        tokio::spawn(async move {
            if let Err(error) = attend(stream, &door, &hub).await {
                eprintln!("an agent lost the connection to the hub: {error}");
            }
        });
    }
}

async fn attend<S: HubStore, A: PlanAccounts, M: ModelCatalog, E: OfficeEvents>(
    stream: net::UnixStream,
    door: &HubDoor,
    hub: &Hub<S, A, M, E>,
) -> io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    let Some(code) = lines.next_line().await? else {
        return Ok(());
    };
    while let Some(line) = lines.next_line().await? {
        // Asked again for each message: the pass ends with the turn.
        let Some(seat) = door.passes().get(&code).copied() else {
            return Ok(());
        };
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let Some(answer) = answer(hub, seat, message).await else {
            continue;
        };
        writer.write_all(format!("{answer}\n").as_bytes()).await?;
    }
    Ok(())
}

/// `None` for notifications, which expect no answer.
async fn answer<S: HubStore, A: PlanAccounts, M: ModelCatalog, E: OfficeEvents>(
    hub: &Hub<S, A, M, E>,
    seat: Seat,
    mut message: Value,
) -> Option<Value> {
    let id = message.get("id")?.clone();
    let params = message["params"].take();
    let result = match message["method"].as_str().unwrap_or_default() {
        "initialize" => Ok(json!({
            "protocolVersion": params["protocolVersion"].as_str().unwrap_or(FALLBACK_VERSION),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": SERVER_NAME, "version": env!("CARGO_PKG_VERSION") },
        })),
        "ping" => Ok(json!({})),
        "tools/list" => hub.tools(seat).map(|tools| {
            let tools = tools.into_iter().map(|tool| {
                json!({
                    "name": tool.name,
                    "description": tool.description,
                    "inputSchema": tool.input,
                })
            });
            json!({ "tools": tools.collect::<Vec<_>>() })
        }),
        "tools/call" => Ok(call_tool(hub, seat, params).await),
        method => {
            let error = json!({ "code": -32601, "message": format!("unknown method: {method}") });
            return Some(json!({ "jsonrpc": "2.0", "id": id, "error": error }));
        }
    };
    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err(error) => {
            let error = json!({ "code": -32603, "message": error.to_string() });
            json!({ "jsonrpc": "2.0", "id": id, "error": error })
        }
    })
}

/// A refused call is a normal result marked as an error, so that the agent reads the reason.
async fn call_tool<S: HubStore, A: PlanAccounts, M: ModelCatalog, E: OfficeEvents>(
    hub: &Hub<S, A, M, E>,
    seat: Seat,
    mut params: Value,
) -> Value {
    let arguments = match params["arguments"].take() {
        Value::Null => json!({}),
        arguments => arguments,
    };
    let name = params["name"].as_str().unwrap_or_default();
    let result = hub.call(seat, name, arguments).await;
    let is_error = result.is_err();
    let text = result.unwrap_or_else(|error| error.to_string());
    json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
}

/// What `agenthub mcp` does.
pub fn relay() -> io::Result<()> {
    let read_variable =
        |name: &str| env::var(name).map_err(|_| io::Error::other(format!("missing {name}")));
    let mut socket = UnixStream::connect(Path::new(&read_variable(SOCKET_VARIABLE)?))?;
    writeln!(socket, "{}", read_variable(PASS_VARIABLE)?)?;
    let mut answers = socket.try_clone()?;
    thread::spawn(move || {
        if let Err(error) = io::copy(&mut answers, &mut io::stdout()) {
            eprintln!("lost the connection to AgentHub: {error}");
        }
        process::exit(0);
    });
    io::copy(&mut io::stdin(), &mut socket)?;
    Ok(())
}
