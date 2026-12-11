import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { checkoutTotal } from "../apps/checkout.js";

test("checkout uses the pricing package public entry point", async () => {
  const source = await readFile(new URL("../apps/checkout.js", import.meta.url), "utf8");
  assert.match(source, /from ["']@northstar\/pricing["']/);
  assert.doesNotMatch(source, /packages\/pricing\/src/);
});

test("checkout keeps the published discount behavior", () => {
  assert.equal(checkoutTotal(120, 25), 90);
});
