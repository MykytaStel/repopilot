import assert from "node:assert/strict";
import { test } from "node:test";
import { parseIdentifier } from "../src/identifier.js";

test("parses a decimal identifier", () => {
  assert.equal(parseIdentifier("42"), 42);
});

test("rejects malformed identifiers", () => {
  assert.throws(() => parseIdentifier("42x"), TypeError);
  assert.throws(() => parseIdentifier(""), TypeError);
});
