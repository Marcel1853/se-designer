// Bauanleitung ohne Projektor (Phase 5): Ebenen- und Schritt-Modus in der 3D-Ansicht, Stückliste, Export.
// Ebenen, Reihenfolge und Stückliste rechnet der Kern (guide_plan, guide_bom).
import { api, type BomInput, type BomLine, type BomReport, type GuideLayer, type GuideStep, type OpenedBlueprint, type RefineryOption } from "../api";
import { testHooks } from "../testing";
import { clear, h } from "../dom";
import { fmtNumber, fmtUnit, lang, t } from "../i18n";
import type { Viewport } from "../viewport/scene";
import { exportGuide } from "./guide-export";
import { iconImg } from "./icons";

export interface GuideContext {
  viewport: Viewport;
  bp: () => OpenedBlueprint | null;
  /** vom Nutzer ausgeblendete Grids wieder setzen (nach dem Verlassen des Modus) */
  restoreGrids: () => void;
  status: (message: string, kind: "ok" | "error" | "hint") => void;
  dlcName: (id: string) => string;
}

type Mode = "layers" | "steps";
type BomKind = "components" | "ingots" | "ores";
type BomScope = "layer" | "grid" | "all";

export class GuidePanel {
  readonly el = h("div", { class: "guide" });
  private active = false;
  private grid = 0;
  private mode: Mode = "layers";
  private axis = 1;
  private negative = false;
  private layer = 0;
  private step = 0;
  private layers: GuideLayer[] = [];
  private steps: GuideStep[] = [];
  private bomKind: BomKind = "components";
  private bomScope: BomScope = "layer";
  private bomInput: BomInput = { assemblerEfficiency: 3, refinery: "LargeRefinery", yieldModules: 0 };
  private bom: BomReport | null = null;
  private refineries: RefineryOption[] = [];
  private lastExport: string | null = null;
  private busy = false;
  private pending = 0;
  /** Reihenfolge-Optionen (Phase 19) */
  private fromBottom = false;
  private viaMounts = false;
  /** Fortschritt je Blaupause und Grid (gebaute Ebenen/Schritte, letzte Stelle); nicht im Testmodus gespeichert */
  private progressKey: string | null = null;
  private done = { layers: 0, steps: 0 };

