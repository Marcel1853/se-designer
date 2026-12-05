// Echte Blockmodelle (Phase 7) in der 3D-Ansicht: je (Grid, Blocktyp) ein InstancedMesh mit den Teilen des
// Modells. Blöcke ohne Modell (Panzer aus Seitenplatten, unbekannte Mods) bleiben Quader. Die Platzhalter der
// Szene bleiben unsichtbar zum Anklicken bestehen.
//
// Lackfarbe wie im Spiel (Shader `ColorizeGray`): Helligkeit der Textur, Farbton/Sättigung aus der Blockfarbe,
// gemischt über die Lackmaske (Alpha der Textur = Alpha der `_add`-Textur). Die Farbverschiebung im sRGB-HSV:
// Sättigung = y + 0,8 und Helligkeit = Texturhelligkeit + z − 0,11, abgeleitet aus `HSVOffsetToHSV`
// (S = y + 0,8; V = z + 0,55 − 0,1) und dem neutralen Grau der Texturen (V 0,56, Kommentar in
// `PixelUtilsMaterials.hlsli`). Annahme mit Herleitung, siehe docs/analyse/mwm-machbarkeit.md.
import { lodKey } from "./lod";
import { invoke } from "@tauri-apps/api/core";
import { loadTask } from "../loading";
import { t } from "../i18n";
import * as THREE from "three";
import type { GridView, OpenedBlueprint } from "../api";

const DIRS: Array<[number, number, number]> = [[0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0], [0, 1, 0], [0, -1, 0]];
const KEY_DELTA = [0, 0.8, 0.55 - 0.1 - 0.56];
const HIGHLIGHT = new THREE.Color(0xf0a830);

interface PartHead { material: string; start: number; count: number; texture: string | null; normal?: string | null; technique: string }
export interface Flame { position: [number, number, number]; direction: [number, number, number]; radius: number; damage: boolean }
export interface ModelData {
  geometry: THREE.BufferGeometry;
  parts: PartHead[];
  offset: [number, number, number] | null;
  flames: Flame[];
  flameLengthScale: number | null;
  flameDamageLengthScale: number | null;
}

/** Geladene Modelle und Texturen (bleiben über Blaupausen hinweg erhalten). */
const modelCache = new Map<string, Promise<ModelData | null>>();
const textureCache = new Map<string, Promise<THREE.Texture | null>>();

export function loadModel(key: string): Promise<ModelData | null> {
  let p = modelCache.get(key);
  if (!p) {
    p = invoke<ArrayBuffer>("block_model", { key }).then((buf) => {
      const dv = new DataView(buf);
      const jsonLen = dv.getUint32(0, true);
      const head = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 4, jsonLen))) as { vertexCount: number; indexCount: number; parts: PartHead[]; offset: [number, number, number] | null; flames: Flame[]; flameLengthScale: number | null; flameDamageLengthScale: number | null };
      let off = 4 + jsonLen;
      const pos = new Float32Array(buf, off, head.vertexCount * 3); off += pos.byteLength;
      const uv = new Float32Array(buf, off, head.vertexCount * 2); off += uv.byteLength;
      const idx = new Uint32Array(buf, off, head.indexCount);
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
      g.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
      g.setIndex(new THREE.BufferAttribute(idx, 1));
      head.parts.forEach((p, i) => g.addGroup(p.start, p.count, i));
      g.computeVertexNormals();
      g.computeBoundingSphere();
      return { geometry: g, parts: head.parts, offset: head.offset, flames: head.flames ?? [], flameLengthScale: head.flameLengthScale, flameDamageLengthScale: head.flameDamageLengthScale };
    }).catch(() => null);
    modelCache.set(key, p);
  }
  return p;
}

