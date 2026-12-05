// Ansicht nach Funktion (Phase 25): Blöcke in der Farbe ihrer Gruppe (Waffen, Strom, Antrieb …), Legende mit Anzahl.
// Die Gruppen kommen aus den Kategorien des Baumenüs (crates/core/src/catalog/function.rs); die Farben sind eigene Wahl.
import type { LocalizedName, OpenedBlueprint } from "../api";
import { h } from "../dom";
import { fmtNumber, lang, t } from "../i18n";
import type { Viewport } from "../viewport/scene";

/** Farben je Gruppe (eigene Festlegung, auf dunklem und hellem Grund unterscheidbar); "" = Sonstiges */
export const FUNCTION_COLORS: Record<string, number> = {
  weapons: 0xe5484d,
  power: 0xf5c518,
  propulsion: 0x3b9eff,
  logistics: 0x30a46c,
  production: 0xf76b15,
  control: 0xab4aba,
  armor: 0x8b9aa8,
  "": 0x4a5560,
};

export interface FunctionHost {
  viewport: Viewport;
  bp: () => OpenedBlueprint | null;
  rows: () => Array<{ key: string; name: LocalizedName | null }>;
}

export class FunctionView {
  active = false;
  /** hervorgehobene Gruppe (andere blass); null = alle */
  private focus: string | null = null;
  private readonly legend = h("div", { class: "func-legend" });

  constructor(private c: FunctionHost) {}

  toggle(): void {
    this.active = !this.active;
    this.focus = null;
    this.refresh();
  }

  /** Gruppe eines Blocks der aktuellen Blaupause */
  private groupOf(gi: number, bi: number): string {
    const bp = this.c.bp();
    const di = bp?.grids[gi]?.defIndex[bi];
    return (di !== undefined && bp?.defs[di]?.function) || "";
  }

  /** nach jeder Änderung der Blaupause und beim Umschalten */
  refresh(): void {
    const bp = this.c.bp();
    const vp = this.c.viewport;
    if (!this.active || !bp) {
      if (vp.tinted) vp.setTint(null);
      this.legend.remove();
      return;
    }
    vp.setTint((gi, bi, out) => {
      const k = this.groupOf(gi, bi);
      out.set(FUNCTION_COLORS[k] ?? FUNCTION_COLORS[""]);
      return this.focus !== null && k !== this.focus;
    });
    this.renderLegend(bp);
    if (!this.legend.isConnected) vp.el.append(this.legend);
  }

  private renderLegend(bp: OpenedBlueprint): void {
    const counts = new Map<string, number>();
    bp.grids.forEach((g, gi) => {
      for (let bi = 0; bi < g.blockCount; bi++) {
        const k = this.groupOf(gi, bi);
        counts.set(k, (counts.get(k) ?? 0) + 1);
      }
    });
    const l = lang();
    const rows = [...this.c.rows().map((r) => ({ key: r.key, name: r.name?.[l] ?? r.key })), { key: "", name: t("func.other") }];
    this.legend.replaceChildren(
      h("div", { class: "func-title" }, t("func.title")),
      ...rows.map((r) => {
        const n = counts.get(r.key) ?? 0;
        const b = h("button", { class: `func-item${this.focus === r.key ? " active" : ""}${n ? "" : " empty"}`, type: "button", "data-func": r.key || "other" },
          h("span", { class: "func-swatch", style: `--c:#${(FUNCTION_COLORS[r.key] ?? 0).toString(16).padStart(6, "0")}` }),
          h("span", { class: "func-name" }, r.name), h("span", { class: "func-count" }, fmtNumber(n, 0)));
        b.addEventListener("click", () => { this.focus = this.focus === r.key ? null : r.key; this.refresh(); });
        return b;
      }),
      h("div", { class: "hint small" }, t("func.legendHint")));
  }
}
