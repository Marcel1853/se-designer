// Malwerkzeug (Phase 9): Farbpalette wie im Spiel (14 Plätze), Skins, Pipette, Auswahl anmalen.
// Standardpalette aus dem Spielcode (`MyPlayer.InitDefaultColors`, Werte `MyRenderComponentBase.Old…ToHSV`):
// Grau, Rot, Grün, Blau, Gelb, Weiß, Schwarz, dann dieselben + (0; 0,15; 0,2). Farben sind ColorMaskHSV.
import { api, type OpenedBlueprint, type Vec3 } from "../api";
import { clear, h } from "../dom";
import { t } from "../i18n";
import type { Editor } from "./editor";
import { iconImg } from "./icons";

const BASE: Vec3[] = [
  [0, -1, 0], [0, 0, 0.05], [0.3333333, -0.48, -0.25], [0.575, 0, 0], [0.1222222, -0.1, 0.26], [0, -0.95, 0.4], [0, -0.96, -0.5],
];
export const DEFAULT_PALETTE: Vec3[] = [...BASE, ...BASE.map((c) => [c[0], c[1] + 0.15, c[2] + 0.2] as Vec3)];
const KEY = "se-palette";

/** ColorMaskHSV → RGB (0–255): H = x, S = y + 0,8, V = z + 0,55 − 0,1 (`HSVOffsetToHSV`, siehe blueprint/color.rs) */
export function maskToRgb(m: Vec3): [number, number, number] {
  const hh = ((m[0] % 1) + 1) % 1;
  const s = Math.min(1, Math.max(0, m[1] + 0.8));
  const v = Math.min(1, Math.max(0, m[2] + 0.45));
  const i = Math.floor(hh * 6), f = hh * 6 - i;
  const p = v * (1 - s), q = v * (1 - s * f), tt = v * (1 - s * (1 - f));
  const [r, g, b] = [[v, tt, p], [q, v, p], [p, v, tt], [p, q, v], [tt, p, v], [v, p, q]][i % 6];
  return [r * 255, g * 255, b * 255].map(Math.round) as [number, number, number];
}

export function rgbToMask(r: number, g: number, b: number): Vec3 {
  const [rr, gg, bb] = [r / 255, g / 255, b / 255];
  const max = Math.max(rr, gg, bb), min = Math.min(rr, gg, bb), d = max - min;
  let hh = 0;
  if (d > 0) {
    if (max === rr) hh = ((gg - bb) / d) % 6;
    else if (max === gg) hh = (bb - rr) / d + 2;
    else hh = (rr - gg) / d + 4;
    hh = (hh / 6 + 1) % 1;
  }
  const s = max > 0 ? d / max : 0;
  const round = (x: number) => Math.round(x * 1000) / 1000;
  return [round(hh), round(s - 0.8), round(max - 0.45)];
}

const hex = (m: Vec3) => "#" + maskToRgb(m).map((c) => c.toString(16).padStart(2, "0")).join("");

export interface PaintContext {
  editor: Editor;
  bp: () => OpenedBlueprint | null;
  owned: () => string[] | null;
  dlcName: (id: string) => string;
  status: (m: string, kind: "ok" | "error" | "hint") => void;
}

export class PaintPanel {
  readonly el = h("div", { class: "paint" });
  palette: Vec3[] = DEFAULT_PALETTE.map((c) => [...c] as Vec3);
  slot = 0;
  private skins: Array<{ id: string; name: string; dlcs: string[] }> = [];
  private useColor = true;
  private skinChoice: string | null = null; // null = Skin nicht ändern

  constructor(private ctx: PaintContext) {
    try {
      const saved = JSON.parse(localStorage.getItem(KEY) ?? "null");
      if (Array.isArray(saved) && saved.length === 14) this.palette = saved;
    } catch { /* ohne Speicher */ }
    this.apply();
  }

  private save(): void {
    try { localStorage.setItem(KEY, JSON.stringify(this.palette)); } catch { /* ohne Speicher */ }
  }

  /** Werte an den Editor geben (Malfarbe, Skin, Farbe neuer Blöcke). */
  apply(): void {
    const e = this.ctx.editor;
    e.paintColor = this.useColor ? this.palette[this.slot] : null;
    e.paintSkin = this.skinChoice;
    e.newColor = this.palette[this.slot];
  }

