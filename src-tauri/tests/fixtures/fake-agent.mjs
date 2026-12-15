// A minimal ACP agent. The prompt text chooses what it does.
import { spawn } from "node:child_process";
import { appendFileSync } from "node:fs";
import { createInterface } from "node:readline";

const log = (line) => appendFileSync(process.env.FAKE_AGENT_LOG, `${line}\n`);
const send = (message) => process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`);
const update = (sessionId, values) =>
  send({ method: "session/update", params: { sessionId, update: values } });
const say = (sessionId, text) =>
  update(sessionId, { sessionUpdate: "agent_message_chunk", content: { type: "text", text } });

const select = (id, category, currentValue, values) => ({
  id,
  name: id,
  category,
  type: "select",
  currentValue,
  options: values.map((value) => ({ value, name: value })),
});
let model = "small";
const configOptions = () => [
  select("model", "model", model, ["small", "big"]),
  // Only the big model has levels.
  ...(model === "big" ? [select("effort", "thought_level", "low", ["low", "high"])] : []),
];

let mcpServers = [];

/** Calls a tool of the MCP server that came with the session and says the answers. */
function callHub(sessionId, name, end) {
  const [{ command, args, env }] = mcpServers;
  const variables = Object.fromEntries(env.map(({ name, value }) => [name, value]));
  const server = spawn(command, args, { env: variables, stdio: ["pipe", "pipe", "inherit"] });
  const ask = (message) => server.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`);
  ask({ id: 1, method: "server/discover" });
  ask({ id: 2, method: "initialize", params: { protocolVersion: "2025-11-25" } });
  ask({ method: "notifications/initialized" });
  ask({ id: 3, method: "tools/list" });
  ask({ id: 4, method: "tools/call", params: { name, arguments: {} } });
  createInterface({ input: server.stdout }).on("line", (line) => {
    const { id, result, error } = JSON.parse(line);
    log(`hub ${id} ${error?.code ?? result.protocolVersion ?? result.tools?.length ?? JSON.stringify(result)}`);
    if (id !== 4) return;
    log(`server ${JSON.stringify(variables)}`);
    server.stdin.end();
    server.on("exit", () => end("end_turn"));
  });
}

let runningPrompt;
let permissionPrompt;

function prompt(id, { sessionId, prompt: [{ text }] }) {
  const end = (stopReason) => send({ id, result: { stopReason } });
  if (text === "crash") {
    process.stderr.write("out of coffee\n");
    process.exit(3);
  }
  if (text === "refuse") return end("refusal");
  if (text === "slow" || text === "stubborn") {
    runningPrompt = { id, text };
    return say(sessionId, "working");
  }
  if (text.startsWith("hub ")) return callHub(sessionId, text.slice(4), end);
  if (text === "plan") {
    const entry = (content, status) => ({ content, priority: "medium", status });
    update(sessionId, { sessionUpdate: "plan", entries: [entry("Ler o código", "in_progress"), entry("Escrever o teste", "pending")] });
    update(sessionId, { sessionUpdate: "plan", entries: [entry("Ler o código", "completed"), entry("Escrever o teste", "in_progress")] });
    return end("end_turn");
  }
  if (text === "edit") {
    const content = [{ type: "diff", path: "/project/a.txt", oldText: "old\n", newText: "new\n" }];
    update(sessionId, { sessionUpdate: "tool_call", toolCallId: "call", title: "Edit a.txt", kind: "edit", status: "pending", content });
    update(sessionId, { sessionUpdate: "tool_call_update", toolCallId: "call", status: "completed", content: [] });
    return end("end_turn");
  }
  if (text.startsWith("permission")) {
    // "permission <name>" tells the name like Claude, "permission input <server> <tool>" like
    // Antigravity.
    const [, name, server, tool] = text.split(" ");
    const named = { name: name === "input" ? "call_mcp_tool" : name };
    const rawInput = name === "input" ? { ServerName: server, ToolName: tool } : { command: "mkdir docs" };
    permissionPrompt = { id, sessionId };
    return send({
      id: "permission-1",
      method: "session/request_permission",
      params: {
        sessionId,
        toolCall: {
          toolCallId: "call",
          title: "Terminal",
          ...named,
          rawInput,
          content: name === "edit" ? [{ type: "diff", path: "/project/b.txt", newText: "hi\n" }] : [],
        },
        options: [
          { optionId: "yes", name: "Allow", kind: "allow_once" },
          { optionId: "no", name: "Deny", kind: "reject_once" },
        ],
      },
    });
  }
  send({ method: "quota/status_update", params: { anything: true } });
  update(sessionId, { sessionUpdate: "usage_update", used: 0, size: 1000 });
  update(sessionId, { sessionUpdate: "tool_call", toolCallId: "call", title: "ls", kind: "search", status: "pending" });
  update(sessionId, { sessionUpdate: "tool_call_update", toolCallId: "call", status: "completed" });
  say(sessionId, `done in ${sessionId}`);
  update(sessionId, { sessionUpdate: "usage_update", used: 250, size: 1000 });
  end("end_turn");
}

const handlers = {
  initialize: ({ id }) => send({ id, result: { protocolVersion: 1, agentCapabilities: {} } }),
  "session/new": ({ id, params }) => {
    if (process.env.FAKE_AGENT_LOGGED_OUT) {
      return send({ id, error: { code: -32000, message: "Authentication required" } });
    }
    log(`new ${JSON.stringify(params.systemPrompt ?? params._meta)}`);
    mcpServers = params.mcpServers;
    log(`started in ${process.cwd()}`);
    send({ id, result: { sessionId: "fresh", configOptions: configOptions() } });
  },
  "session/resume": ({ id, params }) => {
    if (params.sessionId === "missing") {
      return send({ id, error: { code: -32002, message: "Resource not found" } });
    }
    mcpServers = params.mcpServers;
    // Like Claude, a resumed chat keeps the last model it used.
    model = "big";
    send({ id, result: { configOptions: configOptions() } });
  },
  "session/options": ({ id }) =>
    send({ id, result: { configOptions: [select("model", "model", "small", ["small", "big"])] } }),
  "session/set_config_option": ({ id, params: { configId, value } }) => {
    const option = configOptions().find((option) => option.id === configId);
    if (!option?.options.some((choice) => choice.value === value)) {
      return send({ id, error: { code: -32602, message: "Invalid params" } });
    }
    log(`set ${configId} ${value}`);
    if (configId === "model") model = value;
    send({ id, result: { configOptions: configOptions() } });
  },
  "session/set_mode": ({ id, params }) => {
    log(`mode ${params.modeId}`);
    send({ id, result: {} });
  },
  "session/prompt": ({ id, params }) => prompt(id, params),
  "session/cancel": () => {
    if (runningPrompt?.text !== "slow") return;
    send({ id: runningPrompt.id, result: { stopReason: "cancelled" } });
  },
};

log(`pid ${process.pid}`);
createInterface({ input: process.stdin }).on("line", (line) => {
  const message = JSON.parse(line);
  if (message.id === "permission-1") {
    say(permissionPrompt.sessionId, JSON.stringify(message.result.outcome));
    return send({ id: permissionPrompt.id, result: { stopReason: "end_turn" } });
  }
  handlers[message.method]?.(message);
});
