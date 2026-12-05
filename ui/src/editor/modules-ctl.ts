// Bausteine im Editor (Phase 24): Umschalter Blöcke/Bausteine an der Leiste unten, Speichern der Auswahl, Einsetzen,
// Öffnen und Löschen; ist die offene Blaupause selbst ein Baustein, Art und Andockpunkte unter Eigenschaften.
import { ask } from "@tauri-apps/plugin-dialog";
import { api, MODULE_KINDS, type BlueprintEntry, type ModuleEntry, type ModuleInfo, type ModuleKind, type OpenedBlueprint, type Vec3 } from "../api";
import { h } from "../dom";
import { t } from "../i18n";
import type { Editor } from "./editor";
import { ModuleBar } from "./module-bar";
import { saveModuleDialog } from "./module-dialog";

export interface ModulesContext {
  editor: Editor;
  /** die Blockauswahl (wird beim Umschalten ausgeblendet) */
  paletteEl: HTMLElement;
  status: (m: string, kind: "ok" | "error" | "hint") => void;
  describeError: (raw: string) => string;
  open: (e: BlueprintEntry) => Promise<boolean>;
  rerender: () => void;
}

export class ModulesController {
  readonly bar: ModuleBar;
  readonly switchEl = h("div", { class: "dock-switch" });
  showing = false;
  /** Baustein-Angaben der offenen Blaupause (null = normale Blaupause) */
  info: ModuleInfo | null = null;
  private path: string | null = null;

  constructor(private ctx: ModulesContext) {
    const ed = ctx.editor;
    this.bar = new ModuleBar({
      gridSize: () => ed.bp?.grids[0]?.gridSize ?? null,
      active: () => (ed.mode === "paste" && ed.clipDocks.length ? this.activeId : null),
      dockInfo: () => (ed.mode === "paste" && ed.clipDocks.length ? `${ed.dockIndex + 1}/${ed.clipDocks.length}` : null),
      pick: (m) => void this.pick(m),
      canSave: () => ed.singleGrid() !== null,
      save: () => { const g = ed.singleGrid(); if (g !== null) void this.saveSelection(g, [...ed.selection.get(g)!]); },
      open: (m) => void this.openModule(m),
      remove: (m) => void this.remove(m),
    });
    this.renderSwitch();
    this.bar.el.style.display = "none";
  }

  private activeId: string | null = null;

  /** Blöcke oder Bausteine zeigen */
  show(modules: boolean): void {
    this.showing = modules;
    this.ctx.paletteEl.style.display = modules ? "none" : "";
    this.bar.el.style.display = modules ? "" : "none";
    if (modules) this.bar.ensureLoaded();
    this.renderSwitch();
  }

  private renderSwitch(): void {
    const b = (on: boolean, glyph: string, label: string) => h("button", {
      class: `dock-switch-btn${this.showing === on ? " active" : ""}`, type: "button", title: label,
      onclick: () => this.show(on),
    }, h("span", { class: "pal-glyph" }, glyph), h("span", {}, label));
    this.switchEl.replaceChildren(b(false, "▦", t("modules.blocksTab")), b(true, "⬡", t("modules.title")));
  }

  /** Leiste neu zeichnen (aktiver Baustein, Andockpunkt) */
  render(): void {
    this.renderSwitch(); // Texte erst nach dem Laden der Sprache verfügbar
    if (this.showing) this.bar.render();
  }

  private async pick(m: ModuleEntry): Promise<void> {
    try {
      const r = await api.modulePick(m.id);
      this.activeId = m.id;
      this.ctx.editor.startModule(m.name, r.clip, r.docks);
      this.ctx.status(t(r.docks.length ? "modules.placing" : "modules.placingNoDocks", { name: m.name }), "hint");
    } catch (e) {
      this.ctx.status(this.ctx.describeError(String(e)), "error");
    }
    this.bar.render();
  }

  private async openModule(m: ModuleEntry): Promise<void> {
    await this.ctx.open({ name: m.name, path: m.path, source: { kind: "local" }, modified: 0, sizeBytes: 0, thumb: null });
  }

  private async remove(m: ModuleEntry): Promise<void> {
    if (!(await ask(t("modules.deleteConfirm", { name: m.name }), { title: t("app.title"), kind: "warning" }))) return;
    try {
      await api.moduleDelete(m.id);
      this.ctx.status(t("modules.deleted", { name: m.name }), "ok");
    } catch (e) {
      this.ctx.status(this.ctx.describeError(String(e)), "error");
    }
    await this.bar.refresh();
  }

  /** Auswahl als Baustein speichern (Kontextmenü) */
  async saveSelection(grid: number, blocks: number[]): Promise<void> {
    const r = await saveModuleDialog(t("modules.defaultName"), blocks.length);
    if (!r) return;
    try {
      const e = await api.moduleSave(grid, blocks, r.name, r.kind);
      this.ctx.status(t("modules.saved", { name: e.name, docks: e.docks }), "ok");
      await this.bar.refresh();
      this.show(true);
    } catch (err) {
      const raw = String(err);
      this.ctx.status(raw === "module-exists" ? t("modules.exists", { name: r.name }) : this.ctx.describeError(raw), "error");
    }
  }

  /** Blaupause geöffnet bzw. angelegt: ist sie ein Baustein? */
  async useBlueprint(bp: OpenedBlueprint): Promise<void> {
    this.path = bp.path;
    this.info = bp.path ? await api.moduleInfo(bp.path).catch(() => null) : null;
    this.applyDocks();
    this.ctx.rerender();
  }

  private applyDocks(): void {
    const ed = this.ctx.editor;
    ed.isModule = !!this.info;
    ed.ownDocks = this.info?.docks ?? [];
    ed.showDocks();
  }

  /** Andockpunkt setzen/entfernen (Kontextmenü auf einer Fläche) */
  async toggleDock(cell: Vec3, dir: Vec3): Promise<void> {
    if (!this.path || !this.info) return;
    try {
      this.info.docks = await api.moduleToggleDock(this.path, cell, dir);
      this.applyDocks();
      this.ctx.rerender();
    } catch (e) {
      this.ctx.status(this.ctx.describeError(String(e)), "error");
    }
  }

  /** Abschnitt unter Eigenschaften, wenn die Blaupause ein Baustein ist */
  infoSection(): Node[] {
    const info = this.info;
    if (!info || !this.path) return [];
    const path = this.path;
    const sel = h("select", {}, ...MODULE_KINDS.map((k) => h("option", { value: k, selected: k === info.kind }, t(`modules.kind.${k}`))));
    sel.addEventListener("change", () => {
      info.kind = sel.value as ModuleKind;
      void api.moduleSetKind(info.id, info.kind).then(() => this.bar.refresh());
    });
    const redetect = h("button", { type: "button", onclick: async () => {
      try {
        info.docks = await api.moduleRedetect(path);
        this.applyDocks();
        this.ctx.rerender();
      } catch (e) {
        this.ctx.status(this.ctx.describeError(String(e)), "error");
      }
    } }, t("modules.redetect"));
    return [
      h("div", { class: "phys-head" }, t("modules.thisIs")),
      h("table", { class: "kv compact" },
        h("tr", {}, h("th", {}, t("modules.kindLabel")), h("td", {}, sel)),
        h("tr", {}, h("th", {}, t("modules.docks")), h("td", {}, String(info.docks.length)))),
      h("p", { class: "hint small" }, t("modules.dockEditHint")),
      h("div", { class: "row" }, redetect),
    ];
  }
}
