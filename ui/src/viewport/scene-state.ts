// 3D-Ansicht, Zustand je Block: Bauanleitung, Schnitt und Auswahlfarben (Teil der Kette ViewportCore → ViewportState → ViewportCamera → Viewport).
import * as THREE from "three";
import { fadeUniform } from "./models";
import { cutGhost, cutHidden, type Cut } from "./cut";
import { SELECT_COLOR, ViewportCore, type BlockTint } from "./scene-core";

export abstract class ViewportState extends ViewportCore {
  /** Blöcke einfärben (null = Spielfarben). Solange eine Überlagerung gilt, zeigt die Ansicht Quader statt Modelle. */
  setTint(tint: BlockTint | null): void {
    if (tint && !this.tint) {
      this.modelsBeforeTint = this.modelsOn;
      if (this.modelsOn) this.setModels(false);
    }
    const restore = !tint && this.tint && this.modelsBeforeTint;
    this.tint = tint;
    if (restore) this.setModels(true);
    this.applySelectionColors();
  }

  get tinted(): boolean {
    return !!this.tint;
  }

  private marks: THREE.Group | null = null;

  /** Marken an Anschlüssen (Förder-Lücken, Phase 27): Zelle und Richtung im Grid; durch Wände sichtbar. null = aus */
  setMarks(list: Array<{ grid: number; cell: [number, number, number]; dir: [number, number, number] }> | null): void {
    if (!this.marks) { this.marks = new THREE.Group(); this.scene.add(this.marks); }
    for (const c of this.marks.children) if (c instanceof THREE.Mesh) { c.geometry.dispose(); (c.material as THREE.Material).dispose(); }
    this.marks.clear();
    for (const m of list ?? []) {
      const g = this.grids[m.grid];
      const mesh = this.meshes[m.grid];
      if (!g || !mesh) continue;
      const s = g.cellM;
      const dot = new THREE.Mesh(new THREE.SphereGeometry(s * 0.35, 16, 8), new THREE.MeshBasicMaterial({ color: 0xff3b30, depthTest: false, transparent: true, opacity: 0.9 }));
      dot.renderOrder = 10;
      dot.position.set((m.cell[0] + m.dir[0] / 2) * s, (m.cell[1] + m.dir[1] / 2) * s, (m.cell[2] + m.dir[2] / 2) * s).applyMatrix4(mesh.matrix);
      this.marks.add(dot);
    }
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
  protected stateOf(gi: number): Uint8Array | null {
    if (this.guide) return this.guide.grid === gi ? this.guide.state : null;
    const m = this.cutMask[gi];
    return m ? m.map((v) => (v ? 0 : 2)) : null;
  }

  /** Schnitt setzen (null = alles zeigen). Ergebnis: Zahl der ausgeblendeten Blöcke. */
  setCut(cut: Cut | null): number {
    this.cut = cut;
    return this.applyCut();
  }

  protected applyCut(): number {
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

  /** Vom Schnitt ausgeblendet? */
  protected cutAway(gi: number, block: number | undefined): boolean {
    return !this.guide && block !== undefined && !!this.cutMask[gi]?.[block];
  }

  /** Auswahl hervorheben: ausgewählte Blöcke in der Akzentfarbe. Schlüssel „grid:block“. */
  setSelection(keys: Set<string>): void {
    this.selectionKeys = keys;
    this.applySelectionColors();
  }

  protected applySelectionColors(): void {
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
          let dim = st === 1;
          if (this.tint) dim = this.tint(gi, i, color) || dim;
          // Spielfarben sind sRGB, Three.js rechnet linear
          else color.setRGB(g.colors[i * 3], g.colors[i * 3 + 1], g.colors[i * 3 + 2], THREE.SRGBColorSpace);
          if (dim) color.lerp(this.fadeColor, 0.72);
        }
        mesh.setColorAt(i, color);
      }
      if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
      if (states) this.models.applyStates(gi, states, this.fadeColor, !this.guide && !this.cutMask[gi]);
    });
  }
}
