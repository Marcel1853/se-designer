// Achsenanzeige unten links (X rot, Y grün, Z blau) wie in Blender – folgt der Kameradrehung.
import * as THREE from "three";

export class AxisGizmo {
  readonly el = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  private key = "";

  constructor() {
    this.el.setAttribute("class", "axis-gizmo");
    this.el.setAttribute("viewBox", "-32 -32 64 64");
  }

  /** Neu zeichnen, wenn sich die Drehung geändert hat */
  update(q: THREE.Quaternion): void {
    const key = `${q.x.toFixed(3)},${q.y.toFixed(3)},${q.z.toFixed(3)},${q.w.toFixed(3)}`;
    if (key === this.key) return;
    this.key = key;
    const inv = q.clone().invert();
    const axes = [
      { v: new THREE.Vector3(1, 0, 0), c: "#e5534b", l: "X" },
      { v: new THREE.Vector3(0, 1, 0), c: "#6fcf8f", l: "Y" },
      { v: new THREE.Vector3(0, 0, 1), c: "#4f8fe0", l: "Z" },
    ].map((a) => ({ ...a, p: a.v.applyQuaternion(inv) }));
    axes.sort((a, b) => a.p.z - b.p.z); // hintere Achsen zuerst zeichnen
    this.el.innerHTML = axes.map((a) => {
      const x = a.p.x * 22;
      const y = -a.p.y * 22;
      const o = a.p.z < -0.1 ? 0.45 : 1;
      return `<line x1="0" y1="0" x2="${x.toFixed(1)}" y2="${y.toFixed(1)}" stroke="${a.c}" stroke-width="2" opacity="${o}"/>`
        + `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="7" fill="${a.c}" opacity="${o}"/>`
        + `<text x="${x.toFixed(1)}" y="${(y + 4).toFixed(1)}" text-anchor="middle" fill="#101418">${a.l}</text>`;
    }).join("");
  }
}
