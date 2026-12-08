// Editor, Modi und Vorschau: Platzieren, Einfügen (auch Bausteine mit Andockpunkten), Malen; Vorschau im Grid,
// Montagepunkt-Prüfung und Räder der Vorschau.
import { api, type ClipInfo, type Dock } from "../api";
import type { GhostBox, Hit } from "../viewport/scene";
import { apply, IDENTITY, mul, rotatedSize, type Mat3, type Vec3 } from "./orient";
import { mirrorBoxes } from "./symmetry";
import { alignRotation, anchorMin, pasteBoxes, rotatedCell, rotatedDock, shipDocks } from "./dock-align";
import { EditorCore, type PaletteBlock } from "./editor-core";
import { t } from "../i18n";

export abstract class EditorPreview extends EditorCore {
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

  /** Baustein einsetzen: Zwischenablage ist schon geladen (api.modulePick) */
  startModule(name: string, clip: ClipInfo, docks: Dock[]): void {
    this.clip = clip;
    this.clipDocks = docks;
    this.clipName = name;
    this.dockIndex = 0;
    this.docking = true;
    void this.startPaste();
  }

  /** nächster Andockpunkt (Tab): dreht den Baustein so, dass dieser Punkt gegen die Fläche unter der Maus zeigt */
  nextDock(step = 1): void {
    if (!this.clipDocks.length) return;
    this.dockIndex = (this.dockIndex + step + this.clipDocks.length) % this.clipDocks.length;
    this.docking = true;
    const hit = this.lastHit;
    if (hit) {
      const n: Vec3 = [-hit.normal[0], -hit.normal[1], -hit.normal[2]];
      this.pasteRot = mul(alignRotation(apply(this.pasteRot, this.clipDocks[this.dockIndex].dir), n), this.pasteRot);
    }
    this.updateGhost();
    this.ev.onChange();
  }

  /** Einfügen (Phase 45): Kopie bzw. Baustein links ↔ rechts spiegeln, quer zur Blickrichtung. Varianten (links/rechts)
   *  und Ausrichtung tauscht der Kern wie beim Spiegeln der Auswahl. false = nicht im Einfügen-Modus. */
  mirrorClip(): boolean {
    if (this.mode !== "paste" || !this.clip) return false;
    const grid = this.lastHit?.grid ?? 0;
    const side = this.viewport.facingAxis(grid) === 0 ? 2 : 0; // waagrechte Achse quer zur Kamera
    // Achse der Kopie, die nach dem Drehen auf `side` liegt
    const k = [0, 1, 2].find((a) => apply(this.pasteRot, [0, 1, 2].map((j) => (j === a ? 1 : 0)) as Vec3)[side] !== 0) ?? 0;
    const old = this.clip.size;
    void api.editClipMirror(k).then((clip) => {
      this.clip = clip;
      this.clipDocks = this.clipDocks.map((d) => ({
        cell: d.cell.map((v, j) => (j === k ? old[k] - 1 - v : v)) as Vec3,
        dir: d.dir.map((v, j) => (j === k ? -v : v)) as Vec3,
      }));
      this.updateGhost();
      this.ev.onStatus(t("mirror.pasteDone"), "hint");
      this.ev.onChange();
    }).catch((e) => this.ev.onStatus(this.ev.describeError(String(e)), "error"));
    return true;
  }

