// Blockauswahl als Leiste unten (Phase 22, Stil angelehnt an die Modul-Leiste des SE2-Prototyps „Virtual Shipyard“):
// links Suche, Gridgröße und Kategorie-Werkzeuge; oben Reiter mit Anzahl (Schnellleiste, Suche, Zuletzt, eigene
// Kategorien, Spielkategorien), rechts Blättern; darunter nummerierte Karten (Tasten 1–9). Varianten einer Gruppe als
// Zusatzzeile. Selbst anpassbar: Blöcke und Reiter per Ziehen umsortieren, eigene Kategorien, Reiter ausblenden.
// Kategorien und Variantengruppen kommen aus den Spieldateien (BlockCategories.sbc, BlockVariantGroups.sbc); die eigene
// Ordnung steht in den Einstellungen.
import type { CatalogView } from "../api";
import { clear, h } from "../dom";
import { lang, t } from "../i18n";
import type { PaletteBlock } from "./editor";
import { iconImg } from "./icons";
import { hideHoverPreview, hoverPreview } from "./model-preview";
import { icon } from "./ui-icons";
import { DRAG_BLOCK, DRAG_TAB, moveBefore, readLayout, type PaletteLayout } from "./palette-layout";
import { buildTabs, tabColor, type Tab } from "./palette-tabs";
import { openCategoryMenu } from "./palette-menu";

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
  /** angeheftete Blöcke der Schnellleiste und Lösen */
  pinned: () => string[];
  unpin: (key: string) => void;
  /** eigene Ordnung lesen/speichern */
  layout: () => unknown;
  saveLayout: (l: PaletteLayout) => void;
}

export const keyOf = (b: { typeId: string; subtypeId: string }) => `${b.typeId}/${b.subtypeId}`;


/** Breite einer Karte samt Abstand (px), für die Zahl der Karten je Seite */
const CARD_STEP = 108;
/** Kartenhöhe: darunter keine weitere Reihe, darüber wächst die Karte nicht mehr (Phase 46) */
const CARD_MIN_H = 112;
const CARD_MAX_H = 140;

export class Palette {
  readonly el = h("div", { class: "palette dock" });
  private search = "";
  private size: "" | "Large" | "Small" = "";
  private tab = "";
  /** offene Variantengruppe */
  private openGroup: string | null = null;
  private blocks = new Map<string, PaletteBlock>();
  /** Suchfeld bleibt bestehen, damit es beim Neuzeichnen den Fokus behält (sonst landen Tasten im Editor) */
  private searchInput = h("input", { type: "search", class: "pal-search" });
  private leftEl = h("div", { class: "dock-left" });
  private tabsEl = h("div", { class: "dock-tabs" });
  private navEl = h("div", { class: "dock-nav" });
  private extraEl = h("div", { class: "dock-extra" });
  private cardsEl = h("div", { class: "dock-cards" });
  /** Kategorien-Menü (Phase 46) */
  private menuBtn = h("button", { class: "dock-menu-btn", type: "button" });
  private naming = false;
  /** Seite je Reiter und gerade sichtbare Felder (für die Tasten 1–9) */
  private page = new Map<string, number>();
  private visible: PaletteEntry[] = [];
  private perPage = 8;

  constructor(private ctx: PaletteContext) {
    this.searchInput.addEventListener("input", () => {
      this.search = this.searchInput.value;
      if (this.search.trim()) this.tab = "search";
      this.page.set("search", 0);
      this.render();
    });
    this.el.append(this.leftEl, h("div", { class: "dock-main" }, h("div", { class: "dock-top" }, this.menuBtn, this.tabsEl, this.navEl), this.extraEl, this.cardsEl));
    this.menuBtn.addEventListener("click", () => openCategoryMenu(this.menuBtn, this.tabs(this.entries(), this.layout), this.tab, (tab, e) => this.pickFromMenu(tab, e)));
    // Zahl der Karten je Seite folgt der Breite und der Höhe: höhere Leiste = mehr Reihen, Karten bleiben gleich groß
    new ResizeObserver(() => {
      const cols = Math.max(1, Math.floor((this.cardsEl.clientWidth + 6) / CARD_STEP));
      const avail = this.cardsEl.clientHeight;
      const rows = Math.max(1, Math.floor((avail + 6) / (CARD_MIN_H + 6)));
      this.cardsEl.style.setProperty("--card-h", `${Math.min(CARD_MAX_H, Math.floor((avail - 6 * (rows - 1)) / rows))}px`);
      const per = cols * rows;
      if (per !== this.perPage) { this.perPage = per; this.render(); }
    }).observe(this.cardsEl);
    // Mausrad über den Reitern schiebt die Reiterzeile seitlich
    this.tabsEl.addEventListener("wheel", (e) => { e.preventDefault(); this.tabsEl.scrollLeft += e.deltaY + e.deltaX; }, { passive: false });
    // Mausrad über den Karten blättert die Seiten
    this.cardsEl.addEventListener("wheel", (e) => { e.preventDefault(); this.turn(e.deltaY > 0 ? 1 : -1); }, { passive: false });
  }

