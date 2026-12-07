// Fehlercodes des Kerns (`{"code": …, "detail": …}` oder einfacher Text) in lesbare Meldungen übersetzen.
import { t } from "../i18n";
import { hintKeys } from "../keymap";

export function describeEditError(raw: string, dlcName: (id: string) => string): string {
  let code = raw;
  let detail: unknown = null;
  try {
    const j = JSON.parse(raw);
    code = j.code ?? raw;
    detail = j.detail ?? null;
  } catch { /* einfacher Fehlertext */ }
  const list = (v: unknown, f: (x: string) => string = (x) => x) => Array.isArray(v) ? v.map((x) => f(String(x))).join(", ") : "";
  const known: Record<string, string> = {
    overlap: t("editor.err.overlap"),
    "grid-size": t("editor.err.gridSize"),
    "dlc-missing": t("editor.err.dlc", { dlcs: list(detail, (d) => dlcName(d)) }),
    locked: t("editor.err.locked"),
    "unknown-block": t("editor.err.unknown", { id: String(detail ?? "") }),
    "invalid-orientation": t("editor.err.orientation"),
    "single-grid": t("editor.err.singleGrid"),
    "empty-grid": t("editor.err.emptyGrid"),
    "clipboard-empty": t("editor.err.clipboard"),
    "not-attached": t("editor.err.notAttached"),
    approximated: t("editor.approximated", { blocks: list(detail) }),
    copied: t("editor.copied", { count: Number(detail ?? 0), ...hintKeys() }),
    "workshop-read-only": t("blueprints.workshopReadOnly"),
    "inventory-full": t("editor.err.inventoryFull", { detail: String(detail ?? "") }),
    "item-not-allowed": t("editor.err.itemNotAllowed", { item: String(detail ?? "") }),
    "field-not-editable": t("editor.err.fieldNotEditable", { field: String(detail ?? "") }),
    "no-such-block": t("editor.err.noSuchBlock"),
    "not-mechanical": t("editor.err.notMechanical"),
    "top-exists": t("editor.err.topExists"),
    "not-aligned": t("editor.err.notAligned"),
    "whole-grid": t("editor.err.wholeGrid"),
    "no-route": t("editor.err.noRoute"),
    "no-tube": t("editor.err.noTube"),
    "last-grid": t("editor.err.lastGrid"),
    "empty-name": t("editor.err.emptyName"),
    "module-exists": t("modules.existsShort"),
    "not-a-module": t("modules.notAModule"),
  };
  return known[code] ?? t("editor.err.other", { error: raw });
}
