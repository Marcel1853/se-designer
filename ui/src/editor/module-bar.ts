// Baustein-Leiste unten (Phase 24): Reiter nach Art mit Anzahl, nummerierte Karten (Tasten 1–9), Blättern.
// Klick setzt den Baustein ein (Andocken an grünen Punkten), Rechtsklick öffnet ihn zum Bearbeiten oder löscht ihn.
import { api, MODULE_KINDS, type ModuleEntry, type ModuleKind } from "../api";
import { h } from "../dom";
import { fmtNumber, fmtUnit, lang, t } from "../i18n";
import { showMenu } from "./context-menu";
import { hintKeys } from "../keymap";

/** Anzeigename: bei mitgelieferten Beispielen je Sprache */
const label = (m: ModuleEntry): string => m.names?.[lang()] ?? m.name;

export const MODULE_GLYPH: Record<ModuleKind, string> = { cockpit: "◉", drive: "🔥", hull: "▣", cargo: "📦", power: "⚡", other: "✦" };

export interface ModuleBarContext {
  gridSize: () => "Large" | "Small" | null;
  /** gerade eingesetzter Baustein (Kennung) */
  active: () => string | null;
  /** Andockpunkt beim Einsetzen, z. B. „2/6“ */
  dockInfo: () => string | null;
  pick: (m: ModuleEntry) => void;
  /** Auswahl (ein Grid) vorhanden → als Baustein speichern */
  canSave: () => boolean;
  save: () => void;
  open: (m: ModuleEntry) => void;
  remove: (m: ModuleEntry) => void;
}

const CARD_STEP = 108;

export class ModuleBar {
  readonly el = h("div", { class: "palette dock module-bar" });
  private list: ModuleEntry[] = [];
  private loaded = false;
  private tab: "all" | ModuleKind = "all";
  private page = 0;
  private perPage = 8;
  private visible: ModuleEntry[] = [];
  private leftEl = h("div", { class: "dock-left" });
  private tabsEl = h("div", { class: "dock-tabs" });
  private navEl = h("div", { class: "dock-nav" });
  private cardsEl = h("div", { class: "dock-cards" });

  constructor(private ctx: ModuleBarContext) {
    this.el.append(this.leftEl, h("div", { class: "dock-main" }, h("div", { class: "dock-top" }, this.tabsEl, this.navEl), this.cardsEl));
    new ResizeObserver(() => {
      const per = Math.max(1, Math.floor((this.cardsEl.clientWidth + 6) / CARD_STEP));
      if (per !== this.perPage) { this.perPage = per; this.render(); }
    }).observe(this.cardsEl);
    this.cardsEl.addEventListener("wheel", (e) => { e.preventDefault(); this.turn(e.deltaY > 0 ? 1 : -1); }, { passive: false });
  }

  /** Liste neu vom Kern holen */
  async refresh(): Promise<void> {
    try {
      this.list = await api.moduleList();
    } catch {
      this.list = [];
    }
    this.loaded = true;
    this.render();
  }

  /** beim ersten Zeigen laden */
  ensureLoaded(): void {
    if (!this.loaded) void this.refresh();
  }

  entries(): ModuleEntry[] {
    return this.list;
  }

  private turn(d: number): void {
    this.page = Math.max(0, this.page + d);
    this.render();
  }

  pickCard(i: number): boolean {
    const m = this.visible[i];
    if (!m || this.locked(m)) return false;
    this.ctx.pick(m);
    return true;
  }

  private locked(m: ModuleEntry): boolean {
    const gs = this.ctx.gridSize();
    return !!gs && gs !== m.gridSize;
  }

  /** Tooltip: Werte und Komponenten (wie in der Bauanleitung) */
  private tooltip(m: ModuleEntry): string {
    const l = lang();
    const comps = m.components.map((c) => `  ${fmtNumber(c.amount, 0)} × ${c.name[l]}`);
    return [label(m), `${t("modules.mass")}: ${fmtUnit(m.massKg / 1000, "t", 2)} · PCU ${fmtNumber(m.pcu, 0)} · ${t("modules.docks")}: ${m.docks}`,
      t("modules.components"), ...comps, "", t("modules.cardHint")].join("\n");
  }

