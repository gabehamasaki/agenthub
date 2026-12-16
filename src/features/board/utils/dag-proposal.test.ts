import assert from "node:assert/strict";
import { test } from "node:test";
import type { DagNode } from "../types/work-item.ts";
import { removeNode, renameNode } from "./dag-proposal.ts";

function node(key: string, dependsOn: string[] = []): DagNode {
  return { key, kind: "task", title: key, description: "", assigneeId: null, dependsOn, autonomy: null };
}

test("removing a card also stops the others from waiting for it", () => {
  const proposal = { nodes: [node("a"), node("b", ["a"]), node("c", ["a", "b"])] };
  const result = removeNode(proposal, "a");
  assert.deepEqual(result.nodes.map(({ key }) => key), ["b", "c"]);
  assert.deepEqual(result.nodes[1].dependsOn, ["b"]);
  assert.deepEqual(result.nodes[0].dependsOn, []);
});

test("renaming changes only the title of that card", () => {
  const proposal = { nodes: [node("a"), node("b")] };
  const result = renameNode(proposal, "b", "Novo");
  assert.deepEqual(result.nodes.map(({ title }) => title), ["a", "Novo"]);
});
