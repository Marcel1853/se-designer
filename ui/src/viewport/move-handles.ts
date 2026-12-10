// Verschieben mit Pfeilen (Phase 46): drei Pfeile an der Mitte der Auswahl (X rot, Y grün, Z blau wie die
// Achsenanzeige). Ziehen an einem Pfeil verschiebt entlang dieser Grid-Achse (editor/move-tool.ts). Durch den Rumpf
// sichtbar, aus der Entfernung mit Mindestgröße.
import * as THREE from "three";
import type { Vec3 } from "../editor/orient";

const COLORS = [0xe5534b, 0x57c26a, 0x4a8fe7];
/** Bildschirmanteil, den ein Pfeil mindestens einnimmt */
const MIN_SCREEN = 0.09;

export class MoveHandles {
  readonly group = new THREE.Group();
  private arrows: THREE.Mesh[][] = [];
  private hover: number | null = null;

  constructor(scene: THREE.Scene) {
    this.group.renderOrder = 12;
    scene.add(this.group);
  }

  /** Pfeile zeigen: `matrix` = Grid → Welt, `center` und `len` in Metern im Grid (null = ausblenden) */
  set(matrix: THREE.Matrix4 | null, center: Vec3, len: number): void {
    this.group.clear();
    this.arrows = [];
    this.hover = null;
    if (!matrix) return;
    const holder = new THREE.Group();
    holder.matrixAutoUpdate = false;
    holder.matrix.copy(matrix);
    this.group.add(holder);
    const inner = new THREE.Group();
    inner.position.set(...center);
    holder.add(inner);
    const shaftLen = len * 0.8, headLen = len * 0.25, r = Math.max(len * 0.03, 0.03);
    for (let k = 0; k < 3; k++) {
      const parts: THREE.Mesh[] = [];
      for (const sign of [1, -1]) {
        const mat = new THREE.MeshBasicMaterial({ color: COLORS[k], transparent: true, opacity: 0.9, depthTest: false, depthWrite: false });
        const arrow = new THREE.Group();
        const shaft = new THREE.Mesh(new THREE.CylinderGeometry(r, r, shaftLen, 10), mat);
        shaft.position.y = shaftLen / 2 + len * 0.15;
        const head = new THREE.Mesh(new THREE.ConeGeometry(r * 3.2, headLen, 16), mat);
        head.position.y = len * 0.15 + shaftLen + headLen / 2;
        // breiter, unsichtbarer Griff: leichter zu treffen
        const grip = new THREE.Mesh(new THREE.CylinderGeometry(r * 5, r * 5, shaftLen + headLen, 8), new THREE.MeshBasicMaterial({ visible: false }));
        grip.position.y = len * 0.15 + (shaftLen + headLen) / 2;
        for (const m of [shaft, head, grip]) { m.renderOrder = 12; m.userData.axis = k; parts.push(m); arrow.add(m); }
        const dir = new THREE.Vector3(k === 0 ? sign : 0, k === 1 ? sign : 0, k === 2 ? sign : 0);
        arrow.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), dir);
        inner.add(arrow);
      }
      this.arrows.push(parts);
    }
    // Mindestgröße auf dem Bildschirm: vor dem Zeichnen nach der Kameraentfernung skalieren
    const pos = new THREE.Vector3();
    const first = this.arrows[0][0];
    first.onBeforeRender = (_r, _s, cam) => {
      inner.getWorldPosition(pos);
      const persp = cam as THREE.PerspectiveCamera;
      const view = persp.isPerspectiveCamera
        ? 2 * Math.tan(THREE.MathUtils.degToRad(persp.fov / 2)) * pos.distanceTo(cam.position)
        : ((cam as THREE.OrthographicCamera).top - (cam as THREE.OrthographicCamera).bottom) / (cam as THREE.OrthographicCamera).zoom;
      const s = Math.max(1, (view * MIN_SCREEN) / (len * 1.2));
      if (Math.abs(inner.scale.x - s) > 0.01 * s) { inner.scale.setScalar(s); inner.updateMatrixWorld(true); }
    };
    this.group.updateMatrixWorld(true);
  }

  /** Für Tests: Mitte des Griffs am Plus-Pfeil einer Achse in Weltkoordinaten */
  gripWorld(axis: 0 | 1 | 2): THREE.Vector3 | null {
    const grip = this.arrows[axis]?.[2];
    return grip ? grip.getWorldPosition(new THREE.Vector3()) : null;
  }

  get visible(): boolean {
    return this.arrows.length > 0;
  }

  /** Achse des Pfeils unter dem Strahl (null = keiner) */
  pick(ray: THREE.Raycaster): 0 | 1 | 2 | null {
    if (!this.arrows.length) return null;
    const hit = ray.intersectObjects(this.arrows.flat(), false)[0];
    return hit ? (hit.object.userData.axis as 0 | 1 | 2) : null;
  }

  /** Pfeil unter der Maus hervorheben */
  setHover(axis: number | null): void {
    if (axis === this.hover) return;
    this.hover = axis;
    this.arrows.forEach((parts, k) => parts.forEach((m) => {
      const mat = m.material as THREE.MeshBasicMaterial;
      if (mat.visible !== false) mat.color.setHex(k === axis ? 0xffe066 : COLORS[k]);
    }));
  }
}
