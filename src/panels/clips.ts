import { register } from "../core/registry.ts";
import { call, copyText } from "../core/bridge.ts";

interface Clip {
  id: number;
  text: string;
  date: number;
}
interface View {
  watching: boolean;
  recent: Clip[];
}

register("clips", (root) => {
  const note = document.createElement("p");
  note.className = "note";
  note.textContent = "Keeps your last 30 copies in memory. Nothing is saved to disk. Copies from password managers are skipped.";
  const toggle = document.createElement("button");
  const clear = document.createElement("button");
  clear.className = "ghost";
  clear.textContent = "Clear";
  const row = document.createElement("div");
  row.className = "row";
  row.append(toggle, clear);
  const list = document.createElement("div");
  root.append(note, row, list);

  async function draw(): Promise<void> {
    let v: View;
    try {
      v = await call<View>("clips_view");
    } catch (e) {
      list.textContent = String(e instanceof Error ? e.message : e);
      return;
    }
    toggle.className = v.watching ? "ghost" : "act";
    toggle.textContent = v.watching ? "Stop keeping copies" : "Keep my copies";
    list.replaceChildren();
    if (v.watching && v.recent.length === 0) {
      const p = document.createElement("p");
      p.className = "note";
      p.textContent = "Nothing yet. Copy some text.";
      list.append(p);
    }
    for (const c of v.recent) {
      const card = document.createElement("div");
      card.className = "card";
      card.textContent = c.text.length > 400 ? c.text.slice(0, 400) + "..." : c.text;
      card.style.cursor = "pointer";
      card.title = "Click to copy again";
      card.addEventListener("click", () => void copyText(c.text));
      list.append(card);
    }
  }

  toggle.addEventListener("click", async () => {
    const v = await call<View>("clips_view");
    await call<void>("clips_set_watching", { on: !v.watching });
    await draw();
  });
  clear.addEventListener("click", async () => {
    await call<void>("clips_clear");
    await draw();
  });

  void draw();
  const timer = setInterval(() => {
    if (!root.isConnected) return clearInterval(timer);
    void draw();
  }, 1500);
});
