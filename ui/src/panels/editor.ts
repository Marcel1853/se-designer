// Editor im Aufbau anderer 3D-Editoren: oben Werkzeugleiste, links Blöcke, Mitte Ansicht mit Schnellleiste,
// rechts Eigenschaften (Werkzeug, Auswahl, Blaupause, Grids), unten Statusleiste.
import { ask } from "@tauri-apps/plugin-dialog";
import { withLoading } from "../loading";
import { api, type BlueprintEntry, type CatalogView, type OpenedBlueprint, type SaveReport } from "../api";
import { clear, h } from "../dom";
import { Editor, type PaletteBlock } from "../editor/editor";
import { Hotbar } from "../editor/hotbar";
import { clearIconCache, iconImg } from "../editor/icons";
import { keyOf, Palette } from "../editor/palette";
import { AirPanel } from "../editor/air";
import { BlockSettingsView } from "../editor/block-settings";
import { CutPanel } from "../editor/cut-panel";
import { GuidePanel } from "../editor/guide";
import { PaintPanel } from "../editor/paint";
import { PhysicsPanel } from "../editor/physics";
import { testHooks } from "../testing";
import { buildLegend, buildPhysOverlay } from "../viewport/phys-overlay";
import { symmetryBox } from "../editor/symmetry";
import { icon } from "../editor/ui-icons";
import { fmtNumber, fmtUnit, lang, t } from "../i18n";
import { Viewport, type Hit } from "../viewport/scene";

export interface DlcContext {
  /** null = DLCs noch nicht festgelegt */
  owned: string[] | null;
  name: (id: string) => string;
  /** Schnellleiste und zuletzt benutzte Blöcke (aus den Einstellungen) */
  lists: { hotbar: string[]; recent: string[] };
  saveLists: (hotbar: string[], recent: string[]) => void;
  /** Montagepunkte nicht prüfen (Einstellung) */
  freePlacement: boolean;
  setFreePlacement: (v: boolean) => void;
  /** Eigene Ordnung der Blockauswahl (Einstellung, Phase 16) */
  paletteLayout: unknown;
  savePaletteLayout: (l: unknown) => void;
}

type Kind = "ok" | "error" | "hint";

export class EditorPanel {
  readonly el = h("section", { class: "editor-panel" });
  private toolbar = h("div", { class: "ed-toolbar" });
  /** Leiste unten mit der Blockauswahl */
  private dock = h("div", { class: "ed-dock" });
  private right = h("aside", { class: "ed-side ed-right" });
  private statusbar = h("div", { class: "ed-status" });
  private viewport = new Viewport();
  private cutPanel = new CutPanel(this.viewport, () => this.renderToolbar());
  private editor: Editor;
  private palette: Palette;
  private hotbar: Hotbar;
  private status = "";
  private statusKind: Kind = "hint";
  private hover: Hit | null = null;
  private hiddenGrids = new Set<number>();
  private lastBlockCount = -1;
  private mirrorAxis = 0;
  private saveAsOpen = false;
  /** Reiter rechts: Eigenschaften oder Physik */
  private rightTab: "props" | "physics" | "guide" | "air" = "props";
  private air: AirPanel;
  private physics = new PhysicsPanel();
  /** Overlay Schwerpunkt/Schubmittelpunkt an */
  private physOverlay = false;
  private guide: GuidePanel;
  private settings: BlockSettingsView;
  private paintPanel!: PaintPanel;
  catalog: CatalogView | null = null;

  /** Wird nach dem Speichern aufgerufen (Blaupausenliste auffrischen). */
  onSaved: (path: string) => void = () => {};
  /** Zur Blaupausen-Übersicht wechseln („Öffnen“). */
  onOpenList: () => void = () => {};

