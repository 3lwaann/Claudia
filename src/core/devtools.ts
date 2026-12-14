// Offline helpers for code. Nothing here touches the network.

export type Result<T> = ({ ok: true } & T) | { ok: false; error: string };

export function formatJson(s: string): Result<{ value: string }> {
  try {
    return { ok: true, value: JSON.stringify(JSON.parse(s), null, 2) };
  } catch (e) {
    return { ok: false, error: e instanceof Error ? e.message : String(e) };
  }
}

export interface DiffLine {
  kind: "same" | "add" | "del";
  text: string;
}

/** Line diff by longest common subsequence. */
export function diffLines(a: string, b: string): DiffLine[] {
  const x = a.split("\n");
  const y = b.split("\n");
  const n = x.length;
  const m = y.length;
  const t: number[][] = Array.from({ length: n + 1 }, () => new Array<number>(m + 1).fill(0));
  for (let i = n - 1; i >= 0; i--)
    for (let j = m - 1; j >= 0; j--) t[i][j] = x[i] === y[j] ? t[i + 1][j + 1] + 1 : Math.max(t[i + 1][j], t[i][j + 1]);
  const out: DiffLine[] = [];
  let i = 0;
  let j = 0;
  while (i < n && j < m) {
    if (x[i] === y[j]) out.push({ kind: "same", text: x[i++] }), j++;
    else if (t[i + 1][j] >= t[i][j + 1]) out.push({ kind: "del", text: x[i++] });
    else out.push({ kind: "add", text: y[j++] });
  }
  while (i < n) out.push({ kind: "del", text: x[i++] });
  while (j < m) out.push({ kind: "add", text: y[j++] });
  return out;
}

const MAX_INPUT = 100_000;

/** Finds matches. Input is cut at 100,000 characters to keep the widget responsive. */
export function testRegex(pattern: string, flags: string, input: string): Result<{ matches: string[] }> {
  try {
    const re = new RegExp(pattern, flags);
    const text = input.slice(0, MAX_INPUT);
    if (!re.global) {
      const m = re.exec(text);
      return { ok: true, matches: m ? [m[0]] : [] };
    }
    const matches: string[] = [];
    for (const m of text.matchAll(re)) {
      matches.push(m[0]);
      if (matches.length >= MAX_INPUT) break;
    }
    return { ok: true, matches };
  } catch (e) {
    return { ok: false, error: e instanceof Error ? e.message : String(e) };
  }
}

export function b64(s: string, mode: "encode" | "decode"): string {
  if (mode === "encode") {
    let bin = "";
    for (const byte of new TextEncoder().encode(s)) bin += String.fromCharCode(byte);
    return btoa(bin);
  }
  try {
    const bin = atob(s.trim());
    return new TextDecoder("utf-8", { fatal: true }).decode(Uint8Array.from(bin, (c) => c.charCodeAt(0)));
  } catch {
    throw new Error("That is not valid base64 text.");
  }
}

export async function sha256(s: string): Promise<string> {
  const d = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s));
  return [...new Uint8Array(d)].map((b) => b.toString(16).padStart(2, "0")).join("");
}
