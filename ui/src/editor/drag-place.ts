// Blöcke ziehen (Phase 44): Block in der Hand, Umschalt + Ziehen setzt eine Reihe oder Fläche. Die Fläche liegt auf
// der Schicht, in die der erste Block kommt (quer zur angeklickten Seite); entlang einer Achse gezogen = Reihe.
// Schrittweite = gedrehte Blockgröße, belegte Zellen werden übersprungen. Esc/Rechtsklick bricht ab.
import type { Viewport } from "../viewport/scene";
import type { Vec3 } from "./orient";

/** Höchstzahl je Zug (Schutz vor Versehen; 50 × 50) */
export const DRAG_MAX = 2500;

export class DragPlace {
  active = false;
  grid = 0;
  private start: Vec3 = [0, 0, 0];
  private size: Vec3 = [1, 1, 1];
  private axis = 1;
  private steps: Vec3 = [0, 0, 0];
  /** Punkt unter der Maus beim Drücken (auf der Ebene durch die Blockmitte); Schritte zählen ab hier */
  private origin: Vec3 | null = null;

  constructor(private viewport: Viewport) {}

  /** Beginnen am ersten Block (`min`, gedrehte Größe) vor der Seite mit der Normalen `normal` */
  begin(grid: number, min: Vec3, size: Vec3, normal: Vec3, x: number, y: number): void {
    this.active = true;
    this.grid = grid;
    this.start = min;
    this.size = size;
    this.axis = Math.max(0, normal.findIndex((v) => v !== 0));
    this.steps = [0, 0, 0];
    // Der Strahl trifft die Ebene durch die Blockmitte schräg von der Seite woanders als die angeklickte Fläche –
    // ohne Bezug auf diesen Punkt setzte schon ein Klick ohne Bewegung mehrere Blöcke (große Blöcke, flacher Blick).
    this.origin = this.viewport.pointOnGridPlane(grid, x, y, this.axis, this.center(this.axis));
  }

  private center(k: number): number {
    return this.start[k] + (this.size[k] - 1) / 2;
  }

  /** Maus bewegt: Schritte je Achse neu bestimmen; true = geändert */
  move(x: number, y: number): boolean {
    if (!this.active) return false;
    const p = this.viewport.pointOnGridPlane(this.grid, x, y, this.axis, this.center(this.axis));
    if (!p) return false;
    const ref = this.origin;
    const next = [0, 1, 2].map((k) => (k === this.axis ? 0 : Math.round((p[k] - (ref ? ref[k] : this.center(k))) / this.size[k]))) as Vec3;
    // auf die Höchstzahl begrenzen
    const other = [0, 1, 2].filter((k) => k !== this.axis);
    const [a, b] = other;
    while ((Math.abs(next[a]) + 1) * (Math.abs(next[b]) + 1) > DRAG_MAX) {
      const k = Math.abs(next[a]) >= Math.abs(next[b]) ? a : b;
      next[k] -= Math.sign(next[k]);
    }
    if (next.every((v, k) => v === this.steps[k])) return false;
    this.steps = next;
    return true;
  }

  /** Anzahl je Richtung (für die Meldung „4 × 3“) */
  counts(): number[] {
    return [0, 1, 2].filter((k) => k !== this.axis).map((k) => Math.abs(this.steps[k]) + 1);
  }

  /** Ecken (Min) aller Blöcke des Zugs, ohne die mit belegten Zellen */
  mins(occupied: (cell: string) => boolean): Vec3[] {
    const out: Vec3[] = [];
    const range = (k: number) => Array.from({ length: Math.abs(this.steps[k]) + 1 }, (_, i) => i * Math.sign(this.steps[k] || 1));
    for (const i of range(0)) for (const j of range(1)) for (const l of range(2)) {
      const m = [this.start[0] + i * this.size[0], this.start[1] + j * this.size[1], this.start[2] + l * this.size[2]] as Vec3;
      let free = true;
      for (let x = 0; x < this.size[0] && free; x++)
        for (let y = 0; y < this.size[1] && free; y++)
          for (let z = 0; z < this.size[2] && free; z++)
            if (occupied(`${m[0] + x},${m[1] + y},${m[2] + z}`)) free = false;
      if (free) out.push(m);
    }
    return out;
  }

  end(): void {
    this.active = false;
  }
}
