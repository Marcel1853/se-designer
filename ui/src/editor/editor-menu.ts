// Kontextmenü der rechten Maustaste im Editor: Block unter der Maus auswählen, dann Löschen, Kopieren, Drehen,
// Auswahl, Subgrids (Phase 32), Baustein speichern und (in einem Baustein) Andockpunkt setzen/entfernen.
import { t } from "../i18n";
import { short } from "../keymap";
import type { Hit } from "../viewport/scene";
import { showMenu } from "./context-menu";
import { subgridItems } from "./subgrid-menu";
import { openReplaceDialog } from "./replace-dialog";
import type { Editor } from "./editor";

export function openEditorMenu(ed: Editor, e: PointerEvent, hit: Hit | null): void {
  // Block unter der Maus gehört noch nicht zur Auswahl: nur ihn auswählen (wie in Blender)
  if (hit && hit.block !== null && !ed.selection.get(hit.grid)?.has(hit.block)) {
    ed.selection.clear();
    ed.add(hit.grid, hit.block);
    ed.syncSelection();
  }
  const n = ed.selectedCount();
  const single = ed.singleGrid() !== null;
  const g0 = ed.singleGrid();
  // Andockpunkt an der Fläche unter der Maus (nur in einem Baustein)
  const dockHere = ed.isModule && hit && hit.block !== null && hit.grid === 0 ? { cell: hit.cell, dir: hit.normal } : null;
  const hasDock = !!dockHere && ed.ownDocks.some((d) => d.cell.every((v, k) => v === dockHere.cell[k]) && d.dir.every((v, k) => v === dockHere.dir[k]));
  const moduleItems = [
    { label: t("modules.saveSelection"), disabled: g0 === null, run: () => { if (g0 !== null) ed.ev.onSaveModule?.(g0, [...ed.selection.get(g0)!]); } },
    ...(dockHere ? [{ label: t(hasDock ? "modules.dockRemove" : "modules.dockSet"), run: () => ed.ev.onToggleDock?.(dockHere.cell, dockHere.dir) }] : []),
  ];
  showMenu(ed.viewport.el, e.clientX, e.clientY, n ? t("editor.menu.title", { count: n }) : t("editor.menu.nothing"), [
    { label: t("editor.delete"), keys: "X / Entf", disabled: !n, run: () => void ed.deleteSelection() },
    { label: t("editor.cut"), keys: short("cutBlocks"), disabled: !single, run: () => void ed.cut() },
    { label: t("editor.copy"), keys: short("copy"), disabled: !single, run: () => void ed.copy() },
    // links ↔ rechts, so wie man gerade schaut (wie N beim Einfügen)
    { label: ed.mode === "paste" ? t("mirror.handMenu") : t("mirror.copyHandMenu"), keys: ed.mode === "paste" ? short("mirrorPaste") : "",
      disabled: !single && !ed.clip, run: () => void ed.copyMirrored(ed.viewport.facingAxis(g0 ?? 0) === 0 ? 2 : 0) },
    { label: t("editor.menu.duplicate"), keys: "Umschalt+D", disabled: !single, run: () => void ed.duplicate() },
    { label: t("replace.menu"), keys: short("replaceBlocks"), run: () => openReplaceDialog(ed) },
    { label: t("pipette.menu"), keys: short("pickBlock"), disabled: !hit || hit.block === null, run: () => { if (hit && hit.block !== null) ed.pickBlockAt(hit.grid, hit.block); } },
    { label: t("moveTool.menu"), disabled: !single, run: () => ed.toggleMoveTool(true) },
    "sep",
    { label: `${t("editor.rotate")} Y`, keys: "R", disabled: !single, run: () => void ed.rotate(1, 1) },
    { label: `${t("editor.rotate")} X`, keys: "F", disabled: !single, run: () => void ed.rotate(0, 1) },
    { label: `${t("editor.rotate")} Z`, keys: "V", disabled: !single, run: () => void ed.rotate(2, 1) },
    "sep",
    { label: t("editor.menu.focus"), keys: "Ziffernblock ,", disabled: !n, run: () => ed.viewport.focus(ed.selectedList()) },
    { label: t("editor.menu.selectAll"), keys: "A", run: () => ed.selectAll() },
    { label: t("editor.menu.selectNone"), keys: "Alt+A", disabled: !n, run: () => ed.selectNone() },
    "sep",
    ...subgridItems(ed),
    "sep",
    ...moduleItems,
  ]);
}
