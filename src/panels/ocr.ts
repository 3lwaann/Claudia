import { register } from "../core/registry.ts";
import { call, copyText } from "../core/bridge.ts";
import { copyChoices } from "../core/ocr-text.ts";

/** Any image file or clipboard image, as PNG bytes. */
async function toPng(blob: Blob): Promise<Uint8Array> {
  const bmp = await createImageBitmap(blob);
  const canvas = document.createElement("canvas");
  canvas.width = bmp.width;
  canvas.height = bmp.height;
  canvas.getContext("2d")!.drawImage(bmp, 0, 0);
  const png = await new Promise<Blob | null>((ok) => canvas.toBlob(ok, "image/png"));
  if (!png) throw new Error("Could not read that image.");
  return new Uint8Array(await png.arrayBuffer());
}

/** The paste listener of the panel on screen. A new mount removes the old one. */
let stopPaste: (() => void) | null = null;

register("ocr", (root) => {
  root.innerHTML = `
    <p class="note">Press <b>Win+Shift+S</b> to snip any part of the screen, then press <b>Ctrl+V</b> here. You can also drop or pick an image. It is read on your PC. No tokens.</p>
    <div class="row">
      <button class="act" id="paste">Paste image</button>
      <button class="ghost" id="pick">Pick a file</button>
      <input id="file" type="file" accept="image/*" hidden />
    </div>
    <div id="out"></div>`;
  const out = root.querySelector<HTMLElement>("#out")!;
  const file = root.querySelector<HTMLInputElement>("#file")!;

  async function scan(blob: Blob): Promise<void> {
    out.innerHTML = '<p class="note">Reading...</p>';
    try {
      const text = await call<string>("ocr_image", await toPng(blob));
      show(text);
    } catch (e) {
      out.innerHTML = "";
      const p = document.createElement("p");
      p.className = "err";
      p.textContent = String(e instanceof Error ? e.message : e);
      out.append(p);
    }
  }

  function show(text: string): void {
    out.replaceChildren();
    const card = document.createElement("div");
    card.className = "card";
    card.textContent = text;
    const row = document.createElement("div");
    row.className = "row";
    const choices = copyChoices(text);
    for (const c of choices.slice(0, 2)) {
      const b = document.createElement("button");
      b.className = "act";
      b.textContent = c.label;
      b.addEventListener("click", async () => {
        await copyText(c.value);
        b.textContent = "Copied";
      });
      row.append(b);
    }
    out.append(card, row);
    const lineRow = document.createElement("div");
    lineRow.className = "row";
    for (const c of choices.slice(2, 22)) {
      const b = document.createElement("button");
      b.className = "ghost";
      b.textContent = c.label.length > 40 ? c.label.slice(0, 40) + "..." : c.label;
      b.addEventListener("click", () => copyText(c.value));
      lineRow.append(b);
    }
    if (lineRow.childElementCount) out.append(lineRow);
  }

  const firstImage = (items: DataTransferItemList | undefined): File | null => {
    for (const it of items ?? []) if (it.type.startsWith("image/")) return it.getAsFile();
    return null;
  };
  const onPaste = (e: ClipboardEvent) => {
    const f = firstImage(e.clipboardData?.items);
    if (f) void scan(f);
  };
  stopPaste?.();
  document.addEventListener("paste", onPaste);
  stopPaste = () => document.removeEventListener("paste", onPaste);
  root.addEventListener("dragover", (e) => e.preventDefault());
  root.addEventListener("drop", (e) => {
    e.preventDefault();
    const f = e.dataTransfer?.files[0];
    if (f?.type.startsWith("image/")) void scan(f);
  });
  root.querySelector("#pick")!.addEventListener("click", () => file.click());
  file.addEventListener("change", () => file.files?.[0] && void scan(file.files[0]));
  root.querySelector("#paste")!.addEventListener("click", async () => {
    try {
      for (const item of await navigator.clipboard.read()) {
        const type = item.types.find((t) => t.startsWith("image/"));
        if (type) return void scan(await item.getType(type));
      }
      out.innerHTML = '<p class="err">No image on the clipboard. Press Win+Shift+S first.</p>';
    } catch {
      out.innerHTML = '<p class="err">Windows did not allow that. Press Ctrl+V instead.</p>';
    }
  });
});
