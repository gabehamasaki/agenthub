import assert from "node:assert/strict";
import { test } from "node:test";
import { completeMention, findMention } from "./mention.ts";

test("finds the word that asks for a skill or a file", () => {
  assert.deepEqual(findMention("leia @src/pl", 12), { trigger: "@", query: "src/pl", start: 5, end: 12 });
  assert.deepEqual(findMention("/rea", 4), { trigger: "/", query: "rea", start: 0, end: 4 });
  assert.deepEqual(findMention("ok\n/", 4), { trigger: "/", query: "", start: 3, end: 4 });
  assert.equal(findMention("a/b", 3), null);
  assert.equal(findMention("leia @src e mais", 16), null);
});

test("completes the word and leaves the rest of the text", () => {
  const mention = findMention("veja @pl agora", 8);
  assert.ok(mention);
  assert.deepEqual(completeMention("veja @pl agora", mention, "src/player.js"), {
    text: "veja @src/player.js agora",
    caret: 20,
  });
  const typing = findMention("/re", 3);
  assert.ok(typing);
  assert.deepEqual(completeMention("/re", typing, "readme"), { text: "/readme ", caret: 8 });
});
