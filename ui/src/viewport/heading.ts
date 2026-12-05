// Fahrtrichtung (Phase 39): Hologramm-Pfeil auf dem Bauplatz unter der Blaupause. Er zeigt, was die Physik als
// „vorne“ nimmt (Hauptcockpit, sonst erstes Cockpit auf Grid 0, sonst Grid-Achse). Weltkoordinaten = Grid 0.
import * as THREE from "three";
import { CSS2DObject } from "three/examples/jsm/renderers/CSS2DRenderer.js";
import { ringOf } from "./frame";

const COLOR = 0x6ff7d2;

export interface HeadingInfo {
  forward: [number, number, number];
  /** Beschriftung unter „vorne“ (Cockpitname oder Hinweis auf die Grid-Achse) */
  caption: string;
  title: string;
}

function mat(opacity: number): THREE.Material {
  return new THREE.MeshBasicMaterial({ color: COLOR, transparent: true, opacity, depthWrite: false, side: THREE.DoubleSide, blending: THREE.AdditiveBlending });
}

function line(points: THREE.Vector3[], opacity: number): THREE.Line {
  const geo = new THREE.BufferGeometry().setFromPoints(points);
  return new THREE.Line(geo, new THREE.LineBasicMaterial({ color: COLOR, transparent: true, opacity, depthWrite: false }));
}

function label(info: HeadingInfo, at: THREE.Vector3): CSS2DObject {
  const el = document.createElement("div");
  el.className = "heading-label";
  const t = document.createElement("strong");
  t.textContent = info.title;
  const c = document.createElement("span");
  c.textContent = info.caption;
  el.append(t, c);
  const o = new CSS2DObject(el);
  o.position.copy(at);
  return o;
}

/** Pfeil als Umriss (2D: u = vorn, v = quer) */
function outline(r: number): Array<[number, number]> {
  const s0 = r * 0.12, s1 = r * 0.68, tip = r * 0.98, w = r * 0.035, hw = r * 0.13;
  return [[s0, -w], [s1, -w], [s1, -hw], [tip, 0], [s1, hw], [s1, w], [s0, w]];
}

export class HeadingArrow {
  readonly group = new THREE.Group();
  private on = true;
  private info: HeadingInfo | null = null;
  private bounds = new THREE.Box3();

  constructor(scene: THREE.Scene) {
    this.group.renderOrder = 2;
    scene.add(this.group);
  }

  get enabled(): boolean {
    return this.on;
  }

  setEnabled(on: boolean): void {
    this.on = on;
    this.build();
  }

  /** Neuer Bezug (null = keine Blaupause) */
  setInfo(info: HeadingInfo | null): void {
    this.info = info;
    this.build();
  }

  /** Neue Ausdehnung der Blaupause */
  update(bounds: THREE.Box3): void {
    this.bounds = bounds.clone();
    this.build();
  }

  private build(): void {
    this.group.clear();
    if (!this.on || !this.info || this.bounds.isEmpty()) return;
    const { c, r, y } = ringOf(this.bounds);
    const [fx, fy, fz] = this.info.forward;
    const flat = Math.hypot(fx, fz);
    if (flat < 0.3) {
      // vorne zeigt nach oben bzw. unten: senkrechter Pfeil am linken Rand des Bauplatzes (in der Mitte stünde er im Schiff)
      const dir = fy > 0 ? 1 : -1;
      const len = Math.max(this.bounds.max.y - y, r * 0.4) + r * 0.2;
      const x = c.x - r, z = c.z;
      const shaft = new THREE.Mesh(new THREE.CylinderGeometry(r * 0.012, r * 0.012, len * 0.8, 12, 1, true), mat(0.45));
      shaft.position.set(x, dir > 0 ? y + len * 0.4 : y + len * 0.6, z);
      const head = new THREE.Mesh(new THREE.ConeGeometry(r * 0.05, len * 0.2, 16, 1, true), mat(0.55));
      head.position.set(x, dir > 0 ? y + len * 0.9 : y + len * 0.1, z);
      if (dir < 0) head.rotation.x = Math.PI;
      const base = new THREE.Mesh(new THREE.RingGeometry(r * 0.04, r * 0.07, 32), mat(0.35));
      base.rotation.x = -Math.PI / 2;
      base.position.set(x, y + 0.01, z);
      this.group.add(shaft, head, base);
      this.group.add(label(this.info, new THREE.Vector3(x, dir > 0 ? y + len * 1.08 : y + len * 1.05, z)));
      return;
    }
    const u = new THREE.Vector3(fx / flat, 0, fz / flat);
    const v = new THREE.Vector3(-u.z, 0, u.x);
    const at = (a: number, b: number, lift = 0) => new THREE.Vector3(c.x + u.x * a + v.x * b, y + lift, c.z + u.z * a + v.z * b);
    const pts = outline(r);
    // gefüllt und Umriss
    const shape = new THREE.Shape(pts.map(([a, b]) => new THREE.Vector2(a, b)));
    const fill = new THREE.Mesh(new THREE.ShapeGeometry(shape), mat(0.18));
    // Shape liegt in der XY-Ebene: x = vorn, y = quer → auf den Boden drehen. Shape-Achse x → u, y → v (u × v zeigt nach unten, daher z = −Y)
    const m = new THREE.Matrix4().makeBasis(u, v, new THREE.Vector3(0, -1, 0));
    fill.matrixAutoUpdate = false;
    fill.matrix.copy(m).setPosition(c.x, y + 0.01, c.z);
    this.group.add(fill);
    this.group.add(line([...pts, pts[0]].map(([a, b]) => at(a, b, 0.02)), 0.9));
    // zwei Winkel vor der Spitze, außerhalb des Rings
    for (const [k, o] of [[1.06, 0.7], [1.14, 0.4]]) {
      const w = r * 0.09;
      this.group.add(line([at(r * k - w * 0.8, -w, 0.02), at(r * k, 0, 0.02), at(r * k - w * 0.8, w, 0.02)], o));
    }
    this.group.add(label(this.info, at(r * 1.3, 0)));
  }
}
