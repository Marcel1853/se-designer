// Editor, Kern: Zustand, Auswahl, Bearbeitungen (Aufrufe an den Kern) und Tasten. Modi und Vorschau in
// editor-preview.ts, Maus in editor.ts.
import { api, type ClipInfo, type Dock, type EditResponse, type OpenedBlueprint, type SymPlane } from "../api";
import { Grab } from "./grab";
import { t } from "../i18n";
import { short } from "../keymap";
import type { Hit, Viewport } from "../viewport/scene";
import { DEFAULT_ORIENTATION, IDENTITY, matrixOf, mul, orientationOf, rotation, type Mat3, type Orientation, type Vec3 } from "./orient";

export interface PaletteBlock {
  typeId: string;
  subtypeId: string;
  name: string;
  size: Vec3;
  gridSize: "Large" | "Small";
  /** Grund, warum der Block nicht platziert werden darf (z. B. DLC fehlt) */
  locked: string | null;
}

export type Mode = "select" | "place" | "paste" | "paint";

export interface EditorEvents {
  onBlueprint: (bp: OpenedBlueprint, keepCamera: boolean) => void;
  onStatus: (message: string, kind: "ok" | "error" | "hint") => void;
  onChange: () => void;
  /** Fehlercode des Kerns in Text übersetzen */
  describeError: (raw: string) => string;
  /** Ein Block wurde platziert (für „zuletzt benutzt“) */
  onPlaced: (b: PaletteBlock) => void;
  /** Spiegelmodus oder Ebenen-Wahl geändert (Panel neu zeichnen) */
  onSymmetryChanged?: () => void;
  /** Umschalt+A (Blender „Hinzufügen“): Blocksuche öffnen */
  onAddRequest?: () => void;
  /** Zelle unter der Maus (Statusleiste) */
  onHover: (hit: Hit | null) => void;
  /** Pipette im Malwerkzeug: Farbe (ColorMaskHSV) und Skin eines Blocks übernehmen */
  onPick?: (color: Vec3, skin: string) => void;
  /** Pipette (Phase 43): Block „Typ/Subtyp“ zum Platzieren wählen; false = nicht in der Blockauswahl */
  onPickBlock?: (key: string) => boolean;
  /** Auswahl als Baustein speichern (Phase 24) */
  onSaveModule?: (grid: number, blocks: number[]) => void;
  /** Andockpunkt an der Fläche setzen/entfernen; nur wenn die offene Blaupause ein Baustein ist */
  onToggleDock?: (cell: Vec3, dir: Vec3) => void;
  /** eigene DLCs (für Skins mit DLC), null = nicht festgelegt */
  ownedDlcs?: () => string[] | null;
}

/** Standardfarbe neuer Blöcke: wie im Spiel ohne Angabe (ColorMaskHSV 0, −1, 0). */
export const DEFAULT_COLOR: Vec3 = [0, -1, 0];

export abstract class EditorCore {
  mode: Mode = "select";
  bp: OpenedBlueprint | null = null;
  selection = new Map<number, Set<number>>();
  placeBlock: PaletteBlock | null = null;
  orientation: Orientation = DEFAULT_ORIENTATION;
  clip: ClipInfo | null = null;
  pasteRot: Mat3 = IDENTITY;
  /** Baustein im Einfügemodus (Phase 24): Andockpunkte relativ zur Zwischenablage, aktiver Punkt (Tab) */
  clipDocks: Dock[] = [];
  dockIndex = 0;
  /** Bausteine: Andocken an (aus = frei an die Fläche) und ob gerade ein Andockpunkt an der Fläche sitzt */
  docking = true;
  dockActive = false;
  /** Name des Bausteins in der Zwischenablage (Anzeige) */
  clipName: string | null = null;
  /** Malwerkzeug: Farbe (null = Farbe nicht ändern) und Skin (null = nicht ändern, "" = entfernen) */
  paintColor: Vec3 | null = [0, -1, 0];
  paintSkin: string | null = null;
  /** Farbe neuer Blöcke (gewählter Palettenplatz, wie im Spiel) */
  newColor: Vec3 = DEFAULT_COLOR;
  protected occupancy = new Map<number, Map<string, number>>();
  protected shipDockCache = new Map<number, Dock[]>();
  /** Andockpunkte der offenen Blaupause, wenn sie selbst ein Baustein ist (Grid 1) */
  ownDocks: Dock[] = [];
  /** die offene Blaupause ist ein Baustein (Andockpunkte bearbeitbar) */
  isModule = false;
  protected lastHit: Hit | null = null;
  protected down: { x: number; y: number } | null = null;
  protected rightDown: { x: number; y: number } | null = null;
  protected hoverPending = false;
  protected rect: HTMLDivElement;
  protected busy = false;
  /** Spiegelmodus an (Taste M); Ebenen stehen je Grid in der Blaupause */
  symmetric = false;
  /** Achse, deren Ebene der nächste Linksklick setzt */
  planePick: number | null = null;

