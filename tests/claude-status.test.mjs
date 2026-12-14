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

import { geminiCliHelp } from "../src/core/claude-status.ts";

test("gemini cli not installed: install and sign-in steps", () => {
  const h = geminiCliHelp({ installed: false, problem: null });
  assert.equal(h.title, "Gemini CLI is not installed");
  assert.ok(h.steps.some((s) => s.includes("npm install -g @google/gemini-cli")));
  assert.ok(h.steps.some((s) => s.includes("work or school account")));
});

test("gemini cli installed but not signed in: says personal Google accounts no longer work and points to Antigravity", () => {
  const h = geminiCliHelp({ installed: true, problem: "signin" });
  assert.equal(h.title, "Gemini CLI needs you to sign in");
  const all = h.steps.join(" ");
  assert.match(all, /personal Google accounts/);
  assert.match(all, /Antigravity/);
});

test("gemini cli ready: no help card", () => {
  assert.equal(geminiCliHelp({ installed: true, problem: null }), null);
});

import { antigravityHelp } from "../src/core/claude-status.ts";

test("antigravity not installed: points to its install page and the sign-in step", () => {
  const h = antigravityHelp({ installed: false, problem: null });
  assert.equal(h.title, "Antigravity CLI is not installed");
  assert.ok(h.steps.some((s) => s.includes("antigravity.google/docs/cli")));
  assert.ok(h.steps.some((s) => s.includes("Run agy in a terminal and sign in")));
});

test("antigravity installed but not signed in", () => {
  const h = antigravityHelp({ installed: true, problem: "signin" });
  assert.equal(h.title, "Antigravity CLI needs you to sign in");
});

test("antigravity ready: no help card", () => {
  assert.equal(antigravityHelp({ installed: true, problem: null }), null);
});
