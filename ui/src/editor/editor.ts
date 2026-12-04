// Editor-Steuerung: Auswählen, Platzieren, Einfügen; Tasten und Maus; Aufrufe an den Kern.
//
// Tasten (nicht in Eingabefeldern):
//   Rechtsklick löscht den Block unter der Maus · Entf/X löscht die Auswahl · Strg+Z rückgängig · Strg+Y oder Strg+Umschalt+Z wiederholen · Strg+C kopieren ·
//   Strg+V einfügen · Strg+A alles auswählen · Esc abbrechen/Auswahl leeren ·
//   R/F/V drehen um Y/X/Z (Umschalt = andersherum) – Vorschau beim Platzieren/Einfügen, sonst die Auswahl ·
//   Ziffernblock 1/3/7 (Strg = Gegenseite) Ansichten · Ziffernblock , oder Punkt Auswahl zentrieren · Pos1 alles ·
//   M Spiegelmodus an/aus (Ebenen je Grid, Phase 13).
import { api, type ClipInfo, type EditResponse, type OpenedBlueprint, type SymPlane } from "../api";
import { Grab } from "./grab";
import { showMenu } from "./context-menu";
import { t } from "../i18n";
import type { GhostBox, Hit, Viewport } from "../viewport/scene";
import {
  DEFAULT_ORIENTATION, IDENTITY, matrixOf, mul, orientationOf, rotateBox, rotatedSize, rotation, sizeUnder,
  type Mat3, type Orientation, type Vec3,
} from "./orient";
import { mirrorBoxes } from "./symmetry";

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
  /** eigene DLCs (für Skins mit DLC), null = nicht festgelegt */
  ownedDlcs?: () => string[] | null;
}

/** Standardfarbe neuer Blöcke: wie im Spiel ohne Angabe (ColorMaskHSV 0, −1, 0). */
const DEFAULT_COLOR: Vec3 = [0, -1, 0];

export class Editor {
  mode: Mode = "select";
  bp: OpenedBlueprint | null = null;
  selection = new Map<number, Set<number>>();
  placeBlock: PaletteBlock | null = null;
  orientation: Orientation = DEFAULT_ORIENTATION;
  clip: ClipInfo | null = null;
  pasteRot: Mat3 = IDENTITY;
  /** Malwerkzeug: Farbe (null = Farbe nicht ändern) und Skin (null = nicht ändern, "" = entfernen) */
  paintColor: Vec3 | null = [0, -1, 0];
  paintSkin: string | null = null;
  /** Farbe neuer Blöcke (gewählter Palettenplatz, wie im Spiel) */
  newColor: Vec3 = DEFAULT_COLOR;
  private occupancy = new Map<number, Map<string, number>>();
  private lastHit: Hit | null = null;
  private down: { x: number; y: number } | null = null;
  private rightDown: { x: number; y: number } | null = null;
  private hoverPending = false;
  private rect: HTMLDivElement;
  private busy = false;
  /** Spiegelmodus an (Taste M); Ebenen stehen je Grid in der Blaupause */
  symmetric = false;
  /** Achse, deren Ebene der nächste Linksklick setzt */
  planePick: number | null = null;

  /** Verschieben mit der Maus (G, Blender) und letzte Mausposition über der Ansicht */
  private grab: Grab;
  private mouse = { x: 0, y: 0 };

  constructor(private viewport: Viewport, private ev: EditorEvents) {
    this.grab = new Grab(viewport);
    this.rect = document.createElement("div");
    this.rect.className = "select-rect";
    viewport.el.append(this.rect);
    const c = viewport.canvas;
    c.addEventListener("pointerdown", (e) => this.pointerDown(e));
    c.addEventListener("pointermove", (e) => this.pointerMove(e));
    c.addEventListener("pointerup", (e) => void this.pointerUp(e));
    c.addEventListener("pointerleave", () => { if (!this.grab.active) this.viewport.setGhost(null, [], true); this.ev.onHover(null); });
  }

  setBlueprint(bp: OpenedBlueprint, keepCamera: boolean, select: Array<[number, number]> = []): void {
    this.bp = bp;
    this.mountCache.clear();
    this.occupancy.clear();
    this.selection.clear();
    for (const [g, i] of select) this.add(g, i);
    this.ev.onBlueprint(bp, keepCamera);
    if (this.symmetric) this.viewport.setSymmetryPlanes(bp);
    this.syncSelection();
  }