  /** Verschieben mit der Maus (G, Blender) und letzte Mausposition über der Ansicht */
  readonly grab: Grab;
  protected mouse = { x: 0, y: 0 };

  /** Montagepunkt-Prüfung der Vorschau (je Grid, Block, Lage, Ausrichtung einmal beim Kern erfragt) */
  protected mountCache = new Map<string, { attached: boolean; mounts: Array<{ lo: Vec3; hi: Vec3 }> } | null>();

  constructor(readonly viewport: Viewport, readonly ev: EditorEvents) {
    this.grab = new Grab(viewport);
    this.rect = document.createElement("div");
    this.rect.className = "select-rect";
    viewport.el.append(this.rect);
  }

  setBlueprint(bp: OpenedBlueprint, keepCamera: boolean, select: Array<[number, number]> = []): void {
    this.bp = bp;
    this.mountCache.clear();
    this.occupancy.clear();
    this.shipDockCache.clear();
    this.selection.clear();
    for (const [g, i] of select) this.add(g, i);
    this.ev.onBlueprint(bp, keepCamera);
    if (this.symmetric) this.viewport.setSymmetryPlanes(bp);
    this.syncSelection();
  }

  // ---------- Auswahl ----------

  add(g: number, i: number): void {
    if (!this.selection.has(g)) this.selection.set(g, new Set());
    this.selection.get(g)!.add(i);
  }

  selectedList(): Array<[number, number]> {
    const out: Array<[number, number]> = [];
    for (const [g, set] of this.selection) for (const i of set) out.push([g, i]);
    return out;
  }

  selectedCount(): number {
    let n = 0;
    for (const s of this.selection.values()) n += s.size;
    return n;
  }

  /** Grid der Auswahl, wenn alles in einem Grid liegt. */
  singleGrid(): number | null {
    const grids = [...this.selection.entries()].filter(([, s]) => s.size > 0).map(([g]) => g);
    return grids.length === 1 ? grids[0] : null;
  }

  syncSelection(): void {
    const sel = this.selectedList();
    this.viewport.setSelection(new Set(sel.map(([g, i]) => `${g}:${i}`)));
    this.updateUpMarks();
    this.updateMoveHandles();
    this.ev.onChange();
  }

  /** Radaufhängung unter der Maus (für die Markierung „richtig herum?“) */
  protected hoverSusp: [number, number] | null = null;

  private isSuspension(g: number, i: number): boolean {
    const bp = this.bp;
    return !!bp && bp.defs[bp.grids[g]?.defIndex[i]]?.typeId === "MotorSuspension";
  }

