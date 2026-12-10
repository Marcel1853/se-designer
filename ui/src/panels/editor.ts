// Editor im Aufbau anderer 3D-Editoren: oben Werkzeugleiste, links Blöcke, Mitte Ansicht mit Schnellleiste,
// rechts Eigenschaften (Werkzeug, Auswahl, Blaupause, Grids), unten Statusleiste.
import { DOCK_DEFAULT } from "../editor/dock-resize";
import { ask } from "@tauri-apps/plugin-dialog";
import { withLoading } from "../loading";
import { api, type BlueprintEntry, type BlueprintKind, type OpenedBlueprint, type SaveReport } from "../api";
import { clear, h } from "../dom";
import { iconImg } from "../editor/icons";
import { keyOf } from "../editor/palette";
import { newBlueprintDialog, type NewBlueprint } from "../editor/new-dialog";
import { blueprintInfo, gridList, selectionInfo } from "./editor-info";
import { gridActions } from "./grid-menu";
import { testHooks } from "../testing";
import { symmetryBox } from "../editor/symmetry";
import { icon } from "../editor/ui-icons";
import { fmtNumber, fmtUnit, t } from "../i18n";
import { EditorPanelBase } from "./editor-panel-base";
import { hintKeys, short } from "../keymap";
import { keysHelp } from "./keymap";

export type { DlcContext } from "./editor-panel-base";

export class EditorPanel extends EditorPanelBase {
  protected applySides(): void {
    const s = this.sides;
    this.el.style.setProperty("--left-w", s.left ? `${s.lw}px` : "0px");
    // Reiter Physik/Bauanleitung/Luft brauchen mehr Platz (mindestens 400 px)
    const rw = this.el.classList.contains("wide-right") ? Math.max(s.rw, 400) : s.rw;
    this.el.style.setProperty("--right-w", s.right ? `${rw}px` : "0px");
    this.el.classList.toggle("left-closed", !s.left);
    this.el.classList.toggle("right-closed", !s.right);
    if (!testHooks.active) {
      try { localStorage.setItem("se-sides", JSON.stringify(s)); } catch { /* ohne Speicher */ }
    }
    for (const b of this.el.querySelectorAll<HTMLElement>(".side-toggle")) {
      const left = b.classList.contains("left");
      // links = Leiste unten (Phase 22): Pfeil nach unten zum Einklappen
      b.textContent = left ? (s.left ? "▾" : "▴") : (s.right ? "›" : "‹");
      b.title = t(left ? (s.left ? "editor.hideLeft" : "editor.showLeft") : (s.right ? "editor.hideRight" : "editor.showRight"), { key: short(left ? "toggleLeft" : "toggleRight") });
    }
  }

  /** Abschnitte auf Standard auf-/zugeklappt (Testmodus, ohne den gespeicherten Stand zu ändern) */
  resetSections(): void {
    this.openState.clear();
    this.renderRight();
  }

  /** Beide Seiten offen, Standardbreiten (Testmodus) */
  resetSides(): void {
    this.sides = { left: true, right: true, lw: 296, rw: 312 };
    this.applySides();
    // Ansichts-Einstellungen, die vor dem Testmodus aus Marcels Speicher kamen: Standard (Phase 46)
    this.el.style.setProperty("--dock-h", `${DOCK_DEFAULT}px`);
    this.viewport.setUpMarksEnabled(true);
    this.renderToolbar();
  }

  toggleSide(side: "left" | "right"): void {
    this.sides[side] = !this.sides[side];
    this.applySides();
  }

