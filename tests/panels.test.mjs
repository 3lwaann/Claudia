import { test } from "node:test";
import assert from "node:assert/strict";
import { PANELS, PANEL_IDS } from "../src/core/panels.ts";

test("Claudia has exactly these panels, in this order", () => {
  assert.deepEqual(PANEL_IDS, ["chat", "clips", "ocr", "code", "phone", "settings"]);
});

test("every panel has a label and an icon letter", () => {
  for (const p of PANELS) {
    assert.ok(p.label.length > 0, p.id);
    assert.equal(p.icon.length, 1, p.id);
  }
});
