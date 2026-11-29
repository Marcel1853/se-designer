// Blockeinstellungen (Phase 6) im Reiter „Eigenschaften“: Name, Custom Data, Skript der Programmierblöcke,
// Gruppen und eine Liste aller Programmierblöcke. Lesen und Ändern im Kern (verlustfrei, mit Undo).
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { codeEditor } from "./code-editor";
import { api, type BlockArea, type BlockSettings, type EditResponse, type GroupView, type OpenedBlueprint, type SettingsChange } from "../api";
import { clear, h } from "../dom";
import { fmtNumber, lang, t } from "../i18n";
import { inventoryBox } from "./inventory";
import { renameBox, terminalBox } from "./terminal";

export interface BlockSettingsContext {
  bp: () => OpenedBlueprint | null;
  selected: () => Array<[number, number]>;
  /** Antwort übernehmen (Ansicht neu, Kamera bleibt) und diese Blöcke auswählen */
  apply: (r: EditResponse, select: Array<[number, number]>) => void;
  select: (list: Array<[number, number]>) => void;
  focus: (list: Array<[number, number]>) => void;
  status: (message: string, kind: "ok" | "error" | "hint") => void;
  /** Wirkbereich des Blocks in der Ansicht zeigen (Sensor, Safe Zone) */
  showArea?: (grid: number, block: number, area: BlockArea | null) => void;
}

export class BlockSettingsView {
  readonly blockEl = h("div", { class: "bs" });
  readonly groupsEl = h("div", { class: "bs-groups" });
  readonly scriptsEl = h("div", { class: "bs-scripts" });
  /** erhöht sich mit jeder geänderten Blaupause → neu laden */
  private version = 0;
  private blockKey = "";
  private groupsKey = "";
  private scriptsKey = "";
  private editing = false;
  private clearStorage = false;
  private newGroup = "";
  private renaming: string | null = null;

  constructor(private ctx: BlockSettingsContext) {}

  /** Blaupause wurde geändert oder neu geöffnet. */
  invalidate(): void {
    this.version++;
  }

  private label(grid: number, block: number): string {
    const bp = this.ctx.bp();
    const g = bp?.grids[grid];
    if (!bp || !g) return "?";
    return g.customNames[block] || bp.defs[g.defIndex[block]]?.name[lang()] || "?";
  }

  private async change(grid: number, block: number, change: SettingsChange): Promise<void> {
    try {
      const r = await api.setBlockSettings(grid, block, change);
      this.ctx.apply(r, [[grid, block]]);
      this.ctx.status(t("blockset.saved"), "ok");
    } catch (e) {
      this.ctx.status(String(e), "error");
    }
  }

  // ---------- ein Block ----------

  /** Einstellungen des einzeln ausgewählten Blocks (lädt nur bei Wechsel neu). */
  renderBlock(grid: number, block: number): HTMLElement {
    const key = `${this.version}:${grid}:${block}`;
    if (key !== this.blockKey) {
      this.blockKey = key;
      this.editing = false;
      this.clearStorage = false;
      clear(this.blockEl);
      this.blockEl.append(h("p", { class: "hint small" }, t("physics.calculating")));
      void api.blockSettings(grid, block).then((s) => { if (this.blockKey === key) this.fillBlock(grid, block, s); })
        .catch((e) => { clear(this.blockEl); this.blockEl.append(h("p", { class: "error small" }, String(e))); });
    }
    return this.blockEl;
  }