  protected sideControls(): HTMLElement[] {
    const toggle = (side: "left" | "right") => {
      const b = h("button", { class: `side-toggle ${side}`, title: t(side === "left" ? "editor.hideLeft" : "editor.hideRight", { key: short(side === "left" ? "toggleLeft" : "toggleRight") }) }, side === "left" ? "‹" : "›");
      b.addEventListener("click", () => this.toggleSide(side));
      return b;
    };
    // Griff zum Ziehen der Breite am Rand der Ansicht
    const grip = (side: "left" | "right") => {
      const g = h("div", { class: `side-grip ${side}`, title: t("editor.resizeSide") });
      g.addEventListener("pointerdown", (e) => {
        if (!this.sides[side]) return;
        g.setPointerCapture(e.pointerId);
        const start = e.clientX;
        const w0 = side === "left" ? this.sides.lw : this.sides.rw;
        const move = (ev: PointerEvent) => {
          const d = ev.clientX - start;
          const w = Math.min(640, Math.max(200, side === "left" ? w0 + d : w0 - d));
          if (side === "left") this.sides.lw = w; else this.sides.rw = w;
          this.applySides();
        };
        const up = () => { g.removeEventListener("pointermove", move); g.removeEventListener("pointerup", up); };
        g.addEventListener("pointermove", move);
        g.addEventListener("pointerup", up);
      });
      return g;
    };
    queueMicrotask(() => this.applySides());
    return [toggle("left"), toggle("right"), grip("left"), grip("right")];
  }

  /** Ungespeicherte Änderungen verwerfen? */
  protected async confirmDiscard(): Promise<boolean> {
    if (!this.editor.bp?.dirty) return true;
    return ask(t("editor.discard"), { title: t("app.title"), kind: "warning" });
  }

  /** Neue, leere Blaupause anlegen und anzeigen. */
  async createNew(r: NewBlueprint): Promise<boolean> {
    const { name, size, kind } = r;
    if (!(await this.confirmDiscard())) return false;
    try {
      let bp = await api.newBlueprint(name, size, kind, r.description);
      // Vorschaubild merken (wird beim ersten Speichern geschrieben)
      if (r.thumb) { await api.setThumbnail(r.thumb.bytes); bp = (await api.currentBlueprint()) ?? bp; }
      this.meta.remember(r.thumb);
      this.setKind(kind);
      this.editor.cancel();
      this.editor.setBlueprint(bp, false);
      void this.modules.useBlueprint(bp);
      this.palette.resetSize();
      this.render();
      this.setStatus(t("editor.newCreated"), "ok");
      return true;
    } catch (e) {
      this.setStatus(this.describeError(String(e)), "error");
      return false;
    }
  }

  /** Gewählte Art (null = aus den Blöcken ableiten) */
  protected kind: BlueprintKind | null = null;

  protected setKind(k: BlueprintKind | null): void {
    this.kind = k;
    this.physics.kind = k;
  }

  /** Art der offenen Blaupause: gewählt, sonst aus den Blöcken */
  protected currentKind(bp: OpenedBlueprint): BlueprintKind {
    if (bp.grids[0]?.isStatic) return "station";
    if (this.kind) return this.kind;
    return bp.defs.some((d) => d.typeId === "MotorSuspension") ? "rover" : "ship";
  }

  /** Art umstellen: Station macht das Hauptgrid fest (mit Rückgängig), sonst nur die Anzeige */
  protected async changeKind(k: BlueprintKind): Promise<void> {
    const bp = this.editor.bp;
    if (!bp) return;
    const wantStatic = k === "station";
    if ((bp.grids[0]?.isStatic ?? false) !== wantStatic) {
      try {
        const r = await api.setGridStatic(0, wantStatic);
        this.editor.setBlueprint(r.blueprint, true);
      } catch (e) {
        this.setStatus(this.describeError(String(e)), "error");
        return;
      }
    }
    this.setKind(k);
    this.renderToolbar();
    this.renderRight();
    if (this.rightTab === "physics" || this.physOverlay) void this.physics.refresh();
  }

  /** Fenster „Neue Blaupause“ (Werkzeugleiste, Strg+N) */
  async newDialog(): Promise<void> {
    const r = await newBlueprintDialog(t("editor.newName"));
    if (r) await this.createNew(r);
  }

