// Editor-Steuerung in Stufen: editor-core.ts (Zustand, Auswahl, Bearbeitungen) → editor-preview.ts (Modi, Vorschau)
// → hier Maus und Verschieben mit G. Tasten in editor-keys.ts, Kontextmenü der rechten Maustaste in editor-menu.ts.
import { api, type SymPlane } from "../api";
import { lang, t } from "../i18n";
import type { Hit, Viewport } from "../viewport/scene";
import { short } from "../keymap";
import type { Dir6, Vec3 } from "./orient";
import { editorKey } from "./editor-keys";
import { openEditorMenu } from "./editor-menu";
import type { EditorEvents } from "./editor-core";
import { EditorPreview } from "./editor-preview";
import { DragPlace } from "./drag-place";
import { rotatedSize } from "./orient";
import { confirmOverwrite } from "./overwrite";

export { DEFAULT_COLOR, type EditorEvents, type Mode, type PaletteBlock } from "./editor-core";

export class Editor extends EditorPreview {
  /** Umschalt + Ziehen mit Block in der Hand (Phase 44) */
  protected drag: DragPlace;
  /** Ziehen an einem Verschiebe-Pfeil (Phase 46) läuft */
  private handleDrag = false;

  constructor(viewport: Viewport, ev: EditorEvents) {
    super(viewport, ev);
    this.drag = new DragPlace(viewport);
    this.grab.rate = (grid, boxes, blocks) => this.rateMove(grid, boxes, blocks);
    const c = viewport.canvas;
    c.addEventListener("pointerdown", (e) => this.pointerDown(e));
    c.addEventListener("pointermove", (e) => this.pointerMove(e));
    c.addEventListener("pointerup", (e) => void this.pointerUp(e));
    c.addEventListener("pointerleave", () => { if (!this.grab.active && !this.drag.active) this.viewport.setGhost(null, [], true); this.hoverChanged(null); this.ev.onHover(null); });
  }

  protected pointerDown(e: PointerEvent): void {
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
    // Alt + links und Strg + links bewegen die Kamera (scene-core.ts), nicht auswählen
    if (e.button !== 0 || e.altKey || e.ctrlKey) return;
    if (this.moveTool && this.mode === "select" && this.startHandleDrag(e)) return;
    if (e.shiftKey && this.mode === "place" && this.placeBlock && this.startDrag(e)) return;
    this.down = { x: e.clientX, y: e.clientY };
    this.viewport.el.focus();
  }

  /** Verschiebe-Werkzeug: Ziehen an einem Pfeil = Verschieben entlang seiner Achse (wie G mit gesperrter Achse) */
  private startHandleDrag(e: PointerEvent): boolean {
    const axis = this.viewport.pickMoveHandle(e.clientX, e.clientY);
    const grid = this.singleGrid();
    const g = grid === null ? undefined : this.bp?.grids[grid];
    if (axis === null || grid === null || !g) return false;
    this.grab.begin(g, grid, [...this.selection.get(grid)!], { x: e.clientX, y: e.clientY });
    this.grab.setAxis(axis, g);
    this.handleDrag = true;
    this.updateMoveHandles();
    try { this.viewport.canvas.setPointerCapture(e.pointerId); } catch { /* ohne Zeiger-Erfassung geht es auch */ }
    e.stopPropagation();
    return true;
  }

  /** Ebene durch die Mitte des Blocks unter der Maus (bei gerader Größe zwischen zwei Zellen) */
  protected planeAt(hit: Hit | null, axis: number): { grid: number; plane: SymPlane } | null {
    const g = hit && hit.block !== null ? this.bp?.grids[hit.grid] : null;
    if (!hit || !g || hit.block === null) return null;
    const c2 = 2 * g.cells[hit.block * 6 + axis] + g.cells[hit.block * 6 + 3 + axis] - 1;
    return { grid: hit.grid, plane: { cell: Math.ceil(c2 / 2), odd: c2 % 2 !== 0 } };
  }

  /** Reihe/Fläche beginnen am Block, den ein Klick jetzt setzen würde */
  protected startDrag(e: PointerEvent): boolean {
    const hit = this.viewport.pick(e.clientX, e.clientY);
    const p = this.preview(hit);
    if (!hit || !p || !this.placeBlock || p.reason === "grid-size" || p.reason === "locked") return false;
    this.drag.begin(p.grid, p.min, rotatedSize(this.orientation, this.placeBlock.size), hit.normal, e.clientX, e.clientY);
    this.showDrag();
    // Loslassen auch außerhalb der Ansicht mitbekommen
    try { this.viewport.canvas.setPointerCapture(e.pointerId); } catch { /* ohne Zeiger-Erfassung geht es auch */ }
    this.viewport.el.focus();
    return true;
  }

  /** Vorschau des Zugs mit Anzahl in der Statuszeile */
  protected showDrag(): void {
    const size = rotatedSize(this.orientation, this.placeBlock!.size);
    const cells = this.cellsOf(this.drag.grid);
    const mins = this.drag.mins((c) => cells.has(c));
    this.viewport.setGhost(this.drag.grid, mins.map((min) => ({ min, size })), mins.length > 0);
    const [a, b] = this.drag.counts();
    const shape = a > 1 && b > 1 ? `${a} × ${b}` : `${Math.max(a, b)}`;
    this.ev.onStatus(t("dragPlace.hint", { shape, n: mins.length }), "hint");
  }

