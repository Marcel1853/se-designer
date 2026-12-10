// Überschreiben beim Verschieben und Einfügen (Phase 46): Vorhandene Blöcke im Weg werden ersetzt. Vorher kommt eine
// Meldung mit „Nicht mehr fragen“ (für diese Sitzung oder für immer; wieder einschalten in den Einstellungen).
import type { GhostBox } from "../viewport/scene";
import { h } from "../dom";
import { t } from "../i18n";
import { getPref, setPref } from "./view-prefs";

const ASK_KEY = "se-overwrite-ask";
let askThisSession = true;

/** Wird vor dem Überschreiben gefragt? (false = abgeschaltet, für diese Sitzung oder für immer) */
export function overwriteAsks(): boolean {
  return askThisSession && getPref(ASK_KEY) !== "never";
}

/** Meldung wieder einschalten (Einstellungen) */
export function resetOverwriteAsk(): void {
  askThisSession = true;
  setPref(ASK_KEY, "always");
}

/** Schalter in den Einstellungen: vor dem Überschreiben fragen */
export function overwriteSetting(): HTMLElement {
  const cb = h("input", { type: "checkbox", checked: overwriteAsks() });
  cb.addEventListener("change", () => {
    if (cb.checked) resetOverwriteAsk();
    else setPref(ASK_KEY, "never");
  });
  return h("div", { class: "field" }, h("label", { class: "check" }, cb, t("overwrite.setting")), h("div", { class: "hint small" }, t("overwrite.settingHint")));
}

/** Anzahl vorhandener Blöcke, die die Quader belegen (`cells`: Zelle „x,y,z“ → Blockindex; `skip`: bewegte Blöcke) */
export function overwriteCount(cells: Map<string, number>, boxes: GhostBox[], skip: Set<number> = new Set()): number {
  const hit = new Set<number>();
  for (const b of boxes)
    for (let x = b.min[0]; x < b.min[0] + b.size[0]; x++)
      for (let y = b.min[1]; y < b.min[1] + b.size[1]; y++)
        for (let z = b.min[2]; z < b.min[2] + b.size[2]; z++) {
          const i = cells.get(`${x},${y},${z}`);
          if (i !== undefined && !skip.has(i)) hit.add(i);
        }
  return hit.size;
}

/** Überschreiben bestätigen lassen; true = ersetzen. Ohne Rückfrage (abgeschaltet) sofort true. */
export function confirmOverwrite(count: number): Promise<boolean> {
  if (!overwriteAsks()) return Promise.resolve(true);
  return new Promise((resolve) => {
    const never = h("input", { type: "checkbox" });
    const scope = h("select", { disabled: true },
      h("option", { value: "session" }, t("overwrite.forSession")),
      h("option", { value: "always" }, t("overwrite.forever")));
    never.addEventListener("change", () => { scope.disabled = !never.checked; });
    const close = (ok: boolean) => {
      overlay.remove();
      window.removeEventListener("keydown", keys, true);
      if (ok && never.checked) {
        if (scope.value === "always") setPref(ASK_KEY, "never");
        else askThisSession = false;
      }
      resolve(ok);
    };
    const keys = (e: KeyboardEvent) => {
      if (e.key === "Escape") close(false);
      else if (e.key === "Enter" && e.target !== scope) { e.preventDefault(); close(true); }
      e.stopPropagation(); // Tasten nicht an den Editor weitergeben
    };
    const ok = h("button", { class: "primary", type: "button", onclick: () => close(true) }, t("overwrite.replace"));
    const overlay = h("div", { class: "nd-overlay" },
      h("div", { class: "nd-box overwrite-box", role: "alertdialog", "aria-label": t("overwrite.title") },
        h("div", { class: "nd-title" }, t("overwrite.title")),
        h("p", {}, t("overwrite.text", { count })),
        h("p", { class: "hint small" }, t("overwrite.undoHint")),
        h("label", { class: "overwrite-never" }, never, h("span", {}, t("overwrite.never")), scope),
        h("div", { class: "row nd-buttons" },
          h("button", { type: "button", onclick: () => close(false) }, t("editor.cancel")),
          ok)));
    overlay.addEventListener("pointerdown", (e) => { if (e.target === overlay) close(false); });
    window.addEventListener("keydown", keys, true);
    document.body.append(overlay);
    queueMicrotask(() => ok.focus());
  });
}
