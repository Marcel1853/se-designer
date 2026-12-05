// Inhalt der Bauanleitung für den HTML-Export: Seiten sammeln (Ausgabe in guide-html.ts). Bilder als PNG-Data-URLs
// aus der 3D-Ansicht.
import { api, type BomInput, type BomLine, type OpenedBlueprint } from "../api";
import { fmtNumber, fmtUnit, lang, t } from "../i18n";
import type { Viewport } from "../viewport/scene";
import { GuidePanel } from "./guide";

export interface ExportInput {
  viewport: Viewport;
  bp: OpenedBlueprint;
  axis: number;
  negative: boolean;
  bomInput: BomInput;
  /** Anzeigename eines DLC bzw. einer Raffinerie */
  dlcName: (id: string) => string;
  refineryName: (id: string) => string;
}

export type DocBlock =
  | { kind: "h1" | "h2" | "h3" | "p" | "muted" | "warn"; text: string }
  | { kind: "img"; src: string }
  /** `num`: rechtsbündige Spalten; `mark`: hervorgehobene Zeilen (Inseln in der Baureihenfolge) */
  | { kind: "table"; head?: string[]; rows: string[][]; num: number[]; mark?: number[]; small?: boolean; facts?: boolean }
  | { kind: "cols"; cols: DocBlock[][] };

/** Abschnitt; `page` = im Druck auf neuer Seite */
export interface DocSection { page: boolean; blocks: DocBlock[] }
export interface GuideDoc { title: string; lang: string; sections: DocSection[] }

function bom(lines: BomLine[], unit: "pcs" | "kg"): DocBlock {
  if (!lines.length) return { kind: "muted", text: "–" };
  const l = lang();
  return { kind: "table", num: [1], rows: lines.map((x) => [x.name[l], unit === "pcs" ? fmtNumber(x.amount, 0) : fmtUnit(x.amount, "kg", x.amount < 10 ? 2 : 0)]) };
}

/** Sammelt alle Seiten; die Ansicht wird dabei umgeschaltet und am Ende wiederhergestellt. */
export async function collectGuide(inp: ExportInput): Promise<GuideDoc> {
  const { viewport: vp, bp, bomInput } = inp;
  const view = vp.saveView();
  const l = lang();
  const sections: DocSection[] = [];
  const total = await api.guideBom({ grid: null, blocks: null }, bomInput);
  const axisName = "XYZ"[inp.axis];
  try {
    // Deckblatt mit Gesamtbild
    vp.setGuide(null);
    vp.fitAll();
    sections.push({ page: false, blocks: [
      { kind: "h1", text: bp.name },
      { kind: "muted", text: `${t("guide.title")} · SE Designer · ${new Date().toLocaleDateString(l)}` },
      { kind: "img", src: vp.snapshot() },
      { kind: "table", facts: true, num: [], rows: [
        [t("blueprints.author"), bp.author?.trim() || "–"],
        [t("blueprints.blocks"), fmtNumber(bp.blockCount, 0)],
        [t("blueprints.grids"), fmtNumber(bp.grids.length, 0)],
        [t("blueprints.mass"), fmtUnit(bp.massKg / 1000, "t", 1)],
        ["DLC", bp.dlcs.length ? bp.dlcs.map(inp.dlcName).join(", ") : t("blueprints.noDlc")],
      ] },
    ] });

    // Stückliste gesamt
    const warn: DocBlock[] = [];
    if (total.noRecipe.length) warn.push({ kind: "warn", text: t("guide.noRecipe", { items: total.noRecipe.join(", ") }) });
    if (total.unknownBlocks.length) warn.push({ kind: "warn", text: t("guide.unknownBlocks", { blocks: total.unknownBlocks.join(", ") }) });
    sections.push({ page: true, blocks: [
      { kind: "h2", text: `${t("guide.bomTitle")} – ${t("guide.scope.all")}` },
      { kind: "cols", cols: [
        [{ kind: "h3", text: t("guide.bom.components") }, bom(total.components, "pcs")],
        [{ kind: "h3", text: t("guide.bom.ingots") }, bom(total.ingots, "kg"), { kind: "h3", text: t("guide.bom.ores") }, bom(total.ores, "kg")],
      ] },
      { kind: "muted", text: t("guide.exportBomNote", {
        eff: fmtNumber(bomInput.assemblerEfficiency, 1), refinery: total.refinery ? inp.refineryName(total.refinery) : "–", yield: fmtNumber(total.refineryYield * 100, 1),
      }) },
      ...warn,
    ] });

    // Je Grid: Ebenen mit Bild, Blöcken und Stückliste, danach die Baureihenfolge
    for (let gi = 0; gi < bp.grids.length; gi++) {
      const g = bp.grids[gi];
      if (!g.blockCount) continue;
      const plan = await api.guidePlan(gi, inp.axis, inp.negative);
      const gname = `${gi + 1}. ${g.displayName ?? t("blueprints.grid")}`;
      const name = (i: number) => g.customNames[i] || bp.defs[g.defIndex[i]]?.name[l] || "?";
      vp.setGuide({ grid: gi, state: new Uint8Array(g.blockCount).fill(2) });
      vp.fitAll();
      for (let li = 0; li < plan.layers.length; li++) {
        const layer = plan.layers[li];
        vp.setGuide({ grid: gi, state: GuidePanel.layerState(g.blockCount, plan.layers, li) });
        const img = vp.snapshot();
        const counts = new Map<number, number>();
        for (const b of layer.blocks) counts.set(g.defIndex[b], (counts.get(g.defIndex[b]) ?? 0) + 1);
        const rows = [...counts.entries()].sort((a, b) => b[1] - a[1]).map(([d, n]) => [bp.defs[d].name[l], String(n)]);
        const lb = await api.guideBom({ grid: gi, blocks: layer.blocks }, bomInput);
        sections.push({ page: true, blocks: [
          { kind: "h2", text: `${gname} – ${t("guide.layerOf", { n: li + 1, total: plan.layers.length, coord: layer.coord, axis: axisName })}` },
          { kind: "img", src: img },
          { kind: "cols", cols: [
            [{ kind: "h3", text: t("guide.layerBlocks", { count: layer.blocks.length }) }, { kind: "table", num: [1], rows }],
            [{ kind: "h3", text: t("guide.bom.components") }, bom(lb.components, "pcs")],
          ] },
        ] });
      }
      const pos = (i: number) => g.cells.slice(i * 6, i * 6 + 3).join(", ");
      const index = new Map(plan.steps.map((s, i) => [s.block, i + 1]));
      sections.push({ page: true, blocks: [
        { kind: "h2", text: `${gname} – ${t("guide.orderTitle")}` },
        { kind: "muted", text: t("guide.orderNote") },
        { kind: "table", small: true, num: [0], head: ["#", t("guide.colBlock"), t("editor.position"), t("guide.colAttached")],
          mark: plan.steps.flatMap((s, i) => (s.parent === null && s.island ? [i] : [])),
          rows: plan.steps.map((s, i) => [String(i + 1), name(s.block), pos(s.block),
            s.parent === null ? (s.island ? t("guide.newIsland") : t("guide.core")) : `#${index.get(s.parent)}`]) },
      ] });
    }
  } finally {
    vp.restoreView(view);
  }
  return { title: `${bp.name} – ${t("guide.title")}`, lang: l, sections };
}
