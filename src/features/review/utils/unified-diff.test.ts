import assert from "node:assert/strict";
import { test } from "node:test";
import { parseUnifiedDiff } from "./unified-diff.ts";

const DIFF = `diff --git a/a.txt b/a.txt
index 111..222 100644
--- a/a.txt
+++ b/a.txt
@@ -1,3 +1,4 @@ function main
 um
-dois
+DOIS
 tres
+quatro
\\ No newline at end of file
@@ -20 +21 @@
-x
+y
`;

test("numbers the lines of each side and marks what changed", () => {
  const parsed = parseUnifiedDiff(DIFF);
  assert.equal(parsed.kind, "text");
  if (parsed.kind !== "text") return;
  assert.equal(parsed.hunks.length, 2);
  assert.equal(parsed.hunks[0].header, "@@ -1,3 +1,4 @@ function main");
  const rows = parsed.hunks[0].rows.map(({ type, text, oldNumber, newNumber }) => [type, text, oldNumber, newNumber]);
  assert.deepEqual(rows, [
    ["context", "um", 1, 1],
    ["removed", "dois", 2, null],
    ["added", "DOIS", null, 2],
    ["context", "tres", 3, 3],
    ["added", "quatro", null, 4],
  ]);
  assert.deepEqual(parsed.hunks[1].rows.map(({ oldNumber, newNumber }) => [oldNumber, newNumber]), [
    [20, null],
    [null, 21],
  ]);
});

test("knows a binary file and an empty diff", () => {
  assert.deepEqual(parseUnifiedDiff("diff --git a/x.png b/x.png\nBinary files a/x.png and b/x.png differ\n"), {
    kind: "binary",
  });
  assert.deepEqual(parseUnifiedDiff(""), { kind: "empty" });
  assert.deepEqual(parseUnifiedDiff("diff --git a/x b/x\nold mode 100644\nnew mode 100755\n"), { kind: "empty" });
});

test("keeps a line that starts with the marks of a diff", () => {
  const parsed = parseUnifiedDiff("@@ -1 +1 @@\n---- a\n++++ b\n");
  assert.equal(parsed.kind, "text");
  if (parsed.kind !== "text") return;
  assert.deepEqual(parsed.hunks[0].rows.map(({ type, text }) => [type, text]), [
    ["removed", "--- a"],
    ["added", "+++ b"],
  ]);
});