  // ---------- Auswahl ----------

  private add(g: number, i: number): void {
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

  private syncSelection(): void {
    this.viewport.setSelection(new Set(this.selectedList().map(([g, i]) => `${g}:${i}`)));
    this.ev.onChange();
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

  // ---------- Modi ----------

  startPlace(block: PaletteBlock): void {
    this.placeBlock = block;
    this.mode = "place";
    this.ev.onChange();
  }

  async startPaste(): Promise<void> {
    if (!this.clip) return;
    this.mode = "paste";
    this.pasteRot = IDENTITY;
    this.ev.onChange();
  }

  startPaint(): void {
    this.mode = "paint";
    this.viewport.setGhost(null, [], true);
    this.ev.onChange();
  }

  cancel(): void {
    if (this.mode !== "select") {
      this.mode = "select";
      this.placeBlock = null;
      this.viewport.setGhost(null, [], true);
      this.ev.onChange();
    } else {
      this.clearSelection();
    }
  }

  // ---------- Vorschau ----------

  private cellsOf(grid: number): Map<string, number> {
    let m = this.occupancy.get(grid);
    if (m) return m;
    m = new Map();
    const g = this.bp!.grids[grid];
    for (let i = 0; i < g.blockCount; i++) {
      const c = g.cells.slice(i * 6, i * 6 + 6);
      for (let x = c[0]; x < c[0] + c[3]; x++)
        for (let y = c[1]; y < c[1] + c[4]; y++)
          for (let z = c[2]; z < c[2] + c[5]; z++) m.set(`${x},${y},${z}`, i);
    }
    this.occupancy.set(grid, m);
    return m;
  }

  /** Ecke eines Quaders der Größe `size`, der an die getroffene Fläche anschließt. */
  private anchorMin(hit: Hit, size: Vec3): Vec3 {
    // Zelle vor der getroffenen Fläche (beim Boden: die Zelle über dem Raster)
    const anchor = hit.cell.map((v, k) => v + hit.normal[k]) as Vec3;
    return [0, 1, 2].map((k) => {
      if (hit.normal[k] > 0) return anchor[k];
      if (hit.normal[k] < 0) return anchor[k] - size[k] + 1;
      return anchor[k] - Math.floor((size[k] - 1) / 2);
    }) as Vec3;
  }

  /** Boxen der eingefügten Gruppe nach Drehung, relativ zur neuen Ecke; dazu ihre Gesamtgröße. */
  private pasteBoxes(): { boxes: GhostBox[]; size: Vec3 } {
    const clip = this.clip!;
    const hi: Vec3 = [clip.size[0] - 1, clip.size[1] - 1, clip.size[2] - 1];
    const placed = clip.boxes.map((b) => {
      const min: Vec3 = [b[0], b[1], b[2]];
      const size: Vec3 = [b[3], b[4], b[5]];
      const ns = sizeUnder(this.pasteRot, size);
      return { min: rotateBox(min, size, this.pasteRot, [0, 0, 0], hi, ns), size: ns };
    });
    const lo = [0, 1, 2].map((k) => Math.min(...placed.map((p) => p.min[k])));
    const boxes = placed.map((p) => ({ min: p.min.map((v, k) => v - lo[k]) as Vec3, size: p.size }));
    const size = [0, 1, 2].map((k) => Math.max(...boxes.map((b) => b.min[k] + b.size[k]))) as Vec3;
    return { boxes, size };
  }

  /** Was würde ein Klick jetzt tun? Gibt Grid, Boxen, Gültigkeit und ggf. Grund zurück. */
  private preview(hit: Hit | null): { grid: number; boxes: GhostBox[]; min: Vec3; valid: boolean; reason: string | null } | null {
    if (!hit || !this.bp) return null;
    const g = this.bp.grids[hit.grid];
    let boxes: GhostBox[];
    let groupSize: Vec3;
    let reason: string | null = null;
    if (this.mode === "place" && this.placeBlock) {
      const s = rotatedSize(this.orientation, this.placeBlock.size);
      boxes = [{ min: [0, 0, 0], size: s }];
      groupSize = s;
      if (this.placeBlock.gridSize !== g.gridSize) reason = "grid-size";
      else if (this.placeBlock.locked) reason = "locked";
    } else if (this.mode === "paste" && this.clip) {
      const pb = this.pasteBoxes();
      boxes = pb.boxes;
      groupSize = pb.size;
      if (this.clip.gridSize !== g.gridSize) reason = "grid-size";
    } else {
      return null;
    }
    const min = this.anchorMin(hit, groupSize);
    const abs = boxes.map((b) => ({ min: b.min.map((v, k) => v + min[k]) as Vec3, size: b.size }));
    if (!reason) {
      const cells = this.cellsOf(hit.grid);
      outer: for (const b of abs)
        for (let x = b.min[0]; x < b.min[0] + b.size[0]; x++)
          for (let y = b.min[1]; y < b.min[1] + b.size[1]; y++)
            for (let z = b.min[2]; z < b.min[2] + b.size[2]; z++)
              if (cells.has(`${x},${y},${z}`)) { reason = "overlap"; break outer; }
    }
    return { grid: hit.grid, boxes: abs, min, valid: !reason, reason };
  }

  private updateGhost(): void {
    const p = this.preview(this.lastHit);
    if (!p) { this.viewport.setGhost(null, [], true); return; }
    const pb = this.mode === "place" ? this.placeBlock : null;
    const dirs = ["Forward", "Backward", "Left", "Right", "Up", "Down"];
    const model = pb ? { key: `${pb.typeId}/${pb.subtypeId}`, forward: dirs.indexOf(this.orientation.forward), up: dirs.indexOf(this.orientation.up) } : undefined;
    const planes = this.bp?.grids[p.grid]?.symmetry ?? [];
    const boxes = this.symmetric && planes.some((x) => x) ? mirrorBoxes(p.boxes, planes) : p.boxes;
    const mc = pb ? this.mountCheck(p.grid, p.min) : null;
    const valid = p.valid && (mc?.attached ?? true);
    this.viewport.setGhost(p.grid, boxes, valid, model, pb?.typeId === "MotorSuspension" ? this.wheelFor(pb.typeId, pb.subtypeId) : null, mc?.mounts);
  }

  /** Montagepunkt-Prüfung der Vorschau (je Grid, Block, Lage, Ausrichtung einmal beim Kern erfragt) */
  private mountCache = new Map<string, { attached: boolean; mounts: Array<{ lo: Vec3; hi: Vec3 }> } | null>();

  /** Einstellung „Montagepunkte prüfen“ geändert oder Blaupause verändert: Vorschau neu prüfen */
  mountsChanged(): void {
    this.mountCache.clear();
    this.updateGhost();
  }

  private mountCheck(grid: number, min: Vec3): { attached: boolean; mounts: Array<{ lo: Vec3; hi: Vec3 }> } | null {
    const b = this.placeBlock;
    if (!b) return null;
    const k = `${grid}|${b.typeId}/${b.subtypeId}|${min.join(",")}|${this.orientation.forward}|${this.orientation.up}`;
    if (this.mountCache.has(k)) return this.mountCache.get(k)!;
    this.mountCache.set(k, null);
    void api.placementCheck(grid, { typeId: b.typeId, subtypeId: b.subtypeId, min, orientation: this.orientation, colorMask: this.newColor })
      .then((r) => { this.mountCache.set(k, r); this.updateGhost(); })
      .catch(() => {});
    return null;
  }

  /** Rad zur Aufhängung für die Vorschau (je Subtyp und Ausrichtung einmal beim Kern erfragt). */
  private wheels = new Map<string, { key: string; center: Vec3 } | null>();
  private wheelFor(typeId: string, subtypeId: string): { key: string; center: Vec3 } | null {
    const o = { ...this.orientation };
    const k = `${subtypeId}|${o.forward}|${o.up}`;
    if (this.wheels.has(k)) return this.wheels.get(k)!;
    this.wheels.set(k, null);
    void api.wheelPreview(typeId, subtypeId, o).then((w) => { this.wheels.set(k, w); if (w) this.updateGhost(); }).catch(() => {});
    return null;
  }

  /** Auswahl (ein Grid) um `offset` Zellen verschieben. */
  async move(offset: Vec3): Promise<boolean> {
    const grid = this.singleGrid();
    if (grid === null) return false;
    const blocks = [...(this.selection.get(grid) ?? [])];
    return this.run(() => api.editMove(grid, blocks, offset), grid);
  }

  /** Blöcke mit der aktuellen Farbe bzw. dem Skin anmalen (ein Undo-Schritt). */
  async paint(targets: Array<[number, number]>): Promise<boolean> {
    if (!targets.length || (this.paintColor === null && this.paintSkin === null)) return false;
    const byGrid = new Map<number, number[]>();
    for (const [g, i] of targets) { if (!byGrid.has(g)) byGrid.set(g, []); byGrid.get(g)!.push(i); }
    const sel = [...byGrid.entries()];
    return this.run(() => api.paintBlocks(sel, this.paintColor, this.paintSkin, this.ev.ownedDlcs?.() ?? null, this.symmetric), null);
  }

  // ---------- Maus ----------

  private pointerDown(e: PointerEvent): void {
    // während G: links übernimmt, rechts bricht ab
    if (this.grab.active) {
      if (e.button === 0 && !e.altKey) { void this.endGrab(true); e.stopPropagation(); }
      if (e.button === 2) void this.endGrab(false);
      return;
    }
    if (e.button === 2) {
      this.rightDown = { x: e.clientX, y: e.clientY };
      return;
    }
    if (e.button !== 0 || e.altKey) return;
    this.down = { x: e.clientX, y: e.clientY };
    this.viewport.el.focus();
  }

  /** Ebene durch die Mitte des Blocks unter der Maus (bei gerader Größe zwischen zwei Zellen) */
  private planeAt(hit: Hit | null, axis: number): { grid: number; plane: SymPlane } | null {
    const g = hit && hit.block !== null ? this.bp?.grids[hit.grid] : null;
    if (!hit || !g || hit.block === null) return null;
    const c2 = 2 * g.cells[hit.block * 6 + axis] + g.cells[hit.block * 6 + 3 + axis] - 1;
    return { grid: hit.grid, plane: { cell: Math.ceil(c2 / 2), odd: c2 % 2 !== 0 } };
  }

  private pointerMove(e: PointerEvent): void {
    this.mouse = { x: e.clientX, y: e.clientY };
    if (this.grab.active) {
      const g = this.bp?.grids[this.singleGrid() ?? -1];
      if (g) this.grab.move(e.clientX, e.clientY, g);
      return;
    }
    // Ebene per Klick setzen: Vorschau, wo sie landen würde
    if (this.planePick !== null && this.bp) {
      const p = this.planeAt(this.viewport.pick(e.clientX, e.clientY), this.planePick);
      this.viewport.setSymmetryPreview(p ? { bp: this.bp, grid: p.grid, axis: this.planePick, plane: p.plane } : null);
      if (this.mode === "select" || this.mode === "paint") return;
    }
    if (this.mode !== "select" && this.mode !== "paint") {
      this.lastHit = this.viewport.pick(e.clientX, e.clientY);
      this.updateGhost();
      this.ev.onHover(this.lastHit);
      return;
    }
    // Zelle unter der Maus höchstens einmal je Bild bestimmen
    if (!this.hoverPending) {
      this.hoverPending = true;
      const { clientX, clientY } = e;
      requestAnimationFrame(() => {
        this.hoverPending = false;
        this.ev.onHover(this.viewport.pick(clientX, clientY));
      });
    }
    if (this.down && Math.hypot(e.clientX - this.down.x, e.clientY - this.down.y) > 4) {
      const r = this.viewport.el.getBoundingClientRect();
      Object.assign(this.rect.style, {
        display: "block",
        left: `${Math.min(e.clientX, this.down.x) - r.left}px`,
        top: `${Math.min(e.clientY, this.down.y) - r.top}px`,
        width: `${Math.abs(e.clientX - this.down.x)}px`,
        height: `${Math.abs(e.clientY - this.down.y)}px`,
      });
    }
  }

  /** Rechtsklick (ohne Ziehen) löscht den Block unter der Maus – wie im Spiel. */
  /** Rechte Maustaste (Blender-Steuerung): Kontextmenü; beim Platzieren abbrechen, beim Malen Pipette */
  private async rightClick(e: PointerEvent): Promise<void> {
    const start = this.rightDown;
    this.rightDown = null;
    if (!start || Math.hypot(e.clientX - start.x, e.clientY - start.y) > 4) return;
    if (this.mode === "place" || this.mode === "paste") { this.cancel(); return; }
    const hit = this.viewport.pick(e.clientX, e.clientY);
    if (this.mode === "paint") {
      // Pipette
      if (!hit || hit.block === null) return;
      const g = this.bp?.grids[hit.grid];
      if (g) this.ev.onPick?.(g.hsv.slice(hit.block * 3, hit.block * 3 + 3) as Vec3, g.skins[hit.block] ?? "");
      return;
    }
    // Block unter der Maus gehört noch nicht zur Auswahl: nur ihn auswählen (wie in Blender)
    if (hit && hit.block !== null && !this.selection.get(hit.grid)?.has(hit.block)) {
      this.selection.clear();
      this.add(hit.grid, hit.block);
      this.syncSelection();
    }
    const n = this.selectedCount();
    const single = this.singleGrid() !== null;
    showMenu(this.viewport.el, e.clientX, e.clientY, n ? t("editor.menu.title", { count: n }) : t("editor.menu.nothing"), [
      { label: t("editor.delete"), keys: "X / Entf", disabled: !n, run: () => void this.deleteSelection() },
      { label: t("editor.copy"), keys: "Strg+C", disabled: !single, run: () => void this.copy() },
      { label: t("editor.menu.duplicate"), keys: "Umschalt+D", disabled: !single, run: () => void this.duplicate() },
      "sep",
      { label: `${t("editor.rotate")} Y`, keys: "R", disabled: !single, run: () => void this.rotate(1, 1) },
      { label: `${t("editor.rotate")} X`, keys: "F", disabled: !single, run: () => void this.rotate(0, 1) },
      { label: `${t("editor.rotate")} Z`, keys: "V", disabled: !single, run: () => void this.rotate(2, 1) },
      "sep",
      { label: t("editor.menu.focus"), keys: "Ziffernblock ,", disabled: !n, run: () => this.viewport.focus(this.selectedList()) },
      { label: t("editor.menu.selectAll"), keys: "A", run: () => this.selectAll() },
      { label: t("editor.menu.selectNone"), keys: "Alt+A", disabled: !n, run: () => this.selectNone() },
    ]);
  }

  /** G wie Blender: Auswahl mit der Maus verschieben */
  startGrab(): boolean {
    const grid = this.singleGrid();
    const g = grid === null ? undefined : this.bp?.grids[grid];
    if (this.mode !== "select" || grid === null || !g) return false;
    this.grab.begin(g, grid, [...(this.selection.get(grid) ?? [])], this.mouse);
    this.ev.onStatus(t("editor.grabHint"), "hint");
    return true;
  }

  private async endGrab(apply: boolean): Promise<void> {
    const r = this.grab.end(apply);
    this.ev.onStatus(apply && r ? "" : t("editor.grabCancelled"), "hint");
    if (r) await this.run(() => api.editMove(r.grid, r.blocks, r.offset), r.grid);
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

  private async pointerUp(e: PointerEvent): Promise<void> {
    if (e.button === 2) return this.rightClick(e);
    if (e.button !== 0 || !this.down) return;
    const start = this.down;
    this.down = null;
    const dragged = Math.hypot(e.clientX - start.x, e.clientY - start.y) > 4;
    this.rect.style.display = "none";
    if (this.planePick !== null && !dragged) {
      const p = this.planeAt(this.viewport.pick(e.clientX, e.clientY), this.planePick);
      if (p) void this.setPlane(p.grid, this.planePick, p.plane);
      this.planePick = null;
      this.viewport.setSymmetryPreview(null);
      this.ev.onSymmetryChanged?.();
      return;
    }
    if (this.mode === "paint") {
      const targets = dragged
        ? this.viewport.blocksInRect(start.x, start.y, e.clientX, e.clientY)
        : (() => { const h = this.viewport.pick(e.clientX, e.clientY); return h && h.block !== null ? [[h.grid, h.block] as [number, number]] : []; })();
      await this.paint(targets);
      return;
    }
    if (this.mode === "select") {
      if (dragged) {
        if (!e.shiftKey) this.selection.clear();
        for (const [g, i] of this.viewport.blocksInRect(start.x, start.y, e.clientX, e.clientY)) this.add(g, i);
        this.syncSelection();
        return;
      }
      const hit = this.viewport.pick(e.clientX, e.clientY);
      if (!e.shiftKey) this.selection.clear();
      if (hit && hit.block !== null) {
        const set = this.selection.get(hit.grid);
        if (e.shiftKey && set?.has(hit.block)) set.delete(hit.block);
        else this.add(hit.grid, hit.block);
      }
      this.syncSelection();
      return;
    }
    if (dragged) return;
    const p = this.preview(this.viewport.pick(e.clientX, e.clientY));
    if (!p) return;
    if (!p.valid) {
      this.ev.onStatus(this.ev.describeError(JSON.stringify({ code: p.reason })), "error");
      return;
    }
    if (this.mode === "place" && this.placeBlock && this.mountCheck(p.grid, p.min)?.attached === false) {
      this.ev.onStatus(this.ev.describeError(JSON.stringify({ code: "not-attached" })), "error");
      return;
    }
    if (this.mode === "place" && this.placeBlock) {
      const b = this.placeBlock;
      const ok = await this.run(() => api.editPlace(p.grid, [{
        typeId: b.typeId, subtypeId: b.subtypeId, min: p.min, orientation: this.orientation, colorMask: this.newColor,
      }], this.symmetric), p.grid, false);
      if (ok) this.ev.onPlaced(b);
    } else if (this.mode === "paste") {
      await this.run(() => api.editPaste(p.grid, p.min, this.pasteRot, this.symmetric), p.grid, false);
    }
    this.lastHit = this.viewport.pick(e.clientX, e.clientY);
    this.updateGhost();
  }

  // ---------- Bearbeitungen ----------

  /** Aufruf an den Kern; danach Ansicht ohne Kamerasprung neu zeigen und neue Blöcke auswählen. */
  private async run(call: () => Promise<EditResponse>, grid: number | null, selectResult = true): Promise<boolean> {
    if (this.busy) return false;
    this.busy = true;
    try {
      const r = await call();
      const sel: Array<[number, number]> = selectResult && grid !== null ? r.result.blocks.map((i) => [grid, i]) : [];
      this.setBlueprint(r.blueprint, true, sel);
      this.ev.onStatus("", "hint"); // alte Meldungen nach einer erfolgreichen Aktion entfernen
      if (r.result.symmetrySkipped) this.ev.onStatus(t("symmetry.skipped", { count: r.result.symmetrySkipped }), "hint");
      if (r.result.unattached) this.ev.onStatus(t("mounts.loose", { count: r.result.unattached }), "hint");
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

  /** Spiegeln: `mode` = Ort (an der Mitte der Auswahl) oder Kopie auf die +/−-Seite. */
  async mirror(axis: number, mode: "inPlace" | "copyPlus" | "copyMinus"): Promise<void> {
    const g = this.singleGrid();
    if (g === null || !this.bp) return this.needSingleGrid();
    const idx = [...this.selection.get(g)!];
    const cells = this.bp.grids[g].cells;
    const lo = Math.min(...idx.map((i) => cells[i * 6 + axis]));
    const hi = Math.max(...idx.map((i) => cells[i * 6 + axis] + cells[i * 6 + 3 + axis] - 1));
    const plane2 = mode === "inPlace" ? lo + hi : mode === "copyPlus" ? 2 * hi + 1 : 2 * lo - 1;
    await this.run(() => api.editMirror(g, idx, axis, plane2, mode !== "inPlace"), g);
  }

  async copy(): Promise<void> {
    const g = this.singleGrid();
    if (g === null) return this.needSingleGrid();
    try {
      this.clip = await api.editCopy(g, [...this.selection.get(g)!]);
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

  private needSingleGrid(): void {
    this.ev.onStatus(this.ev.describeError(JSON.stringify({ code: "single-grid" })), "hint");
  }

  // ---------- Tasten ----------

  handleKey(e: KeyboardEvent): boolean {
    const ctrl = e.ctrlKey || e.metaKey;
    const k = e.key.toLowerCase();
    const numpad = e.code.startsWith("Numpad");
    // während G: Achse sperren, übernehmen, abbrechen (vor allen anderen Tasten, X ist sonst Löschen)
    if (this.grab.active) {
      const g = this.bp?.grids[this.singleGrid() ?? -1];
      if (["x", "y", "z"].includes(k) && g && !ctrl) { this.grab.setAxis(({ x: 0, y: 1, z: 2 } as const)[k as "x" | "y" | "z"], g); return true; }
      if (e.key === "Enter") { void this.endGrab(true); return true; }
      if (e.key === "Escape") { void this.endGrab(false); return true; }
      if (!numpad) return true;
    }
    if (!ctrl && k === "g" && !e.shiftKey && !e.altKey) return this.startGrab();
    if (e.code === "Numpad5") { this.viewport.toggleOrtho(); this.ev.onChange?.(); return true; }
    // Ziffernblock wie Blender: 2/8 kippen, 4/6 drehen (15°), 9 Gegenseite, +/− zoomen
    const step: Record<string, [number, number]> = { Numpad4: [-15, 0], Numpad6: [15, 0], Numpad8: [0, 15], Numpad2: [0, -15] };
    if (step[e.code]) { this.viewport.orbitStep(...step[e.code]); return true; }
    if (e.code === "Numpad9") { this.viewport.flipView(); return true; }
    if (e.code === "NumpadAdd") { this.viewport.zoomStep(0.8); return true; }
    if (e.code === "NumpadSubtract") { this.viewport.zoomStep(1.25); return true; }
    if (numpad && ["Numpad1", "Numpad3", "Numpad7"].includes(e.code)) {
      const s = ctrl ? -1 : 1;
      const dir: Vec3 = e.code === "Numpad1" ? [0, 0, -s] : e.code === "Numpad3" ? [s, 0, 0] : [0, s, 0];
      this.viewport.view(dir);
      return true;
    }
    if (e.code === "NumpadDecimal" || (k === "." && !ctrl)) {
      const sel = this.selectedList();
      if (sel.length) this.viewport.focus(sel);
      return true;
    }
    if (e.key === "Home") { this.viewport.fitAll(); return true; }
    // Pfeiltasten / Bild auf/ab: Auswahl verschieben (Richtung nach der Kamera)
    if (this.mode === "select" && this.singleGrid() !== null && ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "PageUp", "PageDown"].includes(e.key)) {
      const { right, forward } = this.viewport.cameraAxes(this.singleGrid()!);
      const neg = (v: Vec3): Vec3 => [-v[0], -v[1], -v[2]];
      const off: Record<string, Vec3> = { ArrowRight: right, ArrowLeft: neg(right), ArrowUp: forward, ArrowDown: neg(forward), PageUp: [0, 1, 0], PageDown: [0, -1, 0] };
      void this.move(off[e.key]);
      return true;
    }
    if (e.key === "Escape" && this.planePick !== null) {
      this.planePick = null;
      this.viewport.setSymmetryPreview(null);
      this.ev.onSymmetryChanged?.();
      return true;
    }
    if (e.key === "Escape") { this.cancel(); return true; }
    if (ctrl && k === "z") { void (e.shiftKey ? this.redo() : this.undo()); return true; }
    if (ctrl && k === "y") { void this.redo(); return true; }
    if (ctrl && k === "c") { void this.copy(); return true; }
    if (ctrl && k === "v") { void this.startPaste(); return true; }
    if (ctrl && k === "a") { this.selectAll(); return true; }
    // Blender: A alles, Alt+A nichts auswählen, Umschalt+A hinzufügen (Blocksuche), Umschalt+D duplizieren
    if (!ctrl && k === "a" && e.altKey) { this.selectNone(); return true; }
    if (!ctrl && k === "a" && e.shiftKey) { this.ev.onAddRequest?.(); return true; }
    if (!ctrl && k === "a") { this.selectAll(); return true; }
    if (!ctrl && k === "d" && e.shiftKey) { void this.duplicate(); return true; }
    if (!ctrl && (e.key === "Delete" || k === "x")) { void this.deleteSelection(); return true; }
    if (!ctrl && k === "m") { this.toggleSymmetry(); return true; }
    if (!ctrl && ["r", "f", "v"].includes(k)) {
      void this.rotate(k === "r" ? 1 : k === "f" ? 0 : 2, e.shiftKey ? -1 : 1);
      return true;
    }
    return false;
  }
}
