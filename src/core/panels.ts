export type PanelId = "chat" | "clips" | "ocr" | "code" | "phone" | "settings";

export interface PanelInfo {
  id: PanelId;
  label: string;
  icon: string;
}

export const PANELS: readonly PanelInfo[] = [
  { id: "chat", label: "Chat", icon: "C" },
  { id: "clips", label: "Clipboard", icon: "B" },
  { id: "ocr", label: "Scan text", icon: "T" },
  { id: "code", label: "Code tools", icon: "<" },
  { id: "phone", label: "Phone", icon: "P" },
  { id: "settings", label: "Settings", icon: "S" },
];

export const PANEL_IDS: PanelId[] = PANELS.map((p) => p.id);
