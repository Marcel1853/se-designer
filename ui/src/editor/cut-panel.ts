// Ins Innere schauen (Phase 18): Bedienfeld für den Schnitt in der 3D-Ansicht. Nur Ansicht – ausgeblendete
// Blöcke bleiben in der Blaupause, belegen ihre Zellen und zählen für Physik, Luft und Bauanleitung.
import type { OpenedBlueprint } from "../api";
import { clear, h } from "../dom";
import { fmtNumber, t } from "../i18n";
import { testHooks } from "../testing";
import { cutRange, type Cut, type CutMode } from "../viewport/cut";
import type { Viewport } from "../viewport/scene";
import { short } from "../keymap";

const AXES = ["X", "Y", "Z"];
const MODES: CutMode[] = ["above", "below", "only"];
/** Umriss an/aus merken (nicht im Testmodus – dort teilt sich die App den Speicher mit Marcels Einstellungen) */
const GHOST_KEY = "se-cut-outline";

export class CutPanel {
  readonly el = h("div", { class: "cut-panel" });
  private cut: Cut | null = null;
  private hidden = 0;
  private bp: OpenedBlueprint | null = null;

  constructor(private vp: Viewport, private onChange: () => void) {
    this.el.hidden = true;
  }

  get active(): boolean {
    return !!this.cut;
  }

  /** Nach jeder Änderung der Blaupause; eine andere Blaupause schaltet den Schnitt aus. */
  refresh(bp: OpenedBlueprint, sameBlueprint: boolean): void {
    this.bp = bp;
    if (this.cut && (!sameBlueprint || !bp.grids[this.cut.grid])) { this.off(); return; }
    if (this.cut) this.apply();
  }

  toggle(grid = 0): void {
    if (this.cut) this.off();
    else this.on(grid);
  }

  /** Schnitt einschalten: Standard „über der obersten Ebene weg“ entlang Y, also das Dach ausblenden. */
  on(grid: number): void {
    const g = this.bp?.grids[grid] ?? this.bp?.grids[0];
    if (!g) return;
    let ghost = true;
    if (!testHooks.active) try { ghost = localStorage.getItem(GHOST_KEY) !== "0"; } catch { /* ohne Speicher */ }
    this.cut = { grid: this.bp!.grids[grid] ? grid : 0, axis: 1, mode: "above", value: 0, ghost };
    this.cut.value = this.startValue();
    this.apply();
  }

  off(): void {
    this.cut = null;
    this.apply();
  }

  /** Ebene verschieben (Bild↑/Bild↓); false = Schnitt ist aus */
  step(d: number): boolean {
    if (!this.cut) return false;
    const [lo, hi] = this.range();
    this.cut.value = Math.min(hi, Math.max(lo, this.cut.value + d));
    this.apply();
    return true;
  }

  private range(): [number, number] {
    const g = this.cut && this.bp?.grids[this.cut.grid];
    return g ? cutRange(g, this.cut!.axis, this.cut!.mode) : [0, 0];
  }

  /** Sinnvoller Anfang je Art: oberste bzw. unterste Ebene weg, bei „nur eine“ die Mitte */
  private startValue(): number {
    const [lo, hi] = this.range();
    const m = this.cut!.mode;
    return m === "above" ? Math.max(lo, hi - 1) : m === "below" ? Math.min(hi, lo + 1) : Math.round((lo + hi) / 2);
  }

  private apply(): void {
    this.hidden = this.vp.setCut(this.cut);
    this.render();
    this.onChange();
  }

  render(): void {
    clear(this.el);
    this.el.hidden = !this.cut;
    const cut = this.cut;
    if (!cut || !this.bp) return;
    const [lo, hi] = this.range();
    const set = (f: (c: Cut) => void) => { f(cut); this.apply(); };
    const grids = this.bp.grids;
    const gridSel = h("select", { title: t("cut.grid") }, ...grids.map((g, i) =>
      h("option", { value: String(i), selected: i === cut.grid }, t("cut.gridName", { n: i + 1, name: g.displayName ?? "" }))));
    gridSel.addEventListener("change", () => set((c) => { c.grid = Number(gridSel.value); c.value = this.startValue(); }));
    const axes = h("div", { class: "cut-axes" }, ...AXES.map((a, k) =>
      h("button", { class: k === cut.axis ? "active" : "", onclick: () => set((c) => { c.axis = k as 0 | 1 | 2; c.value = this.startValue(); }) }, a)));
    const mode = h("select", { title: t("cut.modeTitle") }, ...MODES.map((m) => h("option", { value: m, selected: m === cut.mode }, t(`cut.mode.${m}`))));
    mode.addEventListener("change", () => set((c) => { c.mode = mode.value as CutMode; c.value = this.startValue(); }));
    const num = h("input", { type: "number", class: "cut-num", value: String(cut.value), min: String(lo), max: String(hi), step: "1", title: t("cut.layer") });
    num.addEventListener("change", () => { const v = Math.round(Number(num.value)); if (Number.isFinite(v)) set((c) => { c.value = Math.min(hi, Math.max(lo, v)); }); });
    const slider = h("input", { type: "range", min: String(lo), max: String(hi), step: "1", value: String(cut.value), class: "cut-range" });
    // beim Ziehen nur die Ansicht nachführen (kein Neuaufbau, sonst reißt das Ziehen ab)
    const hiddenEl = h("div", { class: "hint small" }, t("cut.hidden", { count: this.hidden }));
    slider.addEventListener("input", () => {
      cut.value = Number(slider.value);
      num.value = slider.value;
      this.hidden = this.vp.setCut(cut);
      hiddenEl.textContent = t("cut.hidden", { count: this.hidden });
    });
    slider.addEventListener("change", () => this.apply());
    const ghost = h("input", { type: "checkbox", checked: cut.ghost });
    ghost.addEventListener("change", () => {
      if (!testHooks.active) try { localStorage.setItem(GHOST_KEY, ghost.checked ? "1" : "0"); } catch { /* ohne Speicher */ }
      set((c) => { c.ghost = ghost.checked; });
    });
    this.el.append(
      h("div", { class: "cut-head" }, h("span", {}, t("cut.title")),
        h("button", { class: "cut-off", title: short("cutToggle"), onclick: () => this.off() }, t("cut.showAll"))),
      grids.length > 1 ? gridSel : "",
      h("div", { class: "cut-row" }, axes, mode),
      h("div", { class: "cut-row" },
        h("button", { title: t("cut.down", { key: short("cutDown") }), onclick: () => this.step(-1) }, "−"), num,
        h("button", { title: t("cut.up", { key: short("cutUp") }), onclick: () => this.step(1) }, "+"),
        h("span", { class: "hint small" }, `${fmtNumber(lo, 0)} … ${fmtNumber(hi, 0)}`)),
      slider,
      h("label", { class: "check" }, ghost, t("cut.ghost")),
      hiddenEl,
      h("div", { class: "hint small" }, t("cut.keys", { toggle: short("cutToggle"), up: short("cutUp"), down: short("cutDown") })),
    );
  }
}
