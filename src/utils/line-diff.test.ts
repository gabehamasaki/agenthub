import assert from "node:assert/strict";
import { test } from "node:test";
import { diffLines } from "./line-diff.ts";

const show = (before: string | null, after: string) =>
  diffLines(before, after).map(({ type, text }) => `${{ same: " ", added: "+", removed: "-" }[type]}${text}`);

test("marks the lines that changed and keeps the rest", () => {
  assert.deepEqual(show("a\nb\nc\n", "a\nB\nc\nd\n"), [" a", "-b", "+B", " c", "+d"]);
});

test("a new file is all additions", () => {
  assert.deepEqual(show(null, "one\ntwo"), ["+one", "+two"]);
});

test("finds lines that moved around a change", () => {
  assert.deepEqual(show("x\ny\nz", "y\nz\nx"), ["-x", " y", " z", "+x"]);
});

test("replaces the whole middle of files too big to compare", () => {
  const old = Array.from({ length: 600 }, (_, i) => `old ${i}`).join("\n");
  const next = Array.from({ length: 600 }, (_, i) => `new ${i}`).join("\n");
  const lines = diffLines(`head\n${old}\ntail`, `head\n${next}\ntail`);
  assert.equal(lines.length, 1202);
  assert.deepEqual([lines[0].type, lines[1].type, lines[601].type, lines.at(-1)?.type], ["same", "removed", "added", "same"]);
});
