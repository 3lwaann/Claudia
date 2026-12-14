import "./style.css";
import { PANELS, type PanelId } from "./core/panels.ts";
import { inTauri } from "./core/bridge.ts";

const tabs = document.getElementById("tabs")!;
const panel = document.getElementById("panel")!;

type Mount = (root: HTMLElement) => void;
const mounts: Partial<Record<PanelId, Mount>> = {};

/** Panels register themselves here (see src/panels/*.ts). */
export function register(id: PanelId, mount: Mount): void {
  mounts[id] = mount;
}

function show(id: PanelId): void {
  for (const b of tabs.querySelectorAll("button")) b.classList.toggle("on", b.dataset.id === id);
  panel.replaceChildren();
  const mount = mounts[id];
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

show("chat");
