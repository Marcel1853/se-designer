// Physik-Overlay (Phase 12): Schwerpunkt (= Drehpunkt), Schubmittelpunkt je Richtung als Pfeil und bei Fahrzeugen
// die Radaufstandspunkte. Koordinaten in Metern im Bezugssystem von Grid 0 (wie der Kern sie liefert).
import * as THREE from "three";
import type { FlightReport } from "../api";
import { h } from "../dom";
import { t } from "../i18n";

const COM_COLOR = 0xff4fd8;
const OK = 0x5fd38a;
const BAD = 0xff6b4a;
const NEUTRAL = 0xb0b8c8;
const WHEEL = 0x4fc3ff;
const CENTER = 0xf2f2f2;

/** Beschriftung als Sprite (immer zur Kamera gedreht, durch den Rumpf sichtbar) */
function label(text: string, color: number, pos: THREE.Vector3, size: number): THREE.Sprite {
  const c = document.createElement("canvas");
  const ctx = c.getContext("2d")!;
  ctx.font = "bold 40px sans-serif";
  const w = Math.ceil(ctx.measureText(text).width) + 24;
  c.width = w; c.height = 56;
  ctx.font = "bold 40px sans-serif";
  ctx.fillStyle = "rgba(10,14,20,0.75)";
  ctx.fillRect(0, 0, w, 56);
  ctx.fillStyle = `#${color.toString(16).padStart(6, "0")}`;
  ctx.fillText(text, 12, 42);
  const s = new THREE.Sprite(new THREE.SpriteMaterial({ map: new THREE.CanvasTexture(c), depthTest: false, transparent: true }));
  s.scale.set(size * w / 56, size, 1);
  s.position.copy(pos);
  s.renderOrder = 1001;
  return s;
}

/** Legende für die Ecke der 3D-Ansicht (wie bei Raketenspielen: Schwerpunkt, Schubmittelpunkt, Mitte) */
export function buildLegend(r: FlightReport): HTMLElement {
  const item = (color: number, shape: string, text: string) =>
    h("div", { class: "legend-item" }, h("span", { class: `legend-mark ${shape}`, style: `--c:#${color.toString(16).padStart(6, "0")}` }), text);
  return h("div", { class: "phys-legend" },
    item(COM_COLOR, "dot", t("overlay.com")),
    item(CENTER, "box", t("overlay.center")),
    r.balance.length ? item(OK, "arrow", t("overlay.thrustOk")) : "",
    r.balance.some((b) => b.gyrosOk === false) ? item(BAD, "arrow", t("overlay.thrustBad")) : "",
    r.rover ? item(WHEEL, "dot", t("overlay.wheel")) : "",
    h("div", { class: "hint small" }, t("overlay.noLift")));
}

/** Material, das durch den Rumpf hindurch sichtbar ist */
function seeThrough(color: number): THREE.MeshBasicMaterial {
  return new THREE.MeshBasicMaterial({ color, depthTest: false, transparent: true, opacity: 0.95 });
}

/** `size`: Größe der Markierungen in m (z. B. eine Zellkante) */
export function buildPhysOverlay(r: FlightReport, size: number): THREE.Group {
  const g = new THREE.Group();
  g.renderOrder = 999;
  const com = new THREE.Vector3(...r.centerOfMass);
  // Schwerpunkt: Kugel mit Achsenkreuz
  const ball = new THREE.Mesh(new THREE.SphereGeometry(size * 0.45, 20, 14), seeThrough(COM_COLOR));
  ball.position.copy(com);
  ball.renderOrder = 1000;
  g.add(ball);
  const cross = new THREE.BufferGeometry().setFromPoints([
    com.clone().add(new THREE.Vector3(-size, 0, 0)), com.clone().add(new THREE.Vector3(size, 0, 0)),
    com.clone().add(new THREE.Vector3(0, -size, 0)), com.clone().add(new THREE.Vector3(0, size, 0)),
    com.clone().add(new THREE.Vector3(0, 0, -size)), com.clone().add(new THREE.Vector3(0, 0, size)),
  ]);
  const lines = new THREE.LineSegments(cross, new THREE.LineBasicMaterial({ color: COM_COLOR, depthTest: false }));
  lines.renderOrder = 1000;
  g.add(lines);
  // Mitte des Umrisses: weißer Würfel-Umriss
  const mid = new THREE.Vector3(...r.center);
  const cube = new THREE.LineSegments(new THREE.EdgesGeometry(new THREE.BoxGeometry(size * 0.7, size * 0.7, size * 0.7)),
    new THREE.LineBasicMaterial({ color: CENTER, depthTest: false }));
  cube.position.copy(mid);
  cube.renderOrder = 1000;
  g.add(cube);
  g.add(label(t("overlay.comShort"), COM_COLOR, com.clone().add(new THREE.Vector3(0, size * 1.2, 0)), size * 0.6));
  if (mid.distanceTo(com) > size * 0.3) g.add(label(t("overlay.centerShort"), CENTER, mid.clone().add(new THREE.Vector3(0, -size * 1.1, 0)), size * 0.6));
  // Schubmittelpunkte: Pfeil entlang der Kraft, Farbe nach „Gyros gleichen aus“
  for (const b of r.balance) {
    const dir = new THREE.Vector3(...b.forceDir).normalize();
    const color = b.gyrosOk === null ? NEUTRAL : b.gyrosOk ? OK : BAD;
    const len = size * 3;
    const start = new THREE.Vector3(...b.center).addScaledVector(dir, -len / 2);
    const arrow = new THREE.ArrowHelper(dir, start, len, color, size * 0.8, size * 0.45);
    arrow.traverse((o) => {
      const m = (o as THREE.Mesh).material as THREE.Material | undefined;
      if (m) m.depthTest = false;
      o.renderOrder = 1000;
    });
    g.add(arrow);
    g.add(label(t(`physics.dir.${b.dir}`), color, start.clone().addScaledVector(dir, len + size * 0.8), size * 0.5));
    // Verbindung zum Schwerpunkt (zeigt den Hebel)
    const lever = new THREE.Line(new THREE.BufferGeometry().setFromPoints([com, new THREE.Vector3(...b.center)]),
      new THREE.LineDashedMaterial({ color, dashSize: size * 0.3, gapSize: size * 0.2, depthTest: false }));
    lever.computeLineDistances();
    lever.renderOrder = 1000;
    g.add(lever);
  }
  // Fahrzeug: Aufstandspunkte und Lot vom Schwerpunkt
  if (r.rover) {
    const up = new THREE.Vector3(0, 1, 0);
    for (const w of r.rover.wheels) {
      const dot = new THREE.Mesh(new THREE.SphereGeometry(size * 0.3, 12, 8), seeThrough(w.share < 0 ? BAD : WHEEL));
      dot.position.set(...w.contact);
      dot.renderOrder = 1000;
      g.add(dot);
    }
    const foot = com.clone().addScaledVector(up, -r.rover.comHeightM);
    const plumb = new THREE.Line(new THREE.BufferGeometry().setFromPoints([com, foot]), new THREE.LineBasicMaterial({ color: COM_COLOR, depthTest: false }));
    plumb.renderOrder = 1000;
    g.add(plumb);
  }
  return g;
}
