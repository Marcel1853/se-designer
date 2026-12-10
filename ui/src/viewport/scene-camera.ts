// 3D-Ansicht, Kamera: Drehen/Zoomen in Schritten, Ortho, Ansichten, Einpassen, Picken und Rahmenauswahl.
import * as THREE from "three";
import type { Vec3 } from "../editor/orient";
import type { Hit } from "./scene-core";
import { ViewportState } from "./scene-state";
import { FlyNav } from "./fly";

export abstract class ViewportCamera extends ViewportState {
  /** Ziffernblock 2/4/6/8 wie Blender: um den Drehpunkt in Schritten drehen (Grad; rechts/oben positiv) */
  orbitStep(yawDeg: number, pitchDeg: number): void {
    const t = this.controls.target;
    const off = this.camera.position.clone().sub(t);
    const s = new THREE.Spherical().setFromVector3(off);
    s.theta -= THREE.MathUtils.degToRad(yawDeg);
    s.phi = THREE.MathUtils.clamp(s.phi - THREE.MathUtils.degToRad(pitchDeg), 0.01, Math.PI - 0.01);
    this.camera.position.copy(t).add(new THREE.Vector3().setFromSpherical(s));
    this.camera.lookAt(t);
    this.controls.update();
  }

  /** Ziffernblock +/−: näher heran bzw. weiter weg */
  zoomStep(factor: number): void {
    const t = this.controls.target;
    this.camera.position.copy(t).add(this.camera.position.clone().sub(t).multiplyScalar(factor));
    this.controls.update();
  }

  /** Ziffernblock 9: von der Gegenseite schauen */
  flipView(): void {
    const t = this.controls.target;
    this.camera.position.copy(t).sub(this.camera.position.clone().sub(t));
    this.camera.lookAt(t);
    this.controls.update();
  }

  /** Orthografisch/perspektivisch umschalten (Ziffernblock 5 wie Blender) */
  toggleOrtho(): void {
    this.orthoOn = !this.orthoOn;
  }

  get orthoEnabled(): boolean {
    return this.orthoOn;
  }

  /** Flugmodus starten (Phase 37). `changed` meldet das Ende (Ansicht neu zeichnen, Hinweise). */
  startFly(changed: () => void): void {
    if (this.flying) return;
    const start = { pos: this.camera.position.clone(), quat: this.camera.quaternion.clone(), target: this.controls.target.clone(), ortho: this.orthoOn };
    const dist = start.pos.distanceTo(start.target);
    this.flying = true;
    this.orthoOn = false;
    this.controls.enabled = false;
    const nav = new FlyNav(this.camera, this.canvas, this.el, THREE.MathUtils.clamp(dist * 0.5, 2, 500), (keep) => {
      if (keep) {
        // neuer Drehpunkt vor der Kamera, damit die mittlere Taste gleich dort weiterdreht
        this.controls.target.copy(this.camera.position).addScaledVector(nav.forward(), THREE.MathUtils.clamp(dist, 2, 25));
      } else {
        this.camera.position.copy(start.pos);
        this.camera.quaternion.copy(start.quat);
        this.controls.target.copy(start.target);
      }
      this.orthoOn = start.ortho;
      this.controls.enabled = true;
      this.flying = false;
      this.controls.update();
      changed();
    });
    changed();
  }

  get flyActive(): boolean {
    return this.flying;
  }

  /** Kamera merken / wiederherstellen (Export macht eigene Bilder) */
  saveView(): { pos: THREE.Vector3; target: THREE.Vector3 } {
    return { pos: this.camera.position.clone(), target: this.controls.target.clone() };
  }

  restoreView(v: { pos: THREE.Vector3; target: THREE.Vector3 }): void {
    this.camera.position.copy(v.pos);
    this.controls.target.copy(v.target);
    this.controls.update();
  }

  protected ndc(clientX: number, clientY: number): THREE.Vector2 {
    const rect = this.canvas.getBoundingClientRect();
    return new THREE.Vector2(((clientX - rect.left) / rect.width) * 2 - 1, -((clientY - rect.top) / rect.height) * 2 + 1);
  }

