// 3D-Ansicht: Platzhalterquader je Block (InstancedMesh je Grid), Kamera wie in Blender. Teile in eigenen Dateien:
// Achsenanzeige (gizmo), Platzier-Vorschau (ghost), Spiegelebenen (sym-planes), Schnitt (cut), Export-Rand (snapshot).
//
// Koordinaten wie im Spiel: rechtshändig, Y oben, vorne = −Z (wie Three.js). Ein Grid liegt laut
// <PositionAndOrientation> mit rechts = vorne × oben, oben, hinten = −vorne. Alle Grids werden relativ
// zum ersten Grid gezeigt, damit Subgrids an Rotoren/Kolben richtig sitzen.
//
// Kamera (Blender): mittlere Maustaste drehen, Umschalt + mittlere verschieben, Rad zoomen,
// Alt + linke drehen (ohne mittlere Taste). Rechte Taste löscht Blöcke (Editor). Ziffernblock 1/3/7 Ansichten (Strg = Gegenseite),
// Ziffernblock , oder Punkt = Auswahl zentrieren, Pos1 = alles zeigen.
import * as THREE from "three";
import { blockMatrix, fadeUniform, ModelLayer } from "./models";
import { AxisGizmo } from "./gizmo";
import { fillGhost, type GhostBox } from "./ghost";
import { cropWhite } from "./snapshot";
import { symmetryPlane } from "./sym-planes";
import { cutGhost, cutHidden, type Cut } from "./cut";
import { CSS2DRenderer } from "three/examples/jsm/renderers/CSS2DRenderer.js";
import { buildFrame } from "./frame";
import { fmtNumber } from "../i18n";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import type { BlockArea, GridView, OpenedBlueprint, Pose, SymPlane } from "../api";
import type { Vec3 } from "../editor/orient";

export interface Hit {
  grid: number;
  /** null = Boden (leere Blaupause) */
  block: number | null;
  /** Flächennormale in Grid-Achsen */
  normal: Vec3;
  /** getroffene Zelle in Grid-Koordinaten */
  cell: Vec3;
}

export type { GhostBox } from "./ghost";

const GAP = 0.04; // Meter Abstand zwischen Quadern, damit einzelne Blöcke erkennbar bleiben
const SELECT_COLOR = new THREE.Color(0xf0a830);
/** Bauanleitung: schon gebaute Blöcke werden zu diesem Dunkelgrau hin abgedunkelt */
const FADE_COLOR = new THREE.Color(0x0d1e2e);
/** … und im Export-Bild (weißer Grund) zu Hellgrau hin aufgehellt */
const FADE_LIGHT = new THREE.Color(0xe4e7ea);

function poseMatrix(p: Pose): THREE.Matrix4 {
  const f = new THREE.Vector3(...p.forward).normalize();
  const u = new THREE.Vector3(...p.up).normalize();
  const r = new THREE.Vector3().crossVectors(f, u).normalize();
  return new THREE.Matrix4().makeBasis(r, u, f.clone().negate()).setPosition(...p.position);
}

