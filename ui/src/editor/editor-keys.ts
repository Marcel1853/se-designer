// Tasten des Editors (nicht in Eingabefeldern): Blender-Steuerung (G, A, Ziffernblock), Auswahl verschieben,
// Undo/Redo, Kopieren/Einfügen, Löschen, Spiegeln, Drehen, Tab für Andockpunkte der Bausteine.
import type { Editor } from "./editor";
import type { Vec3 } from "./orient";

export function editorKey(ed: Editor, e: KeyboardEvent): boolean {
  const ctrl = e.ctrlKey || e.metaKey;
  const k = e.key.toLowerCase();
  const numpad = e.code.startsWith("Numpad");
  // während G: Achse sperren, übernehmen, abbrechen (vor allen anderen Tasten, X ist sonst Löschen)
  if (ed.grab.active) {
    const g = ed.bp?.grids[ed.singleGrid() ?? -1];
    if (["x", "y", "z"].includes(k) && g && !ctrl) { ed.grab.setAxis(({ x: 0, y: 1, z: 2 } as const)[k as "x" | "y" | "z"], g); return true; }
    if (e.key === "Enter") { void ed.endGrab(true); return true; }
    if (e.key === "Escape") { void ed.endGrab(false); return true; }
    if (!numpad) return true;
  }
  if (!ctrl && k === "g" && !e.shiftKey && !e.altKey) return ed.startGrab();
  if (e.code === "Numpad5") { ed.viewport.toggleOrtho(); ed.ev.onChange?.(); return true; }
  // Ziffernblock wie Blender: 2/8 kippen, 4/6 drehen (15°), 9 Gegenseite, +/− zoomen
  const step: Record<string, [number, number]> = { Numpad4: [-15, 0], Numpad6: [15, 0], Numpad8: [0, 15], Numpad2: [0, -15] };
  if (step[e.code]) { ed.viewport.orbitStep(...step[e.code]); return true; }
  if (e.code === "Numpad9") { ed.viewport.flipView(); return true; }
  if (e.code === "NumpadAdd") { ed.viewport.zoomStep(0.8); return true; }
  if (e.code === "NumpadSubtract") { ed.viewport.zoomStep(1.25); return true; }
  if (numpad && ["Numpad1", "Numpad3", "Numpad7"].includes(e.code)) {
    const s = ctrl ? -1 : 1;
    const dir: Vec3 = e.code === "Numpad1" ? [0, 0, -s] : e.code === "Numpad3" ? [s, 0, 0] : [0, s, 0];
    ed.viewport.view(dir);
    return true;
  }
  if (e.code === "NumpadDecimal" || (k === "." && !ctrl)) {
    const sel = ed.selectedList();
    if (sel.length) ed.viewport.focus(sel);
    return true;
  }
  if (e.key === "Home") { ed.viewport.fitAll(); return true; }
  // Pfeiltasten / Bild auf/ab: Auswahl verschieben (Richtung nach der Kamera)
  if (ed.mode === "select" && ed.singleGrid() !== null && ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "PageUp", "PageDown"].includes(e.key)) {
    const { right, forward } = ed.viewport.cameraAxes(ed.singleGrid()!);
    const neg = (v: Vec3): Vec3 => [-v[0], -v[1], -v[2]];
    const off: Record<string, Vec3> = { ArrowRight: right, ArrowLeft: neg(right), ArrowUp: forward, ArrowDown: neg(forward), PageUp: [0, 1, 0], PageDown: [0, -1, 0] };
    void ed.move(off[e.key]);
    return true;
  }
  if (e.key === "Escape" && ed.planePick !== null) {
    ed.planePick = null;
    ed.viewport.setSymmetryPreview(null);
    ed.ev.onSymmetryChanged?.();
    return true;
  }
  if (e.key === "Escape") { ed.cancel(); return true; }
  if (e.key === "Tab" && ed.mode === "paste" && ed.clipDocks.length) { ed.nextDock(e.shiftKey ? -1 : 1); return true; }
  if (ctrl && k === "z") { void (e.shiftKey ? ed.redo() : ed.undo()); return true; }
  if (ctrl && k === "y") { void ed.redo(); return true; }
  if (ctrl && k === "c") { void ed.copy(); return true; }
  if (ctrl && k === "v") { void ed.startPaste(); return true; }
  if (ctrl && k === "a") { ed.selectAll(); return true; }
  // Blender: A alles, Alt+A nichts auswählen, Umschalt+A hinzufügen (Blocksuche), Umschalt+D duplizieren
  if (!ctrl && k === "a" && e.altKey) { ed.selectNone(); return true; }
  if (!ctrl && k === "a" && e.shiftKey) { ed.ev.onAddRequest?.(); return true; }
  if (!ctrl && k === "a") { ed.selectAll(); return true; }
  if (!ctrl && k === "d" && e.shiftKey) { void ed.duplicate(); return true; }
  if (!ctrl && (e.key === "Delete" || k === "x")) { void ed.deleteSelection(); return true; }
  if (!ctrl && k === "m") { ed.toggleSymmetry(); return true; }
  if (!ctrl && ["r", "f", "v"].includes(k)) {
    void ed.rotate(k === "r" ? 1 : k === "f" ? 0 : 2, e.shiftKey ? -1 : 1);
    return true;
  }
  return false;
}
