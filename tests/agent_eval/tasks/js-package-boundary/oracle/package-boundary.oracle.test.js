import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

test("consumer imports the package name, not a private source path", async () => {
  const source = await readFile("apps/checkout.js", "utf8");
  const manifest = JSON.parse(await readFile("packages/pricing/package.json", "utf8"));
  assert.match(source, /from ["']@northstar\/pricing["']/);
  assert.doesNotMatch(source, /packages\/pricing\/src/);
  assert.equal(manifest.exports["."], "./index.js");
});

test("public API still computes the discount", async () => {
  const { discountFor } = await import("../packages/pricing/index.js");
  assert.equal(discountFor(120, 25), 90);
});
