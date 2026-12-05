// Ausrichtung der Ansicht (Phase 40): Welche Achsen sind „Welt“? Bisher immer das erste Grid der Datei – bei mehreren
// Grids stand die Blaupause dann oft hochkant. Jetzt: größtes Grid, Cockpit (dessen Blick = vorn, dessen Oben = oben)
// oder wie bisher das erste Grid. Nur die Ansicht dreht sich, die Datei bleibt unverändert. Dazu das Bodenraster unter
// dem gewählten Grid.
import * as THREE from "three";
import type { GridView, OpenedBlueprint, Pose } from "../api";
import { blockMatrix } from "./models";

export type AlignMode = "auto" | "largest" | "cockpit" | "first";
export const ALIGN_MODES: AlignMode[] = ["auto", "largest", "cockpit", "first"];

export function poseMatrix(p: Pose): THREE.Matrix4 {
  const f = new THREE.Vector3(...p.forward).normalize();
  const u = new THREE.Vector3(...p.up).normalize();
  const r = new THREE.Vector3().crossVectors(f, u).normalize();
  return new THREE.Matrix4().makeBasis(r, u, f.clone().negate()).setPosition(...p.position);
}

/** Grid mit dem größten Rauminhalt (Blöcke × Zellgröße³), bei Gleichstand das erste */
export function largestGrid(grids: GridView[]): number {
  let best = 0, size = -1;
  grids.forEach((g, i) => {
    const v = g.blockCount * g.cellM ** 3;
    if (v > size) { best = i; size = v; }
  });
  return best;
}

export interface Alignment {
  /** Welt ← Blaupause: Matrix je Grid = base · pose */
  base: THREE.Matrix4;
  grid: number;
  /** Nach einem Cockpit gedreht (Block in `grid`) */
  cockpit: number | null;
  /** Welt = Achsen von Grid 0 (wie bisher) */
  isGrid0: boolean;
}

/** `keep`: bei Bearbeitungen das bisher gewählte Grid behalten (sonst spränge die Ansicht, wenn ein anderes größer wird) */
export function alignment(bp: OpenedBlueprint, mode: AlignMode, keep: number | null = null): Alignment {
  const ref = bp.reference;
  const chosen = ref && ref.chosen != null ? ref.cockpits[ref.chosen] : null;
  const useCockpit = chosen && (mode === "cockpit" || (mode === "auto" && chosen.main));
  const kept = keep !== null && keep < bp.grids.length ? keep : null;
  const grid = useCockpit ? chosen.grid : mode === "first" ? 0 : kept ?? largestGrid(bp.grids);
  const frame = poseMatrix(bp.grids[grid].pose);
  let cockpit: number | null = null;
  if (useCockpit) {
    const g = bp.grids[grid];
    const b = chosen.block;
    // nur die Drehung des Cockpits, Ursprung bleibt beim Grid
    frame.multiply(blockMatrix(g.orient[b * 2], g.orient[b * 2 + 1], [0, 0, 0], null));
    cockpit = b;
  }
  const rot = new THREE.Matrix4().extractRotation(frame);
  const isGrid0 = grid === 0 && (cockpit === null || rot.equals(new THREE.Matrix4().extractRotation(poseMatrix(bp.grids[0].pose))));
  return { base: frame.invert(), grid, cockpit, isGrid0 };
}

/** Liegen die Achsen dieser Matrix parallel zur Welt (nur vertauscht/gespiegelt)? */
export function axisAligned(m: THREE.Matrix4): boolean {
  return m.elements.slice(0, 11).every((v, i) => i % 4 === 3 || Math.abs(v) < 1e-3 || Math.abs(Math.abs(v) - 1) < 1e-3);
}

/**
 * Bodenraster unter einem achsparallelen Grid (`m` = seine Matrix; die Drehung vertauscht höchstens Achsen). Die Linien liegen auf den
 * Zellgrenzen (Zellmitten sind Vielfache der Zellgröße, Grenzen also bei ±½ Zelle), damit jeder Block genau in einem
 * Feld sitzt. Es wächst mit der Blaupause mit und liegt unter den untersten Blöcken. `y` = Zelle unter dem Grid.
 */
export function buildGround(g: GridView, m: THREE.Matrix4): { ground: THREE.GridHelper; y: number } {
  const cell = g.cellM;
  const lo = new THREE.Vector3(), hi = new THREE.Vector3();
  if (g.blockCount) {
    lo.set(Infinity, Infinity, Infinity);
    hi.set(-Infinity, -Infinity, -Infinity);
    for (let i = 0; i < g.blockCount; i++) {
      for (let k = 0; k < 3; k++) {
        lo.setComponent(k, Math.min(lo.getComponent(k), g.cells[i * 6 + k]));
        hi.setComponent(k, Math.max(hi.getComponent(k), g.cells[i * 6 + k] + g.cells[i * 6 + 3 + k] - 1));
      }
    }
  }
  // Zellen → Welt: erst nur drehen (ganze Zellen bleiben ganze Zellen), Ursprung des Grids am Ende dazu
  const o = new THREE.Vector3().setFromMatrixPosition(m);
  const rot = new THREE.Matrix4().extractRotation(m);
  const box = new THREE.Box3(lo.clone().multiplyScalar(cell), hi.clone().multiplyScalar(cell)).applyMatrix4(rot);
  const a = box.min.clone().divideScalar(cell).round(), z = box.max.clone().divideScalar(cell).round();
  const extent = Math.max(z.x - a.x, z.z - a.z) + 1;
  const n = Math.max(20, 2 * Math.ceil((extent + 10) / 2)); // gerade Zahl → Linien bei halben Zellen
  const cx = Math.round((a.x + z.x) / 2);
  const cz = Math.round((a.z + z.z) / 2);
  const ground = new THREE.GridHelper(cell * n, n, 0x1f5a78, 0x10304a);
  ground.position.set((cx + 0.5) * cell + o.x, (a.y - 0.5) * cell + o.y, (cz + 0.5) * cell + o.z);
  return { ground, y: a.y - 1 };
}
