// Radaufhängung: Markierung „richtig herum?“ (Phase 45). Die Aufhängung federt entlang ihrer Vorwärtsachse, das Rad
// hängt auf der Gegenseite (`MyMotorSuspension.FillConstraintData`: Federachse = Forward, Rad bei DummyPosition +
// Forward · Height mit Height < 0; im Spiel gebaute Rover haben Forward = oben). Grünes ✓: richtig herum, rotes ✗:
// steht auf dem Kopf, gelbes !: liegt seitlich. Als Schild über dem Block, durch den Rumpf sichtbar.
import * as THREE from "three";
import { CSS2DObject } from "three/examples/jsm/renderers/CSS2DRenderer.js";
import { t } from "../i18n";
import type { Vec3 } from "../editor/orient";

const DIRS: Vec3[] = [[0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0], [0, 1, 0], [0, -1, 0]];

/** „oben“ einer Aufhängung mit Forward-Index `forward` in Grid-Koordinaten */
export function suspensionUp(forward: number): Vec3 {
  return DIRS[forward] ?? DIRS[0];
}

/** Lage im Bauplatz: 1 = richtig herum, −1 = auf dem Kopf, 0 = seitlich (`gridMatrix` = Grid → Welt) */
export function uprightness(forward: number, gridMatrix: THREE.Matrix4): 1 | 0 | -1 {
  const w = new THREE.Vector3(...suspensionUp(forward)).transformDirection(gridMatrix);
  return w.y > 0.7 ? 1 : w.y < -0.7 ? -1 : 0;
}

/** Beschriftung: ein Zustand oder eine Zusammenfassung „4 × oben ✓ · 1 × auf dem Kopf“ */
export function upLabelText(counts: Record<1 | 0 | -1, number>): { text: string; worst: 1 | 0 | -1 } {
  const total = counts[1] + counts[0] + counts[-1];
  const worst: 1 | 0 | -1 = counts[-1] ? -1 : counts[0] ? 0 : 1;
  if (total === 1) return { text: t(worst === 1 ? "suspension.upOk" : worst === -1 ? "suspension.upBad" : "suspension.upSide"), worst };
  const parts = ([[1, "suspension.sumOk"], [-1, "suspension.sumBad"], [0, "suspension.sumSide"]] as const)
    .filter(([s]) => counts[s] > 0).map(([s, k]) => t(k, { n: counts[s] }));
  return { text: parts.join(" · "), worst };
}

const ICON: Record<1 | 0 | -1, string> = { 1: "✓", 0: "!", [-1]: "✗" } as Record<1 | 0 | -1, string>;
const CLS: Record<1 | 0 | -1, string> = { 1: "ok", 0: "side", [-1]: "bad" } as Record<1 | 0 | -1, string>;

/**
 * Markierung an der Blockmitte `center` (Grid-Koordinaten, m): rundes Schild mit ✓ / ✗ / !; mit `label` zusätzlich
 * der Text daneben (Farbe nach dem schlechtesten Zustand).
 */
export function upMark(center: Vec3, state: 1 | 0 | -1, label: { text: string; worst: 1 | 0 | -1 } | null): THREE.Object3D {
  const el = document.createElement("div");
  const w = label ? label.worst : state;
  el.className = `up-mark up-${CLS[w]}`;
  const icon = document.createElement("b");
  icon.textContent = ICON[state];
  el.append(icon);
  if (label) {
    const txt = document.createElement("span");
    txt.textContent = label.text;
    el.append(txt);
  }
  const o = new CSS2DObject(el);
  o.position.set(...center);
  return o;
}

/** Beschriftungen entfernen (CSS2DRenderer räumt sie beim clear() nicht weg) */
export function clearMarks(group: THREE.Group): void {
  group.traverse((o) => { if (o instanceof CSS2DObject) o.element.remove(); });
  group.clear();
}
