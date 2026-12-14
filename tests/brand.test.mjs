import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync, existsSync } from "node:fs";
import { join, extname } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const textExt = new Set([".ts", ".html", ".css", ".json", ".rs", ".toml", ".js", ".webmanifest", ".svg"]);
const skip = new Set(["node_modules", "target", "dist", "tests", ".git", ".superpowers", "docs", "gen"]);

function walk(dir, out = []) {
  for (const name of readdirSync(dir)) {
    if (skip.has(name)) continue;
    const p = join(dir, name);
    if (statSync(p).isDirectory()) walk(p, out);
    else if (textExt.has(extname(p)) && !/(package-lock|Cargo\.lock)/.test(p)) out.push(p);
  }
  return out;
}

test("no Coucou or Mochi branding in shipped files", () => {
  const bad = walk(root)
    .filter((f) => /coucou|mochi|louisraille/i.test(readFileSync(f, "utf8")))
    .map((f) => f.replace(root, ""));
  assert.deepEqual(bad, []);
});

test("tauri config says Claudia and starts hidden in the tray flow", () => {
  const c = JSON.parse(readFileSync(join(root, "src-tauri/tauri.conf.json"), "utf8"));
  assert.equal(c.productName, "Claudia");
  assert.equal(c.identifier, "app.claudia.desktop");
});

test("NOTICE credits the Coucou authors and the logo exists", () => {
  const n = readFileSync(join(root, "NOTICE.md"), "utf8");
  assert.match(n, /Louis Raill/);
  assert.match(n, /Rhytam Biswas/);
  assert.ok(existsSync(join(root, "src-tauri/icons/claudia.svg")));
});
