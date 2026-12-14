import { call } from "../core/bridge.ts";

/** The Gemini API key box. Used in Chat and in Settings, so there are two places to add it. */
export function geminiKeyBox(onChange: () => void = () => {}): HTMLElement {
  const box = document.createElement("div");
  const key = document.createElement("input");
  key.type = "password";
  key.placeholder = "Paste your Gemini API key";
  const save = document.createElement("button");
  save.className = "ghost";
  save.textContent = "Save key";
  const drop = document.createElement("button");
  drop.className = "ghost";
  drop.textContent = "Remove key";
  const row = document.createElement("div");
  row.className = "row";
  row.append(save, drop);
  const msg = document.createElement("p");
  msg.className = "note";
  msg.textContent = "The key stays on this PC, in Windows Credential Manager. It is only used when you pick Gemini (API key).";
  box.append(key, row, msg);

  const refresh = async () => {
    try {
      const has = await call<boolean>("gemini_has_key");
      drop.hidden = !has;
      if (has) msg.textContent = "A key is saved. It stays on this PC.";
    } catch {
      /* not in the app */
    }
  };
  save.addEventListener("click", async () => {
    try {
      await call<void>("gemini_set_key", { key: key.value });
      key.value = "";
      msg.textContent = "Saved.";
      await refresh();
      onChange();
    } catch (e) {
      msg.textContent = String(e instanceof Error ? e.message : e);
    }
  });
  drop.addEventListener("click", async () => {
    await call<void>("gemini_clear_key");
    msg.textContent = "Removed.";
    await refresh();
    onChange();
  });
  void refresh();
  return box;
}