function loadTexture(id: string): Promise<THREE.Texture | null> {
  let p = textureCache.get(id);
  if (!p) {
    p = invoke<ArrayBuffer>("model_texture", { id }).then((buf) => {
      const dv = new DataView(buf);
      const w = dv.getUint32(0, true);
      const h = dv.getUint32(4, true);
      const t = new THREE.DataTexture(new Uint8Array(buf, 8, w * h * 4), w, h, THREE.RGBAFormat);
      t.colorSpace = THREE.SRGBColorSpace;
      t.flipY = false; // UV wie in DirectX: v = 0 oben
      t.wrapS = t.wrapT = THREE.RepeatWrapping;
      t.magFilter = THREE.LinearFilter;
      t.minFilter = THREE.LinearMipmapLinearFilter;
      t.generateMipmaps = true;
      t.needsUpdate = true;
      return t;
    }).catch(() => null);
    textureCache.set(id, p);
  }
  return p;
}

/** Normal-Map (`_ng`, Phase 19): RGB = Normale im Tangentenraum, linear (keine sRGB-Umrechnung) */
const normalCache = new Map<string, Promise<THREE.Texture | null>>();
function loadNormal(path: string): Promise<THREE.Texture | null> {
  let p = normalCache.get(path);
  if (!p) {
    p = invoke<ArrayBuffer>("model_normal", { path }).then((buf) => {
      const dv = new DataView(buf);
      const w = dv.getUint32(0, true);
      const h = dv.getUint32(4, true);
      const t = new THREE.DataTexture(new Uint8Array(buf, 8, w * h * 4), w, h, THREE.RGBAFormat);
      t.colorSpace = THREE.NoColorSpace;
      t.flipY = false;
      t.wrapS = t.wrapT = THREE.RepeatWrapping;
      t.magFilter = THREE.LinearFilter;
      t.minFilter = THREE.LinearMipmapLinearFilter;
      t.generateMipmaps = true;
      t.needsUpdate = true;
      return t;
    }).catch(() => null);
    normalCache.set(path, p);
  }
  return p;
}

/** Blockmatrix (Modellkoordinaten → Grid-Meter): Drehung aus Forward/Up-Index, Lage = Mitte + gedrehter Versatz */
export function blockMatrix(forward: number, upIdx: number, center: [number, number, number], offset: [number, number, number] | null): THREE.Matrix4 {
  const f = DIRS[forward] ?? DIRS[0];
  const u = DIRS[upIdx] ?? DIRS[4];
  const up = new THREE.Vector3(...u);
  const back = new THREE.Vector3(-f[0], -f[1], -f[2]);
  const right = new THREE.Vector3().crossVectors(new THREE.Vector3(...f), up);
  const m = new THREE.Matrix4().makeBasis(right, up, back);
  const o = new THREE.Vector3(...(offset ?? [0, 0, 0])).applyMatrix4(m);
  m.setPosition(center[0] + o.x, center[1] + o.y, center[2] + o.z);
  return m;
}

/**
 * Schadensbereich der Flammen bei Volllast (Spielcode `MyThrust.UpdateThrusterLenght` und `GetDamageCapsuleLine`):
 * L = 10 · FlameLengthScale · Zufall(höchstens 1) · Radius · 0,5 · FlameDamageLengthScale; Kapsel von der Düse
 * 2L − R lang mit Radius R (bei L ≤ R nur eine Kugel bei L). Ergebnis in Modellkoordinaten.
 */
export function flameCapsules(d: ModelData): Array<{ start: THREE.Vector3; end: THREE.Vector3; radius: number }> {
  const fls = d.flameLengthScale ?? 1;
  const fdls = d.flameDamageLengthScale ?? 1;
  return d.flames.filter((f) => f.damage && f.radius > 0).map((f) => {
    const l = 10 * fls * f.radius * 0.5 * fdls;
    const p = new THREE.Vector3(...f.position);
    const dir = new THREE.Vector3(...f.direction).normalize();
    if (l > f.radius) return { start: p, end: p.clone().addScaledVector(dir, 2 * l - f.radius), radius: f.radius };
    const c = p.clone().addScaledVector(dir, l);
    return { start: c, end: c.clone(), radius: f.radius };
  });
}

