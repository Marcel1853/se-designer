// Förder-Netz (Phase 27): Blöcke je Netz einfärben, nicht angeschlossene rot, Lücken als rote Punkte, Legende.
// Netze berechnet der Kern (crates/core/src/conveyor/); die Farben sind eigene Wahl.
import { api, type GridNet, type OpenedBlueprint } from "../api";
import { h } from "../dom";
import { fmtNumber, t } from "../i18n";
import type { Viewport } from "../viewport/scene";

/** Farben der größten Netze (Rang über alle Grids), danach grau-blau */
const NET_COLORS = [0x30a46c, 0x3b9eff, 0xab4aba, 0xf5c518, 0xf76b15, 0x12a5a5];
const OTHER_NET = 0x7d8fa3;
const ALONE = 0xe5484d;
const NO_PORTS = 0x4a5560;

export interface ConveyorHost {
  viewport: Viewport;
  bp: () => OpenedBlueprint | null;
  select: (list: Array<[number, number]>) => void;
  /** nach dem Ein-/Ausschalten (Werkzeugleiste neu zeichnen) */
  changed: () => void;
}

export class ConveyorView {
  active = false;
  private data: GridNet[] = [];
  /** Rang je (Grid, Netz) über alle Grids, nach Größe */
  private rank = new Map<string, number>();
  private focus: number | null = null;
  private token = 0;
  private readonly legend = h("div", { class: "func-legend" });

  constructor(private c: ConveyorHost) {}

  toggle(): void {
    this.active = !this.active;
    this.focus = null;
    void this.refresh();
  }

  private colorOf(gi: number, bi: number): { color: number; group: number } {
    const v = this.data[gi]?.net[bi] ?? -1;
    if (v < 0) return { color: NO_PORTS, group: -1 };
    if ((this.data[gi].nets[v] ?? 0) < 2) return { color: ALONE, group: -2 };
    const r = this.rank.get(`${gi}:${v}`) ?? 99;
    return { color: NET_COLORS[r] ?? OTHER_NET, group: r };
  }

  /** nach jeder Änderung der Blaupause und beim Umschalten */
  async refresh(): Promise<void> {
    const vp = this.c.viewport;
    const bp = this.c.bp();
    const token = ++this.token;
    if (!this.active || !bp) {
      if (vp.tinted) vp.setTint(null);
      vp.setMarks(null);
      this.legend.remove();
      return;
    }
    let data: GridNet[];
    try { data = await api.conveyorNet(); } catch { return; }
    if (token !== this.token || !this.active) return;
    this.data = data;
    const all = data.flatMap((g, gi) => g.nets.map((n, ni) => ({ key: `${gi}:${ni}`, n }))).filter((x) => x.n >= 2).sort((a, b) => b.n - a.n);
    this.rank = new Map(all.map((x, i) => [x.key, i]));
    vp.setTint((gi, bi, out) => {
      const { color, group } = this.colorOf(gi, bi);
      out.set(color);
      return group === -1 || (this.focus !== null && group !== this.focus);
    });
    vp.setMarks(data.flatMap((g, gi) => g.gaps.map((x) => ({ grid: gi, cell: x.cell, dir: x.dir }))));
    this.renderLegend(all);
    if (!this.legend.isConnected) { vp.el.append(this.legend); this.c.changed(); }
  }

  private renderLegend(all: Array<{ key: string; n: number }>): void {
    const multi = this.data.filter((g) => g.nets.some((n) => n >= 2)).length > 1;
    const alone = this.data.reduce((s, g) => s + g.net.filter((v) => v >= 0 && (g.nets[v] ?? 0) < 2).length, 0);
    const seen = new Set<string>();
    const gaps = this.data.flatMap((g, gi) => g.gaps.map((x) => [gi, x.block] as [number, number])).filter(([gi, b]) => !seen.has(`${gi}:${b}`) && !!seen.add(`${gi}:${b}`));
    const gapCount = this.data.reduce((s, g) => s + g.gaps.length, 0);
    const open = this.data.reduce((s, g) => s + g.open, 0);
    const item = (color: number, label: string, count: string, onClick: (() => void) | null, active = false) => {
      const b = h("button", { class: `func-item${active ? " active" : ""}`, type: "button", disabled: !onClick },
        h("span", { class: "func-swatch", style: `--c:#${color.toString(16).padStart(6, "0")}` }), h("span", { class: "func-name" }, label), h("span", { class: "func-count" }, count));
      if (onClick) b.addEventListener("click", onClick);
      return b;
    };
    const nets = all.slice(0, NET_COLORS.length).map((x, i) => {
      const grid = Number(x.key.split(":")[0]);
      const label = multi ? t("conv.netGrid", { n: i + 1, grid: grid + 1 }) : t("conv.net", { n: i + 1 });
      return item(NET_COLORS[i], label, fmtNumber(x.n, 0), () => { this.focus = this.focus === i ? null : i; void this.refresh(); }, this.focus === i);
    });
    const more = all.length - nets.length;
    this.legend.replaceChildren(
      h("div", { class: "func-title" }, t("conv.title")),
      ...nets,
      more > 0 ? item(OTHER_NET, t("conv.moreNets", { n: fmtNumber(more, 0) }), "", null) : "",
      item(ALONE, t("conv.alone"), fmtNumber(alone, 0), alone ? () => { this.focus = this.focus === -2 ? null : -2; void this.refresh(); } : null, this.focus === -2),
      item(0xff3b30, t("conv.gaps"), fmtNumber(gapCount, 0), gaps.length ? () => this.c.select(gaps) : null),
      item(NO_PORTS, t("conv.noPorts"), "", null),
      h("div", { class: "hint small" }, t("conv.hint", { open: fmtNumber(open, 0) })));
  }
}
