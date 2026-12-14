import "./style.css";
import { PANELS, type PanelId } from "./core/panels.ts";
import { inTauri } from "./core/bridge.ts";
import { mountFor } from "./core/registry.ts";
import "./panels/chat.ts";
import "./panels/clips.ts";
import "./panels/ocr.ts";
import "./panels/phone.ts";
import "./panels/settings.ts";
import "./panels/code.ts";

const tabs = document.getElementById("tabs")!;
const panel = document.getElementById("panel")!;

function show(id: PanelId): void {
  for (const b of tabs.querySelectorAll("button")) b.classList.toggle("on", b.dataset.id === id);
  panel.replaceChildren();
  const mount = mountFor(id);
  if (mount) mount(panel);
  else panel.textContent = "Coming soon.";
}

for (const p of PANELS) {
  const b = document.createElement("button");
  b.dataset.id = p.id;
  b.textContent = p.label;
  b.addEventListener("click", () => show(p.id));
  tabs.append(b);
}

document.getElementById("close")!.addEventListener("click", async () => {
  if (!inTauri()) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().hide();
});
addEventListener("keydown", (e) => {
  if (e.key === "Escape") document.getElementById("close")!.click();
});

if (inTauri()) {
  void import("@tauri-apps/api/event").then(({ listen }) =>
    listen<PanelId>("open-panel", (e) => show(e.payload)),
  );
}

show("chat");
