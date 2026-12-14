const NUMBERED = /^\s*\d+\s*[|:] ?/;

/** The non-empty lines of a text, trimmed. */
export function lines(text: string): string[] {
  return text.split("\n").map((l) => l.trim()).filter((l) => l.length > 0);
}

/** Code from a screenshot: removes line numbers (only when every line has one), keeps indentation. */
export function asCode(text: string): string {
  const all = text.split("\n");
  const filled = all.filter((l) => l.trim().length > 0);
  if (filled.length === 0 || !filled.every((l) => NUMBERED.test(l))) return text;
  return all.map((l) => l.replace(NUMBERED, "")).join("\n");
}

export interface CopyChoice {
  label: string;
  value: string;
}

/** What the user can copy from a scan: everything, as code, or one line. */
export function copyChoices(text: string): CopyChoice[] {
  if (text.trim().length === 0) return [];
  return [
    { label: "Copy all", value: text },
    { label: "Copy as code", value: asCode(text) },
    ...lines(text).map((l) => ({ label: l, value: l })),
  ];
}
