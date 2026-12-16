import assert from "node:assert/strict";
import { test } from "node:test";
import { type PaletteCommand, agentCommands, matchCommands, playbookCommands } from "./palette.ts";

const commands: PaletteCommand[] = [
  { kind: "page", id: "board", title: "Ir para Quadro", hint: "Tela" },
  { kind: "page", id: "review", title: "Ir para Revisão", hint: "Tela" },
  ...agentCommands([{ id: "zeca", name: "Zeca", roleTitle: "Dev" }]),
  ...playbookCommands([
    { id: "bugfix", title: "Corrigir um bug", steps: 3 },
    { id: "feature-tdd", title: "Feature com TDD", steps: 3 },
  ]),
];

const ids = (query: string) => matchCommands(commands, query).map(({ id }) => id);

test("matches screens and playbooks by their title", () => {
  assert.deepEqual(ids("quadro"), ["board"]);
  assert.deepEqual(ids("corrigir"), ["/bugfix"]);
  assert.equal(ids("").length, 5);
  assert.deepEqual(ids("zeca"), ["zeca"]);
  assert.deepEqual(ids("dev"), []);
  assert.equal(ids("zzz").length, 0);
});

test("a slash narrows to the playbooks", () => {
  assert.deepEqual(ids("/bug"), ["/bugfix"]);
  assert.deepEqual(ids("/"), ["/bugfix", "/feature-tdd"]);
});
