// Ins Innere schauen (Phase 18): Blöcke jenseits einer Zellreihe ausblenden – nur die Ansicht, die Blaupause bleibt.
// Achsen in Grid-Zellen (x rechts, y oben, z hinten), wie `GridView.cells` (Ecke + gedrehte Größe).
import * as THREE from "three";
import type { GridView } from "../api";

/** above = alles über der Ebene weg, below = alles darunter weg, only = nur diese Ebene */
export type CutMode = "above" | "below" | "only";
export interface Cut {
  grid: number;
  axis: 0 | 1 | 2;
  value: number;
  mode: CutMode;
  /** ausgeblendete Blöcke als durchsichtigen Umriss zeigen */
  ghost: boolean;
}

/**
 * Sinnvoller Bereich der Schnittebene: bei „darüber weg“ von der untersten bis zur obersten Zelle, in der ein Block
 * **beginnt** (so fällt bei jedem Schritt etwas weg), bei „darunter weg“ entsprechend, wo Blöcke **enden**, bei
 * „nur diese Ebene“ der ganze belegte Bereich.
 */
export function cutRange(g: GridView, axis: number, mode: CutMode = "only"): [number, number] {
  let lo = Infinity;
  let hi = -Infinity;
  for (let i = 0; i < g.blockCount; i++) {
    const a = g.cells[i * 6 + axis];
    const b = a + g.cells[i * 6 + 3 + axis] - 1;
    lo = Math.min(lo, mode === "below" ? b : a);
    hi = Math.max(hi, mode === "above" ? a : b);
  }
  return lo <= hi ? [lo, hi] : [0, 0];
}

/** 1 = Block ausgeblendet. Ein Block bleibt sichtbar, solange ein Teil von ihm im sichtbaren Bereich liegt. */
export function cutHidden(g: GridView, cut: Cut): Uint8Array {
  const out = new Uint8Array(g.blockCount);
  const a = cut.axis;
  for (let i = 0; i < g.blockCount; i++) {
    const lo = g.cells[i * 6 + a];
    const hi = lo + g.cells[i * 6 + 3 + a] - 1;
    const hide = cut.mode === "above" ? lo > cut.value : cut.mode === "below" ? hi < cut.value : hi < cut.value || lo > cut.value;
    out[i] = hide ? 1 : 0;
  }
  return out;
}

/** Durchsichtiger Umriss der ausgeblendeten Blöcke (Kanten + leichte Füllung), im Koordinatensystem des Grids. */
export function cutGhost(g: GridView, hidden: Uint8Array, matrix: THREE.Matrix4, color: number): THREE.Group {
  const grp = new THREE.Group();
  grp.matrixAutoUpdate = false;
  grp.matrix.copy(matrix);
  const ids: number[] = [];
  hidden.forEach((h, i) => { if (h) ids.push(i); });
  if (!ids.length) return grp;
  const b = g.boxes;
  // Kanten: 12 Strecken je Quader
  const pos = new Float32Array(ids.length * 24 * 3);
  const corner = (i: number, sx: number, sy: number, sz: number): number[] =>
    [b[i * 6] + sx * b[i * 6 + 3] / 2, b[i * 6 + 1] + sy * b[i * 6 + 4] / 2, b[i * 6 + 2] + sz * b[i * 6 + 5] / 2];
  const edges: Array<[number[], number[]]> = [];
  for (const s of [-1, 1]) for (const t of [-1, 1]) {
    edges.push([[-1, s, t], [1, s, t]], [[s, -1, t], [s, 1, t]], [[s, t, -1], [s, t, 1]]);
  }
  let k = 0;
  for (const i of ids) {
    for (const [p, q] of edges) {
      for (const c of [corner(i, p[0], p[1], p[2]), corner(i, q[0], q[1], q[2])]) { pos[k++] = c[0]; pos[k++] = c[1]; pos[k++] = c[2]; }
    }
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  const lines = new THREE.LineSegments(geo, new THREE.LineBasicMaterial({ color, transparent: true, opacity: 0.28, depthWrite: false }));
  grp.add(lines);
  // leichte Füllung, damit die Form erkennbar bleibt (nicht anklickbar: liegt nicht in den Grid-Meshes)
  const box = new THREE.BoxGeometry(1, 1, 1);
  const fill = new THREE.InstancedMesh(box, new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.05, depthWrite: false }), ids.length);
  const m = new THREE.Matrix4();
  ids.forEach((i, n) => {
    m.compose(new THREE.Vector3(b[i * 6], b[i * 6 + 1], b[i * 6 + 2]), new THREE.Quaternion(), new THREE.Vector3(b[i * 6 + 3], b[i * 6 + 4], b[i * 6 + 5]));
    fill.setMatrixAt(n, m);
  });
  fill.renderOrder = 1;
  grp.add(fill);
  grp.updateMatrixWorld(true);
  return grp;
}