  /** Aufhängung zu einem Rad: die nächstgelegene (das Rad sitzt direkt an ihr, ein eigenes Grid ohne Verweis zurück) */
  private suspensionOfWheel(g: number, i: number): [number, number] | null {
    const bp = this.bp;
    const w = this.viewport.blockWorldCenter(g, i);
    if (!bp || !w) return null;
    let best: [number, number] | null = null, bestD = Infinity;
    bp.grids.forEach((grid, gi) => grid.defIndex.forEach((d, bi) => {
      if (bp.defs[d]?.typeId !== "MotorSuspension") return;
      const c = this.viewport.blockWorldCenter(gi, bi);
      const dist = c ? Math.hypot(c[0] - w[0], c[1] - w[1], c[2] - w[2]) : Infinity;
      if (dist < bestD) { bestD = dist; best = [gi, bi]; }
    }));
    // weiter weg als ein Raddurchmesser plus zwei große Blöcke: gehört zu keiner Aufhängung (loses Rad)
    const wb = bp.grids[g].boxes;
    return bestD < Math.max(wb[i * 6 + 3], wb[i * 6 + 4], wb[i * 6 + 5]) + 5 ? best : null;
  }

  /** Maus über einem Block (null = keiner): Markierung nur, solange sie über einer Radaufhängung oder ihrem Rad ist */
  hoverChanged(hit: { grid: number; block: number | null } | null): void {
    let h: [number, number] | null = null;
    if (hit && hit.block !== null) {
      const type = this.bp?.defs[this.bp.grids[hit.grid]?.defIndex[hit.block]]?.typeId;
      if (type === "MotorSuspension") h = [hit.grid, hit.block];
      else if (type === "Wheel") h = this.suspensionOfWheel(hit.grid, hit.block);
    }
    if (h?.[0] === this.hoverSusp?.[0] && h?.[1] === this.hoverSusp?.[1]) return;
    this.hoverSusp = h;
    this.updateUpMarks();
  }

  /** Markierungen: die Aufhängung unter der Maus; ist sie ausgewählt, alle ausgewählten Aufhängungen */
  protected updateUpMarks(): void {
    const h = this.hoverSusp;
    if (!h || !this.isSuspension(h[0], h[1])) { this.viewport.setUpMarks([]); return; }
    const selected = this.selection.get(h[0])?.has(h[1]);
    const rest = selected ? this.selectedList().filter(([g, i]) => (g !== h[0] || i !== h[1]) && this.isSuspension(g, i)) : [];
    this.viewport.setUpMarks([h, ...rest]);
  }

  /** Verschiebe-Werkzeug (Phase 46): Pfeile an der Auswahl, solange es an ist und alles in einem Grid liegt */
  moveTool = false;

  toggleMoveTool(on = !this.moveTool): void {
    this.moveTool = on;
    if (on && this.mode !== "select") this.cancel();
    this.updateMoveHandles();
    this.ev.onStatus(on ? t(this.singleGrid() === null ? "moveTool.select" : "moveTool.hint") : "", "hint");
    this.ev.onChange();
  }

  protected updateMoveHandles(): void {
    const g = this.moveTool && this.mode === "select" && !this.grab.active ? this.singleGrid() : null;
    this.viewport.setMoveHandles(g, g === null ? [] : [...this.selection.get(g)!]);
  }

  /** Auswahl von außen setzen (z. B. Klick auf eine Gruppe). */
  select(list: Array<[number, number]>): void {
    this.selection.clear();
    for (const [g, i] of list) this.add(g, i);
    this.syncSelection();
  }

  clearSelection(): void {
    this.selection.clear();
    this.syncSelection();
  }

  selectAll(): void {
    if (!this.bp) return;
    this.selection.clear();
    this.bp.grids.forEach((g, gi) => { for (let i = 0; i < g.blockCount; i++) this.add(gi, i); });
    this.syncSelection();
  }

  // ---------- Bearbeitungen ----------

  /** Auswahl (ein Grid) um `offset` Zellen verschieben. */
  async move(offset: Vec3): Promise<boolean> {
    const grid = this.singleGrid();
    if (grid === null) return false;
    return this.moveBlocks(grid, [...(this.selection.get(grid) ?? [])], offset);
  }

