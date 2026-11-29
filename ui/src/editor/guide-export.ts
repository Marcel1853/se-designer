// Export der Bauanleitung als eigenständige, druckbare HTML-Datei (Bilder eingebettet, kein Internet nötig).
// PDF entsteht über „Drucken → Als PDF speichern“ im Browser.
import { save } from "@tauri-apps/plugin-dialog";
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

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]!);

function bomHtml(lines: BomLine[], unit: "pcs" | "kg"): string {
  if (!lines.length) return `<p class="muted">–</p>`;
  const l = lang();
  return `<table class="bom"><tbody>${lines.map((x) => `<tr><td>${esc(x.name[l])}</td><td class="num">${
    unit === "pcs" ? fmtNumber(x.amount, 0) : fmtUnit(x.amount, "kg", x.amount < 10 ? 2 : 0)}</td></tr>`).join("")}</tbody></table>`;
}

/** Fragt nach dem Speicherort, schreibt die Datei und gibt den Pfad zurück (null = abgebrochen). */
export async function exportGuide(inp: ExportInput): Promise<string | null> {
  const { viewport: vp, bp, bomInput } = inp;
  const path = await save({
    title: t("guide.exportHtml"),
    defaultPath: `${bp.name.replace(/[\\/:*?"<>|]/g, "_")} – ${t("guide.title")}.html`,
    filters: [{ name: "HTML", extensions: ["html"] }],
  });
  if (!path) return null;

  const view = vp.saveView();
  const l = lang();
  const parts: string[] = [];
  const total = await api.guideBom({ grid: null, blocks: null }, bomInput);
  const axisName = "XYZ"[inp.axis];

  // Deckblatt mit Gesamtbild
  vp.setGuide(null);
  vp.fitAll();
  const cover = vp.snapshot();
  const dlcs = bp.dlcs.length ? bp.dlcs.map(inp.dlcName).join(", ") : t("blueprints.noDlc");
  parts.push(`<section class="cover">
    <h1>${esc(bp.name)}</h1>
    <p class="muted">${esc(t("guide.title"))} · SE Designer · ${esc(new Date().toLocaleDateString(l))}</p>
    <img src="${cover}" alt="">
    <table class="facts">
      <tr><th>${esc(t("blueprints.author"))}</th><td>${esc(bp.author?.trim() || "–")}</td></tr>
      <tr><th>${esc(t("blueprints.blocks"))}</th><td>${fmtNumber(bp.blockCount, 0)}</td></tr>
      <tr><th>${esc(t("blueprints.grids"))}</th><td>${fmtNumber(bp.grids.length, 0)}</td></tr>
      <tr><th>${esc(t("blueprints.mass"))}</th><td>${fmtUnit(bp.massKg / 1000, "t", 1)}</td></tr>
      <tr><th>DLC</th><td>${esc(dlcs)}</td></tr>
    </table>
  </section>`);

  // Stückliste gesamt
  parts.push(`<section class="page">
    <h2>${esc(t("guide.bomTitle"))} – ${esc(t("guide.scope.all"))}</h2>
    <div class="cols">
      <div><h3>${esc(t("guide.bom.components"))}</h3>${bomHtml(total.components, "pcs")}</div>
      <div><h3>${esc(t("guide.bom.ingots"))}</h3>${bomHtml(total.ingots, "kg")}
        <h3>${esc(t("guide.bom.ores"))}</h3>${bomHtml(total.ores, "kg")}</div>
    </div>
    <p class="muted">${esc(t("guide.exportBomNote", {
      eff: fmtNumber(bomInput.assemblerEfficiency, 1), refinery: total.refinery ? inp.refineryName(total.refinery) : "–", yield: fmtNumber(total.refineryYield * 100, 1),
    }))}</p>
    ${total.noRecipe.length ? `<p class="warn">${esc(t("guide.noRecipe", { items: total.noRecipe.join(", ") }))}</p>` : ""}
    ${total.unknownBlocks.length ? `<p class="warn">${esc(t("guide.unknownBlocks", { blocks: total.unknownBlocks.join(", ") }))}</p>` : ""}
  </section>`);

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
      const rows = [...counts.entries()].sort((a, b) => b[1] - a[1])
        .map(([d, n]) => `<tr><td>${esc(bp.defs[d].name[l])}</td><td class="num">${n}</td></tr>`).join("");
      const lb = await api.guideBom({ grid: gi, blocks: layer.blocks }, bomInput);
      parts.push(`<section class="page layer">
        <h2>${esc(gname)} – ${esc(t("guide.layerOf", { n: li + 1, total: plan.layers.length, coord: layer.coord, axis: axisName }))}</h2>
        <img src="${img}" alt="">
        <div class="cols">
          <div><h3>${esc(t("guide.layerBlocks", { count: layer.blocks.length }))}</h3><table class="bom"><tbody>${rows}</tbody></table></div>
          <div><h3>${esc(t("guide.bom.components"))}</h3>${bomHtml(lb.components, "pcs")}</div>
        </div>
      </section>`);
    }
    const pos = (i: number) => g.cells.slice(i * 6, i * 6 + 3).join(", ");
    const index = new Map(plan.steps.map((s, i) => [s.block, i + 1]));
    parts.push(`<section class="page steps">
      <h2>${esc(gname)} – ${esc(t("guide.orderTitle"))}</h2>
      <p class="muted">${esc(t("guide.orderNote"))}</p>
      <table class="order"><thead><tr><th>#</th><th>${esc(t("guide.colBlock"))}</th><th>${esc(t("editor.position"))}</th><th>${esc(t("guide.colAttached"))}</th></tr></thead><tbody>${
        plan.steps.map((s, i) => `<tr${s.parent === null && s.island ? ' class="island"' : ""}><td class="num">${i + 1}</td><td>${esc(name(s.block))}</td><td>${pos(s.block)}</td><td>${
          s.parent === null ? esc(s.island ? t("guide.newIsland") : t("guide.core")) : `#${index.get(s.parent)}`}</td></tr>`).join("")
      }</tbody></table>
    </section>`);
  }

  vp.restoreView(view);
  const html = `<!doctype html>
<html lang="${l}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(bp.name)} – ${esc(t("guide.title"))}</title>
<style>
  body { font: 14px/1.4 system-ui, sans-serif; color: #1b1f24; margin: 0 auto; max-width: 960px; padding: 16px; }
  h1 { margin: 0 0 4px; } h2 { margin: 0 0 8px; font-size: 18px; } h3 { margin: 12px 0 4px; font-size: 14px; }
  * { box-sizing: border-box; }
  img { width: 100%; max-height: 60vh; object-fit: contain; border: 1px solid #ddd; border-radius: 4px; }
  .muted { color: #6b7480; } .warn { color: #a06a00; }
  table { border-collapse: collapse; width: 100%; } td, th { padding: 3px 6px; border-bottom: 1px solid #e3e6ea; text-align: left; vertical-align: top; }
  .num { text-align: right; white-space: nowrap; } .facts th { width: 30%; color: #6b7480; font-weight: normal; }
  .cols { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
  .order { font-size: 12px; } .order tr.island td { background: #fff4d6; }
  section { margin-bottom: 32px; }
  @media print { section.page { break-before: page; } img { max-height: 55vh; } body { padding: 0; } }
</style></head><body>
${parts.join("\n")}
</body></html>`;
  await api.writeExport(path, html);
  return path;
}
