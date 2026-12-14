import { test } from "node:test";
import assert from "node:assert/strict";
import { lines, asCode, copyChoices } from "../src/core/ocr-text.ts";

test("asCode strips line numbers and keeps indentation", () => {
  assert.equal(asCode("1 | a\n2 |   b"), "a\n  b");
  assert.equal(asCode("12: x = 1\n13:     y = 2"), "x = 1\n    y = 2");
});

test("asCode leaves text without line numbers alone", () => {
  assert.equal(asCode("hello 1 | 2\nworld"), "hello 1 | 2\nworld");
});

test("asCode does not strip when only some lines are numbered", () => {
  assert.equal(asCode("1 | a\nplain"), "1 | a\nplain");
});

test("lines drops empty lines and trims", () => {
  assert.deepEqual(lines("a\n\n  b  \n"), ["a", "b"]);
  assert.deepEqual(lines(""), []);
});

test("copyChoices lists all, code, then each line", () => {
  const c = copyChoices("a\nb");
  assert.deepEqual(c.map((x) => x.label), ["Copy all", "Copy as code", "a", "b"]);
  assert.equal(c[0].value, "a\nb");
});

test("copyChoices of nothing is empty", () => {
  assert.deepEqual(copyChoices(""), []);
});
