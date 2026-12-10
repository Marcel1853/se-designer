// Verschieben mit der Maus wie Blender (G): Auswahl folgt der Maus als Vorschau, X/Y/Z sperrt auf eine Achse
// (noch einmal: frei), Linksklick/Enter übernimmt, Rechtsklick/Esc bricht ab. Achsen wie im Grid und in der
// Achsenanzeige (Y = oben). Frei: waagrecht auf der Ebene durch die Auswahl; Y: senkrecht auf der Ebene zur Kamera.
import type { GridView } from "../api";
import type { GhostBox, GhostState, Viewport } from "../viewport/scene";
import type { Vec3 } from "./orient";

export class Grab {
  active = false;
  axis: 0 | 1 | 2 | null = null;
  offset: Vec3 = [0, 0, 0];
  private grid = 0;
  private blocks: number[] = [];
  private center: Vec3 = [0, 0, 0];
  private startMouse = { x: 0, y: 0 };
  private start: Vec3 | null = null;
  /** Farbe der Vorschau (Phase 46: orange, wenn vorhandene Blöcke überschrieben würden) */
  rate: (grid: number, boxes: GhostBox[], blocks: number[]) => GhostState = () => true;

  constructor(private viewport: Viewport) {}

  /** Beginnen (Mausposition beim Drücken von G) */
  begin(g: GridView, grid: number, blocks: number[], mouse: { x: number; y: number }): void {
    this.active = true;
    this.axis = null;
    this.offset = [0, 0, 0];
    this.grid = grid;
    this.blocks = blocks;
    this.startMouse = mouse;
    // Mitte der Auswahl in Zellen
    const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
    for (const b of blocks) for (let k = 0; k < 3; k++) {
      lo[k] = Math.min(lo[k], g.cells[b * 6 + k]);
      hi[k] = Math.max(hi[k], g.cells[b * 6 + k] + g.cells[b * 6 + 3 + k] - 1);
    }
    this.center = [0, 1, 2].map((k) => (lo[k] + hi[k]) / 2) as Vec3;
    this.start = this.project(mouse.x, mouse.y);
    this.preview(g);
  }

  /** Achse sperren bzw. wieder freigeben */
  setAxis(k: 0 | 1 | 2, g: GridView): void {
    this.axis = this.axis === k ? null : k;
    this.start = this.project(this.startMouse.x, this.startMouse.y);
    this.preview(g);
  }

  /** Punkt unter der Maus auf der passenden Ebene durch die Auswahl */
  private project(x: number, y: number): Vec3 | null {
    if (this.axis === 1) {
      const n = this.viewport.facingAxis(this.grid);
      return this.viewport.pointOnGridPlane(this.grid, x, y, n, this.center[n]);
    }
    return this.viewport.pointOnGridPlane(this.grid, x, y, 1, this.center[1]);
  }

  /** Maus bewegt: Versatz in ganzen Zellen neu berechnen */
  move(x: number, y: number, g: GridView): void {
    if (!this.active || !this.start) return;
    const p = this.project(x, y);
    if (!p) return;
    const d = [0, 1, 2].map((k) => Math.round(p[k] - this.start![k])) as Vec3;
    this.offset = this.axis === null ? [d[0], 0, d[2]] : ([0, 1, 2].map((k) => (k === this.axis ? d[k] : 0)) as Vec3);
    this.preview(g);
  }

  private preview(g: GridView): void {
    const boxes = this.blocks.map((b) => ({
      min: [0, 1, 2].map((k) => g.cells[b * 6 + k] + this.offset[k]) as Vec3,
      size: [g.cells[b * 6 + 3], g.cells[b * 6 + 4], g.cells[b * 6 + 5]] as Vec3,
    }));
    this.viewport.setGhost(this.grid, boxes, this.rate(this.grid, boxes, this.blocks));
  }

  /** Beenden; Ergebnis: Grid, Blöcke und Versatz (null = abgebrochen oder ohne Bewegung) */
  end(apply: boolean): { grid: number; blocks: number[]; offset: Vec3 } | null {
    this.active = false;
    this.viewport.setGhost(null, [], true);
    if (!apply || this.offset.every((v) => v === 0)) return null;
    return { grid: this.grid, blocks: this.blocks, offset: this.offset };
  }
}
