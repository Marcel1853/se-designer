// Reiter der Blockauswahl (aus palette.ts ausgelagert): Schnellleiste, Suche, Zuletzt, eigene Kategorien und
// Spielkategorien in G-Menü-Reihenfolge, dazu die Farbe der Kartenköpfe je Reiter (Werft-Stil, Phase 22).
import type { CatalogView } from "../api";
import { lang, t } from "../i18n";
import type { PaletteBlock } from "./editor";
import { keyOf, type PaletteEntry } from "./palette";
import { ordered, type PaletteLayout } from "./palette-layout";

export interface Tab {
  id: string;
  label: string;
  /** Symbol: Bild eines Blocks oder ein Zeichen */
  iconKey?: string;
  glyph?: string;
  entries: PaletteEntry[];
  kind: "search" | "recent" | "custom" | "game" | "hotbar";
}

export interface TabData {
  all: PaletteEntry[];
  layout: PaletteLayout;
  search: string;
  size: "Large" | "Small";
  blocks: Map<string, PaletteBlock>;
  recent: string[];
  pinned: string[];
  catalog: CatalogView | null;
}

/** Farbe der Kartenköpfe: feste Farben für Schnellleiste/Suche/Zuletzt/eigene, Spielkategorien reihum */
const GAME_COLORS = ["#f0a830", "#3fc1e8", "#6fcf8f", "#e8794f", "#a98cf0", "#e8c35a", "#4fd1b5", "#ff6b8b"];
export function tabColor(tab: Tab, index: number): string {
  if (tab.kind === "hotbar") return "#f0a830";
  if (tab.kind === "search") return "#7d9ab0";
  if (tab.kind === "recent") return "#a98cf0";
  if (tab.kind === "custom") return "#5aa8ff";
  return GAME_COLORS[index % GAME_COLORS.length];
}

export function buildTabs(d: TabData): Tab[] {
  const l = lang();
  const byKey = new Map(d.all.map((e) => [e.key, e]));
  const q = d.search.trim().toLowerCase();
  const search: Tab = {
    id: "search", kind: "search", label: t("palette.tabSearch"), glyph: "⌕",
    entries: q ? d.all.filter((e) => e.name.toLowerCase().includes(q) || e.blocks.some((b) => b.name.toLowerCase().includes(q) || b.subtypeId.toLowerCase().includes(q)))
      .sort((a, b) => a.name.localeCompare(b.name, l)) : [...d.all].sort((a, b) => a.name.localeCompare(b.name, l)),
  };
  const recentKeys = d.recent;
  const recent: Tab = {
    id: "recent", kind: "recent", label: t("palette.recent"), glyph: "⟲",
    entries: recentKeys.map((k) => d.all.find((e) => e.key === k || e.blocks.some((b) => keyOf(b) === k))).filter((e): e is PaletteEntry => !!e)
      .filter((e, i, a) => a.indexOf(e) === i),
  };
  const custom: Tab[] = d.layout.custom.map((c) => {
    // auch einzelne Varianten aus einer Gruppe (beim Ziehen aus der Variantenleiste)
    const single = (k: string): PaletteEntry | undefined => {
      const b = d.blocks.get(k);
      return b && b.gridSize === d.size ? { key: k, iconKey: k, name: b.name, blocks: [b] } : undefined;
    };
    const entries = c.items.map((k) => byKey.get(k) ?? single(k)).filter((e): e is PaletteEntry => !!e);
    return { id: `custom:${c.id}`, kind: "custom", label: c.name || t("palette.customUnnamed"), iconKey: entries[0]?.iconKey, glyph: entries.length ? undefined : "★", entries };
  });
  // Spielkategorien in G-Menü-Reihenfolge (der Name enthält Abschnitt und Position)
  // Spielkategorien („Section…_Position…“) zuerst, Kategorien aus Mods dahinter
  const rank = (n: string) => (/^Section\d/i.test(n) ? 0 : 1);
  const game: Tab[] = [...(d.catalog?.categories ?? [])]
    .sort((a, b) => rank(a.name) - rank(b.name) || a.name.localeCompare(b.name, undefined, { numeric: true }))
    .map((c) => {
      const pos = new Map(c.items.map((k, i) => [k, i]));
      const first = (e: PaletteEntry) => Math.min(...e.blocks.map((b) => pos.get(keyOf(b)) ?? 1e9));
      const entries = d.all.filter((e) => e.blocks.some((b) => pos.has(keyOf(b)))).sort((a, b) => first(a) - first(b));
      return { id: c.name, kind: "game" as const, label: c.displayName[l], iconKey: entries[0]?.iconKey, entries };
    })
    .filter((tab) => tab.entries.length);
  // Schnellleiste: angeheftete Blöcke (Rechtsklick auf eine Karte heftet an bzw. löst)
  const one = (k: string): PaletteEntry | undefined => {
    const b = d.blocks.get(k);
    return b && b.gridSize === d.size ? { key: k, iconKey: k, name: b.name, blocks: [b] } : undefined;
  };
  const hotbar: Tab = { id: "hotbar", kind: "hotbar", label: t("palette.hotbar"), glyph: "★", entries: d.pinned.map(one).filter((e): e is PaletteEntry => !!e) };
  const movable = ordered([...custom, ...game], (x) => x.id, d.layout.tabOrder).filter((x) => !d.layout.hidden.includes(x.id));
  return [hotbar, search, recent, ...movable].map((tab) => ({ ...tab, entries: ordered(tab.entries, (e) => e.key, d.layout.blockOrder[tab.id]) }));
}