  /** Was liegt unter dem Mauszeiger? Block mit Fläche und Zelle oder (leere Blaupause) der Boden. */
  pick(clientX: number, clientY: number): Hit | null {
    const ray = new THREE.Raycaster();
    ray.setFromCamera(this.ndc(clientX, clientY), this.activeCamera());
    // ausgeblendete Blöcke (Schnitt) lassen den Strahl durch
    const hit = ray.intersectObjects(this.meshes.filter((m) => m.visible && m.count > 0), false)
      .find((x) => !this.cutAway(this.meshes.indexOf(x.object as THREE.InstancedMesh), x.instanceId));
    if (hit && hit.instanceId !== undefined && hit.face) {
      const gi = this.meshes.indexOf(hit.object as THREE.InstancedMesh);
      const g = this.grids[gi];
      const n = hit.face.normal; // Quader sind nicht gedreht: Normale liegt in Grid-Achsen
      const normal: Vec3 = [Math.round(n.x), Math.round(n.y), Math.round(n.z)];
      const local = hit.point.clone().applyMatrix4(hit.object.matrix.clone().invert());
      const c = g.cells.slice(hit.instanceId * 6, hit.instanceId * 6 + 6);
      const cell = [0, 1, 2].map((k) => {
        const v = Math.round(local.getComponent(k) / g.cellM - normal[k] * 0.25);
        return Math.min(c[k] + c[k + 3] - 1, Math.max(c[k], v));
      }) as Vec3;
      return { grid: gi, block: hit.instanceId, normal, cell };
    }
    // Boden nur in einer leeren Blaupause: sonst entstünden lose, nicht verbundene Blöcke
    if (this.ground && this.grids[0] && this.grids[0].blockCount === 0 && this.align?.isGrid0) {
      const cm = this.grids[0].cellM;
      const plane = new THREE.Plane(new THREE.Vector3(0, 1, 0), -(this.groundY + 0.5) * cm);
      const p = ray.ray.intersectPlane(plane, new THREE.Vector3());
      if (p) return { grid: 0, block: null, normal: [0, 1, 0], cell: [Math.round(p.x / cm), this.groundY, Math.round(p.z / cm)] };
    }
    return null;
  }

  /** Einfügen ins Leere (Phase 46): Strahl unter der Maus auf der Ebene quer zur Grid-Achse, die am meisten zur
   *  Kamera zeigt, bei Zelle `levels[achse]`. Ergebnis wie eine getroffene Fläche: die Gruppe beginnt in dieser Ebene
   *  und reicht zur Kamera hin. */
  pickFree(clientX: number, clientY: number, grid: number, levels: Vec3): { hit: Hit; axis: 0 | 1 | 2 } | null {
    const mesh = this.meshes[grid], g = this.grids[grid];
    if (!mesh || !g) return null;
    const ray = new THREE.Raycaster();
    ray.setFromCamera(this.ndc(clientX, clientY), this.activeCamera());
    const inv = mesh.matrix.clone().invert();
    const o = ray.ray.origin.clone().applyMatrix4(inv);
    const d = ray.ray.direction.clone().transformDirection(inv);
    const dv = [d.x, d.y, d.z], ov = [o.x, o.y, o.z];
    const axis = [0, 1, 2].reduce((a, k) => (Math.abs(dv[k]) > Math.abs(dv[a]) ? k : a), 0) as 0 | 1 | 2;
    if (Math.abs(dv[axis]) < 1e-6) return null;
    const cm = g.cellM;
    const t = (levels[axis] * cm - ov[axis]) / dv[axis];
    if (t <= 0) return null;
    const normal = [0, 0, 0] as Vec3;
    normal[axis] = dv[axis] > 0 ? -1 : 1; // zur Kamera hin
    const cell = [0, 1, 2].map((k) => (k === axis ? levels[k] - normal[k] : Math.round((ov[k] + dv[k] * t) / cm))) as Vec3;
    return { hit: { grid, block: null, normal, cell }, axis };
  }

