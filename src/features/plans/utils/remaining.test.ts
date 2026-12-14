import assert from "node:assert/strict";
import { test } from "node:test";
import type { PlanLimit } from "../types/plan.ts";
import { remainingInPlan } from "./remaining.ts";

const limit = (group: string | null, window: PlanLimit["window"], usedPercent: number): PlanLimit => ({
  group,
  window,
  usedPercent,
  resetsAt: null,
});

test("the tightest window of a plan decides what is left", () => {
  assert.equal(remainingInPlan([limit(null, "fiveHours", 78), limit(null, "weekly", 47)]), 22);
});

test("a spent group of models does not hide another that still has room", () => {
  const limits = [
    limit("Gemini", "fiveHours", 10),
    limit("Gemini", "weekly", 64),
    limit("Claude and GPT", "weekly", 100),
  ];
  assert.equal(remainingInPlan(limits), 36);
});

test("a plan without limits has nothing to show", () => {
  assert.equal(remainingInPlan([]), null);
});