  constructor(private ctx: GuideContext) {
    window.addEventListener("keydown", (e) => {
      if (!this.active || !this.el.isConnected) return;
      const tag = (e.target as HTMLElement).tagName;
      if (["INPUT", "TEXTAREA", "SELECT"].includes(tag)) return;
      if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
        this.move(e.key === "ArrowRight" ? 1 : -1);
        e.preventDefault();
        e.stopImmediatePropagation();
      }
    }, { capture: true });
  }

  /** Reiter geöffnet/geschlossen */
  async setActive(on: boolean): Promise<void> {
    this.active = on;
    if (!on) {
      this.ctx.viewport.setGuide(null);
      this.ctx.viewport.setStepArrows(null);
      this.ctx.restoreGrids();
      return;
    }
    if (!this.refineries.length) {
      try { this.refineries = await api.guideRefineries(); } catch { /* Katalog fehlt: ohne Auswahl */ }
    }
    await this.reload();
  }

  /** Blaupause geändert: neu rechnen (Ansicht wurde neu aufgebaut). */
  async reload(): Promise<void> {
    if (!this.active) return;
    const bp = this.ctx.bp();
    if (!bp || !bp.grids.length) { this.layers = []; this.steps = []; this.render(); return; }
    if (this.grid >= bp.grids.length) this.grid = 0;
    this.loadProgress(bp);
    try {
      const plan = await api.guidePlan(this.grid, this.axis, this.negative, { fromBottom: this.fromBottom, mounts: this.viaMounts });
      this.layers = plan.layers;
      this.steps = plan.steps;
    } catch (e) {
      this.ctx.status(String(e), "error");
    }
    this.layer = Math.min(this.layer, Math.max(0, this.layers.length - 1));
    this.step = Math.min(this.step, Math.max(0, this.steps.length - 1));
    this.apply();
    this.render();
    void this.loadBom();
  }

  /** Gemerkten Fortschritt laden, wenn Blaupause oder Grid gewechselt hat */
  private loadProgress(bp: OpenedBlueprint): void {
    const key = bp.path && !testHooks.active ? `se-guide:${bp.path}:${this.grid}` : null;
    if (key === this.progressKey) return;
    this.progressKey = key;
    this.done = { layers: 0, steps: 0 };
    if (!key) return;
    try {
      const p = JSON.parse(localStorage.getItem(key) ?? "null") as { layer: number; step: number; doneLayers: number; doneSteps: number } | null;
      if (p) { this.layer = p.layer; this.step = p.step; this.done = { layers: p.doneLayers, steps: p.doneSteps }; }
    } catch { /* ohne Speicher oder kaputter Eintrag */ }
  }

  private saveProgress(): void {
    if (!this.progressKey) return;
    try {
      localStorage.setItem(this.progressKey, JSON.stringify({ layer: this.layer, step: this.step, doneLayers: this.done.layers, doneSteps: this.done.steps }));
    } catch { /* ohne Speicher */ }
  }

  /** „Bis hier gebaut“ umschalten (gebaut = alles bis einschließlich der aktuellen Stelle) */
  private toggleDone(): void {
    const k = this.mode === "layers" ? "layers" : "steps";
    const cur = this.mode === "layers" ? this.layer : this.step;
    this.done[k] = this.done[k] === cur + 1 ? cur : cur + 1;
    this.saveProgress();
    this.render();
  }

  private move(d: number): void {
    if (this.mode === "layers") this.layer = Math.max(0, Math.min(this.layers.length - 1, this.layer + d));
    else this.step = Math.max(0, Math.min(this.steps.length - 1, this.step + d));
    this.apply();
    this.render();
    if (this.mode === "layers" && this.bomScope === "layer") void this.loadBom();
  }

  /** Zustand je Block für die Ansicht: 0 aus, 1 blass, 2 normal, 3 hervorgehoben */
  static layerState(count: number, layers: GuideLayer[], current: number): Uint8Array {
    const st = new Uint8Array(count);
    layers.forEach((l, i) => { for (const b of l.blocks) st[b] = i < current ? 1 : i === current ? 2 : 0; });
    return st;
  }

  private apply(): void {
    const bp = this.ctx.bp();
    const g = bp?.grids[this.grid];
    if (!g) return;
    let st: Uint8Array;
    if (this.mode === "layers") st = GuidePanel.layerState(g.blockCount, this.layers, this.layer);
    else {
      st = new Uint8Array(g.blockCount);
      this.steps.forEach((s, i) => { st[s.block] = i < this.step ? 1 : i === this.step ? 3 : 0; });
    }
    this.ctx.viewport.setGuide({ grid: this.grid, state: st });
    const s = this.mode === "steps" ? this.steps[this.step] : undefined;
    this.ctx.viewport.setStepArrows(s ? { grid: this.grid, block: s.block } : null);
    this.saveProgress();
  }

  private async loadBom(): Promise<void> {
    const id = ++this.pending;
    const scope = this.bomScope === "all" ? { grid: null, blocks: null }
      : this.bomScope === "grid" || this.mode !== "layers" ? { grid: this.grid, blocks: null }
      : { grid: this.grid, blocks: this.layers[this.layer]?.blocks ?? [] };
    try {
      const r = await api.guideBom(scope, this.bomInput);
      if (id !== this.pending) return;
      this.bom = r;
    } catch (e) {
      if (id !== this.pending) return;
      this.bom = null;
      this.ctx.status(String(e), "error");
    }
    this.render();
  }

  // ---------- Darstellung ----------

  private blockName(bp: OpenedBlueprint, i: number): string {
    const g = bp.grids[this.grid];
    return g.customNames[i] || bp.defs[g.defIndex[i]]?.name[lang()] || "?";
  }

  render(): void {
    clear(this.el);
    const bp = this.ctx.bp();
    if (!bp || !bp.grids.length) { this.el.append(h("p", { class: "hint small pad" }, t("guide.empty"))); return; }
    const field = (label: string, ...c: Array<Node | string>) => h("label", { class: "phys-field" }, h("span", { class: "hint small" }, label), ...c);
    const form = h("div", { class: "phys-form" });

    if (bp.grids.length > 1) {
      const sel = h("select", {}, ...bp.grids.map((x, i) => h("option", { value: String(i), selected: i === this.grid },
        `${i + 1}. ${x.displayName ?? t("blueprints.grid")} · ${x.gridSize} · ${fmtNumber(x.blockCount, 0)}`)));
      sel.addEventListener("change", () => { this.grid = Number(sel.value); this.layer = 0; this.step = 0; void this.reload(); });
      form.append(field(t("guide.grid"), sel));
    }
    const seg = (m: Mode, label: string) => h("button", { class: this.mode === m ? "seg active" : "seg", onclick: () => {
      this.mode = m; this.apply(); this.render(); void this.loadBom();
    } }, label);
    form.append(h("div", { class: "seg-row" }, seg("layers", t("guide.modeLayers")), seg("steps", t("guide.modeSteps"))));

    if (this.mode === "layers") {
      const axisSel = h("select", {}, ...["X", "Y", "Z"].map((a, k) => h("option", { value: String(k), selected: k === this.axis }, a)));
      axisSel.addEventListener("change", () => { this.axis = Number(axisSel.value); this.layer = 0; void this.reload(); });
      const dirSel = h("select", {},
        h("option", { value: "0", selected: !this.negative }, t("guide.dirPlus")),
        h("option", { value: "1", selected: this.negative }, t("guide.dirMinus")));
      dirSel.addEventListener("change", () => { this.negative = dirSel.value === "1"; this.layer = 0; void this.reload(); });
      form.append(h("div", { class: "phys-row" }, field(t("guide.axis"), axisSel), field(t("guide.direction"), dirSel)));
    } else {
      const opt = (label: string, hint: string, on: boolean, set: (v: boolean) => void) => {
        const cb = h("input", { type: "checkbox", checked: on });
        cb.addEventListener("change", () => { set(cb.checked); this.step = 0; void this.reload(); });
        return h("label", { class: "check", title: hint }, cb, label);
      };
      form.append(opt(t("guide.fromBottom"), t("guide.fromBottomHint"), this.fromBottom, (v) => { this.fromBottom = v; }),
        opt(t("guide.viaMounts"), t("guide.viaMountsHint"), this.viaMounts, (v) => { this.viaMounts = v; }));
    }
    this.el.append(form);

    // Blättern
    const total = this.mode === "layers" ? this.layers.length : this.steps.length;
    const cur = this.mode === "layers" ? this.layer : this.step;
    const slider = h("input", { type: "range", min: "0", max: String(Math.max(0, total - 1)), value: String(cur), class: "guide-slider" });
    slider.addEventListener("input", () => {
      if (this.mode === "layers") this.layer = Number(slider.value); else this.step = Number(slider.value);
      this.apply();
      this.renderSoon();
    });
    slider.addEventListener("change", () => { if (this.mode === "layers") void this.loadBom(); });
    const label = this.mode === "layers"
      ? t("guide.layerOf", { n: cur + 1, total, coord: this.layers[cur]?.coord ?? 0, axis: "XYZ"[this.axis] })
      : t("guide.stepOf", { n: fmtNumber(cur + 1, 0), total: fmtNumber(total, 0) });
    const out = h("div", { class: "phys-out" },
      h("div", { class: "guide-nav" },
        h("button", { onclick: () => this.move(-1), disabled: cur <= 0, title: "←" }, "◀"),
        h("strong", {}, label),
        h("button", { onclick: () => this.move(1), disabled: cur >= total - 1, title: "→" }, "▶")),
      slider,
      this.progressRow(cur, total),
      h("p", { class: "hint small" }, t("guide.keysHint")));

    if (this.mode === "layers") {
      const l = this.layers[cur];
      if (l) out.append(this.layerBlocks(bp, l));
    } else {
      const s = this.steps[cur];
      if (s) out.append(this.stepCard(bp, s));
      const islands = this.steps.reduce((m, x) => Math.max(m, x.island), 0);
      if (islands) out.append(h("p", { class: "warn small" }, t("guide.islands", { count: islands })));
    }
    out.append(this.bomSection(), this.exportSection(bp));
    this.el.append(out);
  }

  /** Fortschritt: „Bis hier gebaut“, Stand und Sprung zur ersten offenen Stelle */
  private progressRow(cur: number, total: number): HTMLElement {
    const done = this.mode === "layers" ? this.done.layers : this.done.steps;
    const isDone = cur < done;
    const jump = () => {
      const target = Math.min(done, total - 1);
      if (this.mode === "layers") this.layer = target; else this.step = target;
      this.apply();
      this.render();
    };
    return h("div", { class: "guide-progress" },
      h("button", { class: isDone ? "active" : "", onclick: () => this.toggleDone(), title: t("guide.doneHint") }, isDone ? `✓ ${t("guide.done")}` : t("guide.markDone")),
      h("span", { class: "hint small" }, t("guide.doneCount", { n: fmtNumber(Math.min(done, total), 0), total: fmtNumber(total, 0) })),
      done > 0 && done < total ? h("button", { onclick: jump }, t("guide.continue")) : "");
  }

  private renderTimer = 0;
  private renderSoon(): void {
    cancelAnimationFrame(this.renderTimer);
    this.renderTimer = requestAnimationFrame(() => this.render());
  }

  /** Blöcke der aktuellen Ebene, zusammengefasst nach Typ */
  private layerBlocks(bp: OpenedBlueprint, l: GuideLayer): HTMLElement {
    const g = bp.grids[this.grid];
    const counts = new Map<number, number>();
    for (const b of l.blocks) counts.set(g.defIndex[b], (counts.get(g.defIndex[b]) ?? 0) + 1);
    const rows = [...counts.entries()].sort((a, b) => b[1] - a[1]);
    return h("div", {},
      h("div", { class: "phys-head" }, t("guide.layerBlocks", { count: l.blocks.length })),
      h("div", { class: "guide-list" }, ...rows.map(([d, n]) => {
        const def = bp.defs[d];
        return h("div", { class: "guide-row" }, iconImg(`${def.typeId}/${def.subtypeId}`), h("span", {}, def.name[lang()]), h("span", { class: "hint" }, `× ${n}`));
      })));
  }

  private stepCard(bp: OpenedBlueprint, s: GuideStep): HTMLElement {
    const g = bp.grids[this.grid];
    const def = bp.defs[g.defIndex[s.block]];
    const c = g.cells.slice(s.block * 6, s.block * 6 + 6);
    const pos = (i: number) => g.cells.slice(i * 6, i * 6 + 3).join(", ");
    return h("div", { class: "tool-card" },
      h("div", { class: "tool-icon" }, iconImg(`${def.typeId}/${def.subtypeId}`)),
      h("div", { class: "tool-text" },
        h("strong", {}, this.blockName(bp, s.block)),
        h("div", { class: "hint small" }, `${t("editor.position")}: ${c[0]}, ${c[1]}, ${c[2]} · ${c[3]}×${c[4]}×${c[5]}`),
        this.orientLine(g, s.block),
        h("div", { class: "hint small" }, s.parent === null
          ? (s.island ? t("guide.newIsland") : t("guide.core"))
          : t("guide.attachedTo", { name: this.blockName(bp, s.parent), pos: pos(s.parent) }))));
  }

  /** Ausrichtung in Worten, Farben wie die Pfeile in der Ansicht */
  private orientLine(g: OpenedBlueprint["grids"][number], block: number): HTMLElement {
    const dir = (i: number) => t(`guide.dir.${g.orient[block * 2 + i] ?? 0}`);
    return h("div", { class: "hint small guide-orient" },
      h("span", { class: "alt-sw", style: "background:#4f8fe0" }), t("guide.facesFront", { dir: dir(0) }), "  ",
      h("span", { class: "alt-sw", style: "background:#6fcf8f" }), t("guide.facesUp", { dir: dir(1) }));
  }

  private bomSection(): HTMLElement {
    const kindSeg = (k: BomKind) => h("button", { class: this.bomKind === k ? "seg active" : "seg", onclick: () => { this.bomKind = k; this.render(); } }, t(`guide.bom.${k}`));
    const scopeSel = h("select", {},
      ...(this.mode === "layers" ? [h("option", { value: "layer", selected: this.bomScope === "layer" }, t("guide.scope.layer"))] : []),
      h("option", { value: "grid", selected: this.bomScope === "grid" || (this.mode !== "layers" && this.bomScope === "layer") }, t("guide.scope.grid")),
      h("option", { value: "all", selected: this.bomScope === "all" }, t("guide.scope.all")));
    scopeSel.addEventListener("change", () => { this.bomScope = scopeSel.value as BomScope; void this.loadBom(); });
    const box = h("div", { class: "guide-bom" },
      h("div", { class: "phys-head" }, t("guide.bomTitle")),
      h("div", { class: "phys-row" }, h("div", { class: "seg-row" }, kindSeg("components"), kindSeg("ingots"), kindSeg("ores")), scopeSel));
    if (this.bomKind !== "components") box.append(this.bomSettings());
    const r = this.bom;
    if (!r) { box.append(h("p", { class: "hint small" }, t("physics.calculating"))); return box; }
    box.append(bomTable(r[this.bomKind]));
    if (r.noRecipe.length) box.append(h("p", { class: "warn small" }, t("guide.noRecipe", { items: r.noRecipe.join(", ") })));
    if (r.unknownBlocks.length) box.append(h("p", { class: "warn small" }, t("guide.unknownBlocks", { blocks: r.unknownBlocks.join(", ") })));
    return box;
  }

  private bomSettings(): HTMLElement {
    const num = (value: number, min: number, step: number, on: (v: number) => void) => {
      const i = h("input", { type: "number", value: String(value), min: String(min), step: String(step) });
      i.addEventListener("change", () => { const v = Number(i.value); if (Number.isFinite(v) && v >= min) { on(v); void this.loadBom(); } });
      return i;
    };
    const ref = h("select", {}, ...this.refineries.map((r) => h("option", { value: r.id, selected: r.id === this.bomInput.refinery },
      `${r.name[lang()]} (${fmtNumber(r.materialEfficiency * 100, 0)} %)`)));
    ref.addEventListener("change", () => { this.bomInput.refinery = ref.value; void this.loadBom(); });
    const field = (label: string, c: HTMLElement) => h("label", { class: "phys-field" }, h("span", { class: "hint small" }, label), c);
    return h("div", { class: "guide-settings" },
      h("div", { class: "phys-row" },
        field(t("guide.assemblerEff"), num(this.bomInput.assemblerEfficiency, 0.1, 1, (v) => { this.bomInput.assemblerEfficiency = v; })),
        field(t("guide.yieldModules"), num(this.bomInput.yieldModules, 0, 1, (v) => { this.bomInput.yieldModules = Math.round(v); }))),
      this.bomKind === "ores" ? field(t("guide.refinery"), ref) : "",
      h("p", { class: "hint small" }, t("guide.bomNote", { yield: fmtNumber((this.bom?.refineryYield ?? 0) * 100, 1) })));
  }

  private exportSection(bp: OpenedBlueprint): HTMLElement {
    const run = async () => {
      this.busy = true;
      this.render();
      try {
        const target = testHooks.exportTarget;
        const path = await exportGuide({ viewport: this.ctx.viewport, bp, axis: this.axis, negative: this.negative, bomInput: this.bomInput,
          dlcName: this.ctx.dlcName,
          refineryName: (id) => this.refineries.find((r) => r.id === id)?.name[lang()] ?? id }, target);
        if (path) { this.lastExport = path; this.ctx.status(t("guide.exported", { path }), "ok"); }
      } catch (e) {
        this.ctx.status(t("guide.exportFailed", { error: String(e) }), "error");
      }
      this.busy = false;
      this.apply();
      this.render();
    };
    return h("div", { class: "guide-export" },
      h("div", { class: "phys-head" }, t("guide.exportTitle")),
      h("button", { class: "primary", disabled: this.busy, onclick: () => void run() }, this.busy ? t("guide.exporting") : t("guide.exportHtml")),
      this.lastExport ? h("button", { onclick: () => void api.openPath(this.lastExport!) }, t("guide.openBrowser")) : "",
      h("p", { class: "hint small" }, t("guide.exportHint")));
  }
}

/** Tabelle einer Stückliste (auch im Export benutzt) */
export function bomTable(lines: BomLine[]): HTMLElement {
  const l = lang();
  const isComp = lines[0]?.id.startsWith("Component/");
  return h("table", { class: "kv compact guide-bom-table" },
    ...lines.map((x) => h("tr", {},
      h("th", {}, x.name[l]),
      h("td", {}, isComp ? fmtNumber(x.amount, 0) : fmtUnit(x.amount, "kg", x.amount < 10 ? 2 : 0)))),
    lines.length ? "" : h("tr", {}, h("td", { class: "hint" }, "–")));
}
