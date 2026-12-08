// 3D-Ansicht, Kern: Felder, Aufbau (Licht, Kamera, Steuerung), Zeichnen der Blöcke und Modelle, Auswahlfarben,
// Bauanleitung, Schnitt, Rahmen. Kamera und Picken in scene-camera.ts, Anzeigen (Vorschau, Markierungen) in scene.ts.
// Koordinaten und Steuerung siehe Kopf von scene.ts.
import * as THREE from "three";
import { ModelLayer } from "./models";
import { AxisGizmo } from "./gizmo";
import type { Cut } from "./cut";
import { CSS2DObject, CSS2DRenderer } from "three/examples/jsm/renderers/CSS2DRenderer.js";
import { buildFrame } from "./frame";
import { HeadingArrow, type HeadingInfo } from "./heading";
import { alignment, axisAligned, buildGround, largestGrid, poseMatrix, type Alignment, type AlignMode } from "./align";
import { fmtNumber } from "../i18n";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import type { GridView, OpenedBlueprint } from "../api";
import { mouse } from "../keymap";
import type { Vec3 } from "../editor/orient";
import { clearMarks } from "./up-mark";

export interface Hit {
  grid: number;
  /** null = Boden (leere Blaupause) */
  block: number | null;
  /** Flächennormale in Grid-Achsen */
  normal: Vec3;
  /** getroffene Zelle in Grid-Koordinaten */
  cell: Vec3;
}


export const GAP = 0.04; // Meter Abstand zwischen Quadern, damit einzelne Blöcke erkennbar bleiben
export const SELECT_COLOR = new THREE.Color(0xf0a830);
/** Bauanleitung: schon gebaute Blöcke werden zu diesem Dunkelgrau hin abgedunkelt */
export const FADE_COLOR = new THREE.Color(0x0d1e2e);
/** … und im Export-Bild (weißer Grund) zu Hellgrau hin aufgehellt */
export const FADE_LIGHT = new THREE.Color(0xe4e7ea);

/** Farbe eines Blocks in `out` schreiben (linear, z. B. mit `out.set(hex)`); Ergebnis true = blass zeigen */
export type BlockTint = (gi: number, bi: number, out: THREE.Color) => boolean;

