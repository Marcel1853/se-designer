// Werft-Stil (Phase 22): runder Bauplatz unter der Blaupause, Drahtrahmen mit Eckwinkeln und Maße in Metern an den
// Kanten. Alles in Weltkoordinaten (= Grid 0); die Schrift sind HTML-Elemente (CSS2DRenderer), damit sie scharf bleibt.
import * as THREE from "three";
import { CSS2DObject } from "three/examples/jsm/renderers/CSS2DRenderer.js";

const CYAN = 0x3fc1e8;

function lines(points: THREE.Vector3[], opacity: number, color = CYAN): THREE.LineSegments {
  const geo = new THREE.BufferGeometry().setFromPoints(points);
  return new THREE.LineSegments(geo, new THREE.LineBasicMaterial({ color, transparent: true, opacity, depthWrite: false }));
}

function label(text: string, at: THREE.Vector3): CSS2DObject {
  const el = document.createElement("div");
  el.className = "dim-label";
  el.textContent = text;
  const o = new CSS2DObject(el);
  o.position.copy(at);
  return o;
}

/** Mitte, Radius und Höhe des runden Bauplatzes unter einem Quader */
export function ringOf(b: THREE.Box3): { c: THREE.Vector3; r: number; y: number } {
  const size = b.getSize(new THREE.Vector3());
  return { c: b.getCenter(new THREE.Vector3()), r: 0.5 * Math.hypot(size.x, size.z) * 1.12 + 1, y: b.min.y - 0.02 };
}

/** Rahmen, Eckwinkel, Bauplatz und Maße für einen Quader (leer = nichts) */
export function buildFrame(b: THREE.Box3, fmt: (m: number) => string): THREE.Group {
  const g = new THREE.Group();
  if (b.isEmpty()) return g;
  const size = b.getSize(new THREE.Vector3());
  const c = b.getCenter(new THREE.Vector3());
  const { min, max } = b;
  const corners = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => new THREE.Vector3(i & 1 ? max.x : min.x, i & 2 ? max.y : min.y, i & 4 ? max.z : min.z));
  // feine Kanten des ganzen Quaders
  const edges: Array<[number, number]> = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
  g.add(lines(edges.flatMap(([a, z]) => [corners[a], corners[z]]), 0.16));
  // kräftige Eckwinkel: an jeder Ecke drei kurze Striche nach innen
  const arm = Math.max(0.5, Math.min(size.x, size.y, size.z, 40) * 0.18);
  const pts: THREE.Vector3[] = [];
  for (const p of corners) {
    for (const k of ["x", "y", "z"] as const) {
      const q = p.clone();
      q[k] += p[k] === min[k] ? arm : -arm;
      pts.push(p, q);
    }
  }
  g.add(lines(pts, 0.85));
  // runder Bauplatz am Boden: zwei Ringe und Teilstriche
  const { r, y } = ringOf(b);
  const ring = (radius: number, opacity: number) => {
    const p: THREE.Vector3[] = [];
    const n = 96;
    for (let i = 0; i < n; i++) {
      const a0 = (i / n) * Math.PI * 2, a1 = ((i + 1) / n) * Math.PI * 2;
      p.push(new THREE.Vector3(c.x + Math.cos(a0) * radius, y, c.z + Math.sin(a0) * radius), new THREE.Vector3(c.x + Math.cos(a1) * radius, y, c.z + Math.sin(a1) * radius));
    }
    return lines(p, opacity);
  };
  g.add(ring(r, 0.55), ring(r * 0.94, 0.2));
  const ticks: THREE.Vector3[] = [];
  for (let i = 0; i < 48; i++) {
    const a = (i / 48) * Math.PI * 2;
    const inner = i % 4 === 0 ? 0.9 : 0.94;
    ticks.push(new THREE.Vector3(c.x + Math.cos(a) * r * inner, y, c.z + Math.sin(a) * r * inner), new THREE.Vector3(c.x + Math.cos(a) * r, y, c.z + Math.sin(a) * r));
  }
  g.add(lines(ticks, 0.35));
  // Maße an drei Kanten (Breite vorn unten, Tiefe rechts unten, Höhe hinten rechts)
  g.add(label(fmt(size.x), new THREE.Vector3(c.x, min.y, max.z)));
  g.add(label(fmt(size.z), new THREE.Vector3(max.x, min.y, c.z)));
  if (size.y > 0.01) g.add(label(fmt(size.y), new THREE.Vector3(max.x, c.y, max.z)));
  return g;
}
