// Grid-Liste (Phase 43): Rechtsklick-Menü je Grid (Umbenennen, Hauptgrid, Aus-/Einblenden, Löschen) und das
// kleine Fenster zum Umbenennen.
import { api, type OpenedBlueprint } from "../api";
import type { Editor } from "../editor/editor";
import { h } from "../dom";
import { showMenu } from "../editor/context-menu";
import { t } from "../i18n";

/** Was die Grid-Liste auslösen kann */
export interface GridActions {
  setVisible: (grid: number, show: boolean) => void;
  setMain: (grid: number) => void;
  removeEmpty: () => void;
  rename: (grid: number) => void;
  remove: (grid: number) => void;
}

/** Name eines Grids für Menü und Meldungen */
export function gridName(bp: OpenedBlueprint, grid: number): string {
  return bp.grids[grid]?.displayName ?? `${t("blueprints.grid")} ${grid + 1}`;
}

/** Rechtsklick-Menü für ein Grid der Liste */
export function gridMenu(e: MouseEvent, bp: OpenedBlueprint, grid: number, hidden: boolean, act: GridActions): void {
  e.preventDefault();
  showMenu(document.body, e.clientX, e.clientY, gridName(bp, grid), [
    { label: t("gridMenu.rename"), run: () => act.rename(grid) },
    { label: t("mainGrid.set"), disabled: grid === 0, run: () => act.setMain(grid) },
    { label: hidden ? t("editor.show") : t("editor.hide"), run: () => act.setVisible(grid, hidden) },
    "sep",
    { label: t("gridMenu.delete"), disabled: bp.grids.length < 2, run: () => act.remove(grid) },
  ]);
}

/** Fenster „Grid umbenennen“; liefert den neuen Namen oder null (abgebrochen) */
export function renameDialog(current: string, blueprintName: string): Promise<string | null> {
  return new Promise((resolve) => {
    const input = h("input", { type: "text", value: current, maxlength: 200 }) as HTMLInputElement;
    const close = (r: string | null) => { overlay.remove(); window.removeEventListener("keydown", keys, true); resolve(r); };
    const ok = () => { if (input.value.trim()) close(input.value.trim()); };
    const keys = (e: KeyboardEvent) => {
      if (e.key === "Escape") close(null);
      if (e.key === "Enter") { e.preventDefault(); ok(); }
      e.stopPropagation(); // Tasten nicht an den Editor weitergeben
    };
    const overlay = h("div", { class: "nd-overlay" },
      h("div", { class: "nd-box", role: "dialog", "aria-label": t("gridMenu.renameTitle") },
        h("div", { class: "nd-title" }, t("gridMenu.renameTitle")),
        h("p", { class: "hint small" }, t("gridMenu.renameHint")),
        h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("gridMenu.name")), input),
        h("button", { type: "button", onclick: () => { input.value = blueprintName; input.focus(); } }, t("gridMenu.useBlueprintName", { name: blueprintName })),
        h("div", { class: "row nd-buttons" },
          h("button", { type: "button", onclick: () => close(null) }, t("editor.cancel")),
          h("button", { class: "primary", type: "button", onclick: ok }, t("gridMenu.renameOk")))));
    overlay.addEventListener("pointerdown", (e) => { if (e.target === overlay) close(null); });
    window.addEventListener("keydown", keys, true);
    document.body.append(overlay);
    input.focus();
    input.select();
  });
}

/** Ausgeblendete Grids nach dem Löschen von `grid` nachziehen (die dahinter rücken eins vor) */
export function shiftHiddenAfterDelete(hidden: Set<number>, grid: number): void {
  const next = [...hidden].filter((g) => g !== grid).map((g) => (g > grid ? g - 1 : g));
  hidden.clear();
  next.forEach((g) => hidden.add(g));
}

/** Ausgeblendete Grids nachziehen, wenn `grid` an die erste Stelle rückt */
export function shiftHiddenAfterMain(hidden: Set<number>, grid: number): void {
  const next = [...hidden].map((g) => (g === grid ? 0 : g < grid ? g + 1 : g));
  hidden.clear();
  next.forEach((g) => hidden.add(g));
}

/** Was die Aktionen vom Editor-Panel brauchen */
export interface GridCtx {
  editor: Editor;
  hidden: Set<number>;
  setGridVisible: (grid: number, show: boolean) => void;
  rerender: () => void;
  status: (message: string, kind: "ok" | "hint" | "error") => void;
  describeError: (raw: string) => string;
  openSaveAs: (name: string | null) => void;
}

/** Aktionen der Grid-Liste; jede Änderung ist ein Undo-Schritt im Kern */
export function gridActions(c: GridCtx): GridActions {
  const fail = (e: unknown) => c.status(c.describeError(String(e)), "error");
  return {
    setVisible: (grid, show) => {
      if (show) c.hidden.delete(grid); else c.hidden.add(grid);
      c.setGridVisible(grid, show);
      c.rerender();
    },
    // Hauptgrid an die erste Stelle (Phase 41); danach „Speichern unter“ mit seinem Namen anbieten
    setMain: async (grid) => {
      const bp = c.editor.bp;
      if (!bp) return;
      const name = bp.grids[grid]?.displayName ?? null;
      try {
        const r = await api.setMainGrid(grid);
        shiftHiddenAfterMain(c.hidden, grid);
        c.editor.setBlueprint(r.blueprint, false);
        c.status(t("mainGrid.done", { name: name ?? `${grid + 1}` }), "hint");
        c.openSaveAs(name);
      } catch (e) { fail(e); }
    },
    removeEmpty: async () => {
      try {
        const r = await api.removeEmptyGrids();
        c.hidden.clear();
        c.editor.setBlueprint(r.blueprint, true);
        c.status(t("emptyGrids.done", { n: r.removed }), "ok");
      } catch (e) { fail(e); }
    },
    rename: async (grid) => {
      const bp = c.editor.bp;
      if (!bp) return;
      const name = await renameDialog(bp.grids[grid]?.displayName ?? "", bp.name);
      if (name === null) return;
      try {
        c.editor.setBlueprint((await api.renameGrid(grid, name)).blueprint, true);
        c.status(t("gridMenu.renamed", { name }), "ok");
      } catch (e) { fail(e); }
    },
    remove: async (grid) => {
      const bp = c.editor.bp;
      if (!bp) return;
      const name = gridName(bp, grid);
      try {
        const r = await api.deleteGrid(grid);
        shiftHiddenAfterDelete(c.hidden, grid);
        c.editor.setBlueprint(r.blueprint, true);
        c.status(t("gridMenu.deleted", { name, n: bp.grids[grid]?.blockCount ?? 0 }), "ok");
      } catch (e) { fail(e); }
    },
  };
}
