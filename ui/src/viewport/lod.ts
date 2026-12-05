// LOD-Stufen (Phase 29): Ab wie vielen Blöcken die Ansicht die vereinfachten Modelle (LOD 1) lädt.
// Die LOD-Dateien nennt jedes Spielmodell selbst (crates/core/src/models, Abschnitt „LODs“).
import { h } from "../dom";
import { fmtNumber, t } from "../i18n";

const KEY = "se-lod-threshold";
export const LOD_DEFAULT = 5000;
const CHOICES = [0, 2000, 5000, 10000, 20000];

/** Schwelle in Blöcken; 0 = immer volle Modelle */
export function lodThreshold(): number {
  try {
    const v = Number(localStorage.getItem(KEY));
    return localStorage.getItem(KEY) !== null && Number.isFinite(v) ? v : LOD_DEFAULT;
  } catch { return LOD_DEFAULT; }
}

/** Modellschlüssel für eine Blaupause mit `blocks` Blöcken */
export function lodKey(key: string, blocks: number): string {
  const th = lodThreshold();
  return th > 0 && blocks > th ? `${key}#1` : key;
}

/** Auswahl für die Einstellungen; gilt beim nächsten Öffnen einer Blaupause */
export function lodSetting(): HTMLElement {
  const sel = h("select", {}, ...CHOICES.map((n) => h("option", { value: String(n), selected: n === lodThreshold() },
    n ? t("settings.lodFrom", { n: fmtNumber(n, 0) }) : t("settings.lodNever"))));
  sel.addEventListener("change", () => { try { localStorage.setItem(KEY, sel.value); } catch { /* ohne Speicher */ } });
  return h("div", { class: "field" }, h("label", {}, t("settings.lod")), sel, h("div", { class: "hint small" }, t("settings.lodHint")));
}
