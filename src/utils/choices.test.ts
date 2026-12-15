import assert from "node:assert/strict";
import { test } from "node:test";
import { splitChoices } from "./choices.ts";

test("takes the answers out of a final opcoes block", () => {
  const text = "Para quem é a loja?\n\n```opcoes\n- Quem compra café (recomendado)\n2. Cafeterias\n\n```\n";
  assert.deepEqual(splitChoices(text), {
    text: "Para quem é a loja?",
    choices: [
      { label: "Quem compra café", isRecommended: true },
      { label: "Cafeterias", isRecommended: false },
    ],
  });
});

test("leaves other code blocks and blocks in the middle alone", () => {
  for (const text of ["```ts\nconst a = 1;\n```", "```opcoes\nA\n```\n\nE depois?", "Sem pergunta."]) {
    assert.deepEqual(splitChoices(text), { text, choices: [] });
  }
});