  /** Umschalt+A (Blender „Hinzufügen“): in die Suche springen */
  focusSearch(): void {
    this.tab = "search";
    this.render();
    this.searchInput.focus();
    this.searchInput.select();
  }

  /** Aus dem Kategorien-Menü: Block wählen, zu seiner Kategorie und Seite springen, Variantengruppe öffnen */
  private pickFromMenu(tab: Tab, e: PaletteEntry): void {
    this.tab = tab.id;
    this.search = "";
    this.searchInput.value = "";
    const i = Math.max(0, tab.entries.findIndex((x) => x.key === e.key));
    this.page.set(tab.id, Math.floor(i / this.perPage));
    this.openGroup = e.blocks.length > 1 ? e.key : null;
    this.ctx.pick(e.blocks.find((x) => !x.locked) ?? e.blocks[0]);
    this.render();
  }

  /** Seite weiterblättern */
  private turn(d: number): void {
    const p = (this.page.get(this.tab) ?? 0) + d;
    this.page.set(this.tab, Math.max(0, p));
    this.render();
  }

  /** Taste 1–9: Karte dieser Nummer auf der sichtbaren Seite wählen */
  pickCard(i: number): boolean {
    const e = this.visible[i];
    if (!e) return false;
    const b = e.blocks.find((x) => !x.locked) ?? e.blocks[0];
    this.openGroup = e.blocks.length > 1 ? e.key : null;
    this.ctx.pick(b);
    this.render();
    return true;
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
    return buildTabs({ all, layout, search: this.search, size: this.currentSize(), blocks: this.blocks, recent: this.ctx.recent(), pinned: this.ctx.pinned(), catalog: this.ctx.catalog() });
  }

  render(): void {
    if (!this.blocks.size) this.buildBlocks();
    this.searchInput.placeholder = t("palette.search");
    const tabsLeft = this.tabsEl.scrollLeft;
    for (const el of [this.leftEl, this.tabsEl, this.navEl, this.extraEl, this.cardsEl]) clear(el);
    const layout = this.layout;
    const all = this.entries();
    const tabs = this.tabs(all, layout);
    let current = tabs.find((x) => x.id === this.tab);
    if (!current) {
      current = tabs.find((x) => x.kind === "game") ?? tabs[0];
      this.tab = current.id;
    }
    // links: Suche, Gridgröße, Kategorie-Werkzeuge
    const sizeBtn = (s: "Large" | "Small") =>
      h("button", { class: this.currentSize() === s ? "seg active" : "seg", onclick: () => { this.size = s; this.openGroup = null; this.render(); } }, s);
    const plus = h("button", { class: "dock-add", title: t("palette.newCategory") }, "+ ", t("palette.newCategoryShort"));
    plus.addEventListener("click", () => { this.naming = true; this.render(); });
    this.leftEl.append(this.searchInput, h("div", { class: "seg-row" }, sizeBtn("Large"), sizeBtn("Small")),
      this.naming ? this.nameBox() : plus, this.tabHead(current), this.footer(layout));
    // oben: Reiter mit Anzahl
    for (const tab of tabs) this.tabsEl.append(this.tabButton(tab, tabs));
    this.tabsEl.scrollLeft = tabsLeft;
    // rechts: Hinweis und Blättern
    const per = this.perPage;
    const pages = Math.max(1, Math.ceil(current.entries.length / per));
    const page = Math.min(this.page.get(current.id) ?? 0, pages - 1);
    this.page.set(current.id, page);
    this.navEl.append(
      h("button", { class: "dock-page", disabled: page <= 0, title: t("palette.pagePrev"), onclick: () => this.turn(-1) }, "‹"),
      h("span", { class: "dock-pages" }, `${page + 1} / ${pages}`),
      h("button", { class: "dock-page", disabled: page >= pages - 1, title: t("palette.pageNext"), onclick: () => this.turn(1) }, "›"));
    // Varianten der geöffneten Gruppe
    const v = this.variantStrip(all);
    if (v) this.extraEl.append(v);
    // offene Varianten machen die Leiste höher, statt die Karten zusammenzudrücken
    this.el.classList.toggle("has-extra", !!v);
    this.menuBtn.replaceChildren(h("span", { class: "dock-menu-glyph" }, "☰"), h("span", {}, t("palette.menu")));
    this.menuBtn.title = t("palette.menuHint");
    // Karten der Seite, nummeriert (Tasten 1–9); Kopffarbe je Reiter wie bei der Werft
    const games = tabs.filter((x) => x.kind === "game");
    this.cardsEl.style.setProperty("--card-c", tabColor(current, games.indexOf(current)));
    this.visible = current.entries.slice(page * per, page * per + per);
    this.visible.forEach((e, i) => this.cardsEl.append(this.tile(e, current!, i + 1)));
    if (!current.entries.length) {
      this.cardsEl.append(h("p", { class: "hint small" }, current.kind === "custom" ? t("palette.customEmpty") : current.kind === "hotbar" ? t("palette.hotbarEmpty") : t("palette.none")));
    }
  }

