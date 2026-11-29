// Spiegelebenen (Phase 13) als halbdurchsichtige Fläche mit Rand, etwas größer als das Grid.
import * as THREE from "three";
import type { GridView, SymPlane } from "../api";

/** Fläche einer Spiegelebene im Koordinatensystem des Grids (`matrix` = Lage des Grids) */
export function symmetryPlane(g: GridView, matrix: THREE.Matrix4, axis: number, p: SymPlane, preview: boolean): THREE.Group {
  const colors = [0xe0524f, 0x5fc96b, 0x4f8fe0];
  // Ausdehnung des Grids in Zellen (Zellmitten = Vielfache der Zellgröße)
  const lo = [0, 0, 0], hi = [0, 0, 0];
  if (g.blockCount) {
    lo.fill(Infinity); hi.fill(-Infinity);
    for (let i = 0; i < g.blockCount; i++) for (let k = 0; k < 3; k++) {
      lo[k] = Math.min(lo[k], g.cells[i * 6 + k]);
      hi[k] = Math.max(hi[k], g.cells[i * 6 + k] + g.cells[i * 6 + 3 + k] - 1);
    }
  }
  const pad = 3;
  const span = (k: number) => (hi[k] - lo[k] + 1 + 2 * pad) * g.cellM;
  const mid = (k: number) => ((lo[k] + hi[k]) / 2) * g.cellM;
  // Fläche: Kanten entlang der beiden anderen Achsen
  const [a, b] = [0, 1, 2].filter((k) => k !== axis);
  const pos = ((2 * p.cell - (p.odd ? 1 : 0)) / 2) * g.cellM;
  const corner = (u: number, v: number) => {
    const c = [0, 0, 0];
    c[axis] = pos;
    c[a] = mid(a) + u * span(a) / 2;
    c[b] = mid(b) + v * span(b) / 2;
    return new THREE.Vector3(c[0], c[1], c[2]);
  };
  const pts = [corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1)];
  const geo = new THREE.BufferGeometry().setFromPoints([pts[0], pts[1], pts[2], pts[0], pts[2], pts[3]]);
  const grp = new THREE.Group();
  grp.matrixAutoUpdate = false;
  grp.matrix.copy(matrix);
  grp.add(new THREE.Mesh(geo, new THREE.MeshBasicMaterial({
    color: colors[axis], transparent: true, opacity: preview ? 0.35 : 0.18, side: THREE.DoubleSide, depthWrite: false,
  })));
  const edge = new THREE.LineLoop(new THREE.BufferGeometry().setFromPoints(pts), new THREE.LineBasicMaterial({ color: preview ? 0xffffff : colors[axis] }));
  grp.add(edge);
  grp.updateMatrixWorld(true);
  return grp;
}