  /** Blöcke, deren Mitte im Bildschirmrechteck liegt (Rahmenauswahl). */
  blocksInRect(x0: number, y0: number, x1: number, y1: number): Array<[number, number]> {
    const a = this.ndc(Math.min(x0, x1), Math.min(y0, y1));
    const b = this.ndc(Math.max(x0, x1), Math.max(y0, y1));
    const out: Array<[number, number]> = [];
    const v = new THREE.Vector3();
    this.meshes.forEach((mesh, gi) => {
      if (!mesh.visible) return;
      const g = this.grids[gi];
      const cam = this.activeCamera();
      const mvp = new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse).multiply(mesh.matrix);
      for (let i = 0; i < g.blockCount; i++) {
        if (this.cutAway(gi, i)) continue;
        v.set(g.boxes[i * 6], g.boxes[i * 6 + 1], g.boxes[i * 6 + 2]).applyMatrix4(mvp);
        if (v.z < 1 && v.x >= a.x && v.x <= b.x && v.y <= a.y && v.y >= b.y) out.push([gi, i]);
      }
    });
    return out;
  }

  /**
   * Grid-Achsen passend zur Kamera: „rechts“ und „vorn“ (in der waagrechten Ebene des Grids) als
   * Einheitsvektoren in Zellen, für das Verschieben mit Pfeiltasten.
   */
  cameraAxes(grid: number): { right: Vec3; forward: Vec3 } {
    const inv = new THREE.Matrix4().copy(this.meshes[grid]?.matrixWorld ?? new THREE.Matrix4()).invert();
    const toGrid = (v: THREE.Vector3) => v.clone().transformDirection(inv);
    const snap = (v: THREE.Vector3): Vec3 => {
      const a = [Math.abs(v.x), 0, Math.abs(v.z)];
      return a[0] >= a[2] ? [Math.sign(v.x) || 1, 0, 0] : [0, 0, Math.sign(v.z) || 1];
    };
    const camRight = toGrid(new THREE.Vector3(1, 0, 0).applyQuaternion(this.camera.quaternion));
    const camFwd = toGrid(new THREE.Vector3(0, 0, -1).applyQuaternion(this.camera.quaternion));
    const right = snap(camRight);
    let forward = snap(camFwd);
    if (forward[0] !== 0 && right[0] !== 0) forward = [0, 0, Math.sign(camFwd.z) || 1];
    if (forward[2] !== 0 && right[2] !== 0) forward = [Math.sign(camFwd.x) || 1, 0, 0];
    return { right, forward };
  }

  /** Punkt unter der Maus auf einer Ebene im Grid (Normale entlang Achse `axis`, Lage `at` in Zellen); Ergebnis in
   *  Zellen (Kommazahl), null = Ebene nicht getroffen. Für das Verschieben mit G (Blender). */
  pointOnGridPlane(grid: number, clientX: number, clientY: number, axis: number, at: number): Vec3 | null {
    const mesh = this.meshes[grid];
    const g = this.grids[grid];
    if (!mesh || !g) return null;
    const ray = new THREE.Raycaster();
    ray.setFromCamera(this.ndc(clientX, clientY), this.activeCamera());
    const inv = mesh.matrix.clone().invert();
    const r = ray.ray.clone().applyMatrix4(inv);
    const n = new THREE.Vector3(); n.setComponent(axis, 1);
    const p = r.intersectPlane(new THREE.Plane(n, -at * g.cellM), new THREE.Vector3());
    return p ? [p.x / g.cellM, p.y / g.cellM, p.z / g.cellM] : null;
  }

  /** Blickrichtung der Kamera im Grid: welche waagrechte Achse (0 = X, 2 = Z) zeigt eher zur Kamera */
  facingAxis(grid: number): 0 | 2 {
    const inv = new THREE.Matrix4().copy(this.meshes[grid]?.matrixWorld ?? new THREE.Matrix4()).invert();
    const f = new THREE.Vector3(0, 0, -1).applyQuaternion(this.camera.quaternion).transformDirection(inv);
    return Math.abs(f.x) > Math.abs(f.z) ? 0 : 2;
  }

  /** Kamera auf Zellen eines Grids ausrichten. */
  focusCells(grid: number, cells: Vec3[]): void {
    if (!this.meshes[grid] || !cells.length) return;
    const cm = this.grids[grid].cellM;
    const b = new THREE.Box3();
    for (const c of cells) b.expandByPoint(new THREE.Vector3(c[0] * cm, c[1] * cm, c[2] * cm));
    b.expandByScalar(cm);
    this.fit(b.applyMatrix4(this.meshes[grid].matrix), true);
  }

  /** Kamera auf die ausgewählten Blöcke. */
  focus(keys: Array<[number, number]>): void {
    const bounds = new THREE.Box3();
    for (const [gi, i] of keys) {
      const g = this.grids[gi];
      const c = new THREE.Vector3(g.boxes[i * 6], g.boxes[i * 6 + 1], g.boxes[i * 6 + 2]);
      const s = new THREE.Vector3(g.boxes[i * 6 + 3], g.boxes[i * 6 + 4], g.boxes[i * 6 + 5]);
      bounds.union(new THREE.Box3().setFromCenterAndSize(c, s).applyMatrix4(this.meshes[gi].matrix));
    }
    this.fit(bounds, true);
  }

  /** Feste Ansicht entlang einer Achse (Richtung, aus der die Kamera schaut). */
  view(dir: Vec3): void {
    const target = this.controls.target.clone();
    const dist = this.camera.position.distanceTo(target);
    this.camera.position.copy(target).add(new THREE.Vector3(...dir).multiplyScalar(dist));
    this.camera.up.set(0, dir[1] !== 0 ? 0 : 1, dir[1] !== 0 ? -1 : 0);
    this.camera.lookAt(target);
    this.controls.update();
    this.camera.up.set(0, 1, 0);
  }

}