  /** Blöcke mit der aktuellen Farbe bzw. dem Skin anmalen (ein Undo-Schritt). */
  async paint(targets: Array<[number, number]>): Promise<boolean> {
    if (!targets.length || (this.paintColor === null && this.paintSkin === null)) return false;
    const byGrid = new Map<number, number[]>();
    for (const [g, i] of targets) { if (!byGrid.has(g)) byGrid.set(g, []); byGrid.get(g)!.push(i); }
    const sel = [...byGrid.entries()];
    return this.run(() => api.paintBlocks(sel, this.paintColor, this.paintSkin, this.ev.ownedDlcs?.() ?? null, this.symmetric), null);
  }

  /** Umschalt+D wie Blender: kopieren und sofort einfügen (Platzieren mit der Maus) */
  async duplicate(): Promise<void> {
    await this.copy();
    await this.startPaste();
  }

  /** Alt+A: Auswahl leeren */
  selectNone(): void {
    this.selection.clear();
    this.syncSelection();
  }

  /** Aufruf an den Kern; danach Ansicht ohne Kamerasprung neu zeigen und neue Blöcke auswählen. */
  protected async run(call: () => Promise<EditResponse>, grid: number | null, selectResult = true): Promise<boolean> {
    if (this.busy) return false;
    this.busy = true;
    try {
      const r = await call();
      // Überschreiben kann Rad-Grids entfernen und so den Grid-Index verschieben
      const g2 = r.result.grid ?? grid;
      const sel: Array<[number, number]> = selectResult && g2 !== null ? r.result.blocks.map((i) => [g2, i]) : [];
      this.setBlueprint(r.blueprint, true, sel);
      this.ev.onStatus("", "hint"); // alte Meldungen nach einer erfolgreichen Aktion entfernen
      if (r.result.symmetrySkipped) this.ev.onStatus(t("symmetry.skipped", { count: r.result.symmetrySkipped }), "hint");
      if (r.result.unattached) this.ev.onStatus(t("mounts.loose", { count: r.result.unattached }), "hint");
      if (r.result.overwritten) this.ev.onStatus(t("overwrite.done", { count: r.result.overwritten }), "ok");
      if (r.result.approximated.length) {
        this.ev.onStatus(this.ev.describeError(JSON.stringify({ code: "approximated", detail: r.result.approximated })), "hint");
      }
      return true;
    } catch (e) {
      this.ev.onStatus(this.ev.describeError(String(e)), "error");
      return false;
    } finally {
      this.busy = false;
    }
  }

  /** Bearbeitung ohne neue Auswahl (z. B. Beschreibung) */
  runEdit(call: () => Promise<EditResponse>): Promise<boolean> {
    return this.run(call, null, false);
  }

  /** Spiegelmodus an/aus (Ebenen in der Ansicht, gespiegeltes Bauen) */
  toggleSymmetry(): void {
    this.symmetric = !this.symmetric;
    this.viewport.setSymmetryPlanes(this.symmetric ? this.bp : null);
    this.updateGhost();
    this.ev.onStatus(t(this.symmetric ? "symmetry.on" : "symmetry.off"), "hint");
    this.ev.onSymmetryChanged?.();
  }

  /** Spiegelebene eines Grids setzen (Undo-fähig, wird in der Blaupause gespeichert) */
  async setPlane(grid: number, axis: number, plane: SymPlane | null): Promise<void> {
    await this.run(() => api.editSymmetry(grid, axis, plane), null);
    if (plane && !this.symmetric) this.toggleSymmetry();
  }

  async deleteSelection(): Promise<void> {
    const sel: Array<[number, number[]]> = [...this.selection.entries()].filter(([, s]) => s.size).map(([g, s]) => [g, [...s]]);
    if (!sel.length) return;
    await this.run(() => api.editRemove(sel, this.symmetric), null);
  }

  /** Drehen um Grid-Achse (0/1/2): Vorschau beim Platzieren/Einfügen, sonst die Auswahl. */
  async rotate(axis: number, quarter: number): Promise<void> {
    const r = rotation(axis, quarter);
    if (this.mode === "place") {
      this.orientation = orientationOf(mul(r, matrixOf(this.orientation))) ?? this.orientation;
      this.updateGhost();
      this.ev.onChange();
      return;
    }
    if (this.mode === "paste") {
      this.pasteRot = mul(r, this.pasteRot);
      this.updateGhost();
      return;
    }
    const g = this.singleGrid();
    if (g === null) return this.needSingleGrid();
    await this.run(() => api.editRotate(g, [...this.selection.get(g)!], r), g);
  }

