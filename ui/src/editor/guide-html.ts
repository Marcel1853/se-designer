// Bauanleitung als eigenständige, druckbare HTML-Datei (Bilder eingebettet, kein Internet nötig).
import type { DocBlock, GuideDoc } from "./guide-doc";

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]!);

function block(b: DocBlock): string {
  switch (b.kind) {
    case "h1": case "h2": case "h3": return `<${b.kind}>${esc(b.text)}</${b.kind}>`;
    case "p": return `<p>${esc(b.text)}</p>`;
    case "muted": case "warn": return `<p class="${b.kind}">${esc(b.text)}</p>`;
    case "img": return `<img src="${b.src}" alt="">`;
    case "cols": return `<div class="cols">${b.cols.map((c) => `<div>${c.map(block).join("")}</div>`).join("")}</div>`;
    case "table": {
      const cls = b.facts ? "facts" : b.small ? "order" : "bom";
      const cell = (v: string, i: number, tag: string) => `<${tag}${b.num.includes(i) ? ' class="num"' : ""}>${esc(v)}</${tag}>`;
      const head = b.head ? `<thead><tr>${b.head.map((v, i) => cell(v, i, "th")).join("")}</tr></thead>` : "";
      const rows = b.rows.map((r, ri) => `<tr${b.mark?.includes(ri) ? ' class="island"' : ""}>${
        r.map((v, i) => cell(v, i, b.facts && i === 0 ? "th" : "td")).join("")}</tr>`).join("");
      return `<table class="${cls}">${head}<tbody>${rows}</tbody></table>`;
    }
  }
}

export function renderHtml(doc: GuideDoc): string {
  const sections = doc.sections.map((s) => `<section${s.page ? ' class="page"' : ' class="cover"'}>${s.blocks.map(block).join("\n")}</section>`);
  return `<!doctype html>
<html lang="${doc.lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(doc.title)}</title>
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
${sections.join("\n")}
</body></html>`;
}
