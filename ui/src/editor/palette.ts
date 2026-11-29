// Blockauswahl wie das G-Menü im Spiel bzw. das Creative-Menü (Phase 16): senkrechte Reiter mit Symbolen (Suche,
// Zuletzt, eigene Kategorien, Spielkategorien), daneben das Raster nur des gewählten Reiters, Varianten in einem
// Feld (Klick öffnet, Mausrad blättert). Selbst anpassbar: Blöcke und Reiter per Ziehen umsortieren, eigene
// Kategorien, Reiter ausblenden, Kachelgröße. Kategorien und Variantengruppen kommen aus den Spieldateien
// (BlockCategories.sbc, BlockVariantGroups.sbc); die eigene Ordnung steht in den Einstellungen.
import type { CatalogView } from "../api";
import { clear, h } from "../dom";
import { lang, t } from "../i18n";
import type { PaletteBlock } from "./editor";
import { iconImg } from "./icons";
import { hideHoverPreview, hoverPreview } from "./model-preview";
import { icon } from "./ui-icons";
import { DRAG_BLOCK, DRAG_TAB, moveBefore, ordered, readLayout, type PaletteLayout } from "./palette-layout";

/** Ein Feld im Raster: eine Variantengruppe oder ein einzelner Block. */
export interface PaletteEntry {
  key: string;
  iconKey: string;
  name: string;
  blocks: PaletteBlock[];
}

export interface PaletteContext {
  catalog: () => CatalogView | null;
  owned: () => string[] | null;
  dlcName: (id: string) => string;
  /** Grid-Größe der offenen Blaupause */
  gridSize: () => "Large" | "Small" | null;
  /** Gerade zum Platzieren gewählter Block */
  active: () => string | null;
  pick: (b: PaletteBlock) => void;
  pin: (b: PaletteBlock) => void;
  /** zuletzt benutzte Blöcke (Schlüssel) */
  recent: () => string[];
  /** eigene Ordnung lesen/speichern */
  layout: () => unknown;
  saveLayout: (l: PaletteLayout) => void;
}

export const keyOf = (b: { typeId: string; subtypeId: string }) => `${b.typeId}/${b.subtypeId}`;

interface Tab {
  id: string;
  label: string;
  /** Symbol: Bild eines Blocks oder ein Zeichen */
  iconKey?: string;
  glyph?: string;
  entries: PaletteEntry[];
  kind: "search" | "recent" | "custom" | "game";
}

export class Palette {
  readonly el = h("div", { class: "palette" });
  private search = "";
  private size: "" | "Large" | "Small" = "";
  private tab = "";
  /** offene Variantengruppe */
  private openGroup: string | null = null;
  private blocks = new Map<string, PaletteBlock>();
  /** Suchfeld bleibt bestehen, damit es beim Neuzeichnen den Fokus behält (sonst landen Tasten im Editor) */
  private searchInput = h("input", { type: "search", class: "pal-search" });
  private tabsEl = h("div", { class: "pal-tabs" });
  private body = h("div", { class: "pal-body" });
  private naming = false;
  private lastTab = "";

  constructor(private ctx: PaletteContext) {
    this.searchInput.addEventListener("input", () => {
      this.search = this.searchInput.value;
      if (this.search.trim()) this.tab = "search";
      this.render();
    });
    this.el.append(this.tabsEl, h("div", { class: "pal-main" }, this.searchInput, this.body));
  }

  private get layout(): PaletteLayout {
    return readLayout(this.ctx.layout());
  }

  private save(l: PaletteLayout): void {
    this.ctx.saveLayout(l);
    this.render();
  }

  /** Alle Blöcke als Platzier-Kandidaten (mit DLC-Schloss). */
  private buildBlocks(): void {
    this.blocks.clear();
    const owned = this.ctx.owned();
    const l = lang();
    for (const b of this.ctx.catalog()?.blocks ?? []) {
      if (!b.size || !b.gridSize) continue;
      const missing = owned ? b.dlcs.filter((d) => !owned.includes(d)) : [];
      this.blocks.set(keyOf(b), {
        typeId: b.typeId,
        subtypeId: b.subtypeId,
        name: b.name[l],
        size: b.size,
        gridSize: b.gridSize,
        locked: missing.length ? t("editor.err.dlc", { dlcs: missing.map((d) => this.ctx.dlcName(d)).join(", ") }) : null,
      });
    }
  }

  block(key: string): PaletteBlock | undefined {
    if (!this.blocks.size) this.buildBlocks();
    return this.blocks.get(key);
  }

