import assert from "node:assert/strict";
import { test } from "node:test";
import type { Memory } from "../api/project-knowledge";
import { BRAIN_HEIGHT, BRAIN_WIDTH, authorsOf, colorOfAuthor, placesOf, sizeOf, statsOf } from "./brain.ts";

const memory = (patch: Partial<Memory>): Memory => ({
  title: "Deploy",
  text: "x",
  author: null,
  recallCount: 0,
  injectedCount: 0,
  scopePaths: [],
  alwaysInject: false,
  stale: false,
  expiresAt: null,
  lastRecalledAt: null,
  updatedAt: "2026-12-01T00:00:00Z",
  ...patch,
});

test("the notes land inside the board, apart from each other, the same way every time", () => {
  const titles = Array.from({ length: 12 }, (_, index) => `Nota ${index}`);
  const places = placesOf(titles);
  assert.deepEqual(placesOf([...titles].reverse()), places);
  for (const { x, y } of places.values()) {
    assert.ok(x > 0 && x < BRAIN_WIDTH && y > 0 && y < BRAIN_HEIGHT);
  }
  const all = [...places.values()];
  const closest = Math.min(...all.flatMap((a, i) => all.slice(i + 1).map((b) => Math.hypot(a.x - b.x, a.y - b.y))));
  assert.ok(closest > 40, `closest pair is ${closest}px apart`);
});

test("linked notes are drawn closer than unlinked ones", () => {
  const titles = Array.from({ length: 10 }, (_, index) => `Nota ${index}`);
  const distance = (places: Map<string, { x: number; y: number }>) => {
    const a = places.get("Nota 0") ?? { x: 0, y: 0 };
    const b = places.get("Nota 9") ?? { x: 0, y: 0 };
    return Math.hypot(a.x - b.x, a.y - b.y);
  };
  const apart = distance(placesOf(titles));
  const linked = distance(placesOf(titles, [["Nota 0", "Nota 9"]]));
  assert.ok(linked <= apart, `${linked} should not be farther than ${apart}`);
  assert.ok(linked < 260, `linked notes are ${linked}px apart`);
});

test("a note grows with its consultations, up to a limit", () => {
  assert.ok(sizeOf(memory({ recallCount: 3 })) > sizeOf(memory({})));
  assert.equal(sizeOf(memory({ recallCount: 8 })), sizeOf(memory({ recallCount: 80 })));
});

test("the owner and each agent have their own color", () => {
  const authors = authorsOf([memory({ author: "Zeca" }), memory({}), memory({ author: "Bento" })]);
  assert.deepEqual(authors, [null, "Bento", "Zeca"]);
  assert.equal(colorOfAuthor(null, authors), "var(--lamp)");
  assert.notEqual(colorOfAuthor("Zeca", authors), colorOfAuthor("Bento", authors));
});

test("counts what was consulted in the last 30 days and what never was", () => {
  const now = Date.parse("2026-12-15T12:00:00Z");
  const stats = statsOf(
    [
      memory({ recallCount: 2, lastRecalledAt: "2026-12-10T00:00:00Z" }),
      memory({ recallCount: 1, lastRecalledAt: "2026-10-01T00:00:00Z" }),
      memory({}),
    ],
    now,
  );
  assert.deepEqual(stats, { total: 3, consultedRecently: 1, neverConsulted: 1 });
});
