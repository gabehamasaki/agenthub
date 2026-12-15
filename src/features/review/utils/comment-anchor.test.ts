import assert from "node:assert/strict";
import { test } from "node:test";
import type { ReviewComment } from "../api/review.ts";
import { isOutdated, quoteLines } from "./comment-anchor.ts";
import { parseUnifiedDiff } from "./unified-diff.ts";

const DIFF = "@@ -1,3 +1,3 @@\n keep\n-old\n+new\n+more\n tail\n";
const parsed = parseUnifiedDiff(DIFF);
const rows = parsed.kind === "text" ? parsed.hunks.flatMap((hunk) => hunk.rows) : [];

function comment(overrides: Partial<ReviewComment>): ReviewComment {
  return {
    id: "1",
    path: "a.ts",
    side: "new",
    firstLine: 2,
    lastLine: 3,
    quoted: "new\nmore",
    body: "why?",
    isResolved: false,
    ...overrides,
  };
}

test("quotes a range of lines of one side", () => {
  assert.equal(quoteLines(rows, "new", 2, 3), "new\nmore");
  assert.equal(quoteLines(rows, "old", 2, 2), "old");
});

test("has no quote for lines the diff does not show", () => {
  assert.equal(quoteLines(rows, "new", 9, 9), null);
});

test("tells when the commented lines changed or left the diff", () => {
  assert.equal(isOutdated(comment({}), rows), false);
  assert.equal(isOutdated(comment({ quoted: "something else" }), rows), true);
  assert.equal(isOutdated(comment({ firstLine: 9, lastLine: 9 }), rows), true);
});
