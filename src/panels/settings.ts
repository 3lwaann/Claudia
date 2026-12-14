import { register } from "../core/registry.ts";
import { call, inTauri } from "../core/bridge.ts";
import { antigravityHelp, claudeHelp, geminiCliHelp, type Help } from "../core/claude-status.ts";
import { geminiKeyBox } from "./gemini-key.ts";

function section(title: string): HTMLElement {
  const s = document.createElement("div");
  s.className = "card";
  const h = document.createElement("b");
  h.textContent = title;
  s.append(h);
  return s;
}

function statusLine(name: string, ready: boolean, help: Help | null, tool: string): HTMLElement {
  const box = document.createElement("div");
  const p = document.createElement("p");
  p.textContent = ready ? `${name}: found. Sign in once in a terminal if you have not.` : `${name}: not found.`;
  box.append(p);
  if (ready) {
    const b = document.createElement("button");
    b.className = "ghost";
    b.textContent = "Open sign-in window";
    b.addEventListener("click", () => void call<void>("open_sign_in", { tool }).catch((e) => (p.textContent = String(e))));
    box.append(b);
  }
  if (help && !ready) {
    const ol = document.createElement("ol");
    for (const s of help.steps) {
      const li = document.createElement("li");
      li.textContent = s;
      ol.append(li);
    }
    box.append(ol);
  }
  return box;
}

register("settings", (root) => {
  const logins = section("Logins (no API key, no tokens spent by Claudia)");
  const keys = section("Gemini API key (optional)");
  keys.append(geminiKeyBox());
  const about = section("About");
  const p = document.createElement("p");
  p.className = "note";
  p.textContent = "Hotkeys: Ctrl+Alt+Space shows or hides Claudia. Ctrl+Alt+O opens Scan text. Claudia starts with Windows and lives in the tray.";
  about.append(p);
  root.append(logins, keys, about);

  if (inTauri()) {
    void Promise.all([call<boolean>("claude_installed"), call<boolean>("gemini_cli_installed"), call<boolean>("agy_installed")]).then(([c, g, a]) => {
      logins.append(
        statusLine("Claude Code", c, claudeHelp({ installed: c, problem: null }) ?? claudeHelp({ installed: false, problem: null }), "claude"),
        statusLine("Antigravity CLI (Gemini with your Google login)", a, antigravityHelp({ installed: a, problem: null }) ?? antigravityHelp({ installed: false, problem: null }), "agy"),
        statusLine("Gemini CLI (work account or key)", g, geminiCliHelp({ installed: g, problem: null }) ?? geminiCliHelp({ installed: false, problem: null }), "gemini"),
      );
    });
  }
});
