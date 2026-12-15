import assert from "node:assert/strict";
import { test } from "node:test";
import { parseChangelog } from "./parse-changelog.ts";

const TEXT = `# Changelog

## [Não lançado]

- ainda não saiu

## [1.1.0] - 2026-12-15

### Adicionado

- Algo novo.

## [1.0.0] - 2026-12-14

### Adicionado

- Primeira versão.
`;

test("lists the releases from the newest, without the unreleased section", () => {
  assert.deepEqual(
    parseChangelog(TEXT).map(({ version, date }) => [version, date]),
    [
      ["1.1.0", "2026-12-15"],
      ["1.0.0", "2026-12-14"],
    ],
  );
});

test("keeps the categories of each release as its body", () => {
  assert.equal(parseChangelog(TEXT)[0].body, "### Adicionado\n\n- Algo novo.");
});