  /** Pipette */
  pick(color: Vec3, skin: string): void {
    const i = this.palette.findIndex((c) => c.every((v, k) => Math.abs(v - color[k]) < 0.002));
    if (i >= 0) this.slot = i;
    else { this.palette[this.slot] = color; this.save(); }
    this.skinChoice = skin;
    this.apply();
    this.render();
  }

  async loadSkins(): Promise<void> {
    try { this.skins = await api.skins(); } catch { this.skins = []; }
  }

  render(): void {
    clear(this.el);
    const sw = h("div", { class: "swatches" }, ...this.palette.map((c, i) => {
      const b = h("button", { class: `swatch${i === this.slot ? " active" : ""}`, title: `${t("paint.slot", { n: i + 1 })} · HSV ${c.map((v) => v.toFixed(2)).join(" / ")}`, style: `background:${hex(c)}` });
      b.addEventListener("click", () => { this.slot = i; this.apply(); this.render(); });
      return b;
    }));
    const picker = h("input", { type: "color", value: hex(this.palette[this.slot]) });
    picker.addEventListener("change", () => {
      const v = picker.value;
      this.palette[this.slot] = rgbToMask(parseInt(v.slice(1, 3), 16), parseInt(v.slice(3, 5), 16), parseInt(v.slice(5, 7), 16));
      this.save();
      this.apply();
      this.render();
    });
    const useColor = h("label", { class: "check small" }, h("input", { type: "checkbox", checked: this.useColor }), t("paint.useColor"));
    useColor.querySelector("input")!.addEventListener("change", (e) => { this.useColor = (e.target as HTMLInputElement).checked; this.apply(); });
    const owned = this.ctx.owned();
    const skinSel = h("select", {},
      h("option", { value: "keep", selected: this.skinChoice === null }, t("paint.skinKeep")),
      h("option", { value: "", selected: this.skinChoice === "" }, t("paint.skinNone")),
      ...this.skins.map((s) => {
        const missing = owned ? s.dlcs.filter((d) => !owned.includes(d)) : [];
        return h("option", { value: s.id, selected: this.skinChoice === s.id, disabled: missing.length > 0 },
          `${s.name}${s.dlcs.length ? ` (${s.dlcs.map(this.ctx.dlcName).join(", ")})` : ""}${missing.length ? " 🔒" : ""}`);
      }));
    skinSel.addEventListener("change", () => { this.skinChoice = skinSel.value === "keep" ? null : skinSel.value; this.apply(); this.render(); });
    const sel = this.ctx.editor.selectedList();
    this.el.append(
      h("p", { class: "hint small" }, t("paint.hint")),
      sw,
      h("div", { class: "row" }, picker, h("span", { class: "hint small" }, t("paint.editSlot"))),
      useColor,
      h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("paint.skin")), skinSel),
      this.skinChoice ? h("div", { class: "skin-preview" }, iconImg(`skin:${this.skinChoice}`), h("span", { class: "hint small" }, t("paint.skinNameNote"))) : "",
      h("div", { class: "row wrap" },
        h("button", { disabled: !sel.length, onclick: () => void this.ctx.editor.paint(sel) }, t("paint.paintSelection", { count: sel.length })),
        h("button", { onclick: () => this.selectSameColor() }, t("paint.selectSame"))),
      h("button", { onclick: () => { this.palette = DEFAULT_PALETTE.map((c) => [...c] as Vec3); this.save(); this.apply(); this.render(); } }, t("paint.reset")),
    );
  }

  /** Alle Blöcke mit der Farbe des gewählten Platzes auswählen (z. B. um sie umzufärben). */
  private selectSameColor(): void {
    const bp = this.ctx.bp();
    if (!bp) return;
    const c = this.palette[this.slot];
    const list: Array<[number, number]> = [];
    bp.grids.forEach((g, gi) => {
      for (let i = 0; i < g.blockCount; i++) {
        if ([0, 1, 2].every((k) => Math.abs(g.hsv[i * 3 + k] - c[k]) < 0.002)) list.push([gi, i]);
      }
    });
    this.ctx.editor.select(list);
    this.ctx.status(t("paint.selected", { count: list.length }), "hint");
  }
}
