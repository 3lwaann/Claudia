import { register } from "../core/registry.ts";
import { call, inTauri } from "../core/bridge.ts";
import { claudeHelp, type ClaudeStatus } from "../core/claude-status.ts";

interface Turn {
  role: "user" | "assistant";
  text: string;
}
interface Fail {
  kind: "signin" | "other";
  message: string;
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls = "", text = ""): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text) e.textContent = text;
  return e;
}

function option(select: HTMLSelectElement, value: string, label: string): void {
  const o = el("option", "", label);
  o.value = value;
  select.append(o);
}

register("chat", (root) => {
  const history: Turn[] = [];
  const status: ClaudeStatus = { installed: true, problem: null };

  const provider = el("select");
  option(provider, "claude", "Claude Code (your login)");
  const model = el("select");
  for (const [v, l] of [["sonnet", "Sonnet"], ["opus", "Opus"], ["haiku", "Haiku"]]) option(model, v, l);
  const geminiModel = el("input");
  geminiModel.type = "text";
  geminiModel.value = "gemini-2.5-flash";
  geminiModel.hidden = true;

  const help = el("div");
  const log = el("div");
  const input = el("textarea");
  input.placeholder = "Ask Claudia. Ctrl+Enter to send.";
  input.style.minHeight = "60px";
  const send = el("button", "act", "Send");
  const clear = el("button", "ghost", "New chat");
  const note = el("p", "note", "Claude Code uses your Claude plan limits, not an API key. Chat can only answer. It cannot touch your files.");

  const bar = el("div", "row");
  bar.append(provider, model, geminiModel);

  // Open the real Claude Code in a terminal.
  const folder = el("input");
  folder.type = "text";
  folder.placeholder = "Folder path, like C:\\code\\myapp";
  const openCode = el("button", "ghost", "Open Claude Code here");
  const openRow = el("div", "row");
  openRow.append(folder, openCode);
  const openMsg = el("p", "note");

  // Gemini key (optional).
  const keyBox = el("details");
  keyBox.append(el("summary", "note", "Gemini (optional)"));
  const key = el("input");
  key.type = "password";
  key.placeholder = "Paste your Gemini key";
  const saveKey = el("button", "ghost", "Save key");
  const dropKey = el("button", "ghost", "Remove key");
  const keyRow = el("div", "row");
  keyRow.append(saveKey, dropKey);
  const keyMsg = el("p", "note", "The key stays on this PC. Gemini is only used when you pick it.");
  keyBox.append(key, keyRow, keyMsg);

  root.append(bar, help, log, input, el("div", "row"), note, openRow, openMsg, keyBox);
  root.querySelectorAll(".row")[1].append(send, clear);

  function drawHelp(): void {
    help.replaceChildren();
    const h = claudeHelp(status);
    if (!h) return;
    const card = el("div", "card");
    card.append(el("b", "", h.title));
    const ol = el("ol");
    for (const s of h.steps) ol.append(el("li", "", s));
    card.append(ol);
    help.append(card);
  }

  function add(role: Turn["role"], text: string, error = false): void {
    const m = el("div", error ? "card err" : "card", text);
    if (role === "user") m.style.borderColor = "#7c5cff";
    log.append(m);
    m.scrollIntoView({ block: "end" });
  }

  async function ask(): Promise<void> {
    const q = input.value.trim();
    if (!q || send.disabled) return;
    input.value = "";
    add("user", q);
    send.disabled = true;
    const wait = el("p", "note", "Thinking...");
    log.append(wait);
    try {
      const text =
        provider.value === "gemini"
          ? await call<string>("gemini_chat", { model: geminiModel.value, history, question: q })
          : await call<string>("claude_chat", { model: model.value, history, question: q });
      history.push({ role: "user", text: q }, { role: "assistant", text });
      add("assistant", text);
      status.problem = null;
    } catch (e) {
      const f = e as Fail | string | Error;
      const message = typeof f === "string" ? f : f instanceof Error ? f.message : f.message;
      if (typeof f === "object" && "kind" in f && f.kind === "signin") status.problem = "signin";
      add("assistant", message, true);
    } finally {
      wait.remove();
      send.disabled = false;
      drawHelp();
    }
  }

  send.addEventListener("click", () => void ask());
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && e.ctrlKey) void ask();
  });
  clear.addEventListener("click", () => {
    history.length = 0;
    log.replaceChildren();
  });
  provider.addEventListener("change", () => {
    const g = provider.value === "gemini";
    model.hidden = g;
    geminiModel.hidden = !g;
  });
  openCode.addEventListener("click", async () => {
    try {
      await call<void>("open_claude_code", { folder: folder.value });
      openMsg.textContent = "Opened.";
    } catch (e) {
      openMsg.textContent = String(e);
    }
  });
  saveKey.addEventListener("click", async () => {
    try {
      await call<void>("gemini_set_key", { key: key.value });
      key.value = "";
      keyMsg.textContent = "Saved.";
      await refreshGemini();
    } catch (e) {
      keyMsg.textContent = String(e);
    }
  });
  dropKey.addEventListener("click", async () => {
    await call<void>("gemini_clear_key");
    keyMsg.textContent = "Removed.";
    await refreshGemini();
  });

  /** Gemini shows in the list only while a key is saved. */
  async function refreshGemini(): Promise<void> {
    const has = await call<boolean>("gemini_has_key");
    const present = [...provider.options].some((o) => o.value === "gemini");
    if (has && !present) option(provider, "gemini", "Gemini (your key)");
    if (!has && present) {
      provider.querySelector('option[value="gemini"]')?.remove();
      provider.value = "claude";
      provider.dispatchEvent(new Event("change"));
    }
  }

  if (inTauri()) {
    void call<boolean>("claude_installed").then((ok) => {
      status.installed = ok;
      drawHelp();
    });
    void refreshGemini();
  }
});