export class Viewport {
  readonly el: HTMLDivElement;
  private renderer: THREE.WebGLRenderer;
  private scene = new THREE.Scene();
  private camera = new THREE.PerspectiveCamera(50, 1, 0.1, 100000);
  /** Orthografische Ansicht (Ziffernblock 5): folgt der Perspektiv-Kamera, Bildgröße aus dem Abstand zum Ziel */
  private ortho = new THREE.OrthographicCamera(-1, 1, 1, -1, -1000, 100000);
  private orthoOn = false;
  private controls: OrbitControls;
  private meshes: THREE.InstancedMesh[] = [];
  private grids: GridView[] = [];
  private ghost = new THREE.Group();
  /** Markierung für Prüfungen (z. B. Räume, Lecks); unabhängig von der Platzier-Vorschau */
  private overlay = new THREE.Group();
  /** Physik-Overlay (Schwerpunkt, Schubmittelpunkte), Koordinaten von Grid 0 */
  private physGroup = new THREE.Group();
  /** Spiegelebenen (Phase 13), je Grid eine Untergruppe */
  private symGroup = new THREE.Group();
  /** Vorschau einer Ebene beim Setzen per Klick */
  private symPreview = new THREE.Group();
  /** Ins Innere schauen (Phase 18): Schnitt, je Grid 1 = ausgeblendet, Umriss der ausgeblendeten Blöcke */
  private cut: Cut | null = null;
  private cutMask: Array<Uint8Array | null> = [];
  private cutGroup = new THREE.Group();
  /** Bauanleitung Schritt für Schritt: Pfeile „vorn“ (blau) und „oben“ (grün) am aktuellen Block */
  private stepArrows = new THREE.Group();
  /** Wirkbereich des ausgewählten Blocks (Sensor, Safe Zone; 0.21) */
  private areaGroup = new THREE.Group();
  /** Werft-Stil (Phase 22): Rahmen mit Maßen und Bauplatz; Schrift über CSS2DRenderer */
  private frameGroup = new THREE.Group();
  private frameOn = true;
  private labels = new CSS2DRenderer();
  private ground: THREE.GridHelper | null = null;
  /** Zellebene direkt unter dem Bodenraster */
  private groundY = -1;
  private resizeObserver: ResizeObserver;
  private frame = 0;
  private selectionKeys = new Set<string>();
  /** Bauanleitung: je Block 0 = ausgeblendet, 1 = blass, 2 = normal, 3 = hervorgehoben; andere Grids aus */
  private guide: { grid: number; state: Uint8Array } | null = null;
  private fadeColor = FADE_COLOR;
  /** echte Blockmodelle (Phase 7); Platzhalter bleiben unsichtbar zum Anklicken */
  private models: ModelLayer;
  private modelsOn = true;
  private flamesOn = false;
  private ghostToken = 0;
  private bp: OpenedBlueprint | null = null;
  /** Achsenanzeige (X rot, Y grün, Z blau) wie in Blender */
  private gizmo = new AxisGizmo();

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
    this.scene.add(this.physGroup);
    this.scene.add(this.symGroup);
    this.scene.add(this.symPreview);
    this.scene.add(this.cutGroup);
    this.scene.add(this.stepArrows);
    this.scene.add(this.areaGroup);
    this.scene.add(this.frameGroup);
    this.labels.domElement.className = "dim-layer";
    this.models = new ModelLayer(this.scene);

    this.controls = new OrbitControls(this.camera, this.renderer.domElement);
    this.controls.enableDamping = true;
    this.controls.screenSpacePanning = true;
    this.controls.zoomToCursor = true;
    // Blender-Steuerung: mittlere Taste dreht, Umschalt + mittlere verschiebt, Strg + mittlere zoomt; ohne mittlere
    // Taste dasselbe mit Alt + links („3-Tasten-Maus emulieren“). Linke Taste wählt aus, rechte öffnet das Kontextmenü
    // (Editor).
    this.controls.mouseButtons = { LEFT: null, MIDDLE: THREE.MOUSE.ROTATE, RIGHT: null };
    const canvas = this.renderer.domElement;
    canvas.addEventListener("pointerdown", (e) => {
      const drag = e.shiftKey ? THREE.MOUSE.PAN : e.ctrlKey ? THREE.MOUSE.DOLLY : THREE.MOUSE.ROTATE;
      this.controls.mouseButtons.MIDDLE = drag;
      this.controls.mouseButtons.LEFT = e.altKey ? drag : null;
    }, { capture: true });
    canvas.addEventListener("contextmenu", (e) => e.preventDefault());

