// Eigene Ordnung der Blockauswahl (Phase 16): Reiter-Reihenfolge, ausgeblendete Kategorien, Blockreihenfolge je
// Reiter, eigene Kategorien, Kachelgröße. Gespeichert in den Einstellungen (settings.json, `paletteLayout`).

export interface CustomCategory { id: string; name: string; items: string[] }

export interface PaletteLayout {
  /** Reiter in eigener Reihenfolge (Kategorie-Namen bzw. „custom:<id>“); fehlende hinten in Spielreihenfolge */
  tabOrder: string[];
  hidden: string[];
  /** je Reiter die Feld-Schlüssel in eigener Reihenfolge */
  blockOrder: Record<string, string[]>;
  custom: CustomCategory[];
  /** Kachelgröße in Pixeln */
  tile: number;
}

export const DEFAULT_TILE = 60;

export function emptyLayout(): PaletteLayout {
  return { tabOrder: [], hidden: [], blockOrder: {}, custom: [], tile: DEFAULT_TILE };
}

/** Gespeicherten Stand prüfen (unbekannte/fehlerhafte Felder → Standard) */
export function readLayout(v: unknown): PaletteLayout {
  const l = emptyLayout();
  if (!v || typeof v !== "object") return l;
  const o = v as Record<string, unknown>;
  const strs = (x: unknown) => (Array.isArray(x) ? x.filter((s): s is string => typeof s === "string") : []);
  l.tabOrder = strs(o.tabOrder);
  l.hidden = strs(o.hidden);
  if (o.blockOrder && typeof o.blockOrder === "object") {
    for (const [k, val] of Object.entries(o.blockOrder as Record<string, unknown>)) l.blockOrder[k] = strs(val);
  }
  if (Array.isArray(o.custom)) {
    l.custom = o.custom.filter((c): c is CustomCategory => !!c && typeof c === "object" && typeof (c as CustomCategory).id === "string")
      .map((c) => ({ id: c.id, name: String(c.name ?? ""), items: strs(c.items) }));
  }
  if (typeof o.tile === "number" && o.tile >= 36 && o.tile <= 120) l.tile = o.tile;
  return l;
}

/** Liste nach einer gespeicherten Reihenfolge sortieren (Unbekannte behalten ihre Lage hinter den Bekannten) */
export function ordered<T>(items: T[], key: (x: T) => string, order: string[] | undefined): T[] {
  if (!order?.length) return items;
  const pos = new Map(order.map((k, i) => [k, i]));
  return [...items].sort((a, b) => (pos.get(key(a)) ?? 1e9) - (pos.get(key(b)) ?? 1e9));
}

/** `moving` vor `target` einsortieren */
export function moveBefore(list: string[], moving: string, target: string): string[] {
  const out = list.filter((k) => k !== moving);
  const i = out.indexOf(target);
  out.splice(i < 0 ? out.length : i, 0, moving);
  return out;
}

/** Datenformat beim Ziehen */
export const DRAG_BLOCK = "application/x-se-block";
export const DRAG_TAB = "application/x-se-tab";
