import { invoke } from "@tauri-apps/api/core";

/** True inside the Claudia window, false in a plain browser (dev or tests). */
export const inTauri = (): boolean => "__TAURI_INTERNALS__" in window;

export async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!inTauri()) throw new Error("Open Claudia as an app to use this.");
  return invoke<T>(cmd, args);
}
