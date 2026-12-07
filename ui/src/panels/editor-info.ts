// Rechte Seite des Editors: Auswahl, Angaben zur Blaupause und Grid-Liste.
import type { BlueprintKind, OpenedBlueprint } from "../api";
import { h } from "../dom";
import { iconImg } from "../editor/icons";
import { icon } from "../editor/ui-icons";
import { fmtNumber, fmtUnit, lang, t } from "../i18n";
import { gridMenu, type GridActions } from "./grid-menu";

/** Auswahl: Hinweis, Anzahl oder Einzelheiten eines Blocks */
export function selectionInfo(bp: OpenedBlueprint, sel: Array<[number, number]>, dlcName: (id: string) => string): HTMLElement {
  if (!sel.length) return h("p", { class: "hint small" }, t("editor.selectHint"));
  if (sel.length > 1) {
    const grids = new Set(sel.map(([g]) => g)).size;
    return h("div", {}, h("strong", {}, t("editor.selected", { count: fmtNumber(sel.length, 0) })),
      grids > 1 ? h("p", { class: "hint small" }, t("editor.selectedGrids", { count: grids })) : "");
  }
  const [gi, i] = sel[0];
  const g = bp.grids[gi];
  const def = bp.defs[g.defIndex[i]];
  const c = g.cells.slice(i * 6, i * 6 + 6);
  const row = (k: string, v: Node | string) => h("tr", {}, h("th", {}, k), h("td", {}, v));
  return h("div", { class: "sel-detail" },
    h("div", { class: "tool-card" },
      h("div", { class: "tool-icon" }, iconImg(`${def.typeId}/${def.subtypeId}`)),
      h("div", { class: "tool-text" }, h("strong", {}, def.name[lang()]), h("div", { class: "hint small mono" }, `${def.typeId}/${def.subtypeId || "–"}`))),
    h("table", { class: "kv compact" },
      g.customNames[i] ? row(t("blueprints.customName"), g.customNames[i]) : "",
      row(t("blueprints.grid"), `${gi + 1} · ${g.gridSize}`),
      row(t("editor.position"), `${c[0]}, ${c[1]}, ${c[2]}`),
      row(t("catalog.colSize"), `${c[3]} × ${c[4]} × ${c[5]}`),
      row(t("catalog.colMass"), def.massKg === null ? "?" : fmtUnit(def.massKg, "kg")),
      def.dlcs.length ? row("DLC", def.dlcs.map((d) => dlcName(d)).join(", ")) : "",
      !def.known ? row("", t("blueprints.unknownBlock")) : ""));
}

/** Blaupause: Art, Autor, Zahlen, DLCs und Warnungen */
export function blueprintInfo(bp: OpenedBlueprint, ctx: { owned: string[] | null; name: (id: string) => string }, current: BlueprintKind,
changeKind: (k: BlueprintKind) => void): Array<Node | string> {
  const row = (k: string, v: Node | string) => h("tr", {}, h("th", {}, k), h("td", {}, v));
  const missing = ctx.owned ? bp.dlcs.filter((d) => !ctx.owned!.includes(d)) : [];
  // Art: gewählt bzw. abgeleitet (statisch = Station, Radaufhängungen = Fahrzeug)
  const kindSel = h("select", {}, ...(["ship", "rover", "station"] as const).map((k) => h("option", { value: k, selected: k === current }, t(`newBp.kind.${k}`))));
  kindSel.addEventListener("change", () => changeKind(kindSel.value as BlueprintKind));
  return [
    h("table", { class: "kv compact" },
      row(t("newBp.kindShort"), kindSel),
      row(t("blueprints.author"), bp.author?.replace(/[-]/g, "").trim() || "–"),
      row(t("blueprints.blocks"), fmtNumber(bp.blockCount, 0)),
      row(t("blueprints.grids"), fmtNumber(bp.grids.length, 0)),
      row(t("blueprints.mass"), fmtUnit(bp.massKg / 1000, "t", 1))),
    bp.dlcs.length
      ? h("div", { class: "dlc-box" }, ...bp.dlcs.map((d) => h("span", {
        class: ctx.owned === null ? "badge" : missing.includes(d) ? "badge missing" : "badge owned",
      }, ctx.name(d))))
      : h("p", { class: "hint small" }, t("blueprints.noDlc")),
    ctx.owned !== null && missing.length ? h("p", { class: "warn small" }, t("blueprints.dlcMissing", { count: missing.length })) : "",
    bp.unknown.length ? h("details", { class: "warn-box" },
      h("summary", {}, t("blueprints.unknown", { count: bp.unknown.length })),
      h("p", { class: "hint small" }, t("blueprints.unknownHint")),
      ...bp.unknown.map((u) => h("div", { class: "mono small" }, u))) : "",
    bp.emptyGrids.length ? h("p", { class: "warn small" }, t("editor.err.emptyGrid")) : "",
    bp.overlappingCells ? h("p", { class: "warn small" }, t("blueprints.overlap", { count: bp.overlappingCells })) : "",
    !bp.writable ? h("p", { class: "hint small" }, bp.path ? t("blueprints.workshopReadOnly") : t("editor.unsavedNew")) : "",
  ];
}

/** Grids mit Auge zum Aus-/Einblenden und „Als Hauptgrid festlegen“; leere Grids entfernen, Rechtsklick-Menü (Phase 43) */
export function gridList(bp: OpenedBlueprint, hiddenGrids: Set<number>, act: GridActions): HTMLElement {
  const list = h("div", { class: "outliner" });
  // ein leeres Grid darf nur bleiben, wenn es das einzige ist
  if (bp.emptyGrids.length && bp.grids.length > 1) {
    list.append(h("div", { class: "row warn small" }, h("span", {}, t("emptyGrids.found", { n: bp.emptyGrids.length })),
      h("button", { onclick: act.removeEmpty }, t("emptyGrids.remove"))));
  }
  bp.grids.forEach((g, i) => {
    const hidden = hiddenGrids.has(i);
    const eye = h("button", { class: "eye", title: hidden ? t("editor.show") : t("editor.hide") }, icon(hidden ? "eyeOff" : "eye", 15));
    eye.addEventListener("click", () => act.setVisible(i, hidden));
    const row = h("div", { class: `outliner-row${hidden ? " hidden" : ""}`, title: t("gridMenu.hint") }, eye,
      h("span", { class: "outliner-name" }, `${i + 1}. ${g.displayName ?? t("blueprints.grid")}`),
      h("span", { class: "hint small" }, `${g.gridSize}${g.isStatic ? ` · ${t("blueprints.static")}` : ""} · ${fmtNumber(g.blockCount, 0)}`),
      // Hauptgrid = erstes Grid (Phase 41)
      i === 0
        ? h("span", { class: "main-grid-badge", title: t("mainGrid.isMainHint") }, t("mainGrid.isMain"))
        : h("button", { class: "main-grid-btn", title: t("mainGrid.setHint", { name: g.displayName ?? `${i + 1}` }), onclick: () => act.setMain(i) }, t("mainGrid.set")));
    row.addEventListener("contextmenu", (e) => gridMenu(e, bp, i, hidden, act));
    list.append(row);
  });
  return list;
}