  private fillBlock(grid: number, block: number, s: BlockSettings): void {
    clear(this.blockEl);
    this.ctx.showArea?.(grid, block, s.area ?? null);
    const field = (label: string, c: HTMLElement) => h("label", { class: "phys-field" }, h("span", { class: "hint small" }, label), c);
    const name = h("input", { type: "text", value: s.customName ?? "", placeholder: t("blockset.namePlaceholder") });
    name.addEventListener("change", () => void this.change(grid, block, { customName: name.value }));
    const data = h("textarea", { class: "mono", rows: "5", spellcheck: "false" });
    data.value = s.customData ?? "";
    const dataSave = h("button", { disabled: true, onclick: () => void this.change(grid, block, { customData: data.value }) }, t("blockset.apply"));
    data.addEventListener("input", () => { dataSave.disabled = data.value === (s.customData ?? ""); });
    // Custom Data zugeklappt, solange leer (braucht man selten, nimmt viel Platz)
    const dataBox = h("details", { class: "sub-fold", open: !!s.customData },
      h("summary", {}, t("blockset.customData")),
      h("label", { class: "phys-field" }, h("span", { class: "sr-only" }, t("blockset.customData")), data),
      h("div", { class: "row" }, dataSave));
    this.blockEl.append(field(t("blockset.name"), name), dataBox);
    const a = s.area;
    if (a) {
      const size = a.shape === "sphere" ? t("blockset.areaSphere", { r: fmtNumber(a.radius, 1) })
        : t("blockset.areaBox", { x: fmtNumber(a.max[0] - a.min[0], 1), y: fmtNumber(a.max[1] - a.min[1], 1), z: fmtNumber(a.max[2] - a.min[2], 1) });
      if (a.kind === "safeZone" && a.radiusLimits) this.blockEl.append(this.safeZoneBox(grid, block, a));
      this.blockEl.append(h("p", { class: "hint small" }, t(`blockset.area.${a.kind}`, { size, sensor: a.second ? fmtNumber(a.second[1], 1) : "", discard: fmtNumber(a.radiusDiscard ?? 0, 1) }), " ",
        a.stored || a.kind === "drill" ? "" : t("blockset.areaDefault")));
    }
    const term = terminalBox(this.ctx, [[grid, block]], s);
    if (term) this.blockEl.append(term);
    this.blockEl.append(inventoryBox(this.ctx, [[grid, block]]));
    if (s.programmable) this.blockEl.append(this.scriptBox(grid, block, s));
  }

