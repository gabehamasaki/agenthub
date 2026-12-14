import assert from "node:assert/strict";
import { test } from "node:test";
import { headingId, linkTarget, resolvePath } from "./links.ts";

test("opens only web pages, sections and Markdown files", () => {
  assert.deepEqual(linkTarget("https://tauri.app/a.md"), { type: "web", url: "https://tauri.app/a.md" });
  assert.deepEqual(linkTarget("#op%C3%A7%C3%B5es"), { type: "section", id: "opções" });
  assert.deepEqual(linkTarget("docs/rules.md:12"), { type: "document", path: "docs/rules.md" });
  assert.deepEqual(linkTarget("rules.md#frete"), { type: "document", path: "rules.md" });
  for (const href of ["javascript:alert(1)", "file:///etc/a.md", "mailto:a@b.c", "src/main.ts", "100%.ts"]) {
    assert.equal(linkTarget(href), null, href);
  }
});

test("resolves paths from the file that has the link", () => {
  const resolve = (path: string) => resolvePath(path, "docs/api", "/home/ana/loja");
  assert.equal(resolve("./frete.md"), "docs/api/frete.md");
  assert.equal(resolve("../../README.md"), "README.md");
  assert.equal(resolve("/docs/a.md"), "docs/a.md");
  assert.equal(resolve("/home/ana/loja/docs/a.md"), "docs/a.md");
});

test("names headings as GitHub does", () => {
  assert.equal(headingId("Opções de frete (2026)"), "opções-de-frete-2026");
});
