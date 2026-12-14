import { test } from "node:test";
import assert from "node:assert/strict";
import { claudeHelp } from "../src/core/claude-status.ts";

test("not installed: says so and gives the install command", () => {
  const h = claudeHelp({ installed: false, problem: null });
  assert.equal(h.title, "Claude Code is not installed");
  assert.ok(h.steps.some((s) => s.includes("npm install -g @anthropic-ai/claude-code")));
});

test("installed but not signed in: tells the user to sign in once", () => {
  const h = claudeHelp({ installed: true, problem: "signin" });
  assert.equal(h.title, "Claude Code needs you to sign in");
  assert.ok(h.steps.some((s) => s.includes("Run claude in a terminal and sign in")));
});

test("ready: no help card", () => {
  assert.equal(claudeHelp({ installed: true, problem: null }), null);
});