/** Kapsel als halb durchsichtiges Netz (Modellkoordinaten). */
export function capsuleMesh(c: { start: THREE.Vector3; end: THREE.Vector3; radius: number }, color: number): THREE.Mesh {
  const len = c.start.distanceTo(c.end);
  const geom = new THREE.CapsuleGeometry(c.radius, len, 6, 16);
  const mesh = new THREE.Mesh(geom, new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.22, depthWrite: false }));
  mesh.position.copy(c.start.clone().add(c.end).multiplyScalar(0.5));
  if (len > 1e-6) mesh.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), c.end.clone().sub(c.start).normalize());
  return mesh;
}

/** gemeinsame Farbe für „schon gebaut“ (Bauanleitung); die Szene setzt sie für Export-Bilder um */
export const fadeUniform = { value: new THREE.Color(0x0d1e2e) };

function paintMaterial(map: THREE.Texture | null, glass: boolean, normal: THREE.Texture | null = null): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ map, roughness: 0.6, metalness: 0.15, transparent: glass, opacity: glass ? 0.35 : 1, depthWrite: !glass });
  if (normal) {
    m.normalMap = normal;
    // DirectX-Normal-Maps: Grün zeigt nach unten (Three.js erwartet nach oben)
    m.normalScale.set(1, -1);
  }
  m.onBeforeCompile = (shader) => {
    shader.uniforms.uFade = fadeUniform;
    shader.vertexShader = "attribute vec3 aKey;\nattribute float aState;\nvarying vec3 vKey;\nvarying float vState;\n" +
      shader.vertexShader.replace("#include <begin_vertex>", "#include <begin_vertex>\n vKey = aKey; vState = aState;");
    shader.fragmentShader = `varying vec3 vKey;\nvarying float vState;\nuniform vec3 uFade;
vec3 hsv2rgbSE(vec3 c) { vec3 p = abs(fract(c.xxx + vec3(1.0, 2.0/3.0, 1.0/3.0)) * 6.0 - 3.0); return c.z * mix(vec3(1.0), clamp(p - 1.0, 0.0, 1.0), c.y); }
` + shader.fragmentShader.replace("#include <map_fragment>", `
#ifdef USE_MAP
  vec4 texel = texture2D(map, vMapUv);
#else
  vec4 texel = vec4(vec3(0.35), 1.0);
#endif
  vec3 srgb = pow(max(texel.rgb, vec3(0.0)), vec3(1.0 / 2.2));
  float v = max(max(srgb.r, srgb.g), srgb.b);
  vec3 painted = pow(hsv2rgbSE(clamp(vec3(fract(vKey.x), vKey.y, v + vKey.z), 0.0, 1.0)), vec3(2.2));
  vec3 col = mix(texel.rgb, painted, texel.a);
  if (vState > 2.5) col = mix(col, vec3(${HIGHLIGHT.r.toFixed(3)}, ${HIGHLIGHT.g.toFixed(3)}, ${HIGHLIGHT.b.toFixed(3)}), 0.6);
  else if (vState > 0.5 && vState < 1.5) col = mix(col, uFade, 0.72);
  diffuseColor.rgb *= col;
`);
  };
  return m;
}

/** Skin-Texturen je Materialname (`Location`), vom Kern (`skin_textures`) */
const skinCache = new Map<string, Promise<Record<string, string>>>();
function loadSkin(id: string): Promise<Record<string, string>> {
  let p = skinCache.get(id);
  if (!p) {
    p = invoke<Record<string, string>>("skin_textures", { id }).catch(() => ({}));
    skinCache.set(id, p);
  }
  return p;
}