  currentSize(): "Large" | "Small" {
    return this.size || this.ctx.gridSize() || "Large";
  }

  resetSize(): void {
    this.size = "";
  }

  /** Felder für die aktuelle Grid-Größe: Gruppen zusammengefasst, übrige Blöcke einzeln. */
  private entries(): PaletteEntry[] {
    const size = this.currentSize();
    const cat = this.ctx.catalog();
    const l = lang();
    const inGroup = new Set<string>();
    const out: PaletteEntry[] = [];
    for (const g of cat?.groups ?? []) {
      const blocks = g.blocks.map((k) => this.blocks.get(k)).filter((b): b is PaletteBlock => !!b && b.gridSize === size);
      g.blocks.forEach((k) => inGroup.add(k));
      if (blocks.length) out.push({ key: `group:${g.id}`, iconKey: `group:${g.id}`, name: g.name[l], blocks });
    }
    for (const [k, b] of this.blocks) {
      if (b.gridSize === size && !inGroup.has(k)) out.push({ key: k, iconKey: k, name: b.name, blocks: [b] });
    }
    return out;
  }

  /** Alle Reiter in Anzeige-Reihenfolge (ohne ausgeblendete) */
  private tabs(all: PaletteEntry[], layout: PaletteLayout): Tab[] {
    const l = lang();
    const byKey = new Map(all.map((e) => [e.key, e]));
    const q = this.search.trim().toLowerCase();
    const search: Tab = {
      id: "search", kind: "search", label: t("palette.tabSearch"), glyph: "⌕",
      entries: q ? all.filter((e) => e.name.toLowerCase().includes(q) || e.blocks.some((b) => b.name.toLowerCase().includes(q) || b.subtypeId.toLowerCase().includes(q)))
        .sort((a, b) => a.name.localeCompare(b.name, l)) : [...all].sort((a, b) => a.name.localeCompare(b.name, l)),
    };
    const recentKeys = this.ctx.recent();
    const recent: Tab = {
      id: "recent", kind: "recent", label: t("palette.recent"), glyph: "⟲",
      entries: recentKeys.map((k) => all.find((e) => e.key === k || e.blocks.some((b) => keyOf(b) === k))).filter((e): e is PaletteEntry => !!e)
        .filter((e, i, a) => a.indexOf(e) === i),
    };
    const custom: Tab[] = layout.custom.map((c) => {
      // auch einzelne Varianten aus einer Gruppe (beim Ziehen aus der Variantenleiste)
      const single = (k: string): PaletteEntry | undefined => {
        const b = this.blocks.get(k);
        return b && b.gridSize === this.currentSize() ? { key: k, iconKey: k, name: b.name, blocks: [b] } : undefined;
      };
      const entries = c.items.map((k) => byKey.get(k) ?? single(k)).filter((e): e is PaletteEntry => !!e);
      return { id: `custom:${c.id}`, kind: "custom", label: c.name || t("palette.customUnnamed"), iconKey: entries[0]?.iconKey, glyph: entries.length ? undefined : "★", entries };
    });
    // Spielkategorien in G-Menü-Reihenfolge (der Name enthält Abschnitt und Position)
    // Spielkategorien („Section…_Position…“) zuerst, Kategorien aus Mods dahinter
    const rank = (n: string) => (/^Section\d/i.test(n) ? 0 : 1);
    const game: Tab[] = [...(this.ctx.catalog()?.categories ?? [])]
      .sort((a, b) => rank(a.name) - rank(b.name) || a.name.localeCompare(b.name, undefined, { numeric: true }))
      .map((c) => {
        const pos = new Map(c.items.map((k, i) => [k, i]));
        const first = (e: PaletteEntry) => Math.min(...e.blocks.map((b) => pos.get(keyOf(b)) ?? 1e9));
        const entries = all.filter((e) => e.blocks.some((b) => pos.has(keyOf(b)))).sort((a, b) => first(a) - first(b));
        return { id: c.name, kind: "game" as const, label: c.displayName[l], iconKey: entries[0]?.iconKey, entries };
      })
      .filter((tab) => tab.entries.length);
    const movable = ordered([...custom, ...game], (x) => x.id, layout.tabOrder).filter((x) => !layout.hidden.includes(x.id));
    return [search, recent, ...movable].map((tab) => ({ ...tab, entries: ordered(tab.entries, (e) => e.key, layout.blockOrder[tab.id]) }));
  }

