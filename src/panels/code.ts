import { register } from "../core/registry.ts";
import { copyText } from "../core/bridge.ts";
import { b64, diffLines, formatJson, sha256, testRegex } from "../core/devtools.ts";
import { Snippets } from "../core/snippets.ts";

const TOOLS = ["JSON", "Diff", "Regex", "Base64", "SHA-256", "Snippets"] as const;
type Tool = (typeof TOOLS)[number];

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls = "", text = ""): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text) e.textContent = text;
  return e;
}

function area(placeholder: string): HTMLTextAreaElement {
  const t = el("textarea");
  t.placeholder = placeholder;
  return t;
}

function result(): { box: HTMLElement; set: (text: string, error?: boolean) => void } {
  const box = el("div", "card");
  return {
    box,
    set(text, error = false) {
      box.textContent = text;
      box.classList.toggle("err", error);
    },
  };
}

function button(label: string, onClick: () => void, cls = "act"): HTMLButtonElement {
  const b = el("button", cls, label);
  b.addEventListener("click", onClick);
  return b;
}

const tools: Record<Tool, (root: HTMLElement) => void> = {
  JSON(root) {
    const input = area("Paste JSON");
    const r = result();
    const row = el("div", "row");
    row.append(
      button("Format", () => {
        const f = formatJson(input.value);
        r.set(f.ok ? f.value : f.error, !f.ok);
      }),
      button("Copy", () => void copyText(r.box.textContent ?? ""), "ghost"),
    );
    root.append(input, row, r.box);
  },
  Diff(root) {
    const a = area("Text A");
    const b = area("Text B");
    const r = el("div", "card");
    root.append(
      a,
      b,
      button("Compare", () => {
        r.replaceChildren();
        for (const d of diffLines(a.value, b.value)) {
          const line = el("div", "", (d.kind === "add" ? "+ " : d.kind === "del" ? "- " : "  ") + d.text);
          line.style.color = d.kind === "add" ? "#7be0a0" : d.kind === "del" ? "#ff8f8f" : "";
          r.append(line);
        }
      }),
      r,
    );
  },
  Regex(root) {
    const p = el("input");
    p.type = "text";
    p.placeholder = "Pattern, like \\d+";
    const f = el("input");
    f.type = "text";
    f.value = "g";
    f.style.width = "70px";
    const input = area("Text to search");
    const r = result();
    const run = () => {
      const t = testRegex(p.value, f.value, input.value);
      r.set(t.ok ? `${t.matches.length} match(es)\n${t.matches.join("\n")}` : t.error, !t.ok);
    };
    const row = el("div", "row");
    row.append(p, f);
    root.append(row, input, button("Test", run), r.box);
  },
  Base64(root) {
    const input = area("Text");
    const r = result();
    const row = el("div", "row");
    const go = (mode: "encode" | "decode") => () => {
      try {
        r.set(b64(input.value, mode));
      } catch (e) {
        r.set(e instanceof Error ? e.message : String(e), true);
      }
    };
    row.append(button("Encode", go("encode")), button("Decode", go("decode")), button("Copy", () => void copyText(r.box.textContent ?? ""), "ghost"));
    root.append(input, row, r.box);
  },
  "SHA-256"(root) {
    const input = area("Text");
    const r = result();
    root.append(input, button("Hash", async () => r.set(await sha256(input.value))), r.box);
  },
  Snippets(root) {
    const store = new Snippets(localStorage);
    const title = el("input");
    title.type = "text";
    title.placeholder = "Title";
    const body = area("Code to keep");
    const list = el("div");
    const draw = () => {
      list.replaceChildren();
      for (const s of store.list()) {
        const card = el("div", "card");
        card.append(el("b", "", s.title), el("div", "", s.body));
        const row = el("div", "row");
        row.append(
          button("Copy", () => void copyText(s.body), "ghost"),
          button("Delete", () => {
            store.remove(s.id);
            draw();
          }, "ghost"),
        );
        card.append(row);
        list.append(card);
      }
    };
    root.append(
      title,
      body,
      button("Save snippet", () => {
        store.add(title.value, body.value);
        body.value = "";
        draw();
      }),
      list,
    );
    draw();
  },
};

register("code", (root) => {
  const bar = el("div", "row");
  const area_ = el("div");
  const open = (t: Tool) => {
    area_.replaceChildren();
    tools[t](area_);
    for (const b of bar.querySelectorAll("button")) b.className = b.textContent === t ? "act" : "ghost";
  };
  for (const t of TOOLS) bar.append(button(t, () => open(t), "ghost"));
  root.append(bar, area_);
  open("JSON");
});
