// Physik (Phase 31): Gelenke (Rotor, Scharnier, Kolben) verstellen und angedockte Schiffe ausklammern.
// Gelenke und lose Grids liefert der Kern (crates/core/src/physics/joints.rs); hier nur die Eingaben.
import { api, type PhysicsLinks } from "../api";
import { h } from "../dom";
import { fmtNumber, t } from "../i18n";

export interface JointState {
  /** Grids ohne Gelenk-Verbindung zu Grid 0 nicht mitrechnen */
  exclude: boolean;
  /** gewünschter Stand je Gelenk („Grid:Block“ → Grad bzw. Meter) */
  joints: Record<string, number>;
}

export interface JointHost {
  state: () => JointState;
  set: (patch: Partial<JointState>) => void;
  blockName: (grid: number, block: number) => string;
  selectBlocks: (list: Array<[number, number]>) => void;
}

const key = (g: number, b: number) => `${g}:${b}`;

export class JointsForm {
  readonly el = h("div", { class: "phys-joints" });
  private links: PhysicsLinks = { joints: [], separate: [], docked: [] };
  private shown = "";

  constructor(private c: JointHost) {}

  /** Gelenke neu laden (nach Änderungen der Blaupause); das Formular nur bei Änderung neu zeichnen */
  async reload(): Promise<void> {
    try { this.links = await api.physicsLinks(); } catch { this.links = { joints: [], separate: [], docked: [] }; }
    const sig = JSON.stringify(this.links);
    if (sig !== this.shown) { this.shown = sig; this.render(); }
  }

  /** Eingaben für analyze_flight: nur Gelenke, die es gibt */
  input(): { excludeSeparate: boolean; joints: Array<{ grid: number; block: number; value: number }> } {
    const s = this.c.state();
    const joints = this.links.joints
      .filter((j) => s.joints[key(j.grid, j.block)] !== undefined)
      .map((j) => ({ grid: j.grid, block: j.block, value: s.joints[key(j.grid, j.block)] }));
    return { excludeSeparate: s.exclude && this.links.separate.length > 0, joints };
  }

  render(): void {
    const l = this.links;
    const s = this.c.state();
    this.el.replaceChildren();
    if (!l.joints.length && !l.separate.length) return;
    if (l.separate.length) {
      const cb = h("input", { type: "checkbox", checked: s.exclude });
      cb.addEventListener("change", () => this.c.set({ exclude: cb.checked }));
      const hint = l.docked.length ? t("physics.joints.docked", { count: l.docked.length }) : "";
      this.el.append(h("label", { class: "phys-check" }, cb, t("physics.joints.exclude", { count: l.separate.length }), hint ? h("span", { class: "hint small" }, ` (${hint})`) : ""));
    }
    if (!l.joints.length) return;
    const rows = l.joints.map((j) => {
      const k = key(j.grid, j.block);
      const rotate = j.kind === "rotate";
      const value = s.joints[k] ?? j.current;
      const label = `${this.c.blockName(j.grid, j.block)} (${t("blueprints.grid")} ${j.grid + 1})`;
      const input = h("input", { type: "number", value: String(Math.round(value * 100) / 100), step: rotate ? "5" : "0.5", placeholder: label });
      if (j.limits) { input.min = String(Math.min(...j.limits)); input.max = String(Math.max(...j.limits)); }
      input.addEventListener("change", () => {
        const v = Number(input.value);
        if (!Number.isFinite(v)) return;
        this.c.set({ joints: { ...this.c.state().joints, [k]: v } });
      });
      const unit = rotate ? "°" : "m";
      const lim = j.limits ? t("physics.joints.limits", { min: fmtNumber(Math.min(...j.limits), 1), max: fmtNumber(Math.max(...j.limits), 1), unit }) : "";
      const name = h("button", { type: "button", class: "link", title: t("physics.joints.show") }, label);
      name.addEventListener("click", () => this.c.selectBlocks([[j.grid, j.block]]));
      return h("div", { class: "phys-joint" }, name,
        h("span", { class: "phys-num" }, input, h("span", { class: "hint small" }, unit)),
        h("span", { class: "hint small" }, `${t("physics.joints.blueprint", { value: fmtNumber(j.current, 1), unit })}${lim ? ` · ${lim}` : ""}`));
    });
    const changed = Object.keys(s.joints).length > 0;
    const reset = h("button", { type: "button", class: "small", disabled: !changed }, t("physics.joints.reset"));
    reset.addEventListener("click", () => this.c.set({ joints: {} }));
    const det = h("details", { class: "phys-joints-list", open: changed },
      h("summary", {}, t("physics.joints.title", { count: l.joints.length })),
      h("div", { class: "hint small" }, t("physics.joints.hint")), ...rows, reset);
    this.el.append(det);
  }
}
