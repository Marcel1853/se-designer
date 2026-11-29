// Höhenverlauf (Phase 19): Schub nach oben gegen Gewicht über der Höhe – eine Achse (Kraft in N), zwei Linien.
// Wo die Schub-Linie über der Gewichts-Linie liegt, schwebt das Schiff. Farben geprüft (dataviz-Validator, dunkler
// Grund #1c2229): Schub #c97f1c, Gewicht #5b9bf0. Legende + Beschriftung am Linienende, Fadenkreuz mit Werten.
import { h } from "../dom";
import { fmtNumber, t } from "../i18n";

const THRUST = "#c97f1c";
const WEIGHT = "#5b9bf0";
const W = 320, H = 170, L = 46, R = 58, T = 10, B = 26;
const NS = "http://www.w3.org/2000/svg";

function svg(tag: string, attrs: Record<string, string | number>): SVGElement {
  const e = document.createElementNS(NS, tag);
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, String(v));
  return e;
}

/** Kraft lesbar: kN bzw. MN */
function force(n: number): string {
  return n >= 1e6 ? `${fmtNumber(n / 1e6, 2)} MN` : `${fmtNumber(n / 1e3, n >= 1e5 ? 0 : 1)} kN`;
}

function km(m: number): string {
  return `${fmtNumber(m / 1000, m < 10000 ? 1 : 0)} km`;
}

/** Runde Teilung für die Achsen */
function ticks(max: number, n = 4): number[] {
  const raw = max / n;
  const mag = 10 ** Math.floor(Math.log10(raw || 1));
  const step = [1, 2, 2.5, 5, 10].map((f) => f * mag).find((s) => s >= raw) ?? raw;
  const out: number[] = [];
  for (let v = 0; v <= max + 1e-9; v += step) out.push(v);
  return out;
}

