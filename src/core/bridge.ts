import { invoke } from "@tauri-apps/api/core";

/** True inside the Claudia window, false in a plain browser (dev or tests). */
export const inTauri = (): boolean => "__TAURI_INTERNALS__" in window;

export async function call<T>(cmd: string, args?: Record<string, unknown> | Uint8Array): Promise<T> {
  if (!inTauri()) throw new Error("Open Claudia as an app to use this.");
  return invoke<T>(cmd, args);
}

/** Copies text to the system clipboard. */
export async function copyText(text: string): Promise<void> {
  await navigator.clipboard.writeText(text);
}
