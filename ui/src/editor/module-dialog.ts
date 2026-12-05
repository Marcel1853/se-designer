// „Als Baustein speichern“ (Phase 24): Name und Art. Andockpunkte erkennt der Kern; ändern lassen sie sich, wenn man
// den Baustein öffnet (Rechtsklick auf eine Fläche).
import { MODULE_KINDS, type ModuleKind } from "../api";
import { h } from "../dom";
import { t } from "../i18n";
import { MODULE_GLYPH } from "./module-bar";

export function saveModuleDialog(defaultName: string, count: number): Promise<{ name: string; kind: ModuleKind } | null> {
  return new Promise((resolve) => {
    let kind: ModuleKind = "hull";
    const name = h("input", { type: "text", value: defaultName, class: "nd-name" });
    const cards = h("div", { class: "nd-kinds nd-kinds-6" });
    const render = () => cards.replaceChildren(...MODULE_KINDS.map((k) => {
      const b = h("button", { class: `nd-kind${k === kind ? " active" : ""}`, type: "button" },
        h("span", { class: "nd-glyph" }, MODULE_GLYPH[k]), h("strong", {}, t(`modules.kind.${k}`)));
      b.addEventListener("click", () => { kind = k; render(); });
      return b;
    }));
    render();
    const close = (r: { name: string; kind: ModuleKind } | null) => { overlay.remove(); window.removeEventListener("keydown", keys, true); resolve(r); };
    const ok = () => { const n = name.value.trim(); if (n) close({ name: n, kind }); else name.focus(); };
    const keys = (e: KeyboardEvent) => {
      if (e.key === "Escape") { e.stopPropagation(); close(null); }
      if (e.key === "Enter") { e.stopPropagation(); e.preventDefault(); ok(); }
      e.stopPropagation();
    };
    const overlay = h("div", { class: "nd-overlay" },
      h("div", { class: "nd-box", role: "dialog", "aria-label": t("modules.saveTitle") },
        h("div", { class: "nd-title" }, t("modules.saveTitle")),
        h("p", { class: "hint small" }, t("modules.saveInfo", { count })),
        h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("modules.name")), name),
        h("div", { class: "hint small" }, t("modules.kindLabel")), cards,
        h("div", { class: "row nd-buttons" },
          h("button", { type: "button", onclick: () => close(null) }, t("editor.cancel")),
          h("button", { class: "primary", type: "button", onclick: ok }, t("modules.save")))));
    overlay.addEventListener("pointerdown", (e) => { if (e.target === overlay) close(null); });
    window.addEventListener("keydown", keys, true);
    document.body.append(overlay);
    queueMicrotask(() => { name.focus(); name.select(); });
  });
}
