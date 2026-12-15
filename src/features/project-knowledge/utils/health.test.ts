import assert from "node:assert/strict";
import { test } from "node:test";
import type { Memory } from "../api/project-knowledge";
import { healthOf } from "./health.ts";

const memory = (patch: Partial<Memory>): Memory => ({
  title: "Deploy",
  text: "x",
  author: null,
  ownerId: null,
  owner: null,
  links: [],
  recallCount: 0,
  lastRecalledAt: null,
  updatedAt: "2026-12-01T00:00:00Z",
  injectedCount: 0,
  scopePaths: [],
  alwaysInject: false,
  stale: false,
  expiresAt: null,
  ...patch,
});

test("injections and the agents' own recalls are told apart, since each injection is also a recall", () => {
  const health = healthOf([
    memory({ title: "A", recallCount: 5, injectedCount: 4, scopePaths: ["src/**"] }),
    memory({ title: "B", recallCount: 2 }),
    memory({ title: "C" }),
  ]);
  assert.equal(health.injected, 4);
  assert.equal(health.consulted, 3);
  assert.equal(health.neverRead, 1);
  assert.equal(health.pushed, 1);
});

test("stale notes are listed", () => {
  const health = healthOf([memory({ title: "Velha", stale: true }), memory({ title: "Viva" })]);
  assert.deepEqual(health.stale.map(({ title }) => title), ["Velha"]);
});