    this.resizeObserver = new ResizeObserver(() => this.resize());
    this.resizeObserver.observe(this.el);
    this.el.append(this.gizmo.el, this.labels.domElement);
    const loop = () => {
      this.frame = requestAnimationFrame(loop);
      this.controls.update();
      this.renderer.render(this.scene, this.activeCamera());
      this.labels.render(this.scene, this.activeCamera());
      this.gizmo.update(this.camera.quaternion);
    };
    loop();
  }

  /** Kamera, mit der gezeichnet und gepickt wird */
  private activeCamera(): THREE.Camera {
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

  get canvas(): HTMLCanvasElement {
    return this.renderer.domElement;
  }

  private resize(): void {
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
    const base = poseMatrix(bp.grids[0].pose).invert();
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
    this.addGround(bp.grids[0]);
    this.updateFrame();
    this.applyCut();
    if (!keepCamera) this.fitAll();
    this.bp = bp;
    this.loadModels();
  }

  /** Echte Modelle laden (wenn eingeschaltet); fertige Grids ersetzen ihre Platzhalter. */
  private loadModels(): void {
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

  /**
   * Bodenraster unter dem ersten Grid. Die Linien liegen auf den Zellgrenzen (Zellmitten sind Vielfache der
   * Zellgröße, Grenzen also bei ±½ Zelle), damit jeder Block genau in einem Feld sitzt. Es wächst mit der
   * Blaupause mit und liegt unter den untersten Blöcken.
   */
  private addGround(g: GridView): void {
    const cell = g.cellM;
    let lo = [0, 0, 0];
    let hi = [0, 0, 0];
    if (g.blockCount) {
      lo = [Infinity, Infinity, Infinity];
      hi = [-Infinity, -Infinity, -Infinity];
      for (let i = 0; i < g.blockCount; i++) {
        for (let k = 0; k < 3; k++) {
          lo[k] = Math.min(lo[k], g.cells[i * 6 + k]);
          hi[k] = Math.max(hi[k], g.cells[i * 6 + k] + g.cells[i * 6 + 3 + k] - 1);
        }
      }
    }
    const extent = Math.max(hi[0] - lo[0], hi[2] - lo[2]) + 1;
    const n = Math.max(20, 2 * Math.ceil((extent + 10) / 2)); // gerade Zahl → Linien bei halben Zellen
    const cx = Math.round((lo[0] + hi[0]) / 2);
    const cz = Math.round((lo[2] + hi[2]) / 2);
    this.ground = new THREE.GridHelper(cell * n, n, 0x1f5a78, 0x10304a);
    this.ground.position.set((cx + 0.5) * cell, (lo[1] - 0.5) * cell, (cz + 0.5) * cell);
    this.groundY = lo[1] - 1;
    this.scene.add(this.ground);
  }

  private gridMesh(g: GridView, geom: THREE.BoxGeometry): THREE.InstancedMesh {
    const material = new THREE.MeshStandardMaterial({ roughness: 0.75, metalness: 0.1 });
    const mesh = new THREE.InstancedMesh(geom, material, Math.max(1, g.blockCount));
    mesh.count = g.blockCount;
    this.writeMatrices(mesh, g, null);
    return mesh;
  }

  /** Quader setzen; `state[i] === 0` blendet einen Block aus (Größe 0). */
  private writeMatrices(mesh: THREE.InstancedMesh, g: GridView, state: Uint8Array | null): void {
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

  /**
   * Bauanleitung zeigen (null = aus). Andere Grids werden ausgeblendet; danach muss der Aufrufer die vom
   * Nutzer ausgeblendeten Grids wieder setzen.
   */
  setGuide(guide: { grid: number; state: Uint8Array } | null): void {
    this.guide = guide && this.meshes[guide.grid] ? guide : null;
    this.meshes.forEach((mesh, gi) => {
      mesh.visible = !this.guide || gi === this.guide.grid;
      this.models.setGridVisible(gi, mesh.visible);
      if (this.guide?.grid === gi) this.writeMatrices(mesh, this.grids[gi], this.guide.state);
    });
    this.applyCut(); // übrige Grids und Farben; während der Bauanleitung ruht der Schnitt
  }

  /** Zustand je Block (0 aus, 1 blass, 2 normal, 3 hervorgehoben) aus Bauanleitung bzw. Schnitt; null = alles normal */
  private stateOf(gi: number): Uint8Array | null {
    if (this.guide) return this.guide.grid === gi ? this.guide.state : null;
    const m = this.cutMask[gi];
    return m ? m.map((v) => (v ? 0 : 2)) : null;
  }

  /** Schnitt setzen (null = alles zeigen). Ergebnis: Zahl der ausgeblendeten Blöcke. */
  setCut(cut: Cut | null): number {
    this.cut = cut;
    return this.applyCut();
  }

  private applyCut(): number {
    for (const c of this.cutGroup.children) c.traverse((o) => { if (o instanceof THREE.Mesh || o instanceof THREE.LineSegments) { o.geometry.dispose(); (o.material as THREE.Material).dispose(); } });
    this.cutGroup.clear();
    const cut = this.cut;
    this.cutMask = this.grids.map((g, gi) => (cut && cut.grid === gi && this.meshes[gi] ? cutHidden(g, cut) : null));
    let hidden = 0;
    this.meshes.forEach((mesh, gi) => {
      if (this.guide?.grid !== gi) this.writeMatrices(mesh, this.grids[gi], this.stateOf(gi));
      const m = this.cutMask[gi];
      if (!m) return;
      hidden += m.reduce((n, v) => n + v, 0);
      if (cut!.ghost && !this.guide && mesh.visible) this.cutGroup.add(cutGhost(this.grids[gi], m, mesh.matrix, 0x9fb3c8));
    });
    this.applySelectionColors();
    return hidden;
  }

  /** Ausrichtung des Blocks im aktuellen Bauschritt zeigen (null = aus). Richtungsindex wie `GridView.orient`. */
  setStepArrows(v: { grid: number; block: number } | null): void {
    this.stepArrows.clear();
    const mesh = v && this.meshes[v.grid];
    const g = v && this.grids[v.grid];
    if (!v || !mesh || !g || v.block >= g.blockCount) return;
    const DIRV = [[0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0], [0, 1, 0], [0, -1, 0]];
    const b = g.boxes;
    const c = new THREE.Vector3(b[v.block * 6], b[v.block * 6 + 1], b[v.block * 6 + 2]);
    const len = Math.max(b[v.block * 6 + 3], b[v.block * 6 + 4], b[v.block * 6 + 5]) / 2 + g.cellM;
    this.stepArrows.matrixAutoUpdate = false;
    this.stepArrows.matrix.copy(mesh.matrix);
    for (const [k, color] of [[0, 0x4f8fe0], [1, 0x6fcf8f]] as const) {
      const d = DIRV[g.orient[v.block * 2 + k]] ?? DIRV[0];
      const arrow = new THREE.ArrowHelper(new THREE.Vector3(d[0], d[1], d[2]), c, len, color, len * 0.3, len * 0.18);
      (arrow.line.material as THREE.Material).depthTest = false;
      (arrow.cone.material as THREE.Material).depthTest = false;
      arrow.renderOrder = 3;
      this.stepArrows.add(arrow);
    }
    this.stepArrows.updateMatrixWorld(true);
  }

  /** Wirkbereich eines Blocks zeigen (null = aus): Quader bzw. Kugel in Blockkoordinaten, auf der Blockmitte */
  setArea(v: { grid: number; block: number; area: BlockArea } | null): void {
    for (const c of this.areaGroup.children) c.traverse((o) => { if (o instanceof THREE.Mesh || o instanceof THREE.LineSegments) { o.geometry.dispose(); (o.material as THREE.Material).dispose(); } });
    this.areaGroup.clear();
    const mesh = v && this.meshes[v.grid];
    const g = v && this.grids[v.grid];
    if (!v || !mesh || !g || v.block >= g.blockCount) return;
    const b = g.boxes;
    const center: [number, number, number] = [b[v.block * 6], b[v.block * 6 + 1], b[v.block * 6 + 2]];
    const color = v.area.kind === "sensor" ? 0x3fb6e0 : v.area.kind === "drill" ? 0xe05a4f : 0xf0a830;
    const a = v.area;
    const geo = a.shape === "sphere" ? new THREE.SphereGeometry(a.radius, 48, 24) : new THREE.BoxGeometry(a.max[0] - a.min[0], a.max[1] - a.min[1], a.max[2] - a.min[2]);
    const fill = new THREE.Mesh(geo, new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.1, depthWrite: false, side: THREE.DoubleSide }));
    const edges = new THREE.LineSegments(a.shape === "sphere" ? new THREE.WireframeGeometry(new THREE.SphereGeometry(a.radius, 24, 12)) : new THREE.EdgesGeometry(geo),
      new THREE.LineBasicMaterial({ color, transparent: true, opacity: a.shape === "sphere" ? 0.25 : 0.8 }));
    const local = new THREE.Group();
    if (a.shape === "box") local.position.set((a.min[0] + a.max[0]) / 2, (a.min[1] + a.max[1]) / 2, (a.min[2] + a.max[2]) / 2);
    else local.position.set(...a.center);
    local.add(fill, edges);
    // Bohrer: Abbau ohne Einsammeln (Rechtsklick) – größere, blasse Kugel
    if (a.radiusDiscard) {
      local.add(new THREE.Mesh(new THREE.SphereGeometry(a.radiusDiscard, 40, 20), new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.05, depthWrite: false, side: THREE.DoubleSide })),
        new THREE.LineSegments(new THREE.WireframeGeometry(new THREE.SphereGeometry(a.radiusDiscard, 20, 10)), new THREE.LineBasicMaterial({ color, transparent: true, opacity: 0.18 })));
    }
    // zweite Kugel (Bohrer: Erkennungsbereich) nur als feines Gitter
    if (a.second) {
      const [c, r] = a.second;
      const wire = new THREE.LineSegments(new THREE.WireframeGeometry(new THREE.SphereGeometry(r, 20, 10)), new THREE.LineBasicMaterial({ color: 0xf0d060, transparent: true, opacity: 0.35 }));
      wire.position.set(c[0] - local.position.x, c[1] - local.position.y, c[2] - local.position.z);
      local.add(wire);
    }
    this.areaGroup.matrixAutoUpdate = false;
    this.areaGroup.matrix.copy(mesh.matrix).multiply(blockMatrix(g.orient[v.block * 2], g.orient[v.block * 2 + 1], center, null));
    this.areaGroup.add(local);
    this.areaGroup.updateMatrixWorld(true);
  }

  /** Vom Schnitt ausgeblendet? */
  private cutAway(gi: number, block: number | undefined): boolean {
    return !this.guide && block !== undefined && !!this.cutMask[gi]?.[block];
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

  /** Bild der aktuellen Ansicht (für den Export): heller Grund, gebaute Blöcke hell, leerer Rand abgeschnitten. */
  snapshot(): string {
    this.renderer.setClearColor(0xffffff);
    const groundVisible = this.ground?.visible ?? false;
    if (this.ground) this.ground.visible = false;
    this.fadeColor = FADE_LIGHT;
    this.applySelectionColors();
    // doppelte Auflösung für den Druck
    const ratio = this.renderer.getPixelRatio();
    this.renderer.setPixelRatio(Math.max(2, ratio));
    this.renderer.render(this.scene, this.activeCamera());
    const src = this.renderer.domElement;
    const full = document.createElement("canvas");
    full.width = src.width;
    full.height = src.height;
    const ctx = full.getContext("2d")!;
    ctx.drawImage(src, 0, 0); // direkt nach dem Rendern, sonst ist der Puffer leer
    this.renderer.setPixelRatio(ratio);
    this.renderer.setClearColor(0x07111b);
    if (this.ground) this.ground.visible = groundVisible;
    this.fadeColor = FADE_COLOR;
    this.applySelectionColors();
    return cropWhite(full);
  }

  /** Auswahl hervorheben: ausgewählte Blöcke in der Akzentfarbe. Schlüssel „grid:block“. */
  setSelection(keys: Set<string>): void {
    this.selectionKeys = keys;
    this.applySelectionColors();
  }

  private applySelectionColors(): void {
    const color = new THREE.Color();
    fadeUniform.value.copy(this.fadeColor);
    this.meshes.forEach((mesh, gi) => {
      const g = this.grids[gi];
      const states = this.models.isReady(gi) ? new Uint8Array(g.blockCount) : null;
      const sa = this.stateOf(gi);
      for (let i = 0; i < g.blockCount; i++) {
        const st = sa ? sa[i] : 2;
        if (states) states[i] = st === 2 && this.selectionKeys.has(`${gi}:${i}`) ? 3 : st;
        if (st === 3 || (st === 2 && this.selectionKeys.has(`${gi}:${i}`))) {
          color.copy(SELECT_COLOR);
        } else {
          // Spielfarben sind sRGB, Three.js rechnet linear
          color.setRGB(g.colors[i * 3], g.colors[i * 3 + 1], g.colors[i * 3 + 2], THREE.SRGBColorSpace);
          if (st === 1) color.lerp(this.fadeColor, 0.72);
        }
        mesh.setColorAt(i, color);
      }
      if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
      if (states) this.models.applyStates(gi, states, this.fadeColor, !this.guide && !this.cutMask[gi]);
    });
  }

  private ndc(clientX: number, clientY: number): THREE.Vector2 {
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
    if (this.ground && this.grids[0] && this.grids[0].blockCount === 0) {
      const cm = this.grids[0].cellM;
      const plane = new THREE.Plane(new THREE.Vector3(0, 1, 0), -(this.groundY + 0.5) * cm);
      const p = ray.ray.intersectPlane(plane, new THREE.Vector3());
      if (p) return { grid: 0, block: null, normal: [0, 1, 0], cell: [Math.round(p.x / cm), this.groundY, Math.round(p.z / cm)] };
    }
    return null;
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
   * Vorschau im Grid: Umriss der Zellen; grün = möglich, rot = nicht möglich. Mit `model` (ein einzelner Block)
   * zusätzlich das echte Modell in seiner Ausrichtung und bei Triebwerken der Schadensbereich der Flamme.
   */
  /** `wheel`: Rad einer Radaufhängung (Mitte relativ zur Zelle `min` des Blocks, gleiche Ausrichtung). */
  setGhost(grid: number | null, boxes: GhostBox[], valid: boolean, model?: { key: string; forward: number; up: number }, wheel?: { key: string; center: Vec3 } | null,
    mounts?: Array<{ lo: Vec3; hi: Vec3 }>): void {
    const token = ++this.ghostToken;
    this.ghost.clear();
    if (grid === null || !this.meshes[grid]) return;
    fillGhost(this.ghost, this.meshes[grid].matrix, this.grids[grid], boxes, valid, !!model && this.modelsOn, model, wheel, mounts,
      () => token === this.ghostToken);
  }

  /** Flammen aller Triebwerke zeigen (Schadensbereich bei Volllast). */
  setFlames(on: boolean): void {
    this.flamesOn = on;
    this.models.setFlames(on, this.bp);
  }

  get flamesEnabled(): boolean {
    return this.flamesOn;
  }

  /** Physik-Overlay setzen (null = aus); `group` liegt in Koordinaten von Grid 0. */
  setPhysOverlay(group: THREE.Group | null): void {
    this.physGroup.clear();
    if (!group || !this.meshes[0]) return;
    this.physGroup.matrixAutoUpdate = false;
    this.physGroup.matrix.copy(this.meshes[0].matrix);
    this.physGroup.add(group);
    this.physGroup.updateMatrixWorld(true);
  }

  /** Spiegelebenen aller Grids zeigen (null = aus). Farben X rot, Y grün, Z blau; Fläche etwas größer als das Grid. */
  setSymmetryPlanes(bp: OpenedBlueprint | null): void {
    this.symGroup.clear();
    if (!bp) return;
    bp.grids.forEach((g, gi) => {
      g.symmetry?.forEach((p, axis) => { if (p && this.meshes[gi]) this.symGroup.add(symmetryPlane(g, this.meshes[gi].matrix, axis, p, false)); });
    });
  }

  /** Vorschau einer Spiegelebene beim Setzen per Klick (null = aus) */
  setSymmetryPreview(v: { bp: OpenedBlueprint; grid: number; axis: number; plane: SymPlane } | null): void {
    this.symPreview.clear();
    if (v && this.meshes[v.grid] && v.bp.grids[v.grid]) this.symPreview.add(symmetryPlane(v.bp.grids[v.grid], this.meshes[v.grid].matrix, v.axis, v.plane, true));
  }

  /** Zellkante von Grid 0 (m) */
  get cellSize(): number {
    return this.grids[0]?.cellM ?? 2.5;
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

  /** Zellen eines Grids farbig markieren (null = Markierung aus). */
  setOverlay(grid: number | null, cells: Vec3[], color: number): void {
    this.overlay.clear();
    if (grid === null || !this.meshes[grid] || !cells.length) return;
    const cm = this.grids[grid].cellM;
    const geom = new THREE.BoxGeometry(cm * 0.96, cm * 0.96, cm * 0.96);
    const mesh = new THREE.InstancedMesh(geom, new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.4, depthWrite: false, depthTest: false }), cells.length);
    mesh.renderOrder = 10; // durch den Rumpf sichtbar
    const m = new THREE.Matrix4();
    cells.forEach((c, i) => mesh.setMatrixAt(i, m.makeTranslation(c[0] * cm, c[1] * cm, c[2] * cm)));
    this.overlay.matrixAutoUpdate = false;
    this.overlay.matrix.copy(this.meshes[grid].matrix);
    this.overlay.add(mesh);
    this.overlay.updateMatrixWorld(true);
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

  setGridVisible(grid: number, visible: boolean): void {
    if (this.meshes[grid]) this.meshes[grid].visible = visible;
    this.models.setGridVisible(grid, visible);
    if (this.cut?.grid === grid) this.applyCut();
    this.updateFrame();
  }

  /** Rahmen mit Maßen und Bauplatz neu aufbauen (nach Blaupause, Grids ein-/ausblenden) */
  private updateFrame(): void {
    this.frameGroup.clear();
    if (!this.frameOn) return;
    const bounds = new THREE.Box3();
    for (const mesh of this.meshes) {
      if (mesh.visible && mesh.boundingBox && mesh.count > 0) bounds.union(mesh.boundingBox.clone().applyMatrix4(mesh.matrix));
    }
    this.frameGroup.add(buildFrame(bounds, (m) => `${fmtNumber(m, 1)} m`));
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

  private fit(bounds: THREE.Box3, keepDirection = false): void {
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

  private clear(): void {
    this.models.clear();
    this.overlay.clear();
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
    this.ghost.clear();
  }

  dispose(): void {
    cancelAnimationFrame(this.frame);
    this.resizeObserver.disconnect();
    this.clear();
    this.controls.dispose();
    this.renderer.dispose();
  }
}
