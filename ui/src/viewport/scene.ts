// 3D-Ansicht: Platzhalterquader je Block (InstancedMesh je Grid), Kamera wie in Blender. Teile in eigenen Dateien:
// Kern in scene-core.ts, Kamera und Picken in scene-camera.ts, hier die Anzeigen. Weitere Teile:
// Achsenanzeige (gizmo), Platzier-Vorschau (ghost), Spiegelebenen (sym-planes), Schnitt (cut), Export-Rand (snapshot).
//
// Koordinaten wie im Spiel: rechtshändig, Y oben, vorne = −Z (wie Three.js). Ein Grid liegt laut
// <PositionAndOrientation> mit rechts = vorne × oben, oben, hinten = −vorne. Alle Grids werden relativ
// zum ersten Grid gezeigt, damit Subgrids an Rotoren/Kolben richtig sitzen.
//
// Kamera (Blender): mittlere Maustaste drehen, Umschalt + mittlere verschieben, Rad zoomen,
// Alt + linke drehen (ohne mittlere Taste). Rechte Taste öffnet das Kontextmenü (Editor). Ziffernblock 1/3/7 Ansichten (Strg = Gegenseite),
// Ziffernblock , oder Punkt = Auswahl zentrieren, Pos1 = alles zeigen.
import * as THREE from "three";
import { blockMatrix } from "./models";
import { addPasteModels, fillGhost, PASTE_MODEL_LIMIT, type GhostBox, type GhostState } from "./ghost";
import { clearMarks, upLabelText, upMark, uprightness } from "./up-mark";
import { MoveHandles } from "./move-handles";
import { cropWhite } from "./snapshot";
import { symmetryPlane } from "./sym-planes";
import { buildDocks, type DockMark } from "./docks";
import type { BlockArea, OpenedBlueprint, SymPlane } from "../api";
import type { Vec3 } from "../editor/orient";
import { FADE_COLOR, FADE_LIGHT } from "./scene-core";
import { ViewportCamera } from "./scene-camera";

export type { Hit } from "./scene-core";
export type { GhostBox, GhostState } from "./ghost";

/** Farbe je Wirkbereich (eigene Wahl; Texte in blockset.area.*) */
const AREA_COLORS: Record<string, number> = {
  sensor: 0x3fb6e0, safeZone: 0xf0a830, drill: 0xe05a4f, antenna: 0x9b87f5, beacon: 0x9b87f5,
  oreDetector: 0xd9b44a, gravity: 0x4fd1a5, gravitySphere: 0x4fd1a5, turret: 0xff6b9a,
};

export class Viewport extends ViewportCamera {
  /** Ausrichtung des Blocks im aktuellen Bauschritt zeigen (null = aus). Richtungsindex wie `GridView.orient`. */
  setStepArrows(v: { grid: number; block: number } | null): void {
    this.stepArrows.clear();
    const mesh = v && this.meshes[v.grid];
    const g = v && this.grids[v.grid];
    if (!v || !mesh || !g || v.block >= g.blockCount) return;
    const DIRV = [[0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0], [0, 1, 0], [0, -1, 0]];
    const b = g.boxes;
    const c = new THREE.Vector3(b[v.block * 6], b[v.block * 6 + 1], b[v.block * 6 + 2]);
    const len = Math.max(b[v.block * 6 + 3], b[v.block * 6 + 4], b[v.block * 6 + 5]) / 2 + g.cellM;
    this.stepArrows.matrixAutoUpdate = false;
    this.stepArrows.matrix.copy(mesh.matrix);
    for (const [k, color] of [[0, 0x4f8fe0], [1, 0x6fcf8f]] as const) {
      const d = DIRV[g.orient[v.block * 2 + k]] ?? DIRV[0];
      const arrow = new THREE.ArrowHelper(new THREE.Vector3(d[0], d[1], d[2]), c, len, color, len * 0.3, len * 0.18);
      (arrow.line.material as THREE.Material).depthTest = false;
      (arrow.cone.material as THREE.Material).depthTest = false;
      arrow.renderOrder = 3;
      this.stepArrows.add(arrow);
    }
    this.stepArrows.updateMatrixWorld(true);
  }

