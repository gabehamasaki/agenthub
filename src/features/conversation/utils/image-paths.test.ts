import assert from "node:assert/strict";
import { test } from "node:test";
import { imagePathsIn, mimeTypeOf } from "./image-paths.ts";

test("finds the absolute paths to images in a message", () => {
  const text = "Salvei em `/tmp/shot.png` e também C:\\Users\\a\\print.JPG.\nVeja:\n- /home/u/foto.png\n- /x/y.webp";
  assert.deepEqual(imagePathsIn(text), ["/tmp/shot.png", "C:\\Users\\a\\print.JPG", "/home/u/foto.png", "/x/y.webp"]);
});

test("ignores relative paths, other files and repeated mentions", () => {
  assert.deepEqual(imagePathsIn("src/logo.png e /etc/notes.txt"), []);
  assert.deepEqual(imagePathsIn("/a/b.png /a/b.png"), ["/a/b.png"]);
  assert.deepEqual(imagePathsIn("/a/b.pngx"), []);
});

test("tells the type of the image by its extension", () => {
  assert.equal(mimeTypeOf("/a/b.JPG"), "image/jpeg");
  assert.equal(mimeTypeOf("/a/b.webp"), "image/webp");
});
