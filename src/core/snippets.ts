export interface Snippet {
  id: string;
  title: string;
  body: string;
}

interface Store {
  getItem(k: string): string | null;
  setItem(k: string, v: string): void;
}

const KEY = "claudia.snippets";

/** Small code snippets kept on this PC (local storage). */
export class Snippets {
  private items: Snippet[] = [];
  private store: Store;

  constructor(store: Store) {
    this.store = store;
    try {
      const raw = JSON.parse(store.getItem(KEY) ?? "[]");
      if (Array.isArray(raw)) this.items = raw.filter((s) => s && typeof s.id === "string" && typeof s.body === "string");
    } catch {
      this.items = [];
    }
  }

  list(): Snippet[] {
    return [...this.items].reverse();
  }

  add(title: string, body: string): void {
    if (body.trim().length === 0) return;
    this.items.push({ id: `${Date.now()}-${this.items.length}`, title: title.trim() || "Untitled", body });
    this.save();
  }

  remove(id: string): void {
    this.items = this.items.filter((s) => s.id !== id);
    this.save();
  }

  private save(): void {
    this.store.setItem(KEY, JSON.stringify(this.items));
  }
}