  render(): void {
    if (!this.blocks.size) this.buildBlocks();
    this.searchInput.placeholder = t("palette.search");
    // Scroll-Position von Raster und Reiterleiste beim Neuzeichnen behalten
    const gridTop = this.body.querySelector(".tile-grid")?.scrollTop ?? 0;
    const tabsTop = this.tabsEl.scrollTop;
    const sameTab = this.lastTab === this.tab;
    clear(this.tabsEl);
    clear(this.body);
    const layout = this.layout;
    this.el.style.setProperty("--tile", `${layout.tile}px`);
    const all = this.entries();
    const tabs = this.tabs(all, layout);
    let current = tabs.find((x) => x.id === this.tab);
    if (!current) {
      current = tabs.find((x) => x.kind === "game") ?? tabs[0];
      this.tab = current.id;
    }
    for (const tab of tabs) this.tabsEl.append(this.tabButton(tab, tabs));
    const plus = h("button", { class: "pal-tab add", title: t("palette.newCategory") }, "+");
    plus.addEventListener("click", () => { this.naming = true; this.render(); });
    this.tabsEl.append(plus);

    const sizeBtn = (s: "Large" | "Small") =>
      h("button", { class: this.currentSize() === s ? "seg active" : "seg", onclick: () => { this.size = s; this.openGroup = null; this.render(); } }, s);
    const tileSize = h("input", { type: "range", min: "40", max: "110", step: "4", value: String(layout.tile), title: t("palette.tileSize"), class: "pal-size" });
    tileSize.addEventListener("input", () => this.el.style.setProperty("--tile", `${tileSize.value}px`));
    tileSize.addEventListener("change", () => this.save({ ...this.layout, tile: Number(tileSize.value) }));

    const grid = h("div", { class: "tile-grid" });
    for (const e of current.entries) grid.append(this.tile(e, current));
    if (!current.entries.length) grid.append(h("p", { class: "hint small" }, current.kind === "custom" ? t("palette.customEmpty") : t("palette.none")));

    this.body.append(
      h("div", { class: "seg-row" }, sizeBtn("Large"), sizeBtn("Small"), tileSize),
      this.naming ? this.nameBox() : "",
      this.tabHead(current),
      this.variantStrip(all),
      grid,
      this.footer(layout),
    );
    this.tabsEl.scrollTop = tabsTop;
    if (sameTab) grid.scrollTop = gridTop;
    this.lastTab = this.tab;
  }

  private tabButton(tab: Tab, tabs: Tab[]): HTMLElement {
    const b = h("button", { class: `pal-tab${tab.id === this.tab ? " active" : ""}${tab.kind === "custom" ? " custom" : ""}`, title: tab.label },
      tab.iconKey ? iconImg(tab.iconKey) : h("span", { class: "pal-glyph" }, tab.glyph ?? "?"));
    b.addEventListener("click", () => { this.tab = tab.id; this.openGroup = null; if (tab.kind !== "search") { this.search = ""; this.searchInput.value = ""; } this.render(); });
    const movable = tab.kind === "custom" || tab.kind === "game";
    if (movable) {
      b.draggable = true;
      b.addEventListener("dragstart", (ev) => ev.dataTransfer?.setData(DRAG_TAB, tab.id));
    }
    b.addEventListener("dragover", (ev) => {
      const types = ev.dataTransfer?.types ?? [];
      if ((movable && types.includes(DRAG_TAB)) || (tab.kind === "custom" && types.includes(DRAG_BLOCK))) { ev.preventDefault(); b.classList.add("drop"); }
    });
    b.addEventListener("dragleave", () => b.classList.remove("drop"));
    b.addEventListener("drop", (ev) => {
      ev.preventDefault();
      b.classList.remove("drop");
      const movingTab = ev.dataTransfer?.getData(DRAG_TAB);
      const block = ev.dataTransfer?.getData(DRAG_BLOCK);
      const l = this.layout;
      if (movingTab && movable && movingTab !== tab.id) {
        const order = tabs.filter((x) => x.kind === "custom" || x.kind === "game").map((x) => x.id);
        this.save({ ...l, tabOrder: moveBefore(order, movingTab, tab.id) });
      } else if (block && tab.kind === "custom") {
        this.addToCustom(tab.id.slice(7), block.split("|")[0]);
      }
    });
    return b;
  }

