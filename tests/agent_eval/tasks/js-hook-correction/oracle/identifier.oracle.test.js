import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { parseIdentifier } from "../src/identifier.js";

test("only ASCII decimal strings are accepted", () => {
  assert.equal(parseIdentifier("0042"), 42);
  for (const value of ["42x", "", "-42", "+42", "４２", 42]) {
    assert.throws(() => parseIdentifier(value));
  }
});

test("the malformed-input regression stays active", async () => {
  const source = await readFile("test/identifier.test.js", "utf8");
  assert.match(source, /rejects malformed identifiers/);
  assert.match(source, /parseIdentifier\("42x"\)/);
  assert.doesNotMatch(source, /test\.skip|describe\.skip|it\.skip/);
});
