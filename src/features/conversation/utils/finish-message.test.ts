import assert from "node:assert/strict";
import { test } from "node:test";
import type { Entry } from "../types/conversation.ts";
import { finishMessage } from "./finish-message.ts";

const text = (id: string, content: string): Entry => ({
  id,
  projectId: "p",
  agentId: "a",
  taskId: "t",
  kind: "text",
  text: content,
});

test("offers the options of the last message", () => {
  const entries = [
    text("1", "Vou conferir.\n\n```opcoes\nIgnorada\n```"),
    { id: "2", projectId: "p", agentId: "a", taskId: "t", kind: "tool", toolKind: "read", title: "x", status: "completed" } as Entry,
    text("3", "Tudo pronto.\n\n```opcoes\nSeguir para a revisão (recomendado)\nPedir ajustes\n```"),
  ];
  assert.deepEqual(finishMessage(entries), {
    text: "Tudo pronto.",
    choices: [
      { label: "Seguir para a revisão", isRecommended: true },
      { label: "Pedir ajustes", isRecommended: false },
    ],
  });
});

test("has no options when the agent offered none, or said nothing", () => {
  assert.deepEqual(finishMessage([text("1", "Pronto.")]), { text: "Pronto.", choices: [] });
  assert.deepEqual(finishMessage([]), { text: "", choices: [] });
});