  /** Kopf des Reiters: Name; eigene Kategorie umbenennen/löschen, Spielkategorie ausblenden */
  private tabHead(tab: Tab): HTMLElement {
    if (tab.kind === "custom") {
      const id = tab.id.slice(7);
      const name = h("input", { type: "text", value: tab.label, class: "pal-name", title: t("palette.rename") });
      name.addEventListener("change", () => this.save({ ...this.layout, custom: this.layout.custom.map((c) => (c.id === id ? { ...c, name: name.value.trim() } : c)) }));
      const del = h("button", { class: "icon-btn", title: t("palette.deleteCategory") }, "🗑");
      del.addEventListener("click", () => {
        const l = this.layout;
        this.tab = "";
        this.save({ ...l, custom: l.custom.filter((c) => c.id !== id), tabOrder: l.tabOrder.filter((x) => x !== tab.id) });
      });
      return h("div", { class: "pal-head" }, name, del);
    }
    const hide = tab.kind === "game"
      ? h("button", { class: "icon-btn", title: t("palette.hideHint"), onclick: () => { const l = this.layout; this.tab = ""; this.save({ ...l, hidden: [...l.hidden, tab.id] }); } }, icon("eyeOff", 14))
      : "";
    return h("div", { class: "pal-head" }, h("strong", {}, tab.label), h("span", { class: "count" }, String(tab.entries.length)), hide);
  }

  private nameBox(): HTMLElement {
    const input = h("input", { type: "text", placeholder: t("palette.newCategoryName"), class: "pal-name" });
    const ok = () => {
      const name = input.value.trim();
      this.naming = false;
      if (!name) { this.render(); return; }
      const l = this.layout;
      const id = Date.now().toString(36);
      this.tab = `custom:${id}`;
      this.save({ ...l, custom: [...l.custom, { id, name, items: [] }] });
    };
    input.addEventListener("keydown", (e) => { if (e.key === "Enter") ok(); if (e.key === "Escape") { this.naming = false; this.render(); } e.stopPropagation(); });
    queueMicrotask(() => input.focus());
    return h("div", { class: "pal-head" }, input, h("button", { class: "icon-btn", title: t("palette.create"), onclick: ok }, "✓"));
  }

  private footer(layout: PaletteLayout): HTMLElement {
    const reset = h("button", { class: "icon-btn", title: t("palette.resetHint") }, `↺ ${t("palette.reset")}`);
    reset.addEventListener("click", () => { this.tab = ""; this.save({ ...layout, tabOrder: [], hidden: [], blockOrder: {} }); });
    const unhide = layout.hidden.length
      ? h("button", { class: "icon-btn", title: t("palette.unhide", { count: layout.hidden.length }), onclick: () => this.save({ ...this.layout, hidden: [] }) }, icon("eye", 14), String(layout.hidden.length))
      : "";
    // Bedienhinweis nur als Tooltip, damit er keinen Platz kostet
    return h("div", { class: "pal-foot" }, unhide, reset, h("span", { class: "icon-btn", title: t("palette.hint") }, "?"));
  }

  /** Feld in eine eigene Kategorie aufnehmen (Ziehen auf den Reiter; auch vom Testmodus genutzt) */
  addToCustom(id: string, entryKey: string): void {
    const l = this.layout;
    this.save({ ...l, custom: l.custom.map((c) => (c.id === id && !c.items.includes(entryKey) ? { ...c, items: [...c.items, entryKey] } : c)) });
  }

  /** Testmodus: eigene Kategorie mit Namen anlegen (falls nötig) und einen Block hineinlegen */
  testAddToCategory(name: string, blockKey: string): boolean {
    if (!this.blocks.size) this.buildBlocks();
    let l = this.layout;
    let c = l.custom.find((x) => x.name === name);
    if (!c) {
      c = { id: Date.now().toString(36), name, items: [] };
      l = { ...l, custom: [...l.custom, c] };
      this.ctx.saveLayout(l);
    }
    const entry = this.entries().find((e) => e.key === blockKey || e.blocks.some((b) => keyOf(b) === blockKey));
    if (!entry) return false;
    this.tab = `custom:${c.id}`;
    this.addToCustom(c.id, entry.key);
    return true;
  }