export abstract class ViewportCore {
  readonly el: HTMLDivElement;
  protected renderer: THREE.WebGLRenderer;
  protected scene = new THREE.Scene();
  protected camera = new THREE.PerspectiveCamera(50, 1, 0.1, 100000);
  /** Orthografische Ansicht (Ziffernblock 5): folgt der Perspektiv-Kamera, Bildgröße aus dem Abstand zum Ziel */
  protected ortho = new THREE.OrthographicCamera(-1, 1, 1, -1, -1000, 100000);
  protected orthoOn = false;
  /** Flugmodus läuft (Phase 37): Orbit-Steuerung ruht, sonst richtet sie die Kamera aufs Ziel */
  protected flying = false;
  protected controls: OrbitControls;
  protected meshes: THREE.InstancedMesh[] = [];
  protected grids: GridView[] = [];
  protected ghost = new THREE.Group();
  /** Markierung für Prüfungen (z. B. Räume, Lecks); unabhängig von der Platzier-Vorschau */
  protected overlay = new THREE.Group();
  protected dockGroup = new THREE.Group();
  /** Physik-Overlay (Schwerpunkt, Schubmittelpunkte), Koordinaten von Grid 0 */
  protected physGroup = new THREE.Group();
  /** Spiegelebenen (Phase 13), je Grid eine Untergruppe */
  protected symGroup = new THREE.Group();
  /** Vorschau einer Ebene beim Setzen per Klick */
  protected symPreview = new THREE.Group();
  /** Ins Innere schauen (Phase 18): Schnitt, je Grid 1 = ausgeblendet, Umriss der ausgeblendeten Blöcke */
  protected cut: Cut | null = null;
  protected cutMask: Array<Uint8Array | null> = [];
  protected cutGroup = new THREE.Group();
  /** Bauanleitung Schritt für Schritt: Pfeile „vorn“ (blau) und „oben“ (grün) am aktuellen Block */
  protected stepArrows = new THREE.Group();
  /** Wirkbereich des ausgewählten Blocks (Sensor, Safe Zone; 0.21) */
  protected areaGroup = new THREE.Group();
  /** Werft-Stil (Phase 22): Rahmen mit Maßen und Bauplatz; Schrift über CSS2DRenderer */
  protected frameGroup = new THREE.Group();
  protected frameOn = true;
  /** Fahrtrichtung (Phase 39) */
  readonly heading: HeadingArrow;
  protected labels = new CSS2DRenderer();
  protected ground: THREE.GridHelper | null = null;
  /** Zellebene direkt unter dem Bodenraster */
  protected groundY = -1;
  /** Ausrichtung der Ansicht (Phase 40) */
  protected alignMode: AlignMode = "auto";
  protected align: Alignment | null = null;
  private headingRaw: HeadingInfo | null = null;
  protected resizeObserver: ResizeObserver;
  protected frame = 0;
  protected selectionKeys = new Set<string>();
  /** Bauanleitung: je Block 0 = ausgeblendet, 1 = blass, 2 = normal, 3 = hervorgehoben; andere Grids aus */
  protected guide: { grid: number; state: Uint8Array } | null = null;
  /** Farbüberlagerung je Block (Funktionsansicht, Förder-Netz); null = Spielfarben */
  protected tint: BlockTint | null = null;
  /** Modelle waren vor der Überlagerung an (werden danach wieder eingeschaltet) */
  protected modelsBeforeTint = false;
  protected fadeColor = FADE_COLOR;
  /** echte Blockmodelle (Phase 7); Platzhalter bleiben unsichtbar zum Anklicken */
  protected models: ModelLayer;
  protected modelsOn = true;
  protected flamesOn = false;
  protected ghostToken = 0;
  protected bp: OpenedBlueprint | null = null;
  /** Achsenanzeige (X rot, Y grün, Z blau) wie in Blender */
  protected gizmo = new AxisGizmo();

  constructor() {
    this.el = document.createElement("div");
    this.el.className = "viewport";
    this.el.tabIndex = 0;
    this.renderer = new THREE.WebGLRenderer({ antialias: true });
    this.renderer.setPixelRatio(window.devicePixelRatio);
    this.renderer.setClearColor(0x07111b);
    this.el.append(this.renderer.domElement);

    this.scene.add(new THREE.HemisphereLight(0xdfe8f0, 0x30343a, 1.6));
    const sun = new THREE.DirectionalLight(0xffffff, 1.4);
    sun.position.set(0.6, 1, 0.4);
    this.scene.add(sun);
    const fill = new THREE.DirectionalLight(0xffffff, 0.5);
    fill.position.set(-0.5, -0.3, -0.8);
    this.scene.add(fill);
    this.scene.add(this.ghost);
    this.scene.add(this.overlay);
    this.scene.add(this.dockGroup);
    this.scene.add(this.physGroup);
    this.scene.add(this.symGroup);
    this.scene.add(this.symPreview);
    this.scene.add(this.cutGroup);
    this.scene.add(this.stepArrows);
    this.scene.add(this.areaGroup);
    this.scene.add(this.frameGroup);
    this.heading = new HeadingArrow(this.scene);
    this.labels.domElement.className = "dim-layer";
    this.models = new ModelLayer(this.scene);

    this.controls = new OrbitControls(this.camera, this.renderer.domElement);
    this.controls.enableDamping = true;
    this.controls.screenSpacePanning = true;
    this.controls.zoomToCursor = true;
    // Blender-Steuerung: mittlere Taste dreht, Umschalt + mittlere verschiebt, Strg + mittlere zoomt (Verschieben/
    // Zoomen tauschbar im Reiter „Tastenbelegung“); ohne mittlere Taste dasselbe mit Alt + links („3-Tasten-Maus
    // emulieren“, abschaltbar). Strg + links verschiebt ebenfalls (Phase 43). Linke Taste wählt sonst aus, rechte
    // öffnet das Kontextmenü (Editor).
    this.controls.mouseButtons = { LEFT: null, MIDDLE: THREE.MOUSE.ROTATE, RIGHT: null };
    const canvas = this.renderer.domElement;
    canvas.addEventListener("pointerdown", (e) => {
      const m = mouse();
      const [pan, zoom] = m.pan === "Ctrl" ? [e.ctrlKey, e.shiftKey] : [e.shiftKey, e.ctrlKey];
      const ctrlLeft = e.button === 0 && e.ctrlKey && !e.altKey;
      const want = pan || ctrlLeft ? THREE.MOUSE.PAN : zoom ? THREE.MOUSE.DOLLY : THREE.MOUSE.ROTATE;
      // OrbitControls tauscht bei gedrückter Strg-, Umschalt- oder Meta-Taste selbst Drehen und Verschieben – das hier
      // ausgleichen, sonst dreht „Umschalt + mittlere Taste“ statt zu verschieben
      const mod = e.ctrlKey || e.shiftKey || e.metaKey;
      const drag = !mod ? want : want === THREE.MOUSE.PAN ? THREE.MOUSE.ROTATE : want === THREE.MOUSE.ROTATE ? THREE.MOUSE.PAN : want;
      this.controls.mouseButtons.MIDDLE = drag;
      this.controls.mouseButtons.LEFT = (e.altKey && m.altEmulate) || ctrlLeft ? drag : null;
    }, { capture: true });
    canvas.addEventListener("contextmenu", (e) => e.preventDefault());

    this.resizeObserver = new ResizeObserver(() => this.resize());
    this.resizeObserver.observe(this.el);
    this.el.append(this.gizmo.el, this.labels.domElement);
    const loop = () => {
      this.frame = requestAnimationFrame(loop);
      if (!this.flying) this.controls.update();
      this.renderer.render(this.scene, this.activeCamera());
      this.labels.render(this.scene, this.activeCamera());
      this.gizmo.update(this.camera.quaternion);
    };
    loop();
  }

