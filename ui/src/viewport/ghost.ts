// Platzier-Vorschau (Phase 9/14): Umriss der Zellen (grün = möglich, rot = nicht), echtes Modell am ersten Kasten
// (weitere Kästen = Spiegelkopien), Flammen-Schadensbereich, Rad einer Radaufhängung, Montageflächen.
import * as THREE from "three";
import type { GridView } from "../api";
import type { Vec3 } from "../editor/orient";
import { blockMatrix, capsuleMesh, flameCapsules, loadModel } from "./models";
import { upLabelText, upMark, uprightness } from "./up-mark";

export interface GhostBox { min: Vec3; size: Vec3 }

/** grün = möglich, rot = nicht möglich, orange = überschreibt vorhandene Blöcke (Phase 46) */
export type GhostState = boolean | "overwrite";

/** `alive()` = Vorschau noch aktuell (Modelle laden nachträglich); `showMark`: Markierung „richtig herum?“ an Radaufhängungen */
export function fillGhost(ghost: THREE.Group, gridMatrix: THREE.Matrix4, g: GridView, boxes: GhostBox[], valid: GhostState, showModel: boolean,
  model: { key: string; forward: number; up: number } | undefined, wheel: { key: string; center: Vec3 } | null | undefined,
  mounts: Array<{ lo: Vec3; hi: Vec3 }> | undefined, showMark: boolean, alive: () => boolean): void {
  const color = valid === "overwrite" ? 0xf0a040 : valid ? 0x6fcf8f : 0xef6b6b;
  const fill = new THREE.MeshBasicMaterial({ color, transparent: true, opacity: showModel ? 0.12 : 0.35, depthWrite: false });
  const line = new THREE.LineBasicMaterial({ color });
  const geom = new THREE.BoxGeometry(1, 1, 1);
  const edges = new THREE.EdgesGeometry(geom);
  ghost.matrixAutoUpdate = false;
  ghost.matrix.copy(gridMatrix);
  for (const b of boxes) {
    const center = b.min.map((m, k) => (m + (b.size[k] - 1) / 2) * g.cellM) as Vec3;
    const scale = b.size.map((s) => s * g.cellM) as Vec3;
    for (const obj of [new THREE.Mesh(geom, fill), new THREE.LineSegments(edges, line)]) {
      obj.position.set(...center);
      obj.scale.set(...scale);
      ghost.add(obj);
    }
  }
  // Montageflächen (Phase 14): Zelle i reicht von i bis i + 1, in Metern (i − ½) · Zellgröße
  if (mounts?.length) {
    const mmat = new THREE.MeshBasicMaterial({ color: 0x3fe07a, transparent: true, opacity: 0.55, depthWrite: false, side: THREE.DoubleSide });
    for (const m of mounts) {
      const lo = m.lo.map((v) => (v - 0.5) * g.cellM);
      const hi = m.hi.map((v) => (v - 0.5) * g.cellM);
      const size = lo.map((v, k) => Math.max(hi[k] - v, 0.03));
      const plate = new THREE.Mesh(geom, mmat);
      plate.position.set((lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2);
      plate.scale.set(size[0], size[1], size[2]);
      plate.renderOrder = 2;
      ghost.add(plate);
    }
  }
  // Radaufhängung: Markierung „richtig herum?“ am Block selbst (Spiegelkopien richtet erst der Kern nach den Spielregeln aus)
  if (showMark && wheel !== undefined && model && boxes[0]) {
    const b0 = boxes[0];
    const center = b0.min.map((m, k) => (m + (b0.size[k] - 1) / 2) * g.cellM) as Vec3;
    const st = uprightness(model.forward, gridMatrix);
    ghost.add(upMark(center, st, upLabelText({ 1: 0, 0: 0, [-1]: 0, [st]: 1 } as Record<1 | 0 | -1, number>)));
  }
  ghost.updateMatrixWorld(true);
  if (!showModel || !model) return;
  const b = boxes[0];
  const center = b.min.map((m, k) => (m + (b.size[k] - 1) / 2) * g.cellM) as Vec3;
  void loadModel(model!.key).then((data) => {
    if (!data || !alive()) return;
    const m = blockMatrix(model!.forward, model!.up, center, data.offset);
    const mat = new THREE.MeshStandardMaterial({ color, transparent: true, opacity: 0.55, depthWrite: false, roughness: 0.6, emissive: color, emissiveIntensity: 0.25 });
    const mesh = new THREE.Mesh(data.geometry, mat);
    mesh.matrixAutoUpdate = false;
    mesh.matrix.copy(m);
    ghost.add(mesh);
    for (const c of flameCapsules(data)) {
      const fl = capsuleMesh(c, 0xff7a2a);
      fl.applyMatrix4(m);
      ghost.add(fl);
    }
    ghost.updateMatrixWorld(true);
    if (!wheel) return;
    void loadModel(wheel.key).then((w) => {
      if (!w || !alive()) return;
      const c = wheel.center.map((v, k) => v + b.min[k] * g.cellM) as Vec3;
      const wm = new THREE.Mesh(w.geometry, mat);
      wm.matrixAutoUpdate = false;
      wm.matrix.copy(blockMatrix(model!.forward, model!.up, c, w.offset));
      ghost.add(wm);
      ghost.updateMatrixWorld(true);
    });
  });
}

/** höchstens so viele Modelle im Einfüge-Geist, darüber nur Umrisse (die Vorschau folgt der Maus) */
export const PASTE_MODEL_LIMIT = 300;

/** Einfüge-Geist (Phase 46): echtes Modell je Block der Kopie, `models[i]` gehört zu `boxes[i]` */
export function addPasteModels(ghost: THREE.Group, g: GridView, boxes: GhostBox[], models: Array<{ key: string; forward: number; up: number }>,
  valid: GhostState, alive: () => boolean): void {
  if (models.length > PASTE_MODEL_LIMIT) return;
  const color = valid === "overwrite" ? 0xf0a040 : valid ? 0x6fcf8f : 0xef6b6b;
  const mat = new THREE.MeshStandardMaterial({ color, transparent: true, opacity: 0.55, depthWrite: false, roughness: 0.6, emissive: color, emissiveIntensity: 0.25 });
  models.forEach((md, i) => {
    const b = boxes[i];
    if (!b) return;
    const center = b.min.map((m, k) => (m + (b.size[k] - 1) / 2) * g.cellM) as Vec3;
    void loadModel(md.key).then((data) => {
      if (!data || !alive()) return;
      const mesh = new THREE.Mesh(data.geometry, mat);
      mesh.matrixAutoUpdate = false;
      mesh.matrix.copy(blockMatrix(md.forward, md.up, center, data.offset));
      ghost.add(mesh);
      ghost.updateMatrixWorld(true);
    });
  });
}