const materialCache = new Map<string, Promise<THREE.MeshStandardMaterial>>();
function materialFor(part: PartHead, skin: Record<string, string> | null = null): Promise<THREE.MeshStandardMaterial> {
  const glass = part.technique === "GLASS";
  // Skin ersetzt die Textur, wenn er eine für dieses Material hat (`AssetModifier` → `Location`)
  const texture = skin?.[part.material] ?? part.texture;
  part = { ...part, texture };
  const key = `${part.texture ?? "-"}|${glass}|${part.normal ?? "-"}`;
  let p = materialCache.get(key);
  if (!p) {
    p = Promise.all([part.texture ? loadTexture(part.texture) : Promise.resolve(null), part.normal ? loadNormal(part.normal) : Promise.resolve(null)])
      .then(([t, n]) => paintMaterial(t, glass, n));
    materialCache.set(key, p);
  }
  return p;
}

/** Je Block: Instanz in einem Modell-Mesh oder im Quader-Mesh */
interface Slot { mesh: THREE.InstancedMesh; index: number; base: THREE.Matrix4 }

const ZERO = new THREE.Matrix4().makeScale(0, 0, 0);

interface GridLayer {
  group: THREE.Group;
  slots: Array<Slot | null>;
  boxes: THREE.InstancedMesh | null;
  colors: number[];
  hidden: Uint8Array;
  /** innen liegende Panzerwürfel (Phase 19): werden nicht gezeichnet, solange `cull` gilt */
  culled: Uint8Array;
}

export class ModelLayer {
  private grids: GridLayer[] = [];
  private token = 0;
  private flamesOn = false;
  private flameGroups: THREE.Group[] = [];

  constructor(private scene: THREE.Scene) {}

  clear(): void {
    this.token++;
    this.flameGroups = [];
    for (const g of this.grids) {
      this.scene.remove(g.group);
      g.group.traverse((o) => { if (o instanceof THREE.InstancedMesh) o.dispose(); });
    }
    this.grids = [];
  }

  /** Modelle für alle Grids aufbauen. `ready(gi)` meldet ein fertiges Grid (Platzhalter dann ausblenden). */
  async build(bp: OpenedBlueprint, gridMatrix: (gi: number) => THREE.Matrix4, ready: (gi: number) => void): Promise<void> {
    this.clear();
    const token = this.token;
    const keys = new Set<string>();
    for (const g of bp.grids) for (let i = 0; i < g.blockCount; i++) {
      const d = bp.defs[g.defIndex[i]];
      if (d?.known) keys.add(`${d.typeId}/${d.subtypeId}`);
    }
    const loaded = new Map<string, ModelData | null>();
    const task = loadTask(t("loading.models"), keys.size);
    try {
      await Promise.all([...keys].map(async (k) => { loaded.set(k, await loadModel(lodKey(k, bp.blockCount))); task.step(); }));
    } finally {
      task.end();
    }
    for (let gi = 0; gi < bp.grids.length; gi++) {
      if (token !== this.token) return;
      const layer = await this.buildGrid(bp, bp.grids[gi], loaded);
      if (token !== this.token) return;
      layer.group.add(this.flameGroup());
      layer.group.matrixAutoUpdate = false;
      layer.group.matrix.copy(gridMatrix(gi));
      layer.group.updateMatrixWorld(true);
      this.scene.add(layer.group);
      this.grids[gi] = layer;
      ready(gi);
    }
  }