  private tabButton(tab: Tab, tabs: Tab[]): HTMLElement {
    const b = h("button", { class: `pal-tab${tab.id === this.tab ? " active" : ""}${tab.kind === "custom" ? " custom" : ""}`, title: tab.label,
      style: `--tab-c: ${tabColor(tab, tabs.filter((x) => x.kind === "game").indexOf(tab))}` },
      tab.iconKey ? iconImg(tab.iconKey) : h("span", { class: "pal-glyph" }, tab.glyph ?? "?"),
      h("span", { class: "tab-label" }, tab.label), h("span", { class: "tab-count" }, String(tab.entries.length)));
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

  private tile(e: PaletteEntry, tab: Tab, no: number): HTMLElement {
    const active = this.ctx.active();
    const isActive = active !== null && e.blocks.some((b) => keyOf(b) === active);
    const locked = e.blocks.every((b) => b.locked);
    const tile = h("button", {
      class: `tile${isActive ? " active" : ""}${locked ? " locked" : ""}${this.openGroup === e.key ? " open" : ""}`,
      title: `${e.name}${e.blocks.length > 1 ? ` (${t("palette.variants", { count: e.blocks.length })})` : ` · ${e.blocks[0].size.join("×")}`}${locked ? `\n${e.blocks[0].locked}` : ""}`,
      draggable: "true",
    }, h("span", { class: "card-no" }, no <= 9 ? String(no) : ""), h("span", { class: "card-img" }, iconImg(e.iconKey)),
      h("span", { class: "card-name" }, e.name),
      h("span", { class: "card-info" }, e.blocks.length > 1 ? t("palette.variants", { count: e.blocks.length }) : e.blocks[0].size.join("×")),
      locked ? h("span", { class: "tile-lock" }, "🔒") : "");
    tile.classList.add("card");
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
    tile.addEventListener("contextmenu", (ev) => {
      ev.preventDefault();
      if (tab.kind === "hotbar") this.ctx.unpin(e.key); else this.ctx.pin(primary);
      this.render();
    });
    // 3D-Vorschau nach kurzem Verweilen (Phase 19)
    tile.addEventListener("pointerenter", () => hoverPreview(tile, keyOf(primary), e.name));
    for (const ev of ["pointerleave", "pointerdown", "dragstart"]) tile.addEventListener(ev, hideHoverPreview);
    // Ziehen: umsortieren (im selben Reiter), in eigene Kategorie (auf deren Reiter), auf die Schnellleiste
    tile.addEventListener("dragstart", (ev) => ev.dataTransfer?.setData(DRAG_BLOCK, `${e.key}|${keyOf(primary)}`));
    if (tab.kind !== "search" && tab.kind !== "recent" && tab.kind !== "hotbar") {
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
