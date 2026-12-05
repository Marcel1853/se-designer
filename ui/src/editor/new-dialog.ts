// „Neue Blaupause“ als Fenster (0.23): Name, Art (Raumschiff, Fahrzeug mit Rädern, Station), Gridgröße, Beschreibung
// und Vorschaubild – aus den Blaupausen und aus dem Editor gleich. Station = festes Hauptgrid; die Art steuert die Physik.
import type { BlueprintKind } from "../api";
import { pickImageThumb, type Thumb } from "./thumb";
import { h } from "../dom";
import { t } from "../i18n";

export interface NewBlueprint { name: string; size: "Large" | "Small"; kind: BlueprintKind; description: string; thumb: Thumb | null }

const KINDS: Array<{ kind: BlueprintKind; glyph: string; size: "Large" | "Small" }> = [
  { kind: "ship", glyph: "🚀", size: "Large" },
  { kind: "rover", glyph: "🚙", size: "Small" },
  { kind: "station", glyph: "🏗", size: "Large" },
];

/** Fenster zeigen; Ergebnis bei „Anlegen“, null bei Abbrechen */
export function newBlueprintDialog(defaultName: string): Promise<NewBlueprint | null> {
  return new Promise((resolve) => {
    let kind: BlueprintKind = "ship";
    let size: "Large" | "Small" = "Large";
    const name = h("input", { type: "text", value: defaultName, class: "nd-name" });
    const cards = h("div", { class: "nd-kinds" });
    const sizes = h("div", { class: "seg-row nd-sizes" });
    const desc = h("textarea", { class: "nd-desc", rows: 3, placeholder: t("newBp.descPlaceholder") });
    let thumb: Thumb | null = null;
    const thumbBox = h("div", { class: "nd-thumb" });
    const renderThumb = () => thumbBox.replaceChildren(
      thumb ? h("img", { src: thumb.url, alt: "" }) : h("span", { class: "hint small" }, t("newBp.noThumb")),
      h("div", { class: "nd-thumb-btns" },
        h("button", { type: "button", onclick: async () => {
          try { thumb = (await pickImageThumb()) ?? thumb; } catch { /* unlesbares Bild: nichts ändern */ }
          renderThumb();
        } }, t("thumb.pick")),
        thumb ? h("button", { type: "button", onclick: () => { thumb = null; renderThumb(); } }, t("thumb.remove")) : ""));
    renderThumb();
    const render = () => {
      cards.replaceChildren(...KINDS.map((k) => {
        const b = h("button", { class: `nd-kind${k.kind === kind ? " active" : ""}`, type: "button" },
          h("span", { class: "nd-glyph" }, k.glyph), h("strong", {}, t(`newBp.kind.${k.kind}`)), h("span", { class: "hint small" }, t(`newBp.kindHint.${k.kind}`)));
        b.addEventListener("click", () => { kind = k.kind; size = k.size; render(); });
        return b;
      }));
      sizes.replaceChildren(...(["Large", "Small"] as const).map((s) =>
        h("button", { class: s === size ? "seg active" : "seg", type: "button", onclick: () => { size = s; render(); } }, t(`newBp.size.${s}`))));
    };
    render();
    const close = (r: NewBlueprint | null) => { overlay.remove(); window.removeEventListener("keydown", keys, true); resolve(r); };
    const ok = () => { const n = name.value.trim(); if (n) close({ name: n, size, kind, description: desc.value.trim(), thumb }); else name.focus(); };
    const keys = (e: KeyboardEvent) => {
      if (e.key === "Escape") { e.stopPropagation(); close(null); }
      if (e.key === "Enter" && e.target !== desc) { e.stopPropagation(); e.preventDefault(); ok(); }
      e.stopPropagation(); // Tasten nicht an den Editor weitergeben
    };
    const overlay = h("div", { class: "nd-overlay" },
      h("div", { class: "nd-box", role: "dialog", "aria-label": t("newBp.title") },
        h("div", { class: "nd-title" }, t("newBp.title")),
        h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("newBp.name")), name),
        h("div", { class: "hint small" }, t("newBp.kindLabel")), cards,
        h("div", { class: "hint small" }, t("newBp.sizeLabel")), sizes,
        h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("newBp.desc")), desc),
        h("div", { class: "hint small" }, t("newBp.thumb")), thumbBox,
        h("div", { class: "row nd-buttons" },
          h("button", { type: "button", onclick: () => close(null) }, t("editor.cancel")),
          h("button", { class: "primary", type: "button", onclick: ok }, t("newBp.create")))));
    overlay.addEventListener("pointerdown", (e) => { if (e.target === overlay) close(null); });
    window.addEventListener("keydown", keys, true);
    document.body.append(overlay);
    queueMicrotask(() => { name.focus(); name.select(); });
  });
}
