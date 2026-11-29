// 3D-Vorschau eines Blocks (Phase 19): eigenes kleines Bild mit dem echten Modell, dreht sich langsam, mit der Maus
// drehbar. Ein gemeinsamer Renderer für alle Vorschauen (WebGL-Kontexte sind begrenzt).
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { previewObject } from "../viewport/models";

let shared: { renderer: THREE.WebGLRenderer; owner: ModelPreview | null } | null = null;

export class ModelPreview {
  readonly el = document.createElement("div");
  private scene = new THREE.Scene();
  private camera = new THREE.PerspectiveCamera(35, 1, 0.01, 1000);
  private controls: OrbitControls | null = null;
  private frame = 0;
  private token = 0;

  constructor(private size = 220) {
    this.el.className = "model-preview";
    this.el.style.width = this.el.style.height = `${size}px`;
    this.scene.add(new THREE.HemisphereLight(0xdfe8f2, 0x2a2f36, 1.6));
    const sun = new THREE.DirectionalLight(0xffffff, 1.8);
    sun.position.set(3, 5, 4);
    this.scene.add(sun);
  }

  /** Block zeigen („TypeId/SubtypeId“); ohne Modell bleibt die Vorschau leer (Hinweis per CSS) */
  async show(key: string): Promise<void> {
    const token = ++this.token;
    this.el.classList.remove("no-model");
    const obj = await previewObject(key).catch(() => null);
    if (token !== this.token || !this.el.isConnected) return;
    for (const c of [...this.scene.children]) if (c instanceof THREE.InstancedMesh) this.scene.remove(c);
    if (!obj) { this.el.classList.add("no-model"); this.stop(); return; }
    this.scene.add(obj);
    const sphere = (obj as THREE.InstancedMesh).boundingSphere ?? new THREE.Sphere(new THREE.Vector3(), 1);
    const r = Math.max(0.1, sphere.radius);
    this.camera.position.set(r * 1.6, r * 1.1, r * 2.2).add(sphere.center);
    this.camera.near = r / 100;
    this.camera.far = r * 100;
    this.camera.updateProjectionMatrix();
    this.attach(sphere.center);
  }

  /** Gemeinsamen Renderer übernehmen und zeichnen */
  private attach(target: THREE.Vector3): void {
    if (!shared) shared = { renderer: new THREE.WebGLRenderer({ antialias: true, alpha: true }), owner: null };
    const r = shared.renderer;
    if (shared.owner && shared.owner !== this) shared.owner.stop();
    shared.owner = this;
    r.setPixelRatio(window.devicePixelRatio);
    r.setSize(this.size, this.size);
    this.el.replaceChildren(r.domElement);
    this.controls?.dispose();
    this.controls = new OrbitControls(this.camera, r.domElement);
    this.controls.target.copy(target);
    this.controls.enablePan = false;
    this.controls.autoRotate = true;
    this.controls.autoRotateSpeed = 1.5;
    cancelAnimationFrame(this.frame);
    const loop = () => {
      if (!this.el.isConnected || shared?.owner !== this) return this.stop();
      this.frame = requestAnimationFrame(loop);
      this.controls!.update();
      r.render(this.scene, this.camera);
    };
    loop();
  }

  stop(): void {
    cancelAnimationFrame(this.frame);
    this.controls?.dispose();
    this.controls = null;
    if (shared?.owner === this) shared.owner = null;
  }
}

/** Schwebende Vorschau neben einem Element (Blockauswahl): erscheint nach kurzem Verweilen */
let hover: { box: HTMLElement; preview: ModelPreview; timer: number } | null = null;

export function hoverPreview(anchor: HTMLElement, key: string, label: string): void {
  if (!hover) {
    const preview = new ModelPreview(170);
    const box = document.createElement("div");
    box.className = "model-hover";
    hover = { box, preview, timer: 0 };
  }
  const hv = hover;
  clearTimeout(hv.timer);
  hv.timer = window.setTimeout(() => {
    if (!anchor.isConnected || !anchor.matches(":hover")) return;
    const r = anchor.getBoundingClientRect();
    hv.box.replaceChildren(hv.preview.el, Object.assign(document.createElement("div"), { className: "model-hover-name", textContent: label }));
    hv.box.style.left = `${Math.min(window.innerWidth - 190, r.right + 8)}px`;
    hv.box.style.top = `${Math.max(8, Math.min(window.innerHeight - 210, r.top - 40))}px`;
    document.body.append(hv.box);
    void hv.preview.show(key);
  }, 600);
}

export function hideHoverPreview(): void {
  if (!hover) return;
  clearTimeout(hover.timer);
  hover.preview.stop();
  hover.box.remove();
}
