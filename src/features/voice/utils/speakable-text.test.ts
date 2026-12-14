import assert from "node:assert/strict";
import { test } from "node:test";
import { speakableText } from "./speakable-text.ts";

test("reads the words and leaves code and formatting out", () => {
  const answer = [
    "## Pronto",
    "",
    "Criei o **arquivo** `notas.txt`, veja [o guia](docs/guia.md).",
    "",
    "```ts",
    "const x = 1;",
    "```",
    "- primeiro passo",
    "1. segundo passo",
  ].join("\n");
  assert.equal(
    speakableText(answer),
    "Pronto\nCriei o arquivo notas.txt, veja o guia.\nprimeiro passo\nsegundo passo",
  );
});

test("keeps snake case names whole", () => {
  assert.equal(speakableText("Use read_file e list_files."), "Use read_file e list_files.");
});