  /** Blaupause öffnen. Gibt false zurück, wenn der Nutzer ungespeicherte Änderungen behalten will. */
  /** `force`: ohne Rückfrage „Änderungen verwerfen?“ (nur der Testmodus, dort antwortet niemand) */
  async open(e: BlueprintEntry, force = false): Promise<boolean> {
    if (!force && !(await this.confirmDiscard())) return false;
    this.setStatus(t("blueprints.opening", { name: e.name }), "hint");
    try {
      const bp = await withLoading(t("loading.blueprint", { name: e.name }), api.openBlueprint(e.path));
      this.palette.resetSize(); // Palette richtet sich wieder nach der Grid-Größe der Blaupause
      this.editor.cancel();
      this.editor.setBlueprint(bp, false);
      this.setKind(null); // Art aus den Blöcken ableiten
      void this.modules.useBlueprint(bp);
      this.setStatus(t("editor.opened", { name: bp.name }) + (bp.wheelsAdded ? " " + t("editor.wheelsAdded", { count: bp.wheelsAdded }) : ""), "ok");
    } catch (err) {
      this.setStatus(t("blueprints.openFailed", { error: String(err) }), "error");
    }
    this.render();
    return true;
  }

  /** Eine KI hat über den MCP-Server geändert (`edit`) oder eine andere Blaupause geöffnet (`opened`) */
  async mcpChanged(kind: string): Promise<OpenedBlueprint | null> {
    if (kind === "modules") {
      await this.modules.bar.refresh();
      return null;
    }
    const bp = await api.currentBlueprint();
    if (!bp) return null;
    if (kind === "opened") {
      this.palette.resetSize();
      this.editor.cancel();
      this.editor.setBlueprint(bp, false);
      this.setKind(null);
      void this.modules.useBlueprint(bp);
    } else {
      this.editor.setBlueprint(bp, true);
    }
    this.setStatus(t(kind === "opened" ? "settings.mcp.opened" : "settings.mcp.changed", { name: bp.name }), "hint");
    this.render();
    return bp;
  }

  /** Beim Start: letzten Arbeitsstand wiederherstellen (Einstellung „Beim Start“). Gibt die geöffnete Blaupause zurück. */
  async restoreSession(): Promise<OpenedBlueprint | null> {
    try {
      const r = await api.restoreSession();
      if (!r) return null;
      this.palette.resetSize();
      this.editor.cancel();
      this.editor.setBlueprint(r.blueprint, false);
      this.setKind(null);
      void this.modules.useBlueprint(r.blueprint);
      const name = r.blueprint.name;
      const msg = r.kind === "full" ? t("session.restored", { name, count: r.steps }) : t(`session.${r.kind}`, { name });
      this.setStatus(msg, r.kind === "full" || r.kind === "open" ? "ok" : "hint");
      this.render();
      return r.blueprint;
    } catch (e) {
      this.setStatus(this.describeError(String(e)), "error");
      return null;
    }
  }

  protected async runSave(f: () => Promise<SaveReport>): Promise<void> {
    try {
      const r = await f();
      const parts = [t("blueprints.saved", { path: r.path })];
      if (r.backup) parts.push(t("blueprints.backup", { path: r.backup }));
      if (r.deletedCaches.length) parts.push(t("blueprints.cacheDeleted", { files: r.deletedCaches.map((p) => p.split(/[\\/]/).pop()).join(", ") }));
      // lose Teile: im Spiel fallen sie ab, sobald im Grid ein Block entfernt wird (Phase 46)
      const loose = r.looseParts ?? 0;
      this.onSaved(r.path);
      const fresh = await api.currentBlueprint();
      if (fresh) { this.editor.setBlueprint(fresh, true); void this.modules.useBlueprint(fresh); }
      if (this.modules.info) void this.modules.bar.refresh(); // geänderter Baustein: Leiste nachführen
      if (loose) parts.push(t("loose.saved", { count: loose }));
      this.setStatus(parts.join(" "), loose ? "hint" : "ok");
    } catch (e) {
      this.setStatus(this.describeError(String(e)), "error");
    }
  }

  /** Strg+S: überschreiben, wenn möglich, sonst „Speichern unter“ öffnen. */
  protected async save(): Promise<void> {
    const bp = this.editor.bp;
    if (!bp) return;
    if (bp.writable) await this.runSave(() => api.saveBlueprint());
    else this.tb.openSaveAs();
  }

  // ---------- Werkzeugleiste ----------

  protected renderToolbar(): void {
    this.tb?.render();
  }

  // ---------- rechte Seite ----------

