// Andockpunkte der Bausteine (Phase 24): grüne Kugeln auf der Außenfläche der Zelle, aktiver Punkt orange und
// größer, Strich nach außen. Durch den Rumpf sichtbar.
import * as THREE from "three";
import type { Vec3 } from "../editor/orient";

export interface DockMark {
  cell: Vec3;
  dir: Vec3;
  active?: boolean;
}

const GREEN = 0x3fe87a;
const ORANGE = 0xff9a3c;

/** Kugeln und Striche in Grid-Koordinaten (Zellmitte = Zelle · cm) */
export function buildDocks(marks: DockMark[], cm: number): THREE.Group {
  const g = new THREE.Group();
  for (const m of marks) {
    const color = m.active ? ORANGE : GREEN;
    const mat = new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.9, depthTest: false, depthWrite: false });
    const r = cm * (m.active ? 0.22 : 0.15);
    const ball = new THREE.Mesh(new THREE.SphereGeometry(r, 16, 12), mat);
    const at = new THREE.Vector3(...m.cell.map((v, k) => (v + m.dir[k] * 0.5) * cm) as Vec3);
    ball.position.copy(at);
    ball.renderOrder = 12;
    const tip = at.clone().add(new THREE.Vector3(...m.dir).multiplyScalar(cm * 0.6));
    const line = new THREE.Line(new THREE.BufferGeometry().setFromPoints([at, tip]),
      new THREE.LineBasicMaterial({ color, depthTest: false, transparent: true }));
    line.renderOrder = 12;
    g.add(ball, line);
  }
  return g;
}