  render(): void {
    const count = (k: "all" | ModuleKind) => (k === "all" ? this.list.length : this.list.filter((m) => m.kind === k).length);
    // links: Titel, Hinweis bzw. Andockpunkt beim Einsetzen
    const dock = this.ctx.dockInfo();
    this.leftEl.replaceChildren(
      h("div", { class: "pal-head" }, h("strong", {}, t("modules.title")),
        h("button", { class: "dock-page module-reload", type: "button", title: t("modules.reload"), onclick: () => void this.refresh() }, "↻")),
      h("button", { class: "primary small", type: "button", disabled: !this.ctx.canSave(), title: t("modules.howTo"), onclick: () => this.ctx.save() }, t("modules.saveButton")),
      dock ? h("p", { class: "hint small" }, t("modules.dockActive", { n: dock, ...hintKeys() })) : h("p", { class: "hint small" }, t("modules.howTo")));
    // Reiter: alle + Arten mit Bausteinen
    const tabs: Array<"all" | ModuleKind> = ["all", ...MODULE_KINDS.filter((k) => count(k) > 0)];
    if (!tabs.includes(this.tab)) this.tab = "all";
    this.tabsEl.replaceChildren(...tabs.map((k) => h("button", {
      class: `pal-tab${k === this.tab ? " active" : ""}`, type: "button",
      onclick: () => { this.tab = k; this.page = 0; this.render(); },
    }, k === "all" ? "" : h("span", { class: "pal-glyph" }, MODULE_GLYPH[k]), h("span", { class: "tab-label" }, t(`modules.kind.${k}`)), h("span", { class: "tab-count" }, String(count(k))))));
    // Karten der Seite
    const shown = this.list.filter((m) => this.tab === "all" || m.kind === this.tab);
    const pages = Math.max(1, Math.ceil(shown.length / this.perPage));
    this.page = Math.min(this.page, pages - 1);
    this.visible = shown.slice(this.page * this.perPage, (this.page + 1) * this.perPage);
    this.navEl.replaceChildren(
      h("button", { class: "dock-page", type: "button", disabled: this.page === 0, onclick: () => this.turn(-1) }, "‹"),
      h("span", { class: "dock-pages" }, `${this.page + 1}/${pages}`),
      h("button", { class: "dock-page", type: "button", disabled: this.page >= pages - 1, onclick: () => this.turn(1) }, "›"));
    if (!shown.length) {
      this.cardsEl.replaceChildren(h("p", { class: "hint small module-empty" }, this.loaded ? t("modules.empty") : t("modules.loading")));
      return;
    }
    const active = this.ctx.active();
    this.cardsEl.replaceChildren(...this.visible.map((m, i) => {
      const locked = this.locked(m);
      const card = h("button", {
        class: `tile card module-card${m.id === active ? " active" : ""}${locked ? " locked" : ""}`, type: "button",
        title: locked ? t("modules.wrongGrid", { size: m.gridSize }) : this.tooltip(m),
        onclick: () => { if (!locked) this.ctx.pick(m); },
      }, h("span", { class: "card-no" }, i < 9 ? String(i + 1) : ""),
        h("span", { class: "card-img module-glyph" }, MODULE_GLYPH[m.kind] ?? MODULE_GLYPH.other),
        h("span", { class: "card-name" }, label(m)),
        h("span", { class: "card-info" }, `${t("modules.blocks", { count: m.blocks, n: fmtNumber(m.blocks, 0) })} · ${m.size.join("×")} · ${m.gridSize === "Large" ? "L" : "S"}`),
        h("span", { class: "card-info" }, `${fmtUnit(m.massKg / 1000, "t", 1)} · ${fmtNumber(m.pcu, 0)} PCU`));
      card.addEventListener("contextmenu", (e) => {
        e.preventDefault();
        showMenu(document.body, e.clientX, e.clientY, label(m), [
          { label: t("modules.use"), disabled: locked, run: () => this.ctx.pick(m) },
          { label: t("modules.open"), run: () => this.ctx.open(m) },
          "sep",
          { label: t("modules.delete"), run: () => this.ctx.remove(m) },
        ]);
      });
      return card;
    }));
  }
}