  private async buildGrid(bp: OpenedBlueprint, g: GridView, loaded: Map<string, ModelData | null>): Promise<GridLayer> {
    const group = new THREE.Group();
    const byKey = new Map<string, number[]>();
    const plain: number[] = [];
    for (let i = 0; i < g.blockCount; i++) {
      const d = bp.defs[g.defIndex[i]];
      const k = d?.known ? `${d.typeId}/${d.subtypeId}` : "";
      if (k && loaded.get(k)) {
        const gk = `${k}|${g.skins[i] ?? ""}`;
        if (!byKey.has(gk)) byKey.set(gk, []);
        byKey.get(gk)!.push(i);
      } else plain.push(i);
    }
    const slots: Array<Slot | null> = new Array(g.blockCount).fill(null);
    for (const [gk, list] of byKey) {
      const [k, skinId] = gk.split("|");
      const data = loaded.get(k)!;
      const skin = skinId ? await loadSkin(skinId) : null;
      const mats = await Promise.all(data.parts.map((p) => materialFor(p, skin)));
      const mesh = new THREE.InstancedMesh(data.geometry, mats, list.length);
      const keyAttr = new Float32Array(list.length * 3);
      const stateAttr = new Float32Array(list.length).fill(2);
      list.forEach((bi, n) => {
        const m = blockMatrix(g.orient[bi * 2], g.orient[bi * 2 + 1], [g.boxes[bi * 6], g.boxes[bi * 6 + 1], g.boxes[bi * 6 + 2]], data.offset);
        mesh.setMatrixAt(n, g.enclosed?.[bi] ? ZERO : m);
        slots[bi] = { mesh, index: n, base: m };
        const h = g.hsv.slice(bi * 3, bi * 3 + 3);
        keyAttr.set([h[0] + KEY_DELTA[0], h[1] + KEY_DELTA[1], h[2] + KEY_DELTA[2]], n * 3);
      });
      mesh.geometry = data.geometry.clone();
      mesh.geometry.setAttribute("aKey", new THREE.InstancedBufferAttribute(keyAttr, 3));
      mesh.geometry.setAttribute("aState", new THREE.InstancedBufferAttribute(stateAttr, 1));
      mesh.instanceMatrix.needsUpdate = true;
      mesh.computeBoundingSphere();
      group.add(mesh);
    }
    // Quader für Blöcke ohne Modell
    let boxes: THREE.InstancedMesh | null = null;
    if (plain.length) {
      boxes = new THREE.InstancedMesh(new THREE.BoxGeometry(1, 1, 1), new THREE.MeshStandardMaterial({ roughness: 0.75, metalness: 0.1 }), plain.length);
      const pos = new THREE.Vector3(), sc = new THREE.Vector3(), q = new THREE.Quaternion();
      plain.forEach((bi, n) => {
        pos.set(g.boxes[bi * 6], g.boxes[bi * 6 + 1], g.boxes[bi * 6 + 2]);
        sc.set(Math.max(0.05, g.boxes[bi * 6 + 3] - 0.04), Math.max(0.05, g.boxes[bi * 6 + 4] - 0.04), Math.max(0.05, g.boxes[bi * 6 + 5] - 0.04));
        const m = new THREE.Matrix4().compose(pos, q, sc);
        boxes!.setMatrixAt(n, m);
        slots[bi] = { mesh: boxes!, index: n, base: m };
      });
      boxes.instanceMatrix.needsUpdate = true;
      group.add(boxes);
    }
    const culled = Uint8Array.from(g.enclosed ?? new Array(g.blockCount).fill(0));
    return { group, slots, boxes, colors: g.colors, hidden: Uint8Array.from(culled), culled };
  }

  /** Flammen aller Triebwerke eines Grids (unsichtbar, bis eingeschaltet). */
  private flameGroup(): THREE.Group {
    const group = new THREE.Group();
    group.visible = this.flamesOn;
    this.flameGroups.push(group);
    return group;
  }

  /** Flammen zeichnen: braucht die Blaupause für Blocktypen (beim Aufbau gemerkt). */
  setFlames(on: boolean, bp: OpenedBlueprint | null): void {
    this.flamesOn = on;
    if (on && bp) this.fillFlames(bp);
    for (const g of this.flameGroups) g.visible = on;
  }