export function altitudeChart(profile: Array<[number, number, number]>, currentM: number): HTMLElement | null {
  if (profile.length < 2) return null;
  const maxH = profile[profile.length - 1][0];
  const maxF = Math.max(...profile.map((p) => Math.max(p[1], p[2]))) * 1.08 || 1;
  const x = (a: number) => L + (a / maxH) * (W - L - R);
  const y = (f: number) => T + (1 - f / maxF) * (H - T - B);
  const root = svg("svg", { viewBox: `0 0 ${W} ${H}`, class: "alt-chart", role: "img", "aria-label": t("physics.chart.title") }) as SVGSVGElement;

  // Raster und Achsen (zurückhaltend)
  for (const f of ticks(maxF)) {
    root.append(svg("line", { x1: L, x2: W - R, y1: y(f), y2: y(f), class: "alt-grid" }));
    const lb = svg("text", { x: L - 4, y: y(f) + 3, "text-anchor": "end", class: "alt-axis" });
    lb.textContent = f === 0 ? "0" : force(f);
    root.append(lb);
  }
  for (const a of ticks(maxH, 4)) {
    const lb = svg("text", { x: x(a), y: H - B + 14, "text-anchor": "middle", class: "alt-axis" });
    lb.textContent = km(a);
    root.append(lb);
  }
  // aktuelle Höhe
  if (currentM > 0 && currentM <= maxH) root.append(svg("line", { x1: x(currentM), x2: x(currentM), y1: T, y2: H - B, class: "alt-now" }));

  const path = (k: 1 | 2) => profile.map((p, i) => `${i ? "L" : "M"}${x(p[0]).toFixed(1)},${y(p[k]).toFixed(1)}`).join("");
  root.append(svg("path", { d: path(2), stroke: WEIGHT, class: "alt-line" }), svg("path", { d: path(1), stroke: THRUST, class: "alt-line" }));
  // Beschriftung am Linienende (Text in Textfarbe, Farbe nur am Strich davor)
  const last = profile[profile.length - 1];
  const ends: Array<[number, string, string]> = [[last[1], THRUST, t("physics.chart.thrustShort")], [last[2], WEIGHT, t("physics.chart.weight")]];
  if (Math.abs(y(ends[0][0]) - y(ends[1][0])) < 12) ends[y(ends[0][0]) < y(ends[1][0]) ? 1 : 0][0] -= maxF * (12 / (H - T - B)); // nicht überlappen
  for (const [f, c, label] of ends) {
    root.append(svg("line", { x1: W - R + 3, x2: W - R + 10, y1: y(f), y2: y(f), stroke: c, "stroke-width": 2 }));
    const tx = svg("text", { x: W - R + 13, y: y(f) + 3, class: "alt-label" });
    tx.textContent = label;
    root.append(tx);
  }

  // Fadenkreuz mit Werten
  const cross = svg("line", { y1: T, y2: H - B, class: "alt-cross", visibility: "hidden" });
  const dots = [THRUST, WEIGHT].map((c) => svg("circle", { r: 4, fill: c, stroke: "#1c2229", "stroke-width": 2, visibility: "hidden" }));
  const hit = svg("rect", { x: L, y: T, width: W - L - R, height: H - T - B, fill: "transparent" });
  root.append(cross, ...dots, hit);
  const tip = h("div", { class: "alt-tip", hidden: true });
  const wrap = h("div", { class: "alt-wrap" }, root, tip);
  hit.addEventListener("pointermove", (ev) => {
    const box = root.getBoundingClientRect();
    const px = ((ev.clientX - box.left) / box.width) * W;
    const i = Math.max(0, Math.min(profile.length - 1, Math.round(((px - L) / (W - L - R)) * (profile.length - 1))));
    const p = profile[i];
    for (const e of [cross, ...dots]) e.setAttribute("visibility", "visible");
    cross.setAttribute("x1", String(x(p[0])));
    cross.setAttribute("x2", String(x(p[0])));
    dots[0].setAttribute("cx", String(x(p[0]))); dots[0].setAttribute("cy", String(y(p[1])));
    dots[1].setAttribute("cx", String(x(p[0]))); dots[1].setAttribute("cy", String(y(p[2])));
    tip.hidden = false;
    tip.replaceChildren(h("b", {}, km(p[0])),
      h("div", {}, h("span", { class: "alt-sw", style: `background:${THRUST}` }), `${t("physics.chart.thrust")}: ${force(p[1])}`),
      h("div", {}, h("span", { class: "alt-sw", style: `background:${WEIGHT}` }), `${t("physics.chart.weight")}: ${force(p[2])}`),
      h("div", { class: "hint" }, p[1] >= p[2] ? t("physics.chart.hovers") : t("physics.chart.sinks")));
    const left = (x(p[0]) / W) * box.width;
    tip.style.left = `${Math.min(box.width - 150, Math.max(0, left + 10))}px`;
  });
  hit.addEventListener("pointerleave", () => { tip.hidden = true; for (const e of [cross, ...dots]) e.setAttribute("visibility", "hidden"); });

  const legend = h("div", { class: "alt-legend" },
    h("span", {}, h("span", { class: "alt-sw", style: `background:${THRUST}` }), t("physics.chart.thrust")),
    h("span", {}, h("span", { class: "alt-sw", style: `background:${WEIGHT}` }), t("physics.chart.weight")));
  // Tabelle als Alternative zum Bild
  const step = Math.max(1, Math.round(profile.length / 10));
  const table = h("details", { class: "alt-table" }, h("summary", {}, t("physics.chart.table")),
    h("table", { class: "kv compact" },
      h("tr", {}, h("th", {}, t("physics.altitude")), h("th", {}, t("physics.chart.thrust")), h("th", {}, t("physics.chart.weight"))),
      ...profile.filter((_, i) => i % step === 0 || i === profile.length - 1).map((p) => h("tr", {}, h("td", {}, km(p[0])), h("td", {}, force(p[1])), h("td", {}, force(p[2]))))));
  return h("div", { class: "alt-box" }, h("div", { class: "hint small" }, t("physics.chart.title")), legend, wrap, table);
}
