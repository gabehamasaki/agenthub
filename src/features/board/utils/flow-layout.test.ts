import assert from "node:assert/strict";
import { test } from "node:test";
import type { WorkItem } from "../types/work-item.ts";
import { layoutFlow, USER_NODE } from "./flow-layout.ts";

const card = (number: number, reporterId: string | null, assigneeId: string | null): WorkItem => ({
  id: `c${number}`,
  projectId: "p",
  number,
  kind: "task",
  title: `Card ${number}`,
  description: "",
  status: "inProgress",
  parentId: null,
  assigneeId,
  reporterId,
  testedById: null,
});

const people = [
  { id: "ceo", reportsTo: null },
  { id: "lead", reportsTo: "ceo" },
  { id: "dev", reportsTo: "lead" },
];

test("puts the user, the CEO and their reports in columns going right", () => {
  const layout = layoutFlow([card(1, null, "ceo"), card(2, "ceo", "lead"), card(3, "lead", "dev")], people);
  const rowOf = (id: string) => layout.nodes.find((node) => node.id === id)?.x ?? -1;
  assert.ok(rowOf(USER_NODE) < rowOf("ceo"));
  assert.ok(rowOf("ceo") < rowOf("lead"));
  assert.ok(rowOf("lead") < rowOf("dev"));
  assert.equal(layout.edges.length, 3);
});

test("leaves out unassigned and self-assigned cards", () => {
  const layout = layoutFlow([card(1, "ceo", null), card(2, "ceo", "ceo")], people);
  assert.deepEqual(layout.nodes, []);
});
