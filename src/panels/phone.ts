import qrcode from "qrcode-generator";
import { register } from "../core/registry.ts";
import { call } from "../core/bridge.ts";

interface Status {
  running: boolean;
  url: string | null;
}

register("phone", (root) => {
  const note = document.createElement("p");
  note.className = "note";
  note.textContent =
    "Use Claudia from your phone on your home wifi. It is off until you turn it on. It works on this wifi only and uses plain http, so do not use it on public wifi.";
  const toggle = document.createElement("button");
  const reset = document.createElement("button");
  reset.className = "ghost";
  reset.textContent = "Reset pairing";
  const row = document.createElement("div");
  row.className = "row";
  row.append(toggle, reset);
  const box = document.createElement("div");
  const msg = document.createElement("p");
  msg.className = "err";
  root.append(note, row, box, msg);

  function draw(s: Status): void {
    msg.textContent = "";
    toggle.className = s.running ? "ghost" : "act";
    toggle.textContent = s.running ? "Turn off phone link" : "Turn on phone link";
    reset.hidden = !s.running;
    box.replaceChildren();
    if (!s.running || !s.url) return;
    const qr = qrcode(0, "M");
    qr.addData(s.url);
    qr.make();
    const card = document.createElement("div");
    card.className = "card";
    card.style.background = "#fff";
    card.style.width = "fit-content";
    card.innerHTML = qr.createSvgTag({ cellSize: 4, margin: 2, scalable: true });
    card.querySelector("svg")!.setAttribute("width", "220");
    card.querySelector("svg")!.setAttribute("height", "220");
    const help = document.createElement("p");
    help.className = "note";
    help.textContent = "Scan this with your phone camera. Then add the page to your home screen.";
    const link = document.createElement("div");
    link.className = "card";
    link.textContent = s.url;
    box.append(card, help, link);
  }

  const run = async (cmd: string) => {
    try {
      draw(await call<Status>(cmd));
    } catch (e) {
      msg.textContent = String(e instanceof Error ? e.message : e);
    }
  };

  toggle.addEventListener("click", async () => {
    const s = await call<Status>("phone_status");
    await run(s.running ? "phone_stop" : "phone_start");
  });
  reset.addEventListener("click", () => void run("phone_reset"));
  void run("phone_status");
});
