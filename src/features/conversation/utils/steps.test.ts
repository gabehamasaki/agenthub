import assert from "node:assert/strict";
import { test } from "node:test";
import type { ToolKind } from "../../../types/tool-kind.ts";
import type { Entry } from "../types/conversation.ts";
import { describeSteps, groupSteps, type ToolEntry } from "./steps.ts";

let nextId = 0;
const ids = () => ({ id: String(nextId++), projectId: "p", agentId: "a", taskId: "t" });
const text = (): Entry => ({ ...ids(), kind: "text", text: "Vou ler." });
const tool = (toolKind: ToolKind, title: string, status: ToolEntry["status"] = "completed"): ToolEntry => ({
  ...ids(),
  kind: "tool",
  toolKind,
  title,
  status,
});

test("a message separates two groups of steps", () => {
  const blocks = groupSteps([tool("read", "a"), tool("search", "b"), text(), tool("edit", "a")]);
  assert.deepEqual(
    blocks.map((block) => (block.kind === "steps" ? block.tools.length : block.entry.kind)),
    [2, "text", 1],
  );
});

test("says what was done, without counting what failed", () => {
  const steps = [
    tool("read", "a.ts"),
    tool("read", "a.ts"),
    tool("read", "b.ts"),
    tool("execute", "pnpm test"),
    tool("execute", "pnpm test"),
    tool("edit", "a.ts", "failed"),
  ];
  assert.equal(describeSteps(steps), "Leu 2 arquivos, rodou 2 comandos e 1 ação falhou");
  assert.equal(describeSteps([tool("other", "x")]), "Fez 1 outra ação");
});
