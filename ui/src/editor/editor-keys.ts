// Tasten des Editors (nicht in Eingabefeldern). Die Belegung kommt aus dem Reiter „Tastenbelegung“ (keymap, Phase 36);
// fest bleiben nur die Tasten während G (X/Y/Z, Enter, Esc).
import type { Editor } from "./editor";
import type { Vec3 } from "./orient";
import { actionFor, comboOf } from "../keymap";
import { openReplaceDialog } from "./replace-dialog";

const ROTATE: Record<string, [number, number]> = {
  rotateY: [1, 1], rotateYBack: [1, -1], rotateX: [0, 1], rotateXBack: [0, -1], rotateZ: [2, 1], rotateZBack: [2, -1],
};
const ORBIT: Record<string, [number, number]> = { orbitLeft: [-15, 0], orbitRight: [15, 0], orbitUp: [0, 15], orbitDown: [0, -15] };
const VIEW: Record<string, Vec3> = {
  viewFront: [0, 0, -1], viewBack: [0, 0, 1], viewRight: [1, 0, 0], viewLeft: [-1, 0, 0], viewTop: [0, 1, 0], viewBottom: [0, -1, 0],
};
const MOVES = ["moveLeft", "moveRight", "moveForward", "moveBack", "moveUp", "moveDown"];
const EDITOR = [
  "grab", "ortho", "flipView", "zoomIn", "zoomOut", "focusSelection", "fitAll", "cancel", "undo", "redo", "cutBlocks", "copy", "paste",
  "selectAll", "selectNone", "addBlock", "pickBlock", "replaceBlocks", "mirrorPaste", "duplicate", "delete", "symmetry", "flyToggle", ...Object.keys(ORBIT), ...Object.keys(VIEW), ...Object.keys(ROTATE),
];

/** Aktion „Auswahl verschieben“ für diesen Tastendruck (für den Vorrang vor „Ebene“ beim Schnitt) */
export function moveAction(ed: Editor, e: KeyboardEvent): string | null {
  return ed.mode === "select" && ed.singleGrid() !== null && ed.selectedCount() > 0 ? actionFor(e, MOVES) : null;
}

export function editorKey(ed: Editor, e: KeyboardEvent): boolean {
  const ctrl = e.ctrlKey || e.metaKey;
  const k = e.key.toLowerCase();
  // während G: Achse sperren, übernehmen, abbrechen (vor allen anderen Tasten); Kamera-Tasten gehen weiter
  if (ed.grab.active) {
    const g = ed.bp?.grids[ed.singleGrid() ?? -1];
    if (["x", "y", "z"].includes(k) && g && !ctrl) { ed.grab.setAxis(({ x: 0, y: 1, z: 2 } as const)[k as "x" | "y" | "z"], g); return true; }
    if (e.key === "Enter") { void ed.endGrab(true); return true; }
    if (e.key === "Escape") { void ed.endGrab(false); return true; }
    const cam = actionFor(e, ["ortho", "flipView", "zoomIn", "zoomOut", ...Object.keys(ORBIT), ...Object.keys(VIEW)]);
    if (!cam) return comboOf(e) !== null;
  }
  // Bausteine einsetzen: Andockpunkt wechseln, Andocken an/aus
  if (ed.mode === "paste" && ed.clipDocks.length) {
    const p = actionFor(e, ["nextDock", "prevDock", "toggleDocking"]);
    if (p === "toggleDocking") { ed.toggleDocking(); return true; }
    if (p) { ed.nextDock(p === "prevDock" ? -1 : 1); return true; }
  }
  // freies Einfügen (Phase 46): Bild↑/↓ verschiebt die Ebene der Vorschau
  if (ed.mode === "paste" && ed.freeAxis !== null) {
    const lv = actionFor(e, ["moveUp", "moveDown"]);
    if (lv && ed.shiftFreeLevel(lv === "moveUp" ? 1 : -1)) return true;
  }
  const mv = ed.mode === "select" && ed.singleGrid() !== null ? actionFor(e, MOVES) : null;
  if (mv) {
    const { right, forward } = ed.viewport.cameraAxes(ed.singleGrid()!);
    const neg = (v: Vec3): Vec3 => [-v[0], -v[1], -v[2]];
    const off: Record<string, Vec3> = { moveRight: right, moveLeft: neg(right), moveForward: forward, moveBack: neg(forward), moveUp: [0, 1, 0], moveDown: [0, -1, 0] };
    void ed.move(off[mv]);
    return true;
  }
  const act = actionFor(e, EDITOR);
  if (!act) return false;
  if (ROTATE[act]) { void ed.rotate(...ROTATE[act]); return true; }
  if (ORBIT[act]) { ed.viewport.orbitStep(...ORBIT[act]); return true; }
  if (VIEW[act]) { ed.viewport.view(VIEW[act]); return true; }
  switch (act) {
    case "grab": return ed.startGrab();
    case "ortho": ed.viewport.toggleOrtho(); ed.ev.onChange?.(); return true;
    case "flipView": ed.viewport.flipView(); return true;
    case "zoomIn": ed.viewport.zoomStep(0.8); return true;
    case "zoomOut": ed.viewport.zoomStep(1.25); return true;
    case "focusSelection": {
      const sel = ed.selectedList();
      if (sel.length) ed.viewport.focus(sel);
      return true;
    }
    case "fitAll": ed.viewport.fitAll(); return true;
    case "cancel":
      if (ed.planePick !== null) {
        ed.planePick = null;
        ed.viewport.setSymmetryPreview(null);
        ed.ev.onSymmetryChanged?.();
      } else ed.cancel();
      return true;
    case "undo": void ed.undo(); return true;
    case "redo": void ed.redo(); return true;
    case "cutBlocks": void ed.cut(); return true;
    case "copy": void ed.copy(); return true;
    case "paste": void ed.startPaste(); return true;
    case "selectAll": ed.selectAll(); return true;
    case "selectNone": ed.selectNone(); return true;
    case "addBlock": ed.ev.onAddRequest?.(); return true;
    case "pickBlock": return ed.pickBlockAtMouse();
    case "replaceBlocks": if (!ed.bp) return false; openReplaceDialog(ed); return true;
    case "mirrorPaste": return ed.mirrorClip();
    case "duplicate": void ed.duplicate(); return true;
    case "delete": void ed.deleteSelection(); return true;
    case "symmetry": ed.toggleSymmetry(); return true;
    case "flyToggle": ed.viewport.startFly(() => ed.ev.onChange?.()); return true;
  }
  return false;
}
