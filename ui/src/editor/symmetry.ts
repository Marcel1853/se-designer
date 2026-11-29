// Spiegelmodus (Phase 13): Ebenen X/Y/Z wie im Spiel (Zelle, „zwischen Zellen“), Vorschau der Spiegelkopien und
// das Panel zum Setzen. Gerechnet und gespeichert wird im Kern (blueprint/edit/symmetry.rs).
import type { SymPlane, Vec3 } from "../api";
import { h } from "../dom";
import { t } from "../i18n";
import type { GhostBox } from "../viewport/scene";

/** Doppelte Koordinate der Ebene wie im Spiel: 2 · Zelle − Odd (`MirrorBlockByPlane`) */
export const plane2 = (p: SymPlane) => 2 * p.cell - (p.odd ? 1 : 0);

/** Vorschau: Kopien der Kästen an allen aktiven Ebenen (X, dann Y, dann Z – wie beim Bauen). */
export function mirrorBoxes(boxes: GhostBox[], planes: Array<SymPlane | null>): GhostBox[] {
  let set = [...boxes];
  planes.forEach((p, axis) => {
    if (!p) return;
    const add: GhostBox[] = [];
    for (const b of set) {
      const c2 = b.min.map((m, k) => 2 * m + b.size[k] - 1);
      c2[axis] = 2 * plane2(p) - c2[axis];
      const min = c2.map((c, k) => Math.floor((c - (b.size[k] - 1)) / 2)) as Vec3;
      if (min.every((v, k) => v === b.min[k])) continue; // liegt auf der Ebene
      add.push({ min, size: b.size });
    }
    set = set.concat(add);
  });
  return set;
}

export interface SymmetryContext {
  on: boolean;
  planes: Array<SymPlane | null>;
  /** Achse, deren Ebene der nächste Klick setzt */
  picking: number | null;
  toggle: () => void;
  set: (axis: number, plane: SymPlane | null) => void;
  pick: (axis: number | null) => void;
}

const AXES = ["X", "Y", "Z"];

export function symmetryBox(ctx: SymmetryContext): HTMLElement {
  const on = h("label", { class: "check" }, h("input", { type: "checkbox", checked: ctx.on }), t("symmetry.mode"));
  on.querySelector("input")!.addEventListener("change", () => ctx.toggle());
  const rows = AXES.map((name, axis) => {
    const p = ctx.planes[axis];
    const active = h("input", { type: "checkbox", checked: !!p });
    active.addEventListener("change", () => ctx.set(axis, active.checked ? { cell: 0, odd: false } : null));
    const cell = h("input", { type: "number", value: String(p?.cell ?? 0), step: "1", disabled: !p, class: "sym-cell" });
    cell.addEventListener("change", () => { const v = Math.round(Number(cell.value)); if (p && Number.isFinite(v)) ctx.set(axis, { ...p, cell: v }); });
    const odd = h("input", { type: "checkbox", checked: !!p?.odd, disabled: !p });
    odd.addEventListener("change", () => { if (p) ctx.set(axis, { ...p, odd: odd.checked }); });
    const pickBtn = h("button", { class: ctx.picking === axis ? "active small" : "small", title: t("symmetry.pickHint") }, t("symmetry.pick"));
    pickBtn.addEventListener("click", () => ctx.pick(ctx.picking === axis ? null : axis));
    return h("div", { class: `sym-row sym-${name.toLowerCase()}` },
      h("label", { class: "check" }, active, h("strong", {}, name)),
      cell,
      h("label", { class: "check small", title: t("symmetry.oddHint") }, odd, t("symmetry.odd")),
      pickBtn);
  });
  return h("div", { class: "sym-box" },
    on,
    ...rows,
    ctx.picking !== null ? h("p", { class: "hint small" }, t("symmetry.picking", { axis: AXES[ctx.picking] })) : "",
    h("p", { class: "hint small" }, t("symmetry.note")));
}