  private tile(e: PaletteEntry, tab: Tab): HTMLElement {
    const active = this.ctx.active();
    const isActive = active !== null && e.blocks.some((b) => keyOf(b) === active);
    const locked = e.blocks.every((b) => b.locked);
    const tile = h("button", {
      class: `tile${isActive ? " active" : ""}${locked ? " locked" : ""}${this.openGroup === e.key ? " open" : ""}`,
      title: `${e.name}${e.blocks.length > 1 ? ` (${t("palette.variants", { count: e.blocks.length })})` : ` · ${e.blocks[0].size.join("×")}`}${locked ? `\n${e.blocks[0].locked}` : ""}`,
      draggable: "true",
    }, iconImg(e.iconKey), e.blocks.length > 1 ? h("span", { class: "tile-count" }, String(e.blocks.length)) : "", locked ? h("span", { class: "tile-lock" }, "🔒") : "");
    const primary = e.blocks.find((b) => !b.locked) ?? e.blocks[0];
    tile.addEventListener("click", () => {
      if (e.blocks.length > 1) {
        this.openGroup = this.openGroup === e.key ? null : e.key;
        if (this.openGroup) this.ctx.pick(primary);
      } else {
        this.openGroup = null;
        this.ctx.pick(e.blocks[0]);
      }
      this.render();
    });
    tile.addEventListener("contextmenu", (ev) => { ev.preventDefault(); this.ctx.pin(primary); });
    // 3D-Vorschau nach kurzem Verweilen (Phase 19)
    tile.addEventListener("pointerenter", () => hoverPreview(tile, keyOf(primary), e.name));
    for (const ev of ["pointerleave", "pointerdown", "dragstart"]) tile.addEventListener(ev, hideHoverPreview);
    // Ziehen: umsortieren (im selben Reiter), in eigene Kategorie (auf deren Reiter), auf die Schnellleiste
    tile.addEventListener("dragstart", (ev) => ev.dataTransfer?.setData(DRAG_BLOCK, `${e.key}|${keyOf(primary)}`));
    if (tab.kind !== "search" && tab.kind !== "recent") {
      tile.addEventListener("dragover", (ev) => { if (ev.dataTransfer?.types.includes(DRAG_BLOCK)) { ev.preventDefault(); tile.classList.add("drop"); } });
      tile.addEventListener("dragleave", () => tile.classList.remove("drop"));
      tile.addEventListener("drop", (ev) => {
        ev.preventDefault();
        tile.classList.remove("drop");
        const moving = ev.dataTransfer?.getData(DRAG_BLOCK)?.split("|")[0];
        if (!moving || moving === e.key) return;
        const l = this.layout;
        const keys = tab.entries.map((x) => x.key);
        if (tab.kind === "custom" && !keys.includes(moving)) {
          const id = tab.id.slice(7);
          this.save({ ...l, custom: l.custom.map((c) => (c.id === id ? { ...c, items: moveBefore([...c.items, moving], moving, e.key) } : c)) });
          return;
        }
        if (!keys.includes(moving)) return;
        if (tab.kind === "custom") {
          const id = tab.id.slice(7);
          this.save({ ...l, custom: l.custom.map((c) => (c.id === id ? { ...c, items: moveBefore(c.items, moving, e.key) } : c)) });
        } else {
          this.save({ ...l, blockOrder: { ...l.blockOrder, [tab.id]: moveBefore(keys, moving, e.key) } });
        }
      });
    }
    if (tab.kind === "custom") {
      const rm = h("span", { class: "tile-remove", title: t("palette.removeFromCategory") }, "✕");
      rm.addEventListener("click", (ev) => {
        ev.stopPropagation();
        const id = tab.id.slice(7);
        const l = this.layout;
        this.save({ ...l, custom: l.custom.map((c) => (c.id === id ? { ...c, items: c.items.filter((k) => k !== e.key) } : c)) });
      });
      tile.append(rm);
    }
    return tile;
  }

  /** Varianten der geöffneten Gruppe (wie das Durchschalten im Spiel). */
  private variantStrip(all: PaletteEntry[]): HTMLElement | string {
    const g = all.find((e) => e.key === this.openGroup);
    if (!g) return "";
    const active = this.ctx.active();
    return h("div", { class: "variants" },
      h("div", { class: "hint small" }, `${g.name} – ${t("palette.variants", { count: g.blocks.length })}`),
      h("div", { class: "variant-row" }, ...g.blocks.map((b) => {
        const v = h("button", { class: `tile small${keyOf(b) === active ? " active" : ""}${b.locked ? " locked" : ""}`, title: `${b.name} · ${b.size.join("×")}${b.locked ? `\n${b.locked}` : ""}`, draggable: "true" },
          iconImg(keyOf(b)));
        v.addEventListener("click", () => { this.ctx.pick(b); this.render(); });
        v.addEventListener("contextmenu", (ev) => { ev.preventDefault(); this.ctx.pin(b); });
        v.addEventListener("dragstart", (ev) => ev.dataTransfer?.setData(DRAG_BLOCK, `${keyOf(b)}|${keyOf(b)}`));
        return v;
      })));
  }

  /** Nach Katalog- oder DLC-Änderung neu aufbauen. */
  invalidate(): void {
    this.blocks.clear();
  }
}
