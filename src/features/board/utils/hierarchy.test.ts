import assert from "node:assert/strict";
import { test } from "node:test";
import type { WorkItem, WorkItemKind } from "../types/work-item.ts";
import { buildHierarchy, needsParent, possibleParents } from "./hierarchy.ts";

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
