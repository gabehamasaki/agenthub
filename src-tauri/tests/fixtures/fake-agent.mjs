// A minimal ACP agent. The prompt text chooses what it does.
import { appendFileSync } from "node:fs";
import { createInterface } from "node:readline";

const log = (line) => appendFileSync(process.env.FAKE_AGENT_LOG, `${line}\n`);
const send = (message) => process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`);
const update = (sessionId, values) =>
  send({ method: "session/update", params: { sessionId, update: values } });
const say = (sessionId, text) =>
  update(sessionId, { sessionUpdate: "agent_message_chunk", content: { type: "text", text } });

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
  if (text === "permission") {
    permissionPrompt = { id, sessionId };
    return send({
      id: "permission-1",
      method: "session/request_permission",
      params: {
        sessionId,
        toolCall: { toolCallId: "call", title: "Terminal", rawInput: { command: "mkdir docs" } },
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
    log(`started in ${process.cwd()}`);
    send({ id, result: { sessionId: "fresh" } });
  },
  "session/resume": ({ id, params }) => {
    if (params.sessionId === "missing") {
      return send({ id, error: { code: -32002, message: "Resource not found" } });
    }
    send({ id, result: {} });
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
