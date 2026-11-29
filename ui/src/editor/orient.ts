// Ausrichtung und 90°-Drehungen – gleiche Rechnung wie crates/core/src/blueprint/orient.rs,
// damit die Vorschau genau dort liegt, wo der Kern den Block hinsetzt.

export type Vec3 = [number, number, number];
export type Dir6 = "Forward" | "Backward" | "Left" | "Right" | "Up" | "Down";
export interface Orientation { forward: Dir6; up: Dir6 }
/** Spalten: Bild von +X, +Y, +Z */
export type Mat3 = [Vec3, Vec3, Vec3];

export const IDENTITY: Mat3 = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
export const DEFAULT_ORIENTATION: Orientation = { forward: "Forward", up: "Up" };

const DIRS: Record<Dir6, Vec3> = {
  Forward: [0, 0, -1], Backward: [0, 0, 1], Left: [-1, 0, 0], Right: [1, 0, 0], Up: [0, 1, 0], Down: [0, -1, 0],
};

export function dirVector(d: Dir6): Vec3 {
  return DIRS[d];
}

function dirFromVector(v: Vec3): Dir6 | null {
  for (const [k, d] of Object.entries(DIRS)) if (d[0] === v[0] && d[1] === v[1] && d[2] === v[2]) return k as Dir6;
  return null;
}

function cross(a: Vec3, b: Vec3): Vec3 {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}

export function apply(m: Mat3, v: Vec3): Vec3 {
  return [
    v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0],
    v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1],
    v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2],
  ];
}

/** a · b (erst b, dann a) */
export function mul(a: Mat3, b: Mat3): Mat3 {
  return [apply(a, b[0]), apply(a, b[1]), apply(a, b[2])];
}

/** Drehung um Achse 0/1/2 um quarter × 90° (rechtshändig, wie im Spiel). */
export function rotation(axis: number, quarter: number): Mat3 {
  const q = ((quarter % 4) + 4) % 4;
  const [c, s] = [[1, 0], [0, 1], [-1, 0], [0, -1]][q];
  if (axis === 0) return [[1, 0, 0], [0, c, s], [0, -s, c]];
  if (axis === 1) return [[c, 0, -s], [0, 1, 0], [s, 0, c]];
  return [[c, s, 0], [-s, c, 0], [0, 0, 1]];
}

export function matrixOf(o: Orientation): Mat3 {
  const f = DIRS[o.forward];
  const u = DIRS[o.up];
  return [cross(f, u), u, [-f[0], -f[1], -f[2]]];
}

export function orientationOf(m: Mat3): Orientation | null {
  const up = dirFromVector(m[1]);
  const forward = dirFromVector([-m[2][0], -m[2][1], -m[2][2]]);
  return up && forward ? { forward, up } : null;
}

export function rotatedSize(o: Orientation, size: Vec3): Vec3 {
  return apply(matrixOf(o), size).map(Math.abs) as Vec3;
}

export function sizeUnder(m: Mat3, size: Vec3): Vec3 {
  return apply(m, size).map(Math.abs) as Vec3;
}

/** Neue Ecke eines gedrehten Quaders (doppelte Koordinaten, wie rotate_box im Kern). */
export function rotateBox(min: Vec3, size: Vec3, rot: Mat3, selLo: Vec3, selHi: Vec3, newSize: Vec3): Vec3 {
  const pivot2 = [selLo[0] + selHi[0], selLo[1] + selHi[1], selLo[2] + selHi[2]] as Vec3;
  const c2: Vec3 = [2 * min[0] + size[0] - 1, 2 * min[1] + size[1] - 1, 2 * min[2] + size[2] - 1];
  const r = apply(rot, [c2[0] - pivot2[0], c2[1] - pivot2[1], c2[2] - pivot2[2]]);
  return [0, 1, 2].map((k) => Math.floor((r[k] + pivot2[k] - (newSize[k] - 1)) / 2)) as Vec3;
}
