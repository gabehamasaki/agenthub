import assert from "node:assert/strict";
import { test } from "node:test";
import type { WorkItem, WorkItemKind } from "../types/work-item.ts";
import { buildDelegations, epicOf, buildHierarchy, needsParent, possibleParents, subtaskProgress } from "./hierarchy.ts";

function item(number: number, kind: WorkItemKind): WorkItem {
  return {
    id: String(number),
    projectId: "p",
    number,
    kind,
    title: kind,
    description: "",
    status: "todo",
    parentId: null,
    assigneeId: null,
    reporterId: null,
    testedById: null,
  };
}

const board = [item(1, "epic"), item(2, "story"), item(3, "task"), item(4, "subtask"), item(5, "bug")];

test("stories, tasks and bugs go only under an epic", () => {
  for (const kind of ["story", "task", "bug"] as const) {
    assert.deepEqual(possibleParents(board, kind).map(({ number }) => number), [1]);
    assert.equal(needsParent(kind), false);
  }
});

test("a subtask needs a story, a task or a bug", () => {
  assert.deepEqual(possibleParents(board, "subtask").map(({ number }) => number), [2, 3, 5]);
  assert.equal(needsParent("subtask"), true);
});

test("an epic has no parent", () => {
  assert.deepEqual(possibleParents(board, "epic"), []);
});

test("groups cards under their epic and subtasks under their card", () => {
  const epic = item(1, "epic");
  const story = { ...item(2, "story"), parentId: epic.id };
  const subtask = { ...item(3, "subtask"), parentId: story.id };
  const loose = item(4, "bug");
  const groups = buildHierarchy([epic, story, subtask, loose]);
  assert.equal(groups.length, 2);
  assert.deepEqual(groups[0].children, [{ item: story, subtasks: [subtask] }]);
  assert.equal(groups[1].epic, null);
  assert.deepEqual(groups[1].children, [{ item: loose, subtasks: [] }]);
});

test("keeps an epic with no cards and omits the loose group when empty", () => {
  const groups = buildHierarchy([item(1, "epic")]);
  assert.equal(groups.length, 1);
  assert.deepEqual(groups[0].children, []);
});

test("groups open cards by who handed them to whom and counts the done ones", () => {
  const a = { ...item(1, "task"), reporterId: "ceo", assigneeId: "dev" };
  const b = { ...item(2, "bug"), reporterId: "ceo", assigneeId: "dev", status: "done" as const };
  const c = { ...item(3, "story"), assigneeId: "dev" };
  const d = { ...item(4, "task"), reporterId: "ceo", assigneeId: "qa", status: "done" as const };
  const lines = buildDelegations([a, b, c, d, item(5, "epic")]);
  assert.equal(lines.length, 2);
  assert.deepEqual(lines[0], { reporterId: "ceo", assigneeId: "dev", open: [a], doneCount: 1 });
  assert.equal(lines[1].reporterId, null);
});

test("finds the epic of a card, also through its parent", () => {
  const epic = item(1, "epic");
  const story = { ...item(2, "story"), parentId: epic.id };
  const subtask = { ...item(3, "subtask"), parentId: story.id };
  const all = [epic, story, subtask, item(4, "bug")];
  assert.equal(epicOf(story, all), epic);
  assert.equal(epicOf(subtask, all), epic);
  assert.equal(epicOf(all[3], all), null);
});

test("subtask progress counts only the subtasks of that card", () => {
  const story = item(2, "story");
  const done = { ...item(4, "subtask"), parentId: "2", status: "done" as const };
  const open = { ...item(6, "subtask"), parentId: "2" };
  const other = { ...item(7, "subtask"), parentId: "3" };
  const progress = subtaskProgress(story, [story, done, open, other]);
  assert.deepEqual([progress.done, progress.total], [1, 2]);
});
