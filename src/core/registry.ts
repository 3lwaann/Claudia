import type { PanelId } from "./panels.ts";

export type Mount = (root: HTMLElement) => void;
const mounts: Partial<Record<PanelId, Mount>> = {};

/** Panels register themselves here (see src/panels/*.ts). */
export function register(id: PanelId, mount: Mount): void {
  mounts[id] = mount;
}

export function mountFor(id: PanelId): Mount | undefined {
  return mounts[id];
}