  protected section(title: string, body: Array<Node | string>, open = true, id = title): HTMLElement {
    const d = h("details", { class: "side-section", open: this.openState.get(id) ?? open },
      h("summary", { class: "side-head" }, title), h("div", { class: "side-body" }, ...body));
    d.addEventListener("toggle", () => {
      this.openState.set(id, d.open);
      if (!testHooks.active) {
        try { localStorage.setItem("se-sections", JSON.stringify(Object.fromEntries(this.openState))); } catch { /* ohne Speicher */ }
      }
    });
    return d;
  }

  /** Rechts neu zeichnen, ohne nach oben zu springen (auch wenn Teile wie das Inventar später nachladen) */
  protected renderRight(): void {
    const top = this.right.scrollTop;
    this.renderRightInner();
    this.right.scrollTop = top;
    if (top > 0) setTimeout(() => { if (this.right.scrollTop < top) this.right.scrollTop = top; }, 250);
  }

  protected renderRightInner(): void {
    clear(this.right);
    const bp = this.editor.bp;
    if (!bp) {
      this.right.append(h("div", { class: "side-empty" },
        h("p", { class: "hint" }, t("blueprints.selectHint")),
        h("button", { class: "primary", onclick: () => this.onOpenList() }, t("editor.openList")),
        h("button", { onclick: () => void this.newDialog() }, t("editor.newBlueprintButton"))));
      return;
    }
    const tab = (id: "props" | "physics" | "guide" | "air", label: string) => h("button", {
      class: this.rightTab === id ? "rtab active" : "rtab",
      onclick: () => {
        if (this.rightTab === id) return;
        if (this.rightTab === "guide") void this.guide.setActive(false);
        if (this.rightTab === "air") void this.air.setActive(false);
        this.rightTab = id;
        this.el.classList.toggle("wide-right", id !== "props");
        this.applySides();
        if (id === "physics") { this.physics.render(); void this.physics.refresh(); }
        if (id === "guide") void this.guide.setActive(true);
        if (id === "air") void this.air.setActive(true);
        this.renderRight();
      },
    }, label);
    this.right.append(h("div", { class: "rtabs" }, tab("props", t("editor.tabProps")), tab("physics", t("physics.title")), tab("guide", t("guide.title")), tab("air", t("air.title"))));
    if (this.rightTab === "physics") {
      this.right.append(this.physics.el);
      return;
    }
    if (this.rightTab === "guide") {
      this.right.append(this.guide.el);
      return;
    }
    if (this.rightTab === "air") {
      this.right.append(this.air.el);
      return;
    }
    const tool = this.renderTool();
    if (tool) this.right.append(this.section(t("editor.secTool"), [tool], true, "tool"));
    const sel = this.editor.selectedList();
    const groupGrid = this.editor.singleGrid() ?? 0;
    const ed = this.editor;
    const symBox = symmetryBox({
      on: ed.symmetric, planes: bp.grids[groupGrid]?.symmetry ?? [null, null, null], picking: ed.planePick,
      toggle: () => ed.toggleSymmetry(),
      set: (axis, plane) => void ed.setPlane(groupGrid, axis, plane),
      pick: (axis) => { ed.planePick = axis; this.renderRight(); },
    });
    // Reihenfolge: was man gerade bearbeitet oben (Auswahl, Block), Seltenes darunter und zugeklappt.
    // Auf-/Zuklappen merkt sich das Fenster (auch über Neustarts).
    this.right.append(
      this.section(t("editor.secSelection"), [selectionInfo(bp, this.editor.selectedList(), (d) => this.dlc().name(d))], true, "selection"),
      sel.length === 1 ? this.section(t("blockset.title"), [this.settings.renderBlock(sel[0][0], sel[0][1])], true, "block") : "",
      sel.length > 1 ? this.section(t("blockset.title"), [this.settings.renderMulti(sel)], true, "multi") : "",
      this.section(t("symmetry.title", { grid: groupGrid + 1 }), [symBox], ed.symmetric || ed.planePick !== null, "symmetry"),
      this.section(t("editor.secBlueprint"), [...blueprintInfo(bp, this.dlc(), this.currentKind(bp), (k) => void this.changeKind(k)), ...this.meta.section(bp), ...this.modules.infoSection()], false, "blueprint"),
      this.section(t("blueprints.gridList", { count: bp.grids.length }), [gridList(bp, this.hiddenGrids, gridActions({ editor: this.editor, hidden: this.hiddenGrids,
        setGridVisible: (i, show) => this.viewport.setGridVisible(i, show), rerender: () => this.renderRight(),
        status: (m, k) => this.setStatus(m, k), describeError: (raw) => this.describeError(raw), openSaveAs: (name) => this.tb?.openSaveAs(name) }))], false, "grids"),
      this.section(t("blockset.groups", { grid: groupGrid + 1 }), [this.settings.renderGroups(groupGrid)], false, "groups"),
      this.section(t("blockset.pbs"), [this.settings.renderScripts()], false, "pbs"),
      this.section(t("editor.keysTitle"), [h("pre", { class: "keys-list" }, keysHelp())], false, "keys"),
    );
  }

