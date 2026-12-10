// Werkzeugleiste des Editors: Datei, Undo, Werkzeuge, Bearbeiten, Spiegeln, Ansicht und Anzeige-Schalter.
import { clear, h } from "../dom";
import type { CutPanel } from "../editor/cut-panel";
import type { CockpitHint } from "../editor/cockpit-hint";
import type { Editor } from "../editor/editor";
import { icon } from "../editor/ui-icons";
import { t } from "../i18n";
import type { Viewport } from "../viewport/scene";
import { ALIGN_MODES, type AlignMode } from "../viewport/align";
import { getPref, setPref } from "../editor/view-prefs";
import { short } from "../keymap";
import { showMenu, type MenuItem } from "../editor/context-menu";

const ALIGN_KEY = "se-align";
const UP_MARKS_KEY = "se-suspension-marks";

export interface ToolbarHost {
  editor: Editor;
  viewport: Viewport;
  cutPanel: CutPanel;
  /** Fahrtrichtung und Hauptcockpit-Hinweis (Phase 39) */
  cockpitHint: CockpitHint;
  /** Station: Flammen und Schwerpunkt ausblenden */
  station: () => boolean;
  physOverlay: () => boolean;
  togglePhysOverlay: () => void;
  /** Ansicht nach Funktion (Phase 25) */
  functionView: () => boolean;
  toggleFunctionView: () => void;
  /** Förder-Netz (Phase 27) */
  conveyorView: () => boolean;
  toggleConveyorView: () => void;
  newDialog: () => void;
  openList: () => void;
  save: () => void;
  saveAs: (name: string) => void;
  status: (m: string, kind: "ok" | "error" | "hint") => void;
}

export class EditorToolbar {
  readonly el = h("div", { class: "ed-toolbar" });
  private saveAsOpen = false;
  /** vorgeschlagener Name (z. B. neues Hauptgrid) */
  private saveAsName: string | null = null;
  private mirrorAxis = 0;

  constructor(private c: ToolbarHost) {
    const a = getPref(ALIGN_KEY) as AlignMode | null;
    if (a && ALIGN_MODES.includes(a)) c.viewport.setAlignMode(a);
    if (getPref(UP_MARKS_KEY) === "0") c.viewport.setUpMarksEnabled(false);
  }

  /** Knopf mit aufklappendem Menü (Drehen, Spiegeln) */
  private menuButton(name: string, label: string, title: string, disabled: boolean, items: () => Array<MenuItem | "sep">): HTMLElement {
    const b = h("button", { class: "tb-btn tb-menu", title, disabled }, icon(name), h("span", { class: "tb-label" }, label), icon("caret"));
    b.addEventListener("click", () => {
      const r = b.getBoundingClientRect();
      showMenu(document.body, r.left, r.bottom + 2, label, items());
    });
    return b;
  }

  /** Spiegeln-Menü: Achse oben (bleibt gewählt), dann gespiegelt kopieren (Geist in der Hand), an Ort, an Spiegelebene */
  private mirrorItems(): Array<MenuItem | "sep"> {
    const ed = this.c.editor;
    const single = ed.singleGrid() !== null;
    const reopen = (k: number) => {
      this.mirrorAxis = k;
      const b = this.el.querySelectorAll<HTMLElement>(".tb-menu")[1];
      if (b) { const r = b.getBoundingClientRect(); showMenu(document.body, r.left, r.bottom + 2, t("editor.mirror"), this.mirrorItems()); }
    };
    return [
      ...[0, 1, 2].map((k) => ({ label: `${k === this.mirrorAxis ? "●" : "○"} ${t("mirror.axis")} ${"XYZ"[k]}`, run: () => reopen(k) })),
      "sep",
      ed.mode === "paste"
        ? { label: t("mirror.hand"), keys: short("mirrorPaste"), run: () => void ed.copyMirrored(this.mirrorAxis) }
        : { label: t("mirror.copyHand"), keys: "", disabled: !single && !ed.clip, run: () => void ed.copyMirrored(this.mirrorAxis) },
      { label: t("editor.mirrorInPlace"), disabled: !single, run: () => void ed.mirror(this.mirrorAxis, "inPlace") },
      { label: t("mirror.plane"), disabled: !single, run: () => void ed.mirror(this.mirrorAxis, "copyPlane") },
    ];
  }

  /** Ausrichtung der Ansicht (Phase 40): wonach sich oben/vorn richtet */
  private alignSelect(disabled: boolean): HTMLElement {
    const vp = this.c.viewport;
    const sel = h("select", { class: "tb-select", title: t("align.hint"), disabled },
      ...ALIGN_MODES.map((m) => h("option", { value: m, selected: m === vp.alignModeValue }, t(`align.${m}`))));
    sel.addEventListener("change", () => {
      vp.setAlignMode(sel.value as AlignMode);
      setPref(ALIGN_KEY, sel.value);
    });
    return sel;
  }

