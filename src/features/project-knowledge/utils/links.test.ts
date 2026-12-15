import assert from "node:assert/strict";
import { test } from "node:test";
import type { Memory } from "../api/project-knowledge";
import { citedBy, linkEdges, resolveLink } from "./links.ts";

const note = (title: string, ownerId: string | null, links: string[]): Memory => ({
  title,
  text: "",
  author: null,
  ownerId,
  owner: ownerId,
  links,
  recallCount: 0,
  injectedCount: 0,
  scopePaths: [],
  alwaysInject: false,
  stale: false,
  expiresAt: null,
  lastRecalledAt: null,
  updatedAt: "2026-12-01T00:00:00Z",
});

const memories = [
  note("Deploy", null, []),
  note("Deploy", "zeca", []),
  note("Segredo", "bento", []),
  note("Estado", "zeca", ["Deploy", "Segredo"]),
  note("Mapa", null, ["deploy"]),
];

test("a link reaches the own note before the projects' and never another agent's", () => {
  assert.equal(resolveLink(memories, memories[3], "Deploy"), memories[1]);
  assert.equal(resolveLink(memories, memories[4], "deploy"), memories[0]);
  assert.equal(resolveLink(memories, memories[3], "Segredo"), undefined);
});

test("lists the notes that lead to another", () => {
  assert.deepEqual(citedBy(memories, memories[0]), [memories[4]]);
  assert.deepEqual(citedBy(memories, memories[1]), [memories[3]]);
});

test("turns the links into edges between the notes that exist", () => {
  assert.deepEqual(linkEdges(memories), [
    ["zeca|Estado", "zeca|Deploy"],
    ["project|Mapa", "project|Deploy"],
  ]);
});
