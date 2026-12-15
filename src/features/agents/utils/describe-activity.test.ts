import assert from "node:assert/strict";
import { test } from "node:test";
import { describeRetry } from "./describe-activity.ts";

const now = new Date(2026, 11, 15, 10, 0);

test("tells only the time when the agent tries again today", () => {
  assert.equal(describeRetry(new Date(2026, 11, 15, 15, 30).getTime(), now), "às 15:30");
});

test("tells the day too when it is not today", () => {
  assert.equal(describeRetry(new Date(2026, 11, 16, 9, 5).getTime(), now), "dia 16/12 às 09:05");
});