  private fillFlames(bp: OpenedBlueprint): void {
    this.grids.forEach((layer, gi) => {
      const group = this.flameGroups[gi];
      if (!layer || !group || group.children.length) return;
      const g = bp.grids[gi];
      for (let bi = 0; bi < g.blockCount; bi++) {
        const d = bp.defs[g.defIndex[bi]];
        if (d?.typeId !== "Thrust") continue;
        void loadModel(`${d.typeId}/${d.subtypeId}`).then((data) => {
          if (!data) return;
          const m = blockMatrix(g.orient[bi * 2], g.orient[bi * 2 + 1], [g.boxes[bi * 6], g.boxes[bi * 6 + 1], g.boxes[bi * 6 + 2]], data.offset);
          for (const c of flameCapsules(data)) {
            const mesh = capsuleMesh(c, 0xff7a2a);
            mesh.applyMatrix4(m);
            group.add(mesh);
          }
        });
      }
    });
  }

  setGridVisible(gi: number, visible: boolean): void {
    if (this.grids[gi]) this.grids[gi].group.visible = visible;
  }

  isReady(gi: number): boolean {
    return !!this.grids[gi];
  }

  /** Zustand je Block: 0 aus, 1 blass, 2 normal, 3 hervorgehoben. `cull`: innen liegende Panzerwürfel weglassen
   *  (aus bei Schnitt und Bauanleitung, dort können sie sichtbar werden). */
  applyStates(gi: number, states: Uint8Array, fade: THREE.Color, cull = true): void {
    const layer = this.grids[gi];
    if (!layer) return;
    const zero = new THREE.Matrix4().makeScale(0, 0, 0);
    const color = new THREE.Color();
    const touched = new Set<THREE.InstancedMesh>();
    states.forEach((st, bi) => {
      const s = layer.slots[bi];
      if (!s) return;
      const hide = st === 0 || (cull && layer.culled[bi]) ? 1 : 0;
      if (layer.hidden[bi] !== hide) {
        s.mesh.setMatrixAt(s.index, hide ? zero : s.base);
        layer.hidden[bi] = hide;
        touched.add(s.mesh);
      }
      if (s.mesh === layer.boxes) {
        if (st === 3) color.copy(HIGHLIGHT);
        else {
          color.setRGB(layer.colors[bi * 3], layer.colors[bi * 3 + 1], layer.colors[bi * 3 + 2], THREE.SRGBColorSpace);
          if (st === 1) color.lerp(fade, 0.72);
        }
        s.mesh.setColorAt(s.index, color);
      } else {
        const a = s.mesh.geometry.getAttribute("aState") as THREE.InstancedBufferAttribute;
        if (a.getX(s.index) !== st) { a.setX(s.index, st); a.needsUpdate = true; }
      }
    });
    for (const m of touched) m.instanceMatrix.needsUpdate = true;
    if (layer.boxes?.instanceColor) layer.boxes.instanceColor.needsUpdate = true;
  }
}

/** Einzelnes Blockmodell für Vorschauen (Phase 19): eine Instanz in Standardfarbe (Farbmaske 0, −0,8, 0,55 wie
 *  neue Blöcke), Mitte im Ursprung. null = kein Modell. */
export async function previewObject(key: string): Promise<THREE.Object3D | null> {
  const data = await loadModel(key);
  if (!data) return null;
  const mats = await Promise.all(data.parts.map((p) => materialFor(p)));
  const geo = data.geometry.clone();
  geo.setAttribute("aKey", new THREE.InstancedBufferAttribute(new Float32Array([0 + KEY_DELTA[0], -0.8 + KEY_DELTA[1], 0.55 + KEY_DELTA[2]]), 3));
  geo.setAttribute("aState", new THREE.InstancedBufferAttribute(new Float32Array([2]), 1));
  const mesh = new THREE.InstancedMesh(geo, mats, 1);
  mesh.setMatrixAt(0, blockMatrix(0, 4, [0, 0, 0], data.offset));
  mesh.instanceMatrix.needsUpdate = true;
  mesh.computeBoundingBox();
  mesh.computeBoundingSphere();
  return mesh;
}
