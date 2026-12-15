import assert from "node:assert/strict";
import { test } from "node:test";
import { addAttachments, baseName, withAttachments } from "./attachments.ts";

test("names a file by the end of its path, on either system", () => {
  assert.equal(baseName("/home/ana/design/mock.png"), "mock.png");
  assert.equal(baseName("C:\\Users\\ana\\mock.png"), "mock.png");
});

test("lists the attachments after the message", () => {
  assert.equal(withAttachments("Veja isto", []), "Veja isto");
  assert.equal(withAttachments("Veja isto\n", ["/a/b.png", "/c.pdf"]), "Veja isto\n\nAnexos:\n- /a/b.png\n- /c.pdf");
  assert.equal(withAttachments("  ", ["/a/b.png"]), "Anexos:\n- /a/b.png");
});

test("does not attach the same file twice", () => {
  assert.deepEqual(addAttachments(["/a"], ["/b", "/a"]), ["/a", "/b"]);
});