  protected renderTool(): HTMLElement | null {
    const ed = this.editor;
    if (ed.mode === "paint") {
      this.paintPanel.render();
      return this.paintPanel.el;
    }
    if (ed.mode === "place" && ed.placeBlock) {
      const b = ed.placeBlock;
      return h("div", { class: "tool-card" },
        h("div", { class: "tool-icon" }, iconImg(keyOf(b))),
        h("div", { class: "tool-text" },
          h("strong", {}, b.name),
          h("div", { class: "hint small" }, `${b.size.join(" × ")} · ${b.gridSize}`),
          h("div", { class: "hint small" }, t("editor.orientation", { forward: ed.orientation.forward, up: ed.orientation.up })),
          h("div", { class: "hint small" }, t("editor.placeHintShort", hintKeys())),
          (() => {
            const cb = h("input", { type: "checkbox", checked: !this.dlc().freePlacement });
            cb.addEventListener("change", () => { this.dlc().setFreePlacement(!cb.checked); ed.mountsChanged(); this.renderRight(); });
            return h("label", { class: "check small", title: t("mounts.checkHint") }, cb, t("mounts.check"));
          })()));
    }
    if (ed.mode === "paste" && ed.clip) {
      return h("div", { class: "tool-card" },
        h("div", { class: "tool-icon big" }, icon("paste", 30)),
        h("div", { class: "tool-text" },
          h("strong", {}, ed.clipName ? t("modules.placingTitle", { name: ed.clipName }) : t("editor.pasting", { count: ed.clip.count })),
          h("div", { class: "hint small" }, !ed.clipDocks.length ? t("editor.pasteHint", hintKeys()) : ed.dockActive ? t("modules.placingHint", { n: ed.dockIndex + 1, total: ed.clipDocks.length, ...hintKeys() }) : t("modules.placingFree", hintKeys()))));
    }
    return null;
  }

  // ---------- Statusleiste ----------

  protected renderStatus(): void {
    clear(this.statusbar);
    const ed = this.editor;
    const bp = ed.bp;
    const mode = ed.mode === "place" ? t("editor.toolPlace") : ed.mode === "paste" ? t("editor.toolPaste") : ed.mode === "paint" ? t("paint.tool") : t("editor.toolSelect");
    const hover = this.hover && bp ? `${t("blueprints.grid")} ${this.hover.grid + 1} · ${this.hover.cell.join(", ")}` : "–";
    this.statusbar.append(
      h("span", { class: `st-msg ${this.statusKind}`, title: this.status }, this.status || (bp ? t("editor.ready") : "")),
      h("span", { class: "st-item" }, h("span", { class: "hint" }, `${t("editor.mode")}: `), mode),
      h("span", { class: "st-item" }, h("span", { class: "hint" }, `${t("editor.selection")}: `), fmtNumber(ed.selectedCount(), 0)),
      h("span", { class: "st-item mono" }, h("span", { class: "hint" }, `${t("editor.cell")}: `), hover),
      bp ? h("span", { class: "st-item" }, `${fmtNumber(bp.blockCount, 0)} ${t("blueprints.blocks")} · ${fmtUnit(bp.massKg / 1000, "t", 1)}`) : "",
    );
  }
}