  constructor(private dlc: () => DlcContext) {
    try { if (localStorage.getItem("se-models") === "0") this.viewport.setModels(false); } catch { /* ohne Speicher */ }
    const pick = (b: PaletteBlock) => this.pick(b);
    const active = () => (this.editor.mode === "place" && this.editor.placeBlock ? keyOf(this.editor.placeBlock) : null);
    this.palette = new Palette({
      catalog: () => this.catalog,
      owned: () => this.dlc().owned,
      dlcName: (id) => this.dlc().name(id),
      gridSize: () => this.editor.bp?.grids[0]?.gridSize ?? null,
      active,
      pick,
      pin: (b) => this.hotbar.pin(b),
      recent: () => this.dlc().lists.recent,
      pinned: () => this.hotbar.pinned(),
      unpin: (k) => this.hotbar.unpin(k),
      layout: () => this.dlc().paletteLayout,
      saveLayout: (l) => this.dlc().savePaletteLayout(l),
    });
    this.hotbar = new Hotbar({
      block: (k) => this.palette.block(k),
      active,
      pick,
      lists: () => this.dlc().lists,
      save: (hb, recent) => this.dlc().saveLists(hb, recent),
    });
    this.editor = new Editor(this.viewport, {
      onBlueprint: (bp, keep) => {
        this.hiddenGrids.clear();
        // Nach dem ersten Block in einer leeren Blaupause die Kamera einpassen
        const wasEmpty = this.lastBlockCount === 0;
        this.lastBlockCount = bp.blockCount;
        this.viewport.show(bp, keep && !wasEmpty);
        if (!keep) this.physics.useBlueprint(bp.path);
        this.cutPanel.refresh(bp, keep);
        if (this.rightTab === "physics" || this.physOverlay) void this.physics.refresh();
        if (this.rightTab === "guide") void this.guide.reload();
        if (this.rightTab === "air") void this.air.refresh();
        this.settings.invalidate();
      },
      onStatus: (m, kind) => this.setStatus(m, kind),
      onChange: () => { if (this.editor.selectedCount() !== 1) this.viewport.setArea(null); this.renderChrome(); },
      describeError: (raw) => this.describeError(raw),
      onPlaced: (b) => this.hotbar.used(b),
      onSymmetryChanged: () => this.renderChrome(),
      onAddRequest: () => { if (!this.sides.left) this.toggleSide("left"); this.palette.focusSearch(); },
      onHover: (hit) => { this.hover = hit; this.renderStatus(); },
      onPick: (color, skin) => this.paintPanel.pick(color, skin),
      ownedDlcs: () => this.dlc().owned,
    });
    this.paintPanel = new PaintPanel({
      editor: this.editor,
      bp: () => this.editor.bp,
      owned: () => this.dlc().owned,
      dlcName: (id) => this.dlc().name(id),
      status: (m, kind) => this.setStatus(m, kind),
    });
    void this.paintPanel.loadSkins();
    this.guide = new GuidePanel({
      viewport: this.viewport,
      bp: () => this.editor.bp,
      restoreGrids: () => this.hiddenGrids.forEach((g) => this.viewport.setGridVisible(g, false)),
      status: (m, kind) => this.setStatus(m, kind),
      dlcName: (id) => this.dlc().name(id),
    });
    this.air = new AirPanel({ viewport: this.viewport, bp: () => this.editor.bp });
    this.physics.blockName = (g, b) => {
      const bp = this.editor.bp;
      const gv = bp?.grids[g];
      return gv ? gv.customNames[b] || bp!.defs[gv.defIndex[b]]?.name[lang()] || "?" : "?";
    };
    this.physics.selectBlocks = (list) => { this.editor.select(list); this.viewport.focus(list); };
    this.physics.owned = () => this.dlc().owned;
    this.physics.onReport = (r) => {
      this.viewport.setPhysOverlay(this.physOverlay && r ? buildPhysOverlay(r, this.viewport.cellSize) : null);
      this.viewport.el.querySelector(".phys-legend")?.remove();
      if (this.physOverlay && r) this.viewport.el.append(buildLegend(r));
    };
    this.settings = new BlockSettingsView({
      bp: () => this.editor.bp,
      selected: () => this.editor.selectedList(),
      apply: (r, sel) => this.editor.setBlueprint(r.blueprint, true, sel),
      select: (list) => this.editor.select(list),
      focus: (list) => this.viewport.focus(list),
      status: (m, kind) => this.setStatus(m, kind),
      showArea: (grid, block, area) => this.viewport.setArea(area ? { grid, block, area } : null),
    });
    const center = h("div", { class: "ed-center" }, this.viewport.el, ...this.sideControls());
    // Blockauswahl als Leiste unten (Phase 22); die frühere Schnellleiste ist dort ein Reiter
    this.viewport.el.append(this.cutPanel.el);
    this.dock.append(this.palette.el);
    this.el.append(this.toolbar, center, this.dock, this.right, this.statusbar);
    window.addEventListener("keydown", (e) => {
      if (!this.el.isConnected) return;
      const target = e.target as HTMLElement;
      if (["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) return;
      // Ziffern 1–9: Platz der Schnellleiste wählen (wie im Spiel)
      if (/^[1-9]$/.test(e.key) && !e.ctrlKey && !e.altKey && !e.code.startsWith("Numpad")) {
        if (this.palette.pickCard(Number(e.key) - 1)) e.preventDefault();
        return;
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "b") {
        e.preventDefault();
        this.toggleSide(e.shiftKey ? "right" : "left");
        return;
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        void this.save();
        return;
      }
      // Ins Innere schauen: H an/aus, Bild↑/↓ verschiebt die Ebene (mit Umschalt auch bei Auswahl)
      if (e.key.toLowerCase() === "h" && !e.ctrlKey && !e.altKey && !e.metaKey && this.editor.bp) {
        this.cutPanel.toggle(this.editor.singleGrid() ?? 0);
        e.preventDefault();
        return;
      }
      if ((e.key === "PageUp" || e.key === "PageDown") && this.cutPanel.active && (e.shiftKey || this.editor.selectedCount() === 0)) {
        this.cutPanel.step(e.key === "PageUp" ? 1 : -1);
        e.preventDefault();
        return;
      }
      if ((e.key === "p" || e.key === "P") && !e.ctrlKey && this.editor.bp) { this.editor.startPaint(); e.preventDefault(); return; }
      if (this.editor.handleKey(e)) e.preventDefault();
    });
  }

  render(): void {
    this.palette.render();
    this.hotbar.render();
    if (this.rightTab === "physics") this.physics.render();
    if (this.rightTab === "guide") this.guide.render();
    if (this.rightTab === "air") this.air.render();
    this.renderChrome();
  }

  /** Werkzeugleiste, rechte Seite und Statusleiste neu zeichnen. */
  private renderChrome(): void {
    this.renderToolbar();
    this.renderRight();
    this.renderStatus();
  }

  private setStatus(message: string, kind: Kind): void {
    // Fehler aus dem Kern kommen als JSON ({"code": …}) – lesbar machen
    if (kind === "error" && message.trim().startsWith("{")) message = this.describeError(message);
    this.status = message;
    this.statusKind = kind;
    this.renderStatus();
  }

  /** Nach dem Neuladen des Katalogs (andere Mods) die Ansicht neu berechnen. */
  async refreshOpened(): Promise<void> {
    this.render();
    if (!this.editor.bp) return;
    const bp = await api.currentBlueprint();
    if (bp) this.editor.setBlueprint(bp, true);
  }

  /** Katalog oder DLC-Auswahl hat sich geändert. */
  catalogChanged(): void {
    this.palette.invalidate();
    void this.paintPanel.loadSkins();
    void this.physics.loadOptions();
    clearIconCache();
    this.render();
  }

  // ---------- Fehlertexte ----------

  private describeError(raw: string): string {
    let code = raw;
    let detail: unknown = null;
    try {
      const j = JSON.parse(raw);
      code = j.code ?? raw;
      detail = j.detail ?? null;
    } catch { /* einfacher Fehlertext */ }
    const list = (v: unknown, f: (x: string) => string = (x) => x) => Array.isArray(v) ? v.map((x) => f(String(x))).join(", ") : "";
    const known: Record<string, string> = {
      overlap: t("editor.err.overlap"),
      "grid-size": t("editor.err.gridSize"),
      "dlc-missing": t("editor.err.dlc", { dlcs: list(detail, (d) => this.dlc().name(d)) }),
      locked: t("editor.err.locked"),
      "unknown-block": t("editor.err.unknown", { id: String(detail ?? "") }),
      "invalid-orientation": t("editor.err.orientation"),
      "single-grid": t("editor.err.singleGrid"),
      "empty-grid": t("editor.err.emptyGrid"),
      "clipboard-empty": t("editor.err.clipboard"),
      "not-attached": t("editor.err.notAttached"),
      approximated: t("editor.approximated", { blocks: list(detail) }),
      copied: t("editor.copied", { count: Number(detail ?? 0) }),
      "workshop-read-only": t("blueprints.workshopReadOnly"),
      "inventory-full": t("editor.err.inventoryFull", { detail: String(detail ?? "") }),
      "item-not-allowed": t("editor.err.itemNotAllowed", { item: String(detail ?? "") }),
      "field-not-editable": t("editor.err.fieldNotEditable", { field: String(detail ?? "") }),
      "no-such-block": t("editor.err.noSuchBlock"),
    };
    return known[code] ?? t("editor.err.other", { error: raw });
  }

  // ---------- Öffnen, Neu, Speichern ----------

  /** Block zum Platzieren wählen (Palette, Schnellleiste, Tasten 1–9). */
  private pick(b: PaletteBlock): void {
    if (!this.editor.bp) {
      this.setStatus(t("editor.needBlueprint"), "hint");
      return;
    }
    this.editor.startPlace(b);
    this.palette.render();
    this.hotbar.render();
  }

  /** Block über seinen Schlüssel zum Platzieren wählen (Testmodus). */
  pickKey(key: string): boolean {
    const b = this.palette.block(key);
    if (!b || !this.editor.bp) return false;
    this.pick(b);
    return true;
  }

  /** Eigene Kategorie anlegen und Block hineinlegen (Testmodus, ersetzt das Ziehen). */
  testCategory(name: string, key: string): boolean {
    return this.palette.testAddToCategory(name, key);
  }

  /** Genau einen Block auswählen (Testmodus). */
  selectBlock(grid: number, block: number): void {
    this.editor.select([[grid, block]]);
  }

  /** Seitenleisten ein-/ausklappen (Strg+B links, Strg+Umschalt+B rechts) und Breite ziehen; gemerkt pro Rechner. */
  private sides = (() => {
    try { return { left: true, right: true, lw: 296, rw: 312, ...JSON.parse(localStorage.getItem("se-sides") ?? "{}") }; } catch { return { left: true, right: true, lw: 296, rw: 312 }; }
  })();

  private applySides(): void {
    const s = this.sides;
    this.el.style.setProperty("--left-w", s.left ? `${s.lw}px` : "0px");
    // Reiter Physik/Bauanleitung/Luft brauchen mehr Platz (mindestens 400 px)
    const rw = this.el.classList.contains("wide-right") ? Math.max(s.rw, 400) : s.rw;
    this.el.style.setProperty("--right-w", s.right ? `${rw}px` : "0px");
    this.el.classList.toggle("left-closed", !s.left);
    this.el.classList.toggle("right-closed", !s.right);
    if (!testHooks.active) {
      try { localStorage.setItem("se-sides", JSON.stringify(s)); } catch { /* ohne Speicher */ }
    }
    for (const b of this.el.querySelectorAll<HTMLElement>(".side-toggle")) {
      const left = b.classList.contains("left");
      // links = Leiste unten (Phase 22): Pfeil nach unten zum Einklappen
      b.textContent = left ? (s.left ? "▾" : "▴") : (s.right ? "›" : "‹");
      b.title = t(left ? (s.left ? "editor.hideLeft" : "editor.showLeft") : (s.right ? "editor.hideRight" : "editor.showRight"));
    }
  }

  /** Abschnitte auf Standard auf-/zugeklappt (Testmodus, ohne den gespeicherten Stand zu ändern) */
  resetSections(): void {
    this.openState.clear();
    this.renderRight();
  }

  /** Beide Seiten offen, Standardbreiten (Testmodus) */
  resetSides(): void {
    this.sides = { left: true, right: true, lw: 296, rw: 312 };
    this.applySides();
  }

  toggleSide(side: "left" | "right"): void {
    this.sides[side] = !this.sides[side];
    this.applySides();
  }

  private sideControls(): HTMLElement[] {
    const toggle = (side: "left" | "right") => {
      const b = h("button", { class: `side-toggle ${side}`, title: t(side === "left" ? "editor.hideLeft" : "editor.hideRight") }, side === "left" ? "‹" : "›");
      b.addEventListener("click", () => this.toggleSide(side));
      return b;
    };
    // Griff zum Ziehen der Breite am Rand der Ansicht
    const grip = (side: "left" | "right") => {
      const g = h("div", { class: `side-grip ${side}`, title: t("editor.resizeSide") });
      g.addEventListener("pointerdown", (e) => {
        if (!this.sides[side]) return;
        g.setPointerCapture(e.pointerId);
        const start = e.clientX;
        const w0 = side === "left" ? this.sides.lw : this.sides.rw;
        const move = (ev: PointerEvent) => {
          const d = ev.clientX - start;
          const w = Math.min(640, Math.max(200, side === "left" ? w0 + d : w0 - d));
          if (side === "left") this.sides.lw = w; else this.sides.rw = w;
          this.applySides();
        };
        const up = () => { g.removeEventListener("pointermove", move); g.removeEventListener("pointerup", up); };
        g.addEventListener("pointermove", move);
        g.addEventListener("pointerup", up);
      });
      return g;
    };
    queueMicrotask(() => this.applySides());
    return [toggle("left"), toggle("right"), grip("left"), grip("right")];
  }

  /** Ungespeicherte Änderungen verwerfen? */
  private async confirmDiscard(): Promise<boolean> {
    if (!this.editor.bp?.dirty) return true;
    return ask(t("editor.discard"), { title: t("app.title"), kind: "warning" });
  }

  /** Neue, leere Blaupause anlegen und anzeigen. */
  async createNew(name: string, size: "Large" | "Small"): Promise<boolean> {
    if (!(await this.confirmDiscard())) return false;
    try {
      const bp = await api.newBlueprint(name, size);
      this.editor.cancel();
      this.editor.setBlueprint(bp, false);
      this.palette.resetSize();
      this.render();
      this.setStatus(t("editor.newCreated"), "ok");
      return true;
    } catch (e) {
      this.setStatus(this.describeError(String(e)), "error");
      return false;
    }
  }

  /** Blaupause öffnen. Gibt false zurück, wenn der Nutzer ungespeicherte Änderungen behalten will. */
  /** `force`: ohne Rückfrage „Änderungen verwerfen?“ (nur der Testmodus, dort antwortet niemand) */
  async open(e: BlueprintEntry, force = false): Promise<boolean> {
    if (!force && !(await this.confirmDiscard())) return false;
    this.setStatus(t("blueprints.opening", { name: e.name }), "hint");
    try {
      const bp = await withLoading(t("loading.blueprint", { name: e.name }), api.openBlueprint(e.path));
      this.palette.resetSize(); // Palette richtet sich wieder nach der Grid-Größe der Blaupause
      this.editor.cancel();
      this.editor.setBlueprint(bp, false);
      this.setStatus(t("editor.opened", { name: bp.name }) + (bp.wheelsAdded ? " " + t("editor.wheelsAdded", { count: bp.wheelsAdded }) : ""), "ok");
    } catch (err) {
      this.setStatus(t("blueprints.openFailed", { error: String(err) }), "error");
    }
    this.render();
    return true;
  }

  private async runSave(f: () => Promise<SaveReport>): Promise<void> {
    try {
      const r = await f();
      const parts = [t("blueprints.saved", { path: r.path })];
      if (r.backup) parts.push(t("blueprints.backup", { path: r.backup }));
      if (r.deletedCaches.length) parts.push(t("blueprints.cacheDeleted", { files: r.deletedCaches.map((p) => p.split(/[\\/]/).pop()).join(", ") }));
      this.onSaved(r.path);
      const fresh = await api.currentBlueprint();
      if (fresh) this.editor.setBlueprint(fresh, true);
      this.setStatus(parts.join(" "), "ok");
    } catch (e) {
      this.setStatus(this.describeError(String(e)), "error");
    }
  }

  /** Strg+S: überschreiben, wenn möglich, sonst „Speichern unter“ öffnen. */
  private async save(): Promise<void> {
    const bp = this.editor.bp;
    if (!bp) return;
    if (bp.writable) await this.runSave(() => api.saveBlueprint());
    else { this.saveAsOpen = true; this.renderToolbar(); }
  }

  // ---------- Werkzeugleiste ----------

  private renderToolbar(): void {
    clear(this.toolbar);
    const bp = this.editor.bp;
    const ed = this.editor;
    const btn = (name: string, title: string, onclick: () => void, opts: { disabled?: boolean; active?: boolean; label?: string } = {}) =>
      h("button", { class: `tb-btn${opts.active ? " active" : ""}`, title, disabled: !!opts.disabled, onclick },
        icon(name), opts.label ? h("span", { class: "tb-label" }, opts.label) : "");
    const sep = () => h("span", { class: "tb-sep" });
    const none = !bp;
    const single = ed.singleGrid() !== null;
    const hasSel = ed.selectedCount() > 0;

    const saveAs = h("div", { class: "tb-pop-wrap" },
      btn("saveAs", t("blueprints.saveAs"), () => { this.saveAsOpen = !this.saveAsOpen; this.renderToolbar(); }, { disabled: none }));
    if (this.saveAsOpen && bp) {
      const name = h("input", { type: "text", value: bp.path ? `${bp.name} (SE Designer)` : bp.name });
      const ok = () => { this.saveAsOpen = false; void this.runSave(() => api.saveBlueprintAs(name.value)); };
      name.addEventListener("keydown", (e) => { if (e.key === "Enter") ok(); if (e.key === "Escape") { this.saveAsOpen = false; this.renderToolbar(); } });
      saveAs.append(h("div", { class: "tb-pop" },
        h("label", { class: "hint small" }, t("editor.saveAsName")), name,
        h("div", { class: "row" }, h("button", { class: "primary", onclick: ok }, t("blueprints.saveAs")),
          h("button", { onclick: () => { this.saveAsOpen = false; this.renderToolbar(); } }, t("editor.cancel"))),
        h("p", { class: "hint small" }, t("editor.saveAsHint"))));
      setTimeout(() => name.select(), 0);
    }

    const axisSel = h("select", { class: "tb-select", title: t("editor.mirrorAxis") }, ...["X", "Y", "Z"].map((a, k) => h("option", { value: String(k), selected: k === this.mirrorAxis }, a)));
    axisSel.addEventListener("change", () => { this.mirrorAxis = Number(axisSel.value); });

    this.toolbar.append(
      h("div", { class: "tb-group" },
        btn("open", t("editor.openList"), () => this.onOpenList()),
        btn("save", `${t("blueprints.saveOverwrite")} (Strg+S)`, () => void this.save(), { disabled: none || !bp!.writable }),
        saveAs),
      sep(),
      h("div", { class: "tb-group" },
        btn("undo", t("editor.undo"), () => void ed.undo(), { disabled: !bp?.canUndo }),
        btn("redo", t("editor.redo"), () => void ed.redo(), { disabled: !bp?.canRedo })),
      sep(),
      h("div", { class: "tb-group" },
        btn("select", `${t("editor.toolSelect")} (Esc)`, () => ed.cancel(), { active: ed.mode === "select", disabled: none }),
        btn("place", t("editor.toolPlace"), () => ed.placeBlock ? ed.startPlace(ed.placeBlock) : this.setStatus(t("editor.pickBlockFirst"), "hint"), { active: ed.mode === "place", disabled: none }),
        btn("paste", `${t("editor.toolPaste")} (Strg+V)`, () => void ed.startPaste(), { active: ed.mode === "paste", disabled: none || !ed.clip }),
        btn("paint", `${t("paint.tool")} (P)`, () => ed.startPaint(), { active: ed.mode === "paint", disabled: none }),
        btn("mirror", `${t("symmetry.toolHint")} (M)`, () => ed.toggleSymmetry(), { active: ed.symmetric, disabled: none, label: t("symmetry.tool") })),
      sep(),
      h("div", { class: "tb-group" },
        btn("copy", `${t("editor.copy")} (Strg+C)`, () => void ed.copy(), { disabled: !single }),
        btn("trash", `${t("editor.delete")} (Entf)`, () => void ed.deleteSelection(), { disabled: !hasSel }),
        btn("rotate", `${t("editor.rotate")} Y (R)`, () => void ed.rotate(1, 1), { disabled: !single && ed.mode === "select", label: "Y" }),
        btn("rotate", `${t("editor.rotate")} X (F)`, () => void ed.rotate(0, 1), { disabled: !single && ed.mode === "select", label: "X" }),
        btn("rotate", `${t("editor.rotate")} Z (V)`, () => void ed.rotate(2, 1), { disabled: !single && ed.mode === "select", label: "Z" })),
      sep(),
      h("div", { class: "tb-group" },
        h("span", { class: "tb-text", title: t("editor.mirror") }, icon("mirror")), axisSel,
        btn("mirror", t("editor.mirrorInPlaceHint"), () => void ed.mirror(this.mirrorAxis, "inPlace"), { disabled: !single, label: t("editor.mirrorInPlace") }),
        btn("mirror", t("editor.mirrorCopyMinus"), () => void ed.mirror(this.mirrorAxis, "copyMinus"), { disabled: !single, label: "−" }),
        btn("mirror", t("editor.mirrorCopyPlus"), () => void ed.mirror(this.mirrorAxis, "copyPlus"), { disabled: !single, label: "+" })),
      sep(),
      h("div", { class: "tb-group" },
        h("button", { class: "tb-btn text", title: `${t("editor.viewFront")} (Ziffernblock 1)`, disabled: none, onclick: () => this.viewport.view([0, 0, -1]) }, t("editor.viewFrontShort")),
        h("button", { class: "tb-btn text", title: `${t("editor.viewRight")} (Ziffernblock 3)`, disabled: none, onclick: () => this.viewport.view([1, 0, 0]) }, t("editor.viewRightShort")),
        h("button", { class: "tb-btn text", title: `${t("editor.viewTop")} (Ziffernblock 7)`, disabled: none, onclick: () => this.viewport.view([0, 1, 0]) }, t("editor.viewTopShort")),
        h("button", { class: `tb-btn text${this.viewport.orthoEnabled ? " active" : ""}`, title: `${t("editor.orthoHint")} (Ziffernblock 5)`, disabled: none,
          onclick: () => { this.viewport.toggleOrtho(); this.renderToolbar(); } }, t("editor.orthoShort")),
        h("button", { class: `tb-btn text${this.viewport.frameEnabled ? " active" : ""}`, title: t("editor.frameHint"), disabled: none,
          onclick: () => { this.viewport.setFrame(!this.viewport.frameEnabled); this.renderToolbar(); } }, t("editor.frame")),
        btn("fit", `${t("blueprints.fit")} (Pos1)`, () => this.viewport.fitAll(), { disabled: none }),
        btn("place", t("editor.modelsHint"), () => {
          const on = !this.viewport.modelsEnabled;
          this.viewport.setModels(on);
          try { localStorage.setItem("se-models", on ? "1" : "0"); } catch { /* ohne Speicher */ }
          this.renderToolbar();
        }, { active: this.viewport.modelsEnabled, label: t("editor.models") }),
        btn("rotate", t("editor.flamesHint"), () => { this.viewport.setFlames(!this.viewport.flamesEnabled); this.renderToolbar(); },
          { active: this.viewport.flamesEnabled, disabled: !this.viewport.modelsEnabled, label: t("editor.flames") }),
        btn("cut", `${t("cut.toolHint")} (H)`, () => this.cutPanel.toggle(ed.singleGrid() ?? 0), { active: this.cutPanel.active, disabled: none, label: t("cut.tool") }),
        btn("com", t("editor.comHint"), () => {
          this.physOverlay = !this.physOverlay;
          if (this.physOverlay) void this.physics.refresh();
          else { this.viewport.setPhysOverlay(null); this.viewport.el.querySelector(".phys-legend")?.remove(); }
          this.renderToolbar();
        }, { active: this.physOverlay, disabled: none, label: t("editor.com") })),
      h("div", { class: "tb-title" },
        bp ? h("span", { class: "tb-name", title: bp.path ?? t("editor.unsavedNew") }, bp.name) : h("span", { class: "hint" }, t("editor.noBlueprint")),
        bp?.dirty ? h("span", { class: "dirty", title: t("editor.unsaved") }, "●") : ""),
    );
  }

  // ---------- rechte Seite ----------

  /** auf-/zugeklappte Bereiche rechts (Schlüssel = id) */
  /** Auf-/Zugeklappt je Abschnitt (gemerkt im Browser-Speicher, nicht im Testmodus) */
  private openState = new Map<string, boolean>((() => {
    try { return Object.entries(JSON.parse(localStorage.getItem("se-sections") ?? "{}")) as Array<[string, boolean]>; } catch { return []; }
  })());

  private section(title: string, body: Array<Node | string>, open = true, id = title): HTMLElement {
    const d = h("details", { class: "side-section", open: this.openState.get(id) ?? open },
      h("summary", { class: "side-head" }, title), h("div", { class: "side-body" }, ...body));
    d.addEventListener("toggle", () => {
      this.openState.set(id, d.open);
      if (!testHooks.active) {
        try { localStorage.setItem("se-sections", JSON.stringify(Object.fromEntries(this.openState))); } catch { /* ohne Speicher */ }
      }
    });
    return d;
  }

  /** Rechts neu zeichnen, ohne nach oben zu springen (auch wenn Teile wie das Inventar später nachladen) */
  private renderRight(): void {
    const top = this.right.scrollTop;
    this.renderRightInner();
    this.right.scrollTop = top;
    if (top > 0) setTimeout(() => { if (this.right.scrollTop < top) this.right.scrollTop = top; }, 250);
  }

  private renderRightInner(): void {
    clear(this.right);
    const bp = this.editor.bp;
    if (!bp) {
      this.right.append(h("div", { class: "side-empty" },
        h("p", { class: "hint" }, t("blueprints.selectHint")),
        h("button", { class: "primary", onclick: () => this.onOpenList() }, t("editor.openList"))));
      return;
    }
    const tab = (id: "props" | "physics" | "guide" | "air", label: string) => h("button", {
      class: this.rightTab === id ? "rtab active" : "rtab",
      onclick: () => {
        if (this.rightTab === id) return;
        if (this.rightTab === "guide") void this.guide.setActive(false);
        if (this.rightTab === "air") void this.air.setActive(false);
        this.rightTab = id;
        this.el.classList.toggle("wide-right", id !== "props");
        this.applySides();
        if (id === "physics") { this.physics.render(); void this.physics.refresh(); }
        if (id === "guide") void this.guide.setActive(true);
        if (id === "air") void this.air.setActive(true);
        this.renderRight();
      },
    }, label);
    this.right.append(h("div", { class: "rtabs" }, tab("props", t("editor.tabProps")), tab("physics", t("physics.title")), tab("guide", t("guide.title")), tab("air", t("air.title"))));
    if (this.rightTab === "physics") {
      this.right.append(this.physics.el);
      return;
    }
    if (this.rightTab === "guide") {
      this.right.append(this.guide.el);
      return;
    }
    if (this.rightTab === "air") {
      this.right.append(this.air.el);
      return;
    }
    const tool = this.renderTool();
    if (tool) this.right.append(this.section(t("editor.secTool"), [tool], true, "tool"));
    const sel = this.editor.selectedList();
    const groupGrid = this.editor.singleGrid() ?? 0;
    const ed = this.editor;
    const symBox = symmetryBox({
      on: ed.symmetric, planes: bp.grids[groupGrid]?.symmetry ?? [null, null, null], picking: ed.planePick,
      toggle: () => ed.toggleSymmetry(),
      set: (axis, plane) => void ed.setPlane(groupGrid, axis, plane),
      pick: (axis) => { ed.planePick = axis; this.renderRight(); },
    });
    // Reihenfolge: was man gerade bearbeitet oben (Auswahl, Block), Seltenes darunter und zugeklappt.
    // Auf-/Zuklappen merkt sich das Fenster (auch über Neustarts).
    this.right.append(
      this.section(t("editor.secSelection"), [this.renderSelection(bp)], true, "selection"),
      sel.length === 1 ? this.section(t("blockset.title"), [this.settings.renderBlock(sel[0][0], sel[0][1])], true, "block") : "",
      sel.length > 1 ? this.section(t("blockset.title"), [this.settings.renderMulti(sel)], true, "multi") : "",
      this.section(t("symmetry.title", { grid: groupGrid + 1 }), [symBox], ed.symmetric || ed.planePick !== null, "symmetry"),
      this.section(t("editor.secBlueprint"), this.renderBlueprintInfo(bp), false, "blueprint"),
      this.section(t("blueprints.gridList", { count: bp.grids.length }), [this.renderGrids(bp)], false, "grids"),
      this.section(t("blockset.groups", { grid: groupGrid + 1 }), [this.settings.renderGroups(groupGrid)], false, "groups"),
      this.section(t("blockset.pbs"), [this.settings.renderScripts()], false, "pbs"),
      this.section(t("editor.keysTitle"), [h("pre", { class: "keys-list" }, t("editor.keys"))], false, "keys"),
    );
  }

  private renderTool(): HTMLElement | null {
    const ed = this.editor;
    if (ed.mode === "paint") {
      this.paintPanel.render();
      return this.paintPanel.el;
    }
    if (ed.mode === "place" && ed.placeBlock) {
      const b = ed.placeBlock;
      return h("div", { class: "tool-card" },
        h("div", { class: "tool-icon" }, iconImg(keyOf(b))),
        h("div", { class: "tool-text" },
          h("strong", {}, b.name),
          h("div", { class: "hint small" }, `${b.size.join(" × ")} · ${b.gridSize}`),
          h("div", { class: "hint small" }, t("editor.orientation", { forward: ed.orientation.forward, up: ed.orientation.up })),
          h("div", { class: "hint small" }, t("editor.placeHintShort")),
          (() => {
            const cb = h("input", { type: "checkbox", checked: !this.dlc().freePlacement });
            cb.addEventListener("change", () => { this.dlc().setFreePlacement(!cb.checked); ed.mountsChanged(); this.renderRight(); });
            return h("label", { class: "check small", title: t("mounts.checkHint") }, cb, t("mounts.check"));
          })()));
    }
    if (ed.mode === "paste" && ed.clip) {
      return h("div", { class: "tool-card" },
        h("div", { class: "tool-icon big" }, icon("paste", 30)),
        h("div", { class: "tool-text" },
          h("strong", {}, t("editor.pasting", { count: ed.clip.count })),
          h("div", { class: "hint small" }, t("editor.pasteHint"))));
    }
    return null;
  }

  private renderSelection(bp: OpenedBlueprint): HTMLElement {
    const ed = this.editor;
    const sel = ed.selectedList();
    if (!sel.length) return h("p", { class: "hint small" }, t("editor.selectHint"));
    if (sel.length > 1) {
      const grids = new Set(sel.map(([g]) => g)).size;
      return h("div", {}, h("strong", {}, t("editor.selected", { count: fmtNumber(sel.length, 0) })),
        grids > 1 ? h("p", { class: "hint small" }, t("editor.selectedGrids", { count: grids })) : "");
    }
    const [gi, i] = sel[0];
    const g = bp.grids[gi];
    const def = bp.defs[g.defIndex[i]];
    const c = g.cells.slice(i * 6, i * 6 + 6);
    const row = (k: string, v: Node | string) => h("tr", {}, h("th", {}, k), h("td", {}, v));
    return h("div", { class: "sel-detail" },
      h("div", { class: "tool-card" },
        h("div", { class: "tool-icon" }, iconImg(`${def.typeId}/${def.subtypeId}`)),
        h("div", { class: "tool-text" }, h("strong", {}, def.name[lang()]), h("div", { class: "hint small mono" }, `${def.typeId}/${def.subtypeId || "–"}`))),
      h("table", { class: "kv compact" },
        g.customNames[i] ? row(t("blueprints.customName"), g.customNames[i]) : "",
        row(t("blueprints.grid"), `${gi + 1} · ${g.gridSize}`),
        row(t("editor.position"), `${c[0]}, ${c[1]}, ${c[2]}`),
        row(t("catalog.colSize"), `${c[3]} × ${c[4]} × ${c[5]}`),
        row(t("catalog.colMass"), def.massKg === null ? "?" : fmtUnit(def.massKg, "kg")),
        def.dlcs.length ? row("DLC", def.dlcs.map((d) => this.dlc().name(d)).join(", ")) : "",
        !def.known ? row("", t("blueprints.unknownBlock")) : ""));
  }

  private renderBlueprintInfo(bp: OpenedBlueprint): Array<Node | string> {
    const ctx = this.dlc();
    const row = (k: string, v: Node | string) => h("tr", {}, h("th", {}, k), h("td", {}, v));
    const missing = ctx.owned ? bp.dlcs.filter((d) => !ctx.owned!.includes(d)) : [];
    return [
      h("table", { class: "kv compact" },
        row(t("blueprints.author"), bp.author?.replace(/[-]/g, "").trim() || "–"),
        row(t("blueprints.blocks"), fmtNumber(bp.blockCount, 0)),
        row(t("blueprints.grids"), fmtNumber(bp.grids.length, 0)),
        row(t("blueprints.mass"), fmtUnit(bp.massKg / 1000, "t", 1))),
      bp.dlcs.length
        ? h("div", { class: "dlc-box" }, ...bp.dlcs.map((d) => h("span", {
          class: ctx.owned === null ? "badge" : missing.includes(d) ? "badge missing" : "badge owned",
        }, ctx.name(d))))
        : h("p", { class: "hint small" }, t("blueprints.noDlc")),
      ctx.owned !== null && missing.length ? h("p", { class: "warn small" }, t("blueprints.dlcMissing", { count: missing.length })) : "",
      bp.unknown.length ? h("details", { class: "warn-box" },
        h("summary", {}, t("blueprints.unknown", { count: bp.unknown.length })),
        h("p", { class: "hint small" }, t("blueprints.unknownHint")),
        ...bp.unknown.map((u) => h("div", { class: "mono small" }, u))) : "",
      bp.emptyGrids.length ? h("p", { class: "warn small" }, t("editor.err.emptyGrid")) : "",
      bp.overlappingCells ? h("p", { class: "warn small" }, t("blueprints.overlap", { count: bp.overlappingCells })) : "",
      !bp.writable ? h("p", { class: "hint small" }, bp.path ? t("blueprints.workshopReadOnly") : t("editor.unsavedNew")) : "",
    ];
  }

  private renderGrids(bp: OpenedBlueprint): HTMLElement {
    const list = h("div", { class: "outliner" });
    bp.grids.forEach((g, i) => {
      const hidden = this.hiddenGrids.has(i);
      const eye = h("button", { class: "eye", title: hidden ? t("editor.show") : t("editor.hide") }, icon(hidden ? "eyeOff" : "eye", 15));
      eye.addEventListener("click", () => {
        if (hidden) this.hiddenGrids.delete(i); else this.hiddenGrids.add(i);
        this.viewport.setGridVisible(i, hidden);
        this.renderRight();
      });
      list.append(h("div", { class: `outliner-row${hidden ? " hidden" : ""}` }, eye,
        h("span", { class: "outliner-name" }, `${i + 1}. ${g.displayName ?? t("blueprints.grid")}`),
        h("span", { class: "hint small" }, `${g.gridSize}${g.isStatic ? ` · ${t("blueprints.static")}` : ""} · ${fmtNumber(g.blockCount, 0)}`)));
    });
    return list;
  }

  // ---------- Statusleiste ----------

  private renderStatus(): void {
    clear(this.statusbar);
    const ed = this.editor;
    const bp = ed.bp;
    const mode = ed.mode === "place" ? t("editor.toolPlace") : ed.mode === "paste" ? t("editor.toolPaste") : ed.mode === "paint" ? t("paint.tool") : t("editor.toolSelect");
    const hover = this.hover && bp ? `${t("blueprints.grid")} ${this.hover.grid + 1} · ${this.hover.cell.join(", ")}` : "–";
    this.statusbar.append(
      h("span", { class: `st-msg ${this.statusKind}`, title: this.status }, this.status || (bp ? t("editor.ready") : "")),
      h("span", { class: "st-item" }, h("span", { class: "hint" }, `${t("editor.mode")}: `), mode),
      h("span", { class: "st-item" }, h("span", { class: "hint" }, `${t("editor.selection")}: `), fmtNumber(ed.selectedCount(), 0)),
      h("span", { class: "st-item mono" }, h("span", { class: "hint" }, `${t("editor.cell")}: `), hover),
      bp ? h("span", { class: "st-item" }, `${fmtNumber(bp.blockCount, 0)} ${t("blueprints.blocks")} · ${fmtUnit(bp.massKg / 1000, "t", 1)}`) : "",
    );
  }
}
