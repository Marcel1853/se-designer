// Editor-Panel, Basis: Felder und Aufbau (Werkzeugleiste, Ansicht, Leiste unten, rechte Seite, Statusleiste),
// Statusmeldungen, Fehlertexte, Blockwahl. Seitenleisten, Öffnen/Neu/Speichern und die rechte Seite in editor.ts.
import { openEditorMenu } from "../editor/editor-menu";
import { ConveyorView } from "../editor/conveyor-view";
import { FunctionView } from "../editor/function-view";
import { api, type BlueprintEntry, type BlueprintKind, type CatalogView, type OpenedBlueprint, type SaveReport } from "../api";
import { h } from "../dom";
import { Editor, type PaletteBlock } from "../editor/editor";
import { Hotbar } from "../editor/hotbar";
import { clearIconCache } from "../editor/icons";
import { keyOf, Palette } from "../editor/palette";
import { AirPanel } from "../editor/air";
import { BlockSettingsView } from "../editor/block-settings";
import { CutPanel } from "../editor/cut-panel";
import { CockpitHint } from "../editor/cockpit-hint";
import { ModulesController } from "../editor/modules-ctl";
import { BpMeta } from "../editor/bp-meta";
import { describeEditError } from "./editor-errors";
import { EditorToolbar } from "./editor-toolbar";
import { GuidePanel } from "../editor/guide";
import { PaintPanel } from "../editor/paint";
import { PhysicsPanel } from "../editor/physics";
import { buildLegend, buildPhysOverlay } from "../viewport/phys-overlay";
import { lang, t } from "../i18n";
import { Viewport, type Hit } from "../viewport/scene";
import { actionFor } from "../keymap";
import { moveAction } from "../editor/editor-keys";
import { attachDockResize } from "../editor/dock-resize";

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

export type Kind = "ok" | "error" | "hint";

export abstract class EditorPanelBase {
  readonly el = h("section", { class: "editor-panel" });
  /** Leiste unten mit der Blockauswahl */
  protected dock = h("div", { class: "ed-dock" });
  protected right = h("aside", { class: "ed-side ed-right" });
  protected statusbar = h("div", { class: "ed-status" });
  protected viewport = new Viewport();
  protected cutPanel = new CutPanel(this.viewport, () => this.renderToolbar());
  protected editor: Editor;
  protected palette: Palette;
  protected modules!: ModulesController;
  protected meta!: BpMeta;
  protected hotbar: Hotbar;
  protected status = "";
  protected statusKind: Kind = "hint";
  protected hover: Hit | null = null;
  protected hiddenGrids = new Set<number>();
  protected lastBlockCount = -1;
  protected tb!: EditorToolbar;
  /** Reiter rechts: Eigenschaften oder Physik */
  protected rightTab: "props" | "physics" | "guide" | "air" = "props";
  protected air: AirPanel;
  protected physics = new PhysicsPanel();
  /** Overlay Schwerpunkt/Schubmittelpunkt an */
  protected physOverlay = false;
  /** Ansicht nach Funktion (Phase 25) */
  protected funcView!: FunctionView;
  /** Förder-Netz (Phase 27) */
  protected convView!: ConveyorView;
  protected guide: GuidePanel;
  protected settings: BlockSettingsView;
  protected cockpitHint!: CockpitHint;
  protected paintPanel!: PaintPanel;
  catalog: CatalogView | null = null;

  /** Wird nach dem Speichern aufgerufen (Blaupausenliste auffrischen). */
  onSaved: (path: string) => void = () => {};
  /** Zur Blaupausen-Übersicht wechseln („Öffnen“). */
  onOpenList: () => void = () => {};

  /** Seitenleisten ein-/ausklappen (Strg+B links, Strg+Umschalt+B rechts) und Breite ziehen; gemerkt pro Rechner. */
  protected sides = (() => {
    try { return { left: true, right: true, lw: 296, rw: 312, ...JSON.parse(localStorage.getItem("se-sides") ?? "{}") }; } catch { return { left: true, right: true, lw: 296, rw: 312 }; }
  })();

  /** auf-/zugeklappte Bereiche rechts (Schlüssel = id) */
  /** Auf-/Zugeklappt je Abschnitt (gemerkt im Browser-Speicher, nicht im Testmodus) */
  protected openState = new Map<string, boolean>((() => {
    try { return Object.entries(JSON.parse(localStorage.getItem("se-sections") ?? "{}")) as Array<[string, boolean]>; } catch { return []; }
  })());