  /** Kamera, mit der gezeichnet und gepickt wird */
  protected activeCamera(): THREE.Camera {
    if (!this.orthoOn) return this.camera;
    const c = this.camera;
    const o = this.ortho;
    o.position.copy(c.position);
    o.quaternion.copy(c.quaternion);
    // gleicher Bildausschnitt wie die Perspektive in der Entfernung des Drehpunkts
    const d = c.position.distanceTo(this.controls.target);
    const h = d * Math.tan(THREE.MathUtils.degToRad(c.fov / 2));
    o.left = -h * c.aspect; o.right = h * c.aspect; o.top = h; o.bottom = -h;
    o.near = -d * 20;
    o.far = c.far;
    o.updateProjectionMatrix();
    o.updateMatrixWorld(true);
    return o;
  }

  get canvas(): HTMLCanvasElement {
    return this.renderer.domElement;
  }

  protected resize(): void {
    this.labels.setSize(Math.max(1, this.el.clientWidth), Math.max(1, this.el.clientHeight));
    const w = Math.max(1, this.el.clientWidth);
    const h = Math.max(1, this.el.clientHeight);
    this.renderer.setSize(w, h, false);
    this.camera.aspect = w / h;
    this.camera.updateProjectionMatrix();
  }

  /** Blaupause zeigen. `keepCamera`: nach einer Bearbeitung die Kamera nicht zurücksetzen. */
  show(bp: OpenedBlueprint, keepCamera = false): void {
    this.clear();
    this.guide = null;
    this.grids = bp.grids;
    if (!bp.grids.length) return;
    const before = this.align;
    this.align = alignment(bp, this.alignMode, keepCamera && before?.cockpit === null ? before.grid : null);
    // Ausrichtung gewechselt (z. B. Hauptcockpit festgelegt): Kamera neu einpassen, sonst schaut sie ins Leere
    if (before && (before.grid !== this.align.grid || before.cockpit !== this.align.cockpit)) keepCamera = false;
    const base = this.align.base;
    const geom = new THREE.BoxGeometry(1, 1, 1);
    bp.grids.forEach((g) => {
      const mesh = this.gridMesh(g, geom);
      mesh.matrixAutoUpdate = false;
      mesh.matrix.copy(base.clone().multiply(poseMatrix(g.pose)));
      mesh.updateMatrixWorld(true);
      if (g.blockCount) mesh.computeBoundingBox();
      this.scene.add(mesh);
      this.meshes.push(mesh);
    });
    // Boden unter dem größten Grid, wenn es achsparallel liegt, sonst unter dem Grid der Ausrichtung
    const big = largestGrid(bp.grids);
    const gi = axisAligned(this.meshes[big].matrix) ? big : this.align.grid;
    const gr = buildGround(bp.grids[gi], this.meshes[gi].matrix);
    this.ground = gr.ground;
    this.groundY = gr.y;
    this.scene.add(this.ground);
    this.applyHeading();
    this.updateFrame();
    this.applyCut();
    if (!keepCamera) this.fitAll();
    this.bp = bp;
    this.loadModels();
  }

