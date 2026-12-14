import { test } from "node:test";
import assert from "node:assert/strict";
import { Snippets } from "../src/core/snippets.ts";

function memory() {
  const m = new Map();
  return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, v) };
}

test("snippets are saved, listed newest first and removed", () => {
  const s = new Snippets(memory());
  s.add("a", "1");
  s.add("b", "2");
  assert.deepEqual(s.list().map((x) => x.title), ["b", "a"]);
  s.remove(s.list()[0].id);
  assert.deepEqual(s.list().map((x) => x.title), ["a"]);
});

test("snippets survive a reload and ignore broken storage", () => {
  const store = memory();
  new Snippets(store).add("keep", "x");
  assert.equal(new Snippets(store).list().length, 1);
  store.setItem("claudia.snippets", "{not json");
  assert.deepEqual(new Snippets(store).list(), []);
});

test("snippets ignore empty text", () => {
  const s = new Snippets(memory());
  s.add("t", "   ");
  assert.equal(s.list().length, 0);
});