  private scriptBox(grid: number, block: number, s: BlockSettings): HTMLElement {
    const prog = s.program ?? "";
    const lines = prog ? prog.split("\n").length : 0;
    const box = h("div", { class: "bs-script" },
      h("div", { class: "phys-head" }, t("blockset.script")),
      h("p", { class: "hint small" }, prog ? t("blockset.scriptInfo", { lines: fmtNumber(lines, 0), chars: fmtNumber(prog.length, 0) }) : t("blockset.noScript")),
      h("p", { class: "warn small" }, t("blockset.noRun")));
    const storage = h("label", { class: "check small" }, h("input", { type: "checkbox", checked: this.clearStorage, disabled: !s.hasStorage }), t(s.hasStorage ? "blockset.clearStorage" : "blockset.noStorage"));
    storage.querySelector("input")!.addEventListener("change", (e) => { this.clearStorage = (e.target as HTMLInputElement).checked; });
    const setProgram = (program: string) => void this.change(grid, block, { program, clearStorage: this.clearStorage });

    if (this.editing) {
      const ed = codeEditor(prog);
      box.append(ed.el, storage, h("div", { class: "row" },
        h("button", { class: "primary", onclick: () => { this.editing = false; const v = ed.value(); ed.destroy(); setProgram(v); } }, t("blockset.apply")),
        h("button", { onclick: () => { this.editing = false; ed.destroy(); this.fillBlock(grid, block, s); } }, t("editor.cancel"))));
    } else {
      if (prog) box.append(h("pre", { class: "mono bs-preview" }, prog.split("\n").slice(0, 12).join("\n") + (lines > 12 ? "\n…" : "")));
      box.append(storage, h("div", { class: "row wrap" },
        h("button", { onclick: () => { this.editing = true; this.fillBlock(grid, block, s); } }, t("blockset.edit")),
        h("button", { onclick: () => void this.importScript(setProgram) }, t("blockset.fromFile")),
        h("button", { disabled: !prog, onclick: () => void this.exportScript(grid, block, prog) }, t("blockset.toFile")),
        h("button", { disabled: !prog, onclick: async () => {
          if (await ask(t("blockset.clearAsk"), { title: t("app.title"), kind: "warning" })) setProgram("");
        } }, t("blockset.clear"))));
    }
    const arg = h("input", { type: "text", value: s.defaultArgument ?? "" });
    arg.addEventListener("change", () => void this.change(grid, block, { defaultArgument: arg.value }));
    box.append(h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("blockset.argument")), arg));
    return box;
  }

  /** Safe Zone einstellen (0.21.1): Form, Radius, Größe – Grenzen wie die Regler im Spiel */
  private safeZoneBox(grid: number, block: number, a: BlockArea): HTMLElement {
    const [rmin, rmax] = a.radiusLimits!;
    const send = async (change: { radius?: number; shape?: string; size?: [number, number, number] }) => {
      try {
        this.ctx.apply(await api.setSafeZone([[grid, [block]]], change), [[grid, block]]);
        this.ctx.status(t("blockset.saved"), "ok");
      } catch (e) { this.ctx.status(String(e), "error"); }
    };
    const numField = (label: string, value: number, min: number, max: number, on: (v: number) => void) => {
      const n = h("input", { type: "number", value: String(Math.round(value * 10) / 10), min: String(min), max: String(max), step: "1", class: "term-num" });
      const r = h("input", { type: "range", value: String(value), min: String(min), max: String(max), step: "1", class: "term-range" });
      r.addEventListener("input", () => { n.value = r.value; });
      r.addEventListener("change", () => on(Number(r.value)));
      n.addEventListener("change", () => { const v = Math.min(max, Math.max(min, Number(n.value) || min)); on(v); });
      return h("label", { class: "phys-field" }, h("span", { class: "hint small" }, `${label} (${fmtNumber(min, 0)}–${fmtNumber(max, 0)} m)`), h("div", { class: "term-slider" }, r, n));
    };
    const shape = h("select", {}, ...(["Sphere", "Box"] as const).map((v) => h("option", { value: v, selected: (a.shape === "box") === (v === "Box") }, t(`blockset.zone.${v}`))));
    shape.addEventListener("change", () => void send({ shape: shape.value }));
    const size: [number, number, number] = [a.max[0] - a.min[0], a.max[1] - a.min[1], a.max[2] - a.min[2]];
    const parts: HTMLElement[] = [h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("blockset.zone.shape")), shape)];
    if (a.shape === "sphere") parts.push(numField(t("blockset.zone.radius"), a.radius, rmin, rmax, (v) => void send({ radius: v })));
    else ["X", "Y", "Z"].forEach((k, i) => parts.push(numField(t(`blockset.zone.size${k}`), size[i], rmin, rmax * 2, (v) => {
      const s = [...size] as [number, number, number]; s[i] = v; void send({ size: s });
    })));
    return h("div", { class: "bs-script" }, h("div", { class: "phys-head" }, t("blockset.zone.title")), ...parts,
      h("p", { class: "hint small" }, t("blockset.zone.note")));
  }

  private async importScript(setProgram: (p: string) => void): Promise<void> {
    const path = await open({ title: t("blockset.fromFile"), filters: [{ name: "C#", extensions: ["cs", "txt"] }], multiple: false, directory: false });
    if (typeof path !== "string") return;
    try {
      setProgram(await api.readTextFile(path));
    } catch (e) {
      this.ctx.status(String(e), "error");
    }
  }

  private async exportScript(grid: number, block: number, prog: string): Promise<void> {
    const name = this.label(grid, block).replace(/[\\/:*?"<>|]/g, "_");
    const path = await save({ title: t("blockset.toFile"), defaultPath: `${name}.cs`, filters: [{ name: "C#", extensions: ["cs"] }] });
    if (!path) return;
    try {
      await api.writeExport(path, prog);
      this.ctx.status(t("blockset.exported", { path }), "ok");
    } catch (e) {
      this.ctx.status(String(e), "error");
    }
  }

  // ---------- Gruppen ----------

  readonly multiEl = h("div", { class: "bs" });
  private multiKey = "";

  /** Mehrfachauswahl: Namen in Serie, Ein/Aus und gemeinsame Felder (bei gleichem Blocktyp). */
  renderMulti(sel: Array<[number, number]>): HTMLElement {
    const key = `${this.version}:${sel.map((x) => x.join(".")).join(",")}`;
    if (key === this.multiKey) return this.multiEl;
    this.multiKey = key;
    clear(this.multiEl);
    const bp = this.ctx.bp();
    const cellsOf = (g: number, b: number) => bp?.grids[g]?.cells.slice(b * 6, b * 6 + 3) ?? [0, 0, 0];
    this.multiEl.append(renameBox(this.ctx, sel, cellsOf));
    const types = new Set(sel.map(([g, b]) => bp?.defs[bp.grids[g].defIndex[b]]?.typeId));
    const [g0, b0] = sel[0];
    void api.blockSettings(g0, b0).then((s) => {
      if (this.multiKey !== key) return;
      // gemeinsame Felder nur bei gleichem Typ, sonst nur Ein/Aus
      const info = types.size === 1 ? s : { ...s, typeId: "", values: {}, terminal: [] };
      const term = terminalBox(this.ctx, sel, info);
      if (term) this.multiEl.append(term);
      // Inventar gemeinsam nur bei gleichem Blocktyp (gleiche Definition)
      const defs = new Set(sel.map(([g, b]) => this.ctx.bp()?.grids[g].defIndex[b]));
      if (defs.size === 1) this.multiEl.append(inventoryBox(this.ctx, sel));
    }).catch(() => {});
    return this.multiEl;
  }

  renderGroups(grid: number): HTMLElement {
    const key = `${this.version}:${grid}:${this.ctx.selected().length}`;
    if (key !== this.groupsKey) {
      this.groupsKey = key;
      void api.gridGroups(grid).then((groups) => { if (this.groupsKey === key) this.fillGroups(grid, groups); }).catch(() => clear(this.groupsEl));
    }
    return this.groupsEl;
  }

  private async groupChange(grid: number, name: string | null, newName: string | null, blocks: number[] | null): Promise<void> {
    try {
      const r = await api.setGroup(grid, name, newName, blocks);
      this.ctx.apply(r, (blocks ?? []).map((i) => [grid, i]));
      this.ctx.status(t("blockset.saved"), "ok");
    } catch (e) {
      this.ctx.status(String(e), "error");
    }
  }

  private fillGroups(grid: number, groups: GroupView[]): void {
    clear(this.groupsEl);
    const sel = this.ctx.selected().filter(([g]) => g === grid).map(([, i]) => i);
    const list = h("div", { class: "outliner" });
    for (const gr of groups) {
      const pick = () => { const keys = gr.blocks.map((i) => [grid, i] as [number, number]); this.ctx.select(keys); this.ctx.focus(keys); };
      if (this.renaming === gr.name) {
        const inp = h("input", { type: "text", value: gr.name });
        const done = (ok: boolean) => { this.renaming = null; if (ok && inp.value.trim() && inp.value !== gr.name) void this.groupChange(grid, gr.name, inp.value.trim(), null); else this.fillGroups(grid, groups); };
        inp.addEventListener("keydown", (e) => { if (e.key === "Enter") done(true); if (e.key === "Escape") done(false); });
        inp.addEventListener("blur", () => done(true));
        list.append(h("div", { class: "outliner-row bs-group" }, inp));
        setTimeout(() => inp.select(), 0);
        continue;
      }
      const union = [...new Set([...gr.blocks, ...sel])];
      const rest = gr.blocks.filter((i) => !sel.includes(i));
      list.append(h("div", { class: "bs-group" },
        h("button", { class: "bs-group-name", title: t("blockset.groupPick"), onclick: pick }, gr.name),
        h("span", { class: "hint small" }, `${gr.blocks.length}${gr.missing ? ` (+${gr.missing} ?)` : ""}`),
        h("button", { class: "mini", title: t("blockset.groupAdd"), disabled: !sel.length || union.length === gr.blocks.length, onclick: () => void this.groupChange(grid, gr.name, gr.name, union) }, "+"),
        h("button", { class: "mini", title: t("blockset.groupRemove"), disabled: !sel.length || rest.length === gr.blocks.length, onclick: () => void this.groupChange(grid, gr.name, gr.name, rest) }, "−"),
        h("button", { class: "mini", title: t("blockset.groupRename"), onclick: () => { this.renaming = gr.name; this.fillGroups(grid, groups); } }, "✎"),
        h("button", { class: "mini", title: t("blockset.groupDelete"), onclick: async () => {
          if (await ask(t("blockset.groupDeleteAsk", { name: gr.name }), { title: t("app.title"), kind: "warning" })) void this.groupChange(grid, gr.name, null, null);
        } }, "×")));
    }
    if (!groups.length) list.append(h("p", { class: "hint small" }, t("blockset.noGroups")));
    const name = h("input", { type: "text", value: this.newGroup, placeholder: t("blockset.groupNew") });
    name.addEventListener("input", () => { this.newGroup = name.value; });
    const create = h("button", { disabled: !sel.length, onclick: () => {
      const n = name.value.trim();
      if (!n) return;
      if (groups.some((g) => g.name === n)) { this.ctx.status(t("blockset.groupExists"), "error"); return; }
      this.newGroup = "";
      void this.groupChange(grid, null, n, sel);
    } }, t("blockset.groupCreate", { count: sel.length }));
    this.groupsEl.append(list, h("div", { class: "row" }, name, create));
  }

  // ---------- Programmierblöcke ----------

  renderScripts(): HTMLElement {
    const key = String(this.version);
    if (key !== this.scriptsKey) {
      this.scriptsKey = key;
      void api.programmableBlocks().then((rows) => {
        if (this.scriptsKey !== key) return;
        clear(this.scriptsEl);
        if (!rows.length) { this.scriptsEl.append(h("p", { class: "hint small" }, t("blockset.noPbs"))); return; }
        for (const r of rows) {
          this.scriptsEl.append(h("button", { class: "bs-pb", onclick: () => { this.ctx.select([[r.grid, r.block]]); this.ctx.focus([[r.grid, r.block]]); } },
            h("span", {}, this.label(r.grid, r.block)),
            h("span", { class: "hint small" }, r.chars ? t("blockset.chars", { chars: fmtNumber(r.chars, 0) }) : t("blockset.noScript"))));
        }
      }).catch(() => clear(this.scriptsEl));
    }
    return this.scriptsEl;
  }
}