  constructor(protected dlc: () => DlcContext) {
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
        this.funcView.refresh();
        void this.convView.refresh();
        this.editor.showDocks();
        if (!keep) this.physics.useBlueprint(bp.path);
        this.cutPanel.refresh(bp, keep);
        if (this.rightTab === "physics" || this.physOverlay) void this.physics.refresh();
        if (this.rightTab === "guide") void this.guide.reload();
        if (this.rightTab === "air") void this.air.refresh();
        this.settings.invalidate();
        this.cockpitHint.refresh(bp);
      },
      onStatus: (m, kind) => this.setStatus(m, kind),
      onChange: () => { if (this.editor.selectedCount() !== 1) this.viewport.setArea(null); this.renderChrome(); },
      describeError: (raw) => this.describeError(raw),
      onPlaced: (b) => this.hotbar.used(b),
      onSymmetryChanged: () => this.renderChrome(),
      onAddRequest: () => { if (!this.sides.left) this.toggleSide("left"); this.palette.focusSearch(); },
      onHover: (hit) => { this.hover = hit; this.renderStatus(); },
      onPick: (color, skin) => this.paintPanel.pick(color, skin),
      onPickBlock: (key) => { const b = this.palette.block(key); if (!b) return false; this.pick(b); return true; },
      ownedDlcs: () => this.dlc().owned,
      onSaveModule: (grid, blocks) => void this.modules.saveSelection(grid, blocks),
      onToggleDock: (cell, dir) => void this.modules.toggleDock(cell, dir),
    });
    this.meta = new BpMeta({ editor: this.editor, viewCanvas: () => this.viewport.viewCanvas(), status: (m, kind) => this.setStatus(m, kind) });
    this.modules = new ModulesController({
      editor: this.editor,
      paletteEl: this.palette.el,
      status: (m, kind) => this.setStatus(m, kind),
      describeError: (raw) => this.describeError(raw),
      open: (e) => this.open(e),
      rerender: () => this.renderChrome(),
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
    this.funcView = new FunctionView({ viewport: this.viewport, bp: () => this.editor.bp, rows: () => this.catalog?.functions ?? [] });
    this.convView = new ConveyorView({ viewport: this.viewport, bp: () => this.editor.bp, select: (list) => { this.editor.select(list); this.viewport.focus(list); }, changed: () => this.renderChrome() });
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
    this.cockpitHint = new CockpitHint({
      viewport: this.viewport,
      path: () => this.editor.bp?.path ?? null,
      apply: (r, sel) => this.editor.setBlueprint(r.blueprint, true, sel),
      focus: (g, b) => { this.editor.select([[g, b]]); this.viewport.focus([[g, b]]); },
      status: (m, kind) => this.setStatus(m, kind),
      describeError: (raw) => this.describeError(raw),
    });
    const center = h("div", { class: "ed-center" }, this.viewport.el, ...this.sideControls());
    // Blockauswahl als Leiste unten (Phase 22); die frühere Schnellleiste ist dort ein Reiter
    this.viewport.el.append(this.cutPanel.el);
    this.dock.append(this.modules.switchEl, this.palette.el, this.modules.bar.el);
    attachDockResize(this.dock, this.el);
    this.tb = new EditorToolbar({
      editor: this.editor,
      viewport: this.viewport,
      cutPanel: this.cutPanel,
      cockpitHint: this.cockpitHint,
      station: () => !!this.editor.bp && this.currentKind(this.editor.bp) === "station",
      physOverlay: () => this.physOverlay,
      togglePhysOverlay: () => {
        this.physOverlay = !this.physOverlay;
        if (this.physOverlay) void this.physics.refresh();
        else { this.viewport.setPhysOverlay(null); this.viewport.el.querySelector(".phys-legend")?.remove(); }
      },
      functionView: () => this.funcView.active,
      toggleFunctionView: () => { if (this.convView.active) this.convView.toggle(); this.funcView.toggle(); },
      conveyorView: () => this.convView.active,
      toggleConveyorView: () => { if (this.funcView.active) this.funcView.toggle(); this.convView.toggle(); },
      newDialog: () => void this.newDialog(),
      openList: () => this.onOpenList(),
      save: () => void this.save(),
      saveAs: (name) => void this.runSave(() => api.saveBlueprintAs(name)),
      status: (m, kind) => this.setStatus(m, kind),
    });
    this.el.append(this.tb.el, center, this.dock, this.right, this.statusbar);
    window.addEventListener("keydown", (e) => {
      if (!this.el.isConnected) return;
      const target = e.target as HTMLElement;
      if (["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) return;
      // Ziffern 1–9: Platz der Schnellleiste wählen (wie im Spiel)
      if (/^[1-9]$/.test(e.key) && !e.ctrlKey && !e.altKey && !e.code.startsWith("Numpad")) {
        if ((this.modules.showing ? this.modules.bar : this.palette).pickCard(Number(e.key) - 1)) e.preventDefault();
        return;
      }
      // Belegung aus dem Reiter „Tastenbelegung“
      const act = actionFor(e, ["toggleLeft", "toggleRight", "newBlueprint", "save", "cutToggle", "cutUp", "cutDown", "paint"]);
      if (act === "toggleLeft" || act === "toggleRight") { e.preventDefault(); this.toggleSide(act === "toggleRight" ? "right" : "left"); return; }
      if (act === "newBlueprint") { e.preventDefault(); void this.newDialog(); return; }
      if (act === "save") { e.preventDefault(); void this.save(); return; }
      // Ins Innere schauen: an/aus, Ebene höher/tiefer (Auswahl verschieben hat Vorrang, wenn dieselbe Taste)
      if (act === "cutToggle" && this.editor.bp) { this.cutPanel.toggle(this.editor.singleGrid() ?? 0); e.preventDefault(); return; }
      if ((act === "cutUp" || act === "cutDown") && this.cutPanel.active && !moveAction(this.editor, e)) {
        this.cutPanel.step(act === "cutUp" ? 1 : -1);
        e.preventDefault();
        return;
      }
      if (act === "paint" && this.editor.bp) { this.editor.startPaint(); e.preventDefault(); return; }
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
  protected renderChrome(): void {
    this.modules.render();
    this.renderToolbar();
    this.renderRight();
    this.renderStatus();
  }

  protected setStatus(message: string, kind: Kind): void {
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
  /** Sprache gewechselt: Blocknamen der Palette und Schnellleiste neu (sie stehen dort schon übersetzt) */
  languageChanged(): void {
    this.palette.invalidate();
    this.render();
  }

  catalogChanged(): void {
    this.palette.invalidate();
    void this.paintPanel.loadSkins();
    void this.physics.loadOptions();
    clearIconCache();
    this.render();
  }

  // ---------- Fehlertexte ----------

  protected describeError(raw: string): string {
    return describeEditError(raw, (d) => this.dlc().name(d));
  }

  // ---------- Öffnen, Neu, Speichern ----------

  /** Block zum Platzieren wählen (Palette, Schnellleiste, Tasten 1–9). */
  protected pick(b: PaletteBlock): void {
    if (!this.editor.bp) {
      this.setStatus(t("editor.needBlueprint"), "hint");
      return;
    }
    this.editor.startPlace(b);
    this.palette.render();
    this.hotbar.render();
  }

  /** Blockmitte auf dem Bildschirm in % der Ansicht (Testmodus, Befehl „zeiger“). */
  blockScreenPct(grid: number, block: number): [number, number] | null {
    return this.viewport.blockScreenPct(grid, block);
  }

  moveHandleScreenPct(axis: 0 | 1 | 2): [number, number] | null {
    return this.viewport.moveHandleScreenPct(axis);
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

  /** Genau diese Blöcke auswählen (Testmodus). */
  selectBlocks(list: Array<[number, number]>): void {
    this.editor.select(list);
  }

  /** Kontextmenü in der Mitte der Ansicht öffnen (Testmodus) */
  /** Kontextmenü ohne Maus (Tests); `px`/`py` = Position in % der Ansicht, Standard Mitte */
  openMenu(px = 50, py = 50): void {
    const r = this.viewport.el.getBoundingClientRect();
    openEditorMenu(this.editor, { clientX: r.left + r.width * px / 100, clientY: r.top + r.height * py / 100 } as PointerEvent, null);
  }

  // ---------- in EditorPanel umgesetzt ----------
  protected abstract renderToolbar(): void;
  protected abstract renderRight(): void;
  protected abstract renderStatus(): void;
  protected abstract sideControls(): HTMLElement[];
  protected abstract currentKind(bp: OpenedBlueprint): BlueprintKind;
  protected abstract save(): Promise<void>;
  protected abstract runSave(f: () => Promise<SaveReport>): Promise<void>;
  abstract toggleSide(side: "left" | "right"): void;
  abstract open(e: BlueprintEntry, force?: boolean): Promise<boolean>;
  abstract newDialog(): Promise<void>;
}