  /** Spiegeln: `mode` = Ort (an der Mitte der Auswahl), Kopie auf die +/−-Seite oder Kopie an der Spiegelebene des
   *  Grids (Phase 45; ohne Spiegelebene an der Mitte des Grids) – z. B. Triebwerke auf die andere Schiffsseite. */
  async mirror(axis: number, mode: "inPlace" | "copyPlus" | "copyMinus" | "copyPlane"): Promise<void> {
    const g = this.singleGrid();
    if (g === null || !this.bp) return this.needSingleGrid();
    const idx = [...this.selection.get(g)!];
    const grid = this.bp.grids[g];
    const cells = grid.cells;
    const span = (list: number[]) => [Math.min(...list.map((i) => cells[i * 6 + axis])), Math.max(...list.map((i) => cells[i * 6 + axis] + cells[i * 6 + 3 + axis] - 1))];
    const [lo, hi] = span(idx);
    let plane2: number;
    if (mode === "copyPlane") {
      const sp = grid.symmetry[axis];
      // Spiegelebene wie im Kern: 2 · Ebene − Odd; sonst Mitte aller Blöcke des Grids
      const [glo, ghi] = span(Array.from({ length: grid.blockCount }, (_, i) => i));
      plane2 = sp ? 2 * sp.cell - (sp.odd ? 1 : 0) : glo + ghi;
    } else {
      plane2 = mode === "inPlace" ? lo + hi : mode === "copyPlus" ? 2 * hi + 1 : 2 * lo - 1;
    }
    const ok = await this.run(() => api.editMirror(g, idx, axis, plane2, mode !== "inPlace"), g);
    if (ok && mode === "copyPlane") this.ev.onStatus(t(grid.symmetry[axis] ? "mirror.donePlane" : "mirror.doneCenter"), "ok");
  }

  /** Ausschneiden (Strg+X): kopieren und entfernen, ein Undo-Schritt; danach mit Strg+V einfügen */
  async cut(): Promise<void> {
    const g = this.singleGrid();
    if (g === null) return this.needSingleGrid();
    let clip: ClipInfo | null = null;
    const ok = await this.run(async () => { const r = await api.editCut(g, [...this.selection.get(g)!]); clip = r.clip; return r; }, null, false);
    if (!ok || !clip) return;
    this.clip = clip;
    this.clipDocks = [];
    this.clipName = null;
    this.ev.onStatus(t("editor.cutDone", { count: (clip as ClipInfo).count, keys: short("paste") }), "ok");
    this.ev.onChange();
  }

  async copy(): Promise<void> {
    const g = this.singleGrid();
    if (g === null) return this.needSingleGrid();
    try {
      this.clip = await api.editCopy(g, [...this.selection.get(g)!]);
      this.clipDocks = [];
      this.clipName = null;
      this.ev.onStatus(this.ev.describeError(JSON.stringify({ code: "copied", detail: this.clip.count })), "ok");
      this.ev.onChange();
    } catch (e) {
      this.ev.onStatus(this.ev.describeError(String(e)), "error");
    }
  }

  async undo(): Promise<void> {
    if (this.bp?.canUndo) await this.run(() => api.editUndo(), null);
  }

  async redo(): Promise<void> {
    if (this.bp?.canRedo) await this.run(() => api.editRedo(), null);
  }

  protected needSingleGrid(): void {
    this.ev.onStatus(this.ev.describeError(JSON.stringify({ code: "single-grid" })), "hint");
  }

  // ---------- von EditorPreview umgesetzt ----------
  abstract startPaste(): Promise<void>;
  abstract cancel(): void;
  /** Verschieben, belegte Zellen nach Rückfrage überschreiben */
  abstract moveBlocks(grid: number, blocks: number[], offset: Vec3): Promise<boolean>;
  protected abstract updateGhost(): void;
}
