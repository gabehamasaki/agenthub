import assert from "node:assert/strict";
import { test } from "node:test";
import { matchPlaybooks } from "./palette.ts";

const playbooks = [
  { id: "bugfix", title: "Corrigir um bug", steps: 3 },
  { id: "feature-tdd", title: "Feature com TDD", steps: 3 },
];

test("matches by the command or by the title, with or without the slash", () => {
  assert.deepEqual(matchPlaybooks(playbooks, "/bug").map(({ id }) => id), ["bugfix"]);
  assert.deepEqual(matchPlaybooks(playbooks, "tdd").map(({ id }) => id), ["feature-tdd"]);
  assert.deepEqual(matchPlaybooks(playbooks, "corrigir").map(({ id }) => id), ["bugfix"]);
  assert.equal(matchPlaybooks(playbooks, "").length, 2);
  assert.equal(matchPlaybooks(playbooks, "zzz").length, 0);
});
