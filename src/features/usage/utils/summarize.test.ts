import assert from "node:assert/strict";
import { test } from "node:test";
import type { DailySpend } from "../types/daily-spend.ts";
import { formatCost, localDay, tallyBy, tallyByDay, total } from "./summarize.ts";

const spend = (day: string, model: string, tokens: number, costMicros: number | null): DailySpend => ({
  day,
  projectId: "p",
  projectName: "AgentHub",
  agentId: "a",
  agentName: "Zeca",
  model,
  inputTokens: tokens,
  outputTokens: 0,
  cacheReadTokens: 0,
  cacheWriteTokens: 0,
  estimatedCostMicros: costMicros,
});

test("models without a price add tokens but no cost", () => {
  const sum = total([spend("2026-12-14", "claude-opus-5-5", 100, 400), spend("2026-12-14", "claude-default", 50, null)]);
  assert.deepEqual(sum, { key: "total", label: "Total", tokens: 150, costMicros: 400, unpricedTokens: 50 });
});

test("the costliest comes first", () => {
  const tallies = tallyBy(
    [spend("2026-12-14", "cheap", 1000, 10), spend("2026-12-14", "dear", 10, 900), spend("2026-12-15", "cheap", 1000, 10)],
    ({ model }) => model,
    ({ model }) => model,
  );
  assert.deepEqual(
    tallies.map(({ key, tokens, costMicros }) => [key, tokens, costMicros]),
    [
      ["dear", 10, 900],
      ["cheap", 2000, 20],
    ],
  );
});

test("days without spending still get a bar", () => {
  const days = tallyByDay([spend("2026-12-31", "m", 5, 5)], "2026-12-30", "2027-01-01");
  assert.deepEqual(
    days.map(({ key, tokens }) => [key, tokens]),
    [
      ["2026-12-30", 0],
      ["2026-12-31", 5],
      ["2027-01-01", 0],
    ],
  );
});

test("local days count back from the user's today", () => {
  assert.equal(localDay(0, new Date(2026, 0, 1, 23, 30)), "2026-01-01");
  assert.equal(localDay(1, new Date(2026, 0, 1, 23, 30)), "2025-12-31");
});

test("a fraction of a cent is not shown as zero", () => {
  assert.match(formatCost(0), /^US\$\s0,00$/);
  assert.match(formatCost(5), /^< US\$\s0,01$/);
  assert.match(formatCost(3_400_000), /^US\$\s3,40$/);
});
