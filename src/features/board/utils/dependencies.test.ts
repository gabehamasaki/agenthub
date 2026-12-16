import assert from "node:assert/strict";
import { test } from "node:test";
import type { WorkItem, WorkItemStatus } from "../types/work-item.ts";
import { blockersOf } from "./dependencies.ts";

function card(number: number, status: WorkItemStatus): WorkItem {
  return {
    id: String(number),
    projectId: "p",
    number,
    kind: "task",
    title: "task",
    description: "",
    status,
    parentId: null,
    assigneeId: null,
    reporterId: null,
    testedById: null,
  };
}

test("a card is blocked only by the dependencies that are not done", () => {
  const items = [card(1, "todo"), card(2, "inProgress"), card(3, "done")];
  const dependencies = [
    { itemId: "1", dependsOnId: "2" },
    { itemId: "1", dependsOnId: "3" },
  ];
  assert.deepEqual(blockersOf(items[0], dependencies, items).map(({ number }) => number), [2]);
  assert.deepEqual(blockersOf(items[1], dependencies, items), []);
});