  /** Andocken an/aus: aus = Baustein frei an die Fläche setzen */
  toggleDocking(): void {
    this.docking = !this.docking;
    this.updateGhost();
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
      this.showDocks();
      this.ev.onChange();
    } else {
      this.clearSelection();
    }
  }

  // ---------- Vorschau ----------

  protected cellsOf(grid: number): Map<string, number> {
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

  protected pasteBoxes(rot: Mat3 = this.pasteRot): { boxes: GhostBox[]; size: Vec3; lo: Vec3 } {
    return pasteBoxes(this.clip!, rot);
  }

  /** Andockpunkt für die Fläche: Die Drehung (R/F/V) bleibt, angedockt wird ein Punkt, der damit gegen die Fläche
   *  zeigt – der aktive, sonst der erste passende (wird dann aktiv). Keiner passt oder Andocken aus: null (frei). */
  protected dockFor(hit: Hit): number | null {
    if (!this.docking || !this.clipDocks.length) return null;
    const n: Vec3 = [-hit.normal[0], -hit.normal[1], -hit.normal[2]];
    const faces = (d: Dock) => apply(this.pasteRot, d.dir).every((v, k) => v === n[k]);
    if (this.clipDocks[this.dockIndex] && faces(this.clipDocks[this.dockIndex])) return this.dockIndex;
    const i = this.clipDocks.findIndex(faces);
    if (i < 0) return null;
    this.dockIndex = i;
    return i;
  }

  /** Was würde ein Klick jetzt tun? Gibt Grid, Boxen, Gültigkeit und ggf. Grund zurück. */
  protected preview(hit: Hit | null): { grid: number; boxes: GhostBox[]; min: Vec3; valid: boolean; reason: string | null; rot: Mat3 } | null {
    if (!hit || !this.bp) return null;
    const g = this.bp.grids[hit.grid];
    let boxes: GhostBox[];
    let groupSize: Vec3;
    let reason: string | null = null;
    let rot = this.pasteRot;
    let docked: Vec3 | null = null;
    if (this.mode === "place" && this.placeBlock) {
      const s = rotatedSize(this.orientation, this.placeBlock.size);
      boxes = [{ min: [0, 0, 0], size: s }];
      groupSize = s;
      if (this.placeBlock.gridSize !== g.gridSize) reason = "grid-size";
      else if (this.placeBlock.locked) reason = "locked";
    } else if (this.mode === "paste" && this.clip) {
      const pb = this.pasteBoxes(rot);
      boxes = pb.boxes;
      groupSize = pb.size;
      if (this.clip.gridSize !== g.gridSize) reason = "grid-size";
      const di = this.dockFor(hit);
      const changed = this.dockActive !== (di !== null);
      this.dockActive = di !== null;
      if (changed) queueMicrotask(() => this.ev.onChange());
      const d = di === null ? null : this.clipDocks[di];
      if (d) {
        // Andockpunkt in die Zelle vor der getroffenen Fläche
        const c = rotatedCell(d.cell, this.clip.size, rot, pb.lo);
        docked = [0, 1, 2].map((k) => hit.cell[k] + hit.normal[k] - c[k]) as Vec3;
      }
    } else {
      return null;
    }
    const min = docked ?? anchorMin(hit, groupSize);
    const abs = boxes.map((b) => ({ min: b.min.map((v, k) => v + min[k]) as Vec3, size: b.size }));
    if (!reason) {
      const cells = this.cellsOf(hit.grid);
      outer: for (const b of abs)
        for (let x = b.min[0]; x < b.min[0] + b.size[0]; x++)
          for (let y = b.min[1]; y < b.min[1] + b.size[1]; y++)
            for (let z = b.min[2]; z < b.min[2] + b.size[2]; z++)
              if (cells.has(`${x},${y},${z}`)) { reason = "overlap"; break outer; }
    }
    return { grid: hit.grid, boxes: abs, min, valid: !reason, reason, rot };
  }

  /** Andockpunkte zeigen: beim Einsetzen eines Bausteins die am Schiff und am Baustein, sonst die eigenen */
  showDocks(p: { grid: number; min: Vec3; rot: Mat3 } | null = null): void {
    if (this.mode === "paste" && this.clipDocks.length && this.clip && this.bp) {
      const grid = p?.grid ?? 0;
      let ship = this.shipDockCache.get(grid);
      if (!ship) { ship = shipDocks(this.cellsOf(grid).keys()); this.shipDockCache.set(grid, ship); }
      const marks: Array<Dock & { active?: boolean }> = [...ship];
      if (p) {
        const lo = this.pasteBoxes(p.rot).lo;
        this.clipDocks.forEach((d, i) => {
          const r = rotatedDock(d, this.clip!.size, p.rot, lo);
          marks.push({ cell: [0, 1, 2].map((k) => r.cell[k] + p.min[k]) as Vec3, dir: r.dir, active: this.dockActive && i === this.dockIndex });
        });
      }
      this.viewport.setDocks(grid, marks);
    } else {
      this.viewport.setDocks(this.ownDocks.length && this.bp ? 0 : null, this.ownDocks);
    }
  }

  protected updateGhost(): void {
    const p = this.preview(this.lastHit);
    this.showDocks(p);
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

  /** Einstellung „Montagepunkte prüfen“ geändert oder Blaupause verändert: Vorschau neu prüfen */
  mountsChanged(): void {
    this.mountCache.clear();
    this.updateGhost();
  }

  protected mountCheck(grid: number, min: Vec3): { attached: boolean; mounts: Array<{ lo: Vec3; hi: Vec3 }> } | null {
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
  protected wheels = new Map<string, { key: string; center: Vec3 } | null>();
  protected wheelFor(typeId: string, subtypeId: string): { key: string; center: Vec3 } | null {
    const o = { ...this.orientation };
    const k = `${subtypeId}|${o.forward}|${o.up}`;
    if (this.wheels.has(k)) return this.wheels.get(k)!;
    this.wheels.set(k, null);
    void api.wheelPreview(typeId, subtypeId, o).then((w) => { this.wheels.set(k, w); if (w) this.updateGhost(); }).catch(() => {});
    return null;
  }

}