  /** Zug beenden: alle freien Plätze als ein Undo-Schritt setzen */
  protected async endDrag(): Promise<void> {
    const b = this.placeBlock;
    const cells = this.cellsOf(this.drag.grid);
    const mins = this.drag.mins((c) => cells.has(c));
    const grid = this.drag.grid;
    this.drag.end();
    if (!b || !mins.length) { this.updateGhost(); return; }
    const ok = await this.run(() => api.editPlace(grid, mins.map((min) => ({
      typeId: b.typeId, subtypeId: b.subtypeId, min, orientation: this.orientation, colorMask: this.newColor,
    })), this.symmetric), grid, false);
    if (ok) { this.ev.onPlaced(b); this.ev.onStatus(t("dragPlace.done", { n: mins.length }), "ok"); }
    this.updateGhost();
  }

  /** Esc: laufenden Zug abbrechen, sonst wie gehabt */
  override cancel(): void {
    if (this.drag.active) {
      this.drag.end();
      this.ev.onStatus(t("dragPlace.cancelled"), "hint");
      this.updateGhost();
      return;
    }
    // Esc beendet zuerst das Verschiebe-Werkzeug, erst dann wird die Auswahl geleert
    if (this.moveTool && this.mode === "select") {
      this.toggleMoveTool(false);
      return;
    }
    super.cancel();
  }

  protected pointerMove(e: PointerEvent): void {
    this.mouse = { x: e.clientX, y: e.clientY };
    if (this.drag.active) {
      if (this.drag.move(e.clientX, e.clientY)) this.showDrag();
      return;
    }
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
      this.hoverChanged(null);
      this.lastHit = this.pickAt(e.clientX, e.clientY);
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
        const hit = this.viewport.pick(clientX, clientY);
        if (this.moveTool) this.viewport.canvas.style.cursor = this.viewport.pickMoveHandle(clientX, clientY, true) === null ? "" : "grab";
        this.hoverChanged(hit);
        this.ev.onHover(hit);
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
  protected async rightClick(e: PointerEvent): Promise<void> {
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
    openEditorMenu(this, e, hit);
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

  async endGrab(apply: boolean): Promise<void> {
    const r = this.grab.end(apply);
    this.ev.onStatus(apply && r ? "" : t("editor.grabCancelled"), "hint");
    if (r) await this.moveBlocks(r.grid, r.blocks, r.offset);
    else this.updateMoveHandles();
  }

  protected async pointerUp(e: PointerEvent): Promise<void> {
    if (e.button === 2) return this.rightClick(e);
    if (e.button === 0 && this.drag.active) return this.endDrag();
    if (e.button === 0 && this.handleDrag) {
      this.handleDrag = false;
      if (this.grab.active) await this.endGrab(true);
      return;
    }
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
    const p = this.preview(this.pickAt(e.clientX, e.clientY));
    const loose = this.freeAxis !== null;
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
      // vorhandene Blöcke im Weg: nach Rückfrage überschreiben (Phase 46)
      if (p.overwrite && !(await confirmOverwrite(p.overwrite))) {
        this.ev.onStatus(t("overwrite.cancelled"), "hint");
        return;
      }
      const ok = await this.run(() => api.editPaste(p.grid, p.min, p.rot, this.symmetric, p.overwrite > 0, loose), p.grid, false);
      // frei gesetzt: hält noch nirgends, mit den Pfeilen ansetzen (Phase 46)
      if (ok && loose) this.ev.onStatus(t("loose.pasted", { key: short("grab") }), "hint");
    }
    this.lastHit = this.pickAt(e.clientX, e.clientY);
    this.updateGhost();
  }

  /** Pipette (Phase 43): Block mit seiner Drehung in die Hand nehmen (danach Platzieren) */
  pickBlockAt(grid: number, block: number): boolean {
    const g = this.bp?.grids[grid];
    const def = g ? this.bp!.defs[g.defIndex[block]] : undefined;
    if (!g || !def) return false;
    const name = def.name[lang()] || def.subtypeId;
    if (!this.ev.onPickBlock?.(`${def.typeId}/${def.subtypeId}`)) {
      this.ev.onStatus(t("pipette.unknown", { name }), "error");
      return false;
    }
    // Reihenfolge der Richtungsnummern wie in viewport/models.ts
    const dirs: Dir6[] = ["Forward", "Backward", "Left", "Right", "Up", "Down"];
    const [f, u] = [dirs[g.orient[block * 2]], dirs[g.orient[block * 2 + 1]]];
    if (f && u) this.orientation = { forward: f, up: u };
    this.ev.onStatus(t("pipette.done", { name }), "hint");
    this.ev.onChange();
    return true;
  }

  /** Pipette über die Taste: Block unter der Maus */
  pickBlockAtMouse(): boolean {
    const hit = this.viewport.pick(this.mouse.x, this.mouse.y);
    if (!hit || hit.block === null) return false;
    return this.pickBlockAt(hit.grid, hit.block);
  }

  handleKey(e: KeyboardEvent): boolean {
    return editorKey(this, e);
  }
}
