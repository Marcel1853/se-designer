// Geometrie beim Einfügen (Ecke an der Fläche, gedrehte Gruppe) und Andocken von Bausteinen (Phase 24): Drehung, die den aktiven Andockpunkt gegen die Fläche unter der Maus richtet,
// Lage der Andockpunkte nach der Drehung und einfache Punkte am Schiff (je Seite die Randzelle nächst der Mitte).
import type { ClipInfo, Dock } from "../api";
import type { GhostBox, Hit } from "../viewport/scene";
import { apply, IDENTITY, rotateBox, rotation, sizeUnder, type Mat3, type Vec3 } from "./orient";

const eq = (a: Vec3, b: Vec3) => a[0] === b[0] && a[1] === b[1] && a[2] === b[2];

/** Kleinste Drehung, die die Richtung `v` auf `w` bringt (beides Achsen-Einheitsvektoren); Y zuerst */
export function alignRotation(v: Vec3, w: Vec3): Mat3 {
  if (eq(v, w)) return IDENTITY;
  for (const q of [1, 3, 2]) {
    for (const axis of [1, 0, 2]) {
      const r = rotation(axis, q);
      if (eq(apply(r, v), w)) return r;
    }
  }
  return IDENTITY;
}

/** Zelle `cell` (relativ zur Zwischenablage der Größe `size`) nach Drehung `rot`, bezogen auf die neue Ecke `lo` */
export function rotatedCell(cell: Vec3, size: Vec3, rot: Mat3, lo: Vec3): Vec3 {
  const hi: Vec3 = [size[0] - 1, size[1] - 1, size[2] - 1];
  const c = rotateBox(cell, [1, 1, 1], rot, [0, 0, 0], hi, [1, 1, 1]);
  return [c[0] - lo[0], c[1] - lo[1], c[2] - lo[2]];
}

export function rotatedDock(d: Dock, size: Vec3, rot: Mat3, lo: Vec3): Dock {
  return { cell: rotatedCell(d.cell, size, rot, lo), dir: apply(rot, d.dir) };
}

const DIRS: Vec3[] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

/** Punkte am Schiff: je Seite die äußerste Zelle nächst der Flächenmitte (Schlüssel "x,y,z") */
export function shipDocks(cells: Iterable<string>): Dock[] {
  const list = [...cells].map((k) => k.split(",").map(Number) as Vec3);
  if (!list.length) return [];
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (const c of list) for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k], c[k]); hi[k] = Math.max(hi[k], c[k]); }
  return DIRS.map((d) => {
    const dot = (c: Vec3) => c[0] * d[0] + c[1] * d[1] + c[2] * d[2];
    const dist = (c: Vec3) => [0, 1, 2].filter((k) => d[k] === 0).reduce((s, k) => s + Math.abs(2 * c[k] - lo[k] - hi[k]), 0);
    let best = list[0];
    for (const c of list) {
      const a = dot(c), b = dot(best);
      if (a > b || (a === b && dist(c) < dist(best))) best = c;
    }
    return { cell: best, dir: d };
  });
}

/** Ecke eines Quaders der Größe `size`, der an die getroffene Fläche anschließt. */
export function anchorMin(hit: Hit, size: Vec3): Vec3 {
  // Zelle vor der getroffenen Fläche (beim Boden: die Zelle über dem Raster)
  const anchor = hit.cell.map((v, k) => v + hit.normal[k]) as Vec3;
  return [0, 1, 2].map((k) => {
    if (hit.normal[k] > 0) return anchor[k];
    if (hit.normal[k] < 0) return anchor[k] - size[k] + 1;
    return anchor[k] - Math.floor((size[k] - 1) / 2);
  }) as Vec3;
}

/** Boxen der eingefügten Gruppe nach Drehung, relativ zur neuen Ecke; dazu ihre Gesamtgröße. */
export function pasteBoxes(clip: ClipInfo, rot: Mat3): { boxes: GhostBox[]; size: Vec3; lo: Vec3 } {
  const hi: Vec3 = [clip.size[0] - 1, clip.size[1] - 1, clip.size[2] - 1];
  const placed = clip.boxes.map((b) => {
    const min: Vec3 = [b[0], b[1], b[2]];
    const size: Vec3 = [b[3], b[4], b[5]];
    const ns = sizeUnder(rot, size);
    return { min: rotateBox(min, size, rot, [0, 0, 0], hi, ns), size: ns };
  });
  const lo = [0, 1, 2].map((k) => Math.min(...placed.map((p) => p.min[k]))) as Vec3;
  const boxes = placed.map((p) => ({ min: p.min.map((v, k) => v - lo[k]) as Vec3, size: p.size }));
  const size = [0, 1, 2].map((k) => Math.max(...boxes.map((b) => b.min[k] + b.size[k]))) as Vec3;
  return { boxes, size, lo };
}
