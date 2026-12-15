import assert from "node:assert/strict";
import { test } from "node:test";
import type { ReviewComment } from "../api/review.ts";
import { reviewMessage } from "./review-message.ts";

function comment(overrides: Partial<ReviewComment>): ReviewComment {
  return {
    id: "1",
    path: "src/a.ts",
    side: "new",
    firstLine: 4,
    lastLine: 4,
    quoted: "const a = 1;",
    body: " Por que 1? ",
    isResolved: false,
    ...overrides,
  };
}

test("lists the open comments with their place, the quoted lines and the text", () => {
  const message = reviewMessage([
    comment({}),
    comment({ id: "2", path: "b.css", side: "old", firstLine: 2, lastLine: 3, quoted: "a\nb", body: "Voltar." }),
  ]);
  assert.match(message, /### src\/a\.ts, linha 4\n> const a = 1;\n\nPor que 1\?/);
  assert.match(message, /### b\.css, linhas 2-3 \(antes da mudança\)\n> a\n> b\n\nVoltar\./);
});

test("leaves out the resolved comments", () => {
  const message = reviewMessage([comment({ isResolved: true, body: "Já resolvido" }), comment({ id: "2", body: "Aberto" })]);
  assert.doesNotMatch(message, /Já resolvido/);
  assert.match(message, /Aberto/);
});
