import { test } from "node:test";
import assert from "node:assert/strict";
import { formatJson, diffLines, testRegex, b64, sha256 } from "../src/core/devtools.ts";

test("formatJson indents with two spaces", () => {
  assert.deepEqual(formatJson('{"a":1,"b":[2]}'), { ok: true, value: '{\n  "a": 1,\n  "b": [\n    2\n  ]\n}' });
});

test("formatJson reports bad JSON", () => {
  const r = formatJson("{");
  assert.equal(r.ok, false);
  assert.ok(r.error.length > 0);
});

test("diffLines marks same, deleted and added lines", () => {
  assert.deepEqual(diffLines("a\nb", "a\nc"), [
    { kind: "same", text: "a" },
    { kind: "del", text: "b" },
    { kind: "add", text: "c" },
  ]);
});

test("diffLines of equal text is all same", () => {
  assert.deepEqual(diffLines("x", "x"), [{ kind: "same", text: "x" }]);
});

test("testRegex returns matches", () => {
  assert.deepEqual(testRegex("\\d+", "g", "a1 b22"), { ok: true, matches: ["1", "22"] });
});

test("testRegex reports a bad pattern", () => {
  assert.equal(testRegex("(", "", "x").ok, false);
});

test("testRegex does not hang on huge input", () => {
  const r = testRegex("a", "g", "a".repeat(500000));
  assert.equal(r.ok, true);
  assert.ok(r.matches.length <= 100000);
});

test("b64 encodes and decodes text, including non-ASCII", () => {
  assert.equal(b64("hi", "encode"), "aGk=");
  assert.equal(b64("aGk=", "decode"), "hi");
  assert.equal(b64(b64("café", "encode"), "decode"), "café");
});

test("b64 decode of garbage gives a clear error", () => {
  assert.throws(() => b64("***", "decode"), /not valid base64/i);
});

test("sha256 of empty text", async () => {
  assert.equal(await sha256(""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
});