  /** Echte Modelle laden (wenn eingeschaltet); fertige Grids ersetzen ihre Platzhalter. */
  protected loadModels(): void {
    this.models.clear();
    if (!this.modelsOn || !this.bp) return;
    void this.models.build(this.bp, (gi) => this.meshes[gi].matrix, (gi) => {
      const mesh = this.meshes[gi];
      if (!mesh) return;
      (mesh.material as THREE.Material).visible = false;
      this.models.setGridVisible(gi, mesh.visible);
      if (this.flamesOn) this.models.setFlames(true, this.bp);
      this.applySelectionColors();
    });
  }

  /** Umschalter „Modelle / Platzhalter“. */
  setModels(on: boolean): void {
    if (on === this.modelsOn) return;
    this.modelsOn = on;
    for (const m of this.meshes) (m.material as THREE.Material).visible = true;
    this.loadModels();
  }

  get modelsEnabled(): boolean {
    return this.modelsOn;
  }

  protected gridMesh(g: GridView, geom: THREE.BoxGeometry): THREE.InstancedMesh {
    const material = new THREE.MeshStandardMaterial({ roughness: 0.75, metalness: 0.1 });
    const mesh = new THREE.InstancedMesh(geom, material, Math.max(1, g.blockCount));
    mesh.count = g.blockCount;
    this.writeMatrices(mesh, g, null);
    return mesh;
  }

  /** Quader setzen; `state[i] === 0` blendet einen Block aus (Größe 0). */
  protected writeMatrices(mesh: THREE.InstancedMesh, g: GridView, state: Uint8Array | null): void {
    const m = new THREE.Matrix4();
    const pos = new THREE.Vector3();
    const scale = new THREE.Vector3();
    const q = new THREE.Quaternion();
    const b = g.boxes;
    for (let i = 0; i < g.blockCount; i++) {
      pos.set(b[i * 6], b[i * 6 + 1], b[i * 6 + 2]);
      if (state && state[i] === 0) scale.set(0, 0, 0);
      else scale.set(Math.max(0.05, b[i * 6 + 3] - GAP), Math.max(0.05, b[i * 6 + 4] - GAP), Math.max(0.05, b[i * 6 + 5] - GAP));
      mesh.setMatrixAt(i, m.compose(pos, q, scale));
    }
    mesh.instanceMatrix.needsUpdate = true;
  }

  protected abstract applyCut(): number;
  protected abstract applySelectionColors(): void;

  /** Zellkante von Grid 0 (m) */
  get cellSize(): number {
    return this.grids[0]?.cellM ?? 2.5;
  }

  setGridVisible(grid: number, visible: boolean): void {
    if (this.meshes[grid]) this.meshes[grid].visible = visible;
    this.models.setGridVisible(grid, visible);
    if (this.cut?.grid === grid) this.applyCut();
    this.updateFrame();
  }

