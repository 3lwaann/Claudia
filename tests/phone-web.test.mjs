import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (f) => readFileSync(new URL(`../phone/${f}`, import.meta.url), "utf8");

test("manifest names Claudia and opens as an app", () => {
  const m = JSON.parse(read("manifest.webmanifest"));
  assert.equal(m.name, "Claudia");
  assert.equal(m.display, "standalone");
  assert.equal(m.start_url, "/");
  assert.ok(m.icons.some((i) => i.src === "/icon.svg"));
});

test("page links the manifest, fits a phone screen and loads app.js", () => {
  const h = read("index.html");
  assert.match(h, /rel="manifest" href="\/manifest\.webmanifest"/);
  assert.match(h, /name="viewport"[^>]*width=device-width/);
  assert.match(h, /src="\/app\.js"/);
});

test("app.js sends the token as a header and removes it from the address bar", () => {
  const j = read("app.js");
  assert.match(j, /x-claudia-token/);
  assert.match(j, /history\.replaceState/);
  assert.doesNotMatch(j, /console\.log\(.*token/i);
});

test("the page has no Coucou or Mochi branding and calls no outside host", () => {
  for (const f of ["index.html", "app.js", "manifest.webmanifest"]) {
    assert.doesNotMatch(read(f), /coucou|mochi/i, f);
    assert.doesNotMatch(read(f), /https?:\/\/(?!www\.w3\.org)/, f);
  }
});
