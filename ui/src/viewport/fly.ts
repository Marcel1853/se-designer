// Flugmodus (Phase 37, wie Blender „Walk/Fly Navigation“): W/A/S/D fliegen, Leertaste/C hoch/runter, Maus schaut
// (Zeiger gefangen), Mausrad = Geschwindigkeit, Umschalt = schneller. Klick/Enter behält die Position, Esc/Rechtsklick
// springt zurück. Tasten aus dem Reiter „Tastenbelegung“; solange der Flug läuft, bekommt der Editor keine Tasten.
import * as THREE from "three";
import { fmtNumber, t } from "../i18n";
import { baseActionFor, matches, short } from "../keymap";

const MOVE = ["flyForward", "flyBack", "flyLeft", "flyRight", "flyUp", "flyDown"];
const LOOK = 0.0025; // Bogenmaß je Pixel
const FAST = 4;

export class FlyNav {
  private held = new Set<string>();
  private fast = false;
  private yaw: number;
  private pitch: number;
  private last = performance.now();
  private frame = 0;
  private hint = document.createElement("div");
  private off: Array<() => void> = [];
  private locked = false;
  private ended = false;

  constructor(
    private camera: THREE.PerspectiveCamera,
    private canvas: HTMLCanvasElement,
    host: HTMLElement,
    private speed: number,
    private done: (keep: boolean) => void,
  ) {
    const e = new THREE.Euler().setFromQuaternion(camera.quaternion, "YXZ");
    this.yaw = e.y;
    this.pitch = e.x;
    this.hint.className = "fly-hint";
    host.append(this.hint);
    this.showHint();
    const on = <K extends keyof WindowEventMap>(type: K, f: (ev: WindowEventMap[K]) => void, opts: AddEventListenerOptions = { capture: true }) => {
      window.addEventListener(type, f, opts);
      this.off.push(() => window.removeEventListener(type, f, opts));
    };
    on("keydown", (ev) => this.key(ev, true));
    on("keyup", (ev) => this.key(ev, false));
    on("mousemove", (ev) => this.look(ev.movementX, ev.movementY));
    on("pointerdown", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      if (ev.button === 0) this.end(true);
      else if (ev.button === 2) this.end(false);
    });
    on("wheel", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      this.speed = THREE.MathUtils.clamp(this.speed * (ev.deltaY < 0 ? 1.25 : 0.8), 0.5, 5000);
      this.showHint();
    }, { capture: true, passive: false });
    on("blur", () => this.held.clear());
    // Bei gefangenem Zeiger nimmt die Ansicht Esc selbst (Zeiger frei, keine Taste für uns): dann wie Esc beenden
    const lockChange = () => {
      if (document.pointerLockElement === canvas) this.locked = true;
      else if (this.locked) this.end(false);
    };
    document.addEventListener("pointerlockchange", lockChange);
    this.off.push(() => document.removeEventListener("pointerlockchange", lockChange));
    // Zeiger fangen, damit die Maus endlos schauen kann (ohne Unterstützung: Bewegung im Fenster reicht auch)
    try { void Promise.resolve(canvas.requestPointerLock()).catch(() => { /* ohne Fangen weiter */ }); } catch { /* dito */ }
    const loop = () => {
      this.frame = requestAnimationFrame(loop);
      this.step();
    };
    loop();
  }

  private key(ev: KeyboardEvent, down: boolean): void {
    ev.preventDefault();
    ev.stopPropagation();
    this.fast = ev.shiftKey;
    if (down && ev.key === "Escape") return this.end(false);
    if (down && ev.key === "Enter") return this.end(true);
    if (down && !ev.repeat && matches("flyToggle", ev)) return this.end(true); // dieselbe Taste beendet den Flug
    const a = baseActionFor(ev, MOVE);
    if (!a) return;
    if (down && ev.repeat && !this.held.has(a)) return; // gehaltene Starttaste (z. B. Leertaste) nicht als Flug
    if (down) this.held.add(a); else this.held.delete(a);
  }

  private look(dx: number, dy: number): void {
    this.yaw -= dx * LOOK;
    this.pitch = THREE.MathUtils.clamp(this.pitch - dy * LOOK, -1.55, 1.55);
    this.camera.quaternion.setFromEuler(new THREE.Euler(this.pitch, this.yaw, 0, "YXZ"));
  }

  private step(): void {
    const now = performance.now();
    const dt = Math.min(0.1, (now - this.last) / 1000);
    this.last = now;
    if (!this.held.size) return;
    const fwd = new THREE.Vector3(0, 0, -1).applyQuaternion(this.camera.quaternion);
    const right = new THREE.Vector3(1, 0, 0).applyQuaternion(this.camera.quaternion);
    const dir = new THREE.Vector3();
    const h = (id: string) => (this.held.has(id) ? 1 : 0);
    dir.addScaledVector(fwd, h("flyForward") - h("flyBack"));
    dir.addScaledVector(right, h("flyRight") - h("flyLeft"));
    dir.y += h("flyUp") - h("flyDown");
    if (dir.lengthSq() === 0) return;
    this.camera.position.addScaledVector(dir.normalize(), this.speed * (this.fast ? FAST : 1) * dt);
  }

  private showHint(): void {
    const k = (id: string) => short(id);
    this.hint.textContent = t("fly.hint", {
      move: [k("flyForward"), k("flyLeft"), k("flyBack"), k("flyRight")].join("/"),
      up: k("flyUp"), down: k("flyDown"), toggle: k("flyToggle"), speed: fmtNumber(this.speed, this.speed < 10 ? 1 : 0),
    });
  }

  /** Richtung, in die die Kamera schaut (für den neuen Drehpunkt) */
  forward(): THREE.Vector3 {
    return new THREE.Vector3(0, 0, -1).applyQuaternion(this.camera.quaternion);
  }

  end(keep: boolean): void {
    if (this.ended) return;
    this.ended = true;
    cancelAnimationFrame(this.frame);
    this.off.forEach((f) => f());
    this.hint.remove();
    if (document.pointerLockElement === this.canvas) document.exitPointerLock();
    this.done(keep);
  }
}
