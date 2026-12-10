// Höhe der Blockleiste unten per Ziehen am oberen Rand ändern (Phase 46). Die Höhe wird gemerkt.
import { h } from "../dom";
import { t } from "../i18n";
import { getPref, setPref } from "./view-prefs";

const KEY = "se-dock-height";
export const DOCK_MIN = 120;
export const DOCK_MAX = 420;
export const DOCK_DEFAULT = 168;

function clamp(v: number): number {
  return Math.round(Math.min(DOCK_MAX, Math.max(DOCK_MIN, v)));
}

/** Griff an den oberen Rand von `dock` setzen; die Höhe gilt als CSS-Variable `--dock-h` an `host`. */
export function attachDockResize(dock: HTMLElement, host: HTMLElement): HTMLElement {
  const apply = (v: number) => host.style.setProperty("--dock-h", `${v}px`);
  const saved = Number(getPref(KEY));
  apply(saved ? clamp(saved) : DOCK_DEFAULT);
  const grip = h("div", { class: "dock-grip", title: t("palette.resizeHint"), role: "separator", "aria-orientation": "horizontal" });
  grip.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    try { grip.setPointerCapture(e.pointerId); } catch { /* ohne Zeiger-Erfassung geht es auch */ }
    const startY = e.clientY;
    const start = parseFloat(getComputedStyle(host).getPropertyValue("--dock-h")) || DOCK_DEFAULT;
    grip.classList.add("active");
    const move = (ev: PointerEvent) => apply(clamp(start + (startY - ev.clientY)));
    const up = () => {
      grip.classList.remove("active");
      grip.removeEventListener("pointermove", move);
      grip.removeEventListener("pointerup", up);
      grip.removeEventListener("pointercancel", up);
      setPref(KEY, String(parseFloat(host.style.getPropertyValue("--dock-h")) || DOCK_DEFAULT));
    };
    grip.addEventListener("pointermove", move);
    grip.addEventListener("pointerup", up);
    grip.addEventListener("pointercancel", up);
  });
  // Doppelklick: zurück auf Standard
  grip.addEventListener("dblclick", () => { apply(DOCK_DEFAULT); setPref(KEY, String(DOCK_DEFAULT)); });
  dock.prepend(grip);
  return grip;
}