  /** Rahmen mit Maßen, Bauplatz und Fahrtrichtung neu aufbauen (nach Blaupause, Grids ein-/ausblenden) */
  protected updateFrame(): void {
    // Beschriftungen stecken in einer Untergruppe: deren HTML entfernt CSS2DRenderer beim clear() nicht
    this.frameGroup.traverse((o) => { if (o instanceof CSS2DObject) o.element.remove(); });
    this.frameGroup.clear();
    const bounds = new THREE.Box3();
    for (const mesh of this.meshes) {
      if (mesh.visible && mesh.boundingBox && mesh.count > 0) bounds.union(mesh.boundingBox.clone().applyMatrix4(mesh.matrix));
    }
    this.heading.update(bounds);
    if (this.frameOn) this.frameGroup.add(buildFrame(bounds, (m) => `${fmtNumber(m, 1)} m`));
  }

  /** Ausrichtung der Ansicht ändern (Phase 40): neu aufbauen und einpassen */
  setAlignMode(mode: AlignMode): void {
    this.alignMode = mode;
    if (this.bp) this.show(this.bp, false);
  }

  get alignModeValue(): AlignMode {
    return this.alignMode;
  }

  /** Fahrtrichtung (Richtung in Achsen von Grid 0) */
  setHeading(info: HeadingInfo | null): void {
    this.headingRaw = info;
    this.applyHeading();
  }

  private applyHeading(): void {
    const i = this.headingRaw, m = this.meshes[0]?.matrix;
    const f = i && m ? new THREE.Vector3(...i.forward).transformDirection(m) : null;
    this.heading.setInfo(i && f ? { ...i, forward: [f.x, f.y, f.z] } : i);
  }

  /** Rahmen und Maße an/aus */
  setFrame(on: boolean): void {
    this.frameOn = on;
    this.updateFrame();
  }

  get frameEnabled(): boolean {
    return this.frameOn;
  }

  /** Kamera auf alles Sichtbare ausrichten. */
  fitAll(): void {
    const bounds = new THREE.Box3();
    for (const mesh of this.meshes) {
      if (mesh.visible && mesh.boundingBox) bounds.union(mesh.boundingBox.clone().applyMatrix4(mesh.matrix));
    }
    if (bounds.isEmpty() && this.grids[0]) bounds.setFromCenterAndSize(new THREE.Vector3(), new THREE.Vector3().setScalar(this.grids[0].cellM * 8));
    this.fit(bounds);
  }

  protected fit(bounds: THREE.Box3, keepDirection = false): void {
    if (bounds.isEmpty()) return;
    const center = bounds.getCenter(new THREE.Vector3());
    // Mindestens ein paar Zellen Abstand, sonst klebt die Kamera an einzelnen Blöcken
    const minRadius = (this.grids[0]?.cellM ?? 2.5) * 4;
    const radius = Math.max(minRadius, bounds.getSize(new THREE.Vector3()).length() / 2);
    const dist = radius / Math.sin(THREE.MathUtils.degToRad(this.camera.fov / 2));
    const dir = keepDirection
      ? this.camera.position.clone().sub(this.controls.target).normalize()
      : new THREE.Vector3(1, 0.7, 1.2).normalize();
    this.controls.target.copy(center);
    this.camera.position.copy(center).add(dir.multiplyScalar(dist));
    this.camera.near = Math.max(0.05, dist / 1000);
    this.camera.far = dist * 50;
    this.camera.updateProjectionMatrix();
    this.controls.update();
  }

  protected clear(): void {
    this.models.clear();
    this.overlay.clear();
    this.dockGroup.clear();
    this.physGroup.clear();
    this.symGroup.clear();
    this.symPreview.clear();
    this.cutGroup.clear();
    this.stepArrows.clear();
    for (const mesh of this.meshes) {
      this.scene.remove(mesh);
      (mesh.material as THREE.Material).dispose();
      mesh.dispose();
    }
    if (this.meshes[0]) this.meshes[0].geometry.dispose();
    this.meshes = [];
    if (this.ground) {
      this.scene.remove(this.ground);
      this.ground.dispose();
      this.ground = null;
    }
    clearMarks(this.ghost);
  }

  dispose(): void {
    cancelAnimationFrame(this.frame);
    this.resizeObserver.disconnect();
    this.clear();
    this.controls.dispose();
    this.renderer.dispose();
  }
}