  /** Wirkbereich eines Blocks zeigen (null = aus): Quader bzw. Kugel in Blockkoordinaten, auf der Blockmitte */
  setArea(v: { grid: number; block: number; area: BlockArea } | null): void {
    for (const c of this.areaGroup.children) c.traverse((o) => { if (o instanceof THREE.Mesh || o instanceof THREE.LineSegments) { o.geometry.dispose(); (o.material as THREE.Material).dispose(); } });
    this.areaGroup.clear();
    const mesh = v && this.meshes[v.grid];
    const g = v && this.grids[v.grid];
    if (!v || !mesh || !g || v.block >= g.blockCount) return;
    const b = g.boxes;
    const center: [number, number, number] = [b[v.block * 6], b[v.block * 6 + 1], b[v.block * 6 + 2]];
    const color = AREA_COLORS[v.area.kind] ?? 0xf0a830;
    const a = v.area;
    const geo = a.shape === "sphere" ? new THREE.SphereGeometry(a.radius, 48, 24) : new THREE.BoxGeometry(a.max[0] - a.min[0], a.max[1] - a.min[1], a.max[2] - a.min[2]);
    const fill = new THREE.Mesh(geo, new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.1, depthWrite: false, side: THREE.DoubleSide }));
    const edges = new THREE.LineSegments(a.shape === "sphere" ? new THREE.WireframeGeometry(new THREE.SphereGeometry(a.radius, 24, 12)) : new THREE.EdgesGeometry(geo),
      new THREE.LineBasicMaterial({ color, transparent: true, opacity: a.shape === "sphere" ? 0.25 : 0.8 }));
    const local = new THREE.Group();
    if (a.shape === "box") local.position.set((a.min[0] + a.max[0]) / 2, (a.min[1] + a.max[1]) / 2, (a.min[2] + a.max[2]) / 2);
    else local.position.set(...a.center);
    local.add(fill, edges);
    // Bohrer: Abbau ohne Einsammeln (Rechtsklick) – größere, blasse Kugel
    if (a.radiusDiscard) {
      local.add(new THREE.Mesh(new THREE.SphereGeometry(a.radiusDiscard, 40, 20), new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.05, depthWrite: false, side: THREE.DoubleSide })),
        new THREE.LineSegments(new THREE.WireframeGeometry(new THREE.SphereGeometry(a.radiusDiscard, 20, 10)), new THREE.LineBasicMaterial({ color, transparent: true, opacity: 0.18 })));
    }
    // zweite Kugel (Bohrer: Erkennungsbereich) nur als feines Gitter
    if (a.second) {
      const [c, r] = a.second;
      const wire = new THREE.LineSegments(new THREE.WireframeGeometry(new THREE.SphereGeometry(r, 20, 10)), new THREE.LineBasicMaterial({ color: 0xf0d060, transparent: true, opacity: 0.35 }));
      wire.position.set(c[0] - local.position.x, c[1] - local.position.y, c[2] - local.position.z);
      local.add(wire);
    }
    this.areaGroup.matrixAutoUpdate = false;
    this.areaGroup.matrix.copy(mesh.matrix).multiply(blockMatrix(g.orient[v.block * 2], g.orient[v.block * 2 + 1], center, null));
    this.areaGroup.add(local);
    this.areaGroup.updateMatrixWorld(true);
  }

  /** Bild der aktuellen Ansicht (für den Export): heller Grund, gebaute Blöcke hell, leerer Rand abgeschnitten. */
  /** aktuelle Ansicht als Bild (für das Vorschaubild, normale Farben) */
  viewCanvas(): HTMLCanvasElement {
    // Hilfen (Gitter, Rahmen, Vorschau, Markierungen) nicht ins Bild
    const helpers: THREE.Object3D[] = [this.ghost, this.overlay, this.dockGroup, this.physGroup, this.symGroup, this.symPreview,
      this.cutGroup, this.stepArrows, this.areaGroup, this.frameGroup, this.heading.group, ...(this.ground ? [this.ground] : [])];
    const was = helpers.map((o) => o.visible);
    helpers.forEach((o) => { o.visible = false; });
    this.renderer.render(this.scene, this.activeCamera());
    helpers.forEach((o, i) => { o.visible = was[i]; });
    const src = this.renderer.domElement;
    const c = document.createElement("canvas");
    c.width = src.width;
    c.height = src.height;
    c.getContext("2d")!.drawImage(src, 0, 0); // direkt nach dem Rendern, sonst ist der Puffer leer
    return c;
  }

  snapshot(): string {
    this.renderer.setClearColor(0xffffff);
    const groundVisible = this.ground?.visible ?? false;
    if (this.ground) this.ground.visible = false;
    this.fadeColor = FADE_LIGHT;
    this.applySelectionColors();
    // doppelte Auflösung für den Druck
    const ratio = this.renderer.getPixelRatio();
    this.renderer.setPixelRatio(Math.max(2, ratio));
    this.renderer.render(this.scene, this.activeCamera());
    const src = this.renderer.domElement;
    const full = document.createElement("canvas");
    full.width = src.width;
    full.height = src.height;
    const ctx = full.getContext("2d")!;
    ctx.drawImage(src, 0, 0); // direkt nach dem Rendern, sonst ist der Puffer leer
    this.renderer.setPixelRatio(ratio);
    this.renderer.setClearColor(0x07111b);
    if (this.ground) this.ground.visible = groundVisible;
    this.fadeColor = FADE_COLOR;
    this.applySelectionColors();
    return cropWhite(full);
  }

  /**
   * Vorschau im Grid: Umriss der Zellen; grün = möglich, rot = nicht möglich. Mit `model` (ein einzelner Block)
   * zusätzlich das echte Modell in seiner Ausrichtung und bei Triebwerken der Schadensbereich der Flamme.
   */
  /** `wheel`: Rad einer Radaufhängung (Mitte relativ zur Zelle `min` des Blocks, gleiche Ausrichtung). */
  setGhost(grid: number | null, boxes: GhostBox[], valid: GhostState, model?: { key: string; forward: number; up: number }, wheel?: { key: string; center: Vec3 } | null,
    mounts?: Array<{ lo: Vec3; hi: Vec3 }>, pasteModels?: Array<{ key: string; forward: number; up: number }>): void {
    const token = ++this.ghostToken;
    clearMarks(this.ghost);
    if (grid === null || !this.meshes[grid]) return;
    const alive = () => token === this.ghostToken;
    const paste = this.modelsOn && !!pasteModels?.length && pasteModels.length <= PASTE_MODEL_LIMIT;
    fillGhost(this.ghost, this.meshes[grid].matrix, this.grids[grid], boxes, valid, (!!model || paste) && this.modelsOn, model, wheel, mounts, this.upMarksOn, alive);
    if (paste) addPasteModels(this.ghost, this.grids[grid], boxes, pasteModels!, valid, alive);
  }

  /** Flammen aller Triebwerke zeigen (Schadensbereich bei Volllast). */
  setFlames(on: boolean): void {
    this.flamesOn = on;
    this.models.setFlames(on, this.bp);
  }

  get flamesEnabled(): boolean {
    return this.flamesOn;
  }

  /** Physik-Overlay setzen (null = aus); `group` liegt in Koordinaten von Grid 0. */
  setPhysOverlay(group: THREE.Group | null): void {
    this.physGroup.clear();
    if (!group || !this.meshes[0]) return;
    this.physGroup.matrixAutoUpdate = false;
    this.physGroup.matrix.copy(this.meshes[0].matrix);
    this.physGroup.add(group);
    this.physGroup.updateMatrixWorld(true);
  }

  /** Spiegelebenen aller Grids zeigen (null = aus). Farben X rot, Y grün, Z blau; Fläche etwas größer als das Grid. */
  setSymmetryPlanes(bp: OpenedBlueprint | null): void {
    this.symGroup.clear();
    if (!bp) return;
    bp.grids.forEach((g, gi) => {
      g.symmetry?.forEach((p, axis) => { if (p && this.meshes[gi]) this.symGroup.add(symmetryPlane(g, this.meshes[gi].matrix, axis, p, false)); });
    });
  }

  /** Vorschau einer Spiegelebene beim Setzen per Klick (null = aus) */
  setSymmetryPreview(v: { bp: OpenedBlueprint; grid: number; axis: number; plane: SymPlane } | null): void {
    this.symPreview.clear();
    if (v && this.meshes[v.grid] && v.bp.grids[v.grid]) this.symPreview.add(symmetryPlane(v.bp.grids[v.grid], this.meshes[v.grid].matrix, v.axis, v.plane, true));
  }

  /** Zellen eines Grids farbig markieren (null = Markierung aus). */
  setOverlay(grid: number | null, cells: Vec3[], color: number): void {
    this.overlay.clear();
    if (grid === null || !this.meshes[grid] || !cells.length) return;
    const cm = this.grids[grid].cellM;
    const geom = new THREE.BoxGeometry(cm * 0.96, cm * 0.96, cm * 0.96);
    const mesh = new THREE.InstancedMesh(geom, new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.4, depthWrite: false, depthTest: false }), cells.length);
    mesh.renderOrder = 10; // durch den Rumpf sichtbar
    const m = new THREE.Matrix4();
    cells.forEach((c, i) => mesh.setMatrixAt(i, m.makeTranslation(c[0] * cm, c[1] * cm, c[2] * cm)));
    this.overlay.matrixAutoUpdate = false;
    this.overlay.matrix.copy(this.meshes[grid].matrix);
    this.overlay.add(mesh);
    this.overlay.updateMatrixWorld(true);
  }

  /** Andockpunkte zeigen (Phase 24; leer = aus) */
  setDocks(grid: number | null, marks: DockMark[]): void {
    this.dockGroup.clear();
    if (grid === null || !this.meshes[grid] || !marks.length) return;
    this.dockGroup.matrixAutoUpdate = false;
    this.dockGroup.matrix.copy(this.meshes[grid].matrix);
    this.dockGroup.add(buildDocks(marks, this.grids[grid].cellM));
    this.dockGroup.updateMatrixWorld(true);
  }

  private upMarks = new THREE.Group();
  private upMarksOn = true;
  private lastUpMarks: Array<[number, number]> = [];

  /** Markierung „richtig herum?“ an Radaufhängungen ein/aus (manche Bauten brauchen sie verkehrt herum) */
  get upMarksEnabled(): boolean {
    return this.upMarksOn;
  }

  setUpMarksEnabled(on: boolean): void {
    this.upMarksOn = on;
    this.setUpMarks(this.lastUpMarks);
  }

  /** Markierung „richtig herum?“ an Radaufhängungen [grid, block]; Text (Zusammenfassung) nur am ersten Eintrag */
  setUpMarks(list: Array<[number, number]>): void {
    this.lastUpMarks = list;
    clearMarks(this.upMarks);
    if (!this.upMarks.parent) this.scene.add(this.upMarks);
    if (!this.upMarksOn) return;
    const items = list.flatMap(([gi, i]) => {
      const g = this.grids[gi], mesh = this.meshes[gi];
      if (!g || !mesh || i >= g.blockCount) return [];
      const fwd = g.orient[i * 2];
      return [{ g, mesh, i, fwd, st: uprightness(fwd, mesh.matrix) }];
    });
    const counts: Record<1 | 0 | -1, number> = { 1: 0, 0: 0, [-1]: 0 } as Record<1 | 0 | -1, number>;
    for (const it of items) counts[it.st]++;
    const label = items.length ? upLabelText(counts) : null;
    items.forEach(({ g, mesh, i, st }, n) => {
      const c = g.cells.slice(i * 6, i * 6 + 6);
      const center = [0, 1, 2].map((k) => (c[k] + (c[k + 3] - 1) / 2) * g.cellM) as Vec3;
      const holder = new THREE.Group();
      holder.matrixAutoUpdate = false;
      holder.matrix.copy(mesh.matrix);
      holder.add(upMark(center, st, n === 0 ? label : null));
      this.upMarks.add(holder);
    });
    this.upMarks.updateMatrixWorld(true);
  }

  /** Für Tests: Blockmitte auf dem Bildschirm in % der Ansicht (null = nicht im Bild) */
  blockScreenPct(gi: number, i: number): [number, number] | null {
    const c = this.blockWorldCenter(gi, i);
    if (!c) return null;
    // bewusst die Perspektiv-Kamera wie bisher: die Abläufe (z. B. aufhängung) zielen damit auf das gewünschte Rad
    return this.screenPct(new THREE.Vector3(...c), this.camera);
  }

  private screenPct(world: THREE.Vector3, cam: THREE.Camera = this.activeCamera()): [number, number] | null {
    const v = world.project(cam);
    if (Math.abs(v.x) > 1 || Math.abs(v.y) > 1 || v.z > 1) return null;
    return [(v.x + 1) * 50, (1 - v.y) * 50];
  }

  /** Für Tests: Griff des Verschiebe-Pfeils einer Achse auf dem Bildschirm in % (null = keiner sichtbar) */
  moveHandleScreenPct(axis: 0 | 1 | 2): [number, number] | null {
    const w = this.moveHandles?.gripWorld(axis);
    return w ? this.screenPct(w) : null;
  }

  /** Blockmitte in Weltkoordinaten (null = gibt es nicht) */
  blockWorldCenter(gi: number, i: number): Vec3 | null {
    const g = this.grids[gi], mesh = this.meshes[gi];
    if (!g || !mesh || i >= g.blockCount) return null;
    const v = new THREE.Vector3(g.boxes[i * 6], g.boxes[i * 6 + 1], g.boxes[i * 6 + 2]).applyMatrix4(mesh.matrix);
    return [v.x, v.y, v.z];
  }

  private moveHandles: MoveHandles | null = null;

  /** Verschiebe-Pfeile (Phase 46) an der Auswahl [grid, block] eines Grids; leer = ausblenden */
  setMoveHandles(grid: number | null, blocks: number[]): void {
    this.moveHandles ??= new MoveHandles(this.scene);
    const g = grid === null ? undefined : this.grids[grid];
    const mesh = grid === null ? undefined : this.meshes[grid];
    if (!g || !mesh || !blocks.length) { this.moveHandles.set(null, [0, 0, 0], 1); return; }
    const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
    for (const b of blocks) for (let k = 0; k < 3; k++) {
      lo[k] = Math.min(lo[k], g.cells[b * 6 + k]);
      hi[k] = Math.max(hi[k], g.cells[b * 6 + k] + g.cells[b * 6 + 3 + k] - 1);
    }
    const center = [0, 1, 2].map((k) => ((lo[k] + hi[k]) / 2) * g.cellM) as Vec3;
    const span = Math.max(...[0, 1, 2].map((k) => hi[k] - lo[k] + 1)) * g.cellM;
    this.moveHandles.set(mesh.matrix, center, span / 2 + 2 * g.cellM);
  }

  /** Verschiebe-Pfeil unter der Maus (Achse) oder null; `hover`: hervorheben */
  pickMoveHandle(clientX: number, clientY: number, hover = false): 0 | 1 | 2 | null {
    if (!this.moveHandles?.visible) return null;
    const ray = new THREE.Raycaster();
    ray.setFromCamera(this.ndc(clientX, clientY), this.activeCamera());
    const k = this.moveHandles.pick(ray);
    if (hover) this.moveHandles.setHover(k);
    return k;
  }
}