  /** „Speichern unter“ aufklappen (Strg+S bei schreibgeschützter Blaupause) */
  openSaveAs(name: string | null = null): void {
    this.saveAsOpen = true;
    this.saveAsName = name;
    this.render();
  }

  render(): void {
    const c = this.c;
    const vp = c.viewport;
    clear(this.el);
    const ed = c.editor;
    const bp = ed.bp;
    const station = c.station();
    const btn = (name: string, title: string, onclick: () => void, opts: { disabled?: boolean; active?: boolean; label?: string } = {}) =>
      h("button", { class: `tb-btn${opts.active ? " active" : ""}`, title, disabled: !!opts.disabled, onclick },
        icon(name), opts.label ? h("span", { class: "tb-label" }, opts.label) : "");
    const sep = () => h("span", { class: "tb-sep" });
    const none = !bp;
    const single = ed.singleGrid() !== null;
    const hasSel = ed.selectedCount() > 0;

    const saveAs = h("div", { class: "tb-pop-wrap" },
      btn("saveAs", t("blueprints.saveAs"), () => { this.saveAsOpen = !this.saveAsOpen; this.saveAsName = null; this.render(); }, { disabled: none }));
    if (this.saveAsOpen && bp) {
      const name = h("input", { type: "text", value: this.saveAsName ?? (bp.path ? `${bp.name} (SE Designer)` : bp.name) });
      const ok = () => { this.saveAsOpen = false; c.saveAs(name.value); };
      name.addEventListener("keydown", (e) => { if (e.key === "Enter") ok(); if (e.key === "Escape") { this.saveAsOpen = false; this.render(); } });
      saveAs.append(h("div", { class: "tb-pop" },
        h("label", { class: "hint small" }, t("editor.saveAsName")), name,
        h("div", { class: "row" }, h("button", { class: "primary", onclick: ok }, t("blueprints.saveAs")),
          h("button", { onclick: () => { this.saveAsOpen = false; this.render(); } }, t("editor.cancel"))),
        h("p", { class: "hint small" }, t("editor.saveAsHint"))));
      setTimeout(() => name.select(), 0);
    }

    this.el.append(
      h("div", { class: "tb-group" },
        btn("new", `${t("editor.new")} (Strg+N)`, () => c.newDialog()),
        btn("open", t("editor.openList"), () => c.openList()),
        btn("save", `${t("blueprints.saveOverwrite")} (Strg+S)`, () => c.save(), { disabled: none || !bp!.writable }),
        saveAs),
      sep(),
      h("div", { class: "tb-group" },
        btn("undo", t("editor.undo", { key: short("undo") }), () => void ed.undo(), { disabled: !bp?.canUndo }),
        btn("redo", t("editor.redo", { key: short("redo") }), () => void ed.redo(), { disabled: !bp?.canRedo })),
      sep(),
      h("div", { class: "tb-group" },
        btn("select", `${t("editor.toolSelect")} (Esc)`, () => ed.cancel(), { active: ed.mode === "select", disabled: none }),
        btn("place", t("editor.toolPlace"), () => ed.placeBlock ? ed.startPlace(ed.placeBlock) : c.status(t("editor.pickBlockFirst"), "hint"), { active: ed.mode === "place", disabled: none }),
        btn("paint", `${t("paint.tool")} (P)`, () => ed.startPaint(), { active: ed.mode === "paint", disabled: none }),
        btn("mirror", `${t("symmetry.toolHint")} (M)`, () => ed.toggleSymmetry(), { active: ed.symmetric, disabled: none, label: t("symmetry.tool") })),
      sep(),
      // Bearbeiten (Phase 46): Ausschneiden, Kopieren, Einfügen, Löschen, Verschieben
      h("div", { class: "tb-group" },
        btn("scissors", `${t("editor.cut")} (${short("cutBlocks")})`, () => void ed.cut(), { disabled: !single }),
        btn("copy", `${t("editor.copy")} (${short("copy")})`, () => void ed.copy(), { disabled: !single }),
        btn("paste", `${t("editor.toolPaste")} (${short("paste")})`, () => void ed.startPaste(), { active: ed.mode === "paste", disabled: none || !ed.clip }),
        btn("trash", `${t("editor.delete")} (${short("delete")})`, () => void ed.deleteSelection(), { disabled: !hasSel }),
        btn("move", t("moveTool.button", { key: short("grab") }), () => ed.toggleMoveTool(), { active: ed.moveTool, disabled: none, label: t("moveTool.label") })),
      sep(),
      h("div", { class: "tb-group" },
        this.menuButton("rotate", t("editor.rotate"), t("editor.rotateMenuHint"), none, () => [
          { label: `${t("editor.rotate")} Y`, keys: short("rotateY"), disabled: !single && ed.mode === "select", run: () => void ed.rotate(1, 1) },
          { label: `${t("editor.rotate")} X`, keys: short("rotateX"), disabled: !single && ed.mode === "select", run: () => void ed.rotate(0, 1) },
          { label: `${t("editor.rotate")} Z`, keys: short("rotateZ"), disabled: !single && ed.mode === "select", run: () => void ed.rotate(2, 1) },
        ]),
        this.menuButton("mirror", t("editor.mirror"), t("mirror.menuHint"), none, () => this.mirrorItems())),
      sep(),
      h("div", { class: "tb-group" },
        h("button", { class: "tb-btn text", title: `${t("editor.viewFront")} (Ziffernblock 1)`, disabled: none, onclick: () => vp.view([0, 0, -1]) }, t("editor.viewFrontShort")),
        h("button", { class: "tb-btn text", title: `${t("editor.viewRight")} (Ziffernblock 3)`, disabled: none, onclick: () => vp.view([1, 0, 0]) }, t("editor.viewRightShort")),
        h("button", { class: "tb-btn text", title: `${t("editor.viewTop")} (Ziffernblock 7)`, disabled: none, onclick: () => vp.view([0, 1, 0]) }, t("editor.viewTopShort")),
        h("button", { class: `tb-btn text${vp.orthoEnabled ? " active" : ""}`, title: `${t("editor.orthoHint")} (Ziffernblock 5)`, disabled: none,
          onclick: () => { vp.toggleOrtho(); this.render(); } }, t("editor.orthoShort")),
        h("button", { class: `tb-btn text${vp.frameEnabled ? " active" : ""}`, title: t("editor.frameHint"), disabled: none,
          onclick: () => { vp.setFrame(!vp.frameEnabled); this.render(); } }, t("editor.frame")),
        h("button", { class: `tb-btn text${c.cockpitHint.arrowEnabled ? " active" : ""}`, title: t("cockpitHint.arrowHint"), disabled: none,
          onclick: () => { c.cockpitHint.toggleArrow(); this.render(); } }, t("cockpitHint.arrow")),
        h("button", { class: `tb-btn text${vp.upMarksEnabled ? " active" : ""}`, title: t("suspension.toggleHint"), disabled: none,
          onclick: () => { vp.setUpMarksEnabled(!vp.upMarksEnabled); setPref(UP_MARKS_KEY, vp.upMarksEnabled ? "1" : "0"); this.render(); } }, t("suspension.toggle")),
        this.alignSelect(none),
        btn("fit", `${t("blueprints.fit")} (Pos1)`, () => vp.fitAll(), { disabled: none }),
        btn("place", t("editor.modelsHint"), () => {
          const on = !vp.modelsEnabled;
          vp.setModels(on);
          try { localStorage.setItem("se-models", on ? "1" : "0"); } catch { /* ohne Speicher */ }
          this.render();
        }, { active: vp.modelsEnabled, disabled: vp.tinted, label: t("editor.models") }),
        h("button", { class: `tb-btn text${c.functionView() ? " active" : ""}`, title: t("func.hint"), disabled: none,
          onclick: () => { c.toggleFunctionView(); this.render(); } }, t("func.tool")),
        h("button", { class: `tb-btn text${c.conveyorView() ? " active" : ""}`, title: t("conv.toolHint"), disabled: none,
          onclick: () => { c.toggleConveyorView(); this.render(); } }, t("conv.tool")),
        station ? "" : btn("rotate", t("editor.flamesHint"), () => { vp.setFlames(!vp.flamesEnabled); this.render(); },
          { active: vp.flamesEnabled, disabled: !vp.modelsEnabled, label: t("editor.flames") }),
        btn("cut", `${t("cut.toolHint")} (H)`, () => c.cutPanel.toggle(ed.singleGrid() ?? 0), { active: c.cutPanel.active, disabled: none, label: t("cut.tool") }),
        station && !c.physOverlay() ? "" : btn("com", t("editor.comHint"), () => { c.togglePhysOverlay(); this.render(); },
          { active: c.physOverlay(), disabled: none, label: t("editor.com") })),
      h("div", { class: "tb-title" },
        bp ? h("span", { class: "tb-name", title: bp.path ?? t("editor.unsavedNew") }, bp.name) : h("span", { class: "hint" }, t("editor.noBlueprint")),
        bp?.dirty ? h("span", { class: "dirty", title: t("editor.unsaved") }, "●") : ""),
    );
  }
}
