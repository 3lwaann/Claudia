import { register } from "../core/registry.ts";
import { call, inTauri } from "../core/bridge.ts";
import { antigravityHelp, claudeHelp, geminiCliHelp, type ClaudeStatus } from "../core/claude-status.ts";
import { geminiKeyBox } from "./gemini-key.ts";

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
  const claude: ClaudeStatus = { installed: true, problem: null };
  const geminiCli: ClaudeStatus = { installed: false, problem: null };
  const agy: ClaudeStatus = { installed: false, problem: null };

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

  // Gemini API key (optional). Also in Settings.
  const keyBox = el("details");
  keyBox.append(el("summary", "note", "Gemini API key (optional)"));
  keyBox.append(geminiKeyBox(() => void refreshProviders()));

  root.append(bar, help, log, input, el("div", "row"), note, openRow, openMsg, keyBox);
  root.querySelectorAll(".row")[1].append(send, clear);

  function drawHelp(): void {
    help.replaceChildren();
    const h =
      provider.value === "agy"
        ? antigravityHelp(agy)
        : provider.value === "gemini-cli"
          ? geminiCliHelp(geminiCli)
          : provider.value === "claude"
            ? claudeHelp(claude)
            : null;
    if (!h) return;
    const card = el("div", "card");
    card.append(el("b", "", h.title));
    const ol = el("ol");
    for (const s of h.steps) ol.append(el("li", "", s));
    card.append(ol);
    const st = provider.value === "agy" ? agy : provider.value === "gemini-cli" ? geminiCli : claude;
    if (st.installed) {
      const tool = provider.value === "agy" ? "agy" : provider.value === "gemini-cli" ? "gemini" : "claude";
      const b = el("button", "act", "Open sign-in window");
      b.addEventListener("click", () => void call<void>("open_sign_in", { tool }).catch((e) => add("assistant", String(e), true)));
      card.append(b);
    }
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
          : provider.value === "gemini-cli"
            ? await call<string>("gemini_cli_chat", { model: "", history, question: q })
            : provider.value === "agy"
              ? await call<string>("agy_chat", { history, question: q })
              : await call<string>("claude_chat", { model: model.value, history, question: q });
      history.push({ role: "user", text: q }, { role: "assistant", text });
      add("assistant", text);
      claude.problem = null;
      geminiCli.problem = null;
      agy.problem = null;
    } catch (e) {
      const f = e as Fail | string | Error;
      const message = typeof f === "string" ? f : f instanceof Error ? f.message : f.message;
      if (typeof f === "object" && "kind" in f && f.kind === "signin") {
        (provider.value === "agy" ? agy : provider.value === "gemini-cli" ? geminiCli : claude).problem = "signin";
      }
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
    model.hidden = provider.value !== "claude";
    geminiModel.hidden = provider.value !== "gemini";
    drawHelp();
  });
  openCode.addEventListener("click", async () => {
    try {
      await call<void>("open_claude_code", { folder: folder.value });
      openMsg.textContent = "Opened.";
    } catch (e) {
      openMsg.textContent = String(e);
    }
  });
  /** Gemini shows in the list when the CLI is found or a key is saved. */
  async function refreshProviders(): Promise<void> {
    const wanted: [string, string, boolean][] = [
      ["agy", "Antigravity (your Google login)", agy.installed],
      ["gemini-cli", "Gemini CLI (work account or key)", geminiCli.installed],
      ["gemini", "Gemini (API key)", await call<boolean>("gemini_has_key")],
    ];
    for (const [value, label, on] of wanted) {
      const present = [...provider.options].some((o) => o.value === value);
      if (on && !present) option(provider, value, label);
      if (!on && present) provider.querySelector(`option[value="${value}"]`)?.remove();
    }
    if (![...provider.options].some((o) => o.value === provider.value)) provider.value = "claude";
    provider.dispatchEvent(new Event("change"));
  }

  if (inTauri()) {
    void Promise.all([call<boolean>("claude_installed"), call<boolean>("gemini_cli_installed"), call<boolean>("agy_installed")]).then(async ([c, g, a]) => {
      claude.installed = c;
      geminiCli.installed = g;
      agy.installed = a;
      await refreshProviders();
      drawHelp();
    });
  }
});
