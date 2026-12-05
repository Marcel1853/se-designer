// Subgrids im Kontextmenü (Phase 32): Oberteil an Rotor/Scharnier/Kolben anlegen oder lösen, Auswahl als eigenes
// Grid abtrennen, zwei Grids verbinden (anschweißen); Förderweg legen (Phase 34/42). Die Arbeit macht der Kern (blueprint/edit/tops.rs, merge.rs).
import { api, type RouteOutcome } from "../api";
import { t } from "../i18n";
import type { MenuItem } from "./context-menu";
import type { Editor } from "./editor";
import { routeDialog } from "./route-dialog";

const MECHANICAL = ["MotorStator", "MotorAdvancedStator", "PistonBase", "ExtendedPistonBase"];

export function subgridItems(ed: Editor): MenuItem[] {
  const bp = ed.bp;
  if (!bp) return [];
  const list = ed.selectedList();
  const grids = [...new Set(list.map(([g]) => g))].sort((a, b) => a - b);
  const items: MenuItem[] = [];
  // genau ein Fuß ausgewählt: Oberteil anlegen / lösen
  if (list.length === 1) {
    const [g, b] = list[0];
    const def = bp.defs[bp.grids[g].defIndex[b]];
    if (def && MECHANICAL.includes(def.typeId)) {
      items.push(
        { label: t("subgrid.attach"), run: () => void ed.runEdit(() => api.attachTop(g, b)).then((ok) => ok && ed.ev.onStatus(t("subgrid.attached"), "ok")) },
        { label: t("subgrid.detach"), run: () => void ed.runEdit(() => api.detachTop(g, b)).then((ok) => ok && ed.ev.onStatus(t("subgrid.detached"), "ok")) },
      );
    }
  }
  if (grids.length === 1 && list.length) {
    const g = grids[0];
    const whole = list.length >= bp.grids[g].blockCount;
    items.push({ label: t("subgrid.split", { count: list.length }), disabled: whole, run: () => void ed.runEdit(() => api.splitBlocks(g, list.map(([, b]) => b))).then((ok) => ok && ed.ev.onStatus(t("subgrid.splitDone", { grid: g + 2 }), "ok")) });
  }
  // zwei oder mehr Blöcke eines Grids: Förderweg legen (Phase 34; mehrere Ziele, Fenster mit Optionen: Phase 42)
  if (list.length >= 2 && grids.length === 1) {
    const g = grids[0];
    const blocks = list.map(([, b]) => b);
    items.push({ label: blocks.length === 2 ? t("conv.route") : t("conv.routeMulti", { n: blocks.length - 1 }), run: () => void layRoute(ed, g, blocks) });
  }
  if (grids.length === 2) {
    const [dst, src] = grids;
    items.push({ label: t("subgrid.merge", { src: src + 1, dst: dst + 1 }), run: () => void ed.runEdit(() => api.mergeGrids(src, dst)).then((ok) => ok && ed.ev.onStatus(t("subgrid.merged", { src: src + 1, dst: dst + 1 }), "ok")) });
  }
  return items;
}

/** Fenster „Förderweg legen“, dann legen; Meldung mit Zahlen und Lufthinweis */
async function layRoute(ed: Editor, g: number, blocks: number[]): Promise<void> {
  let lists;
  try {
    lists = await api.conveyorTubes(g);
  } catch (e) {
    ed.ev.onStatus(String(e), "error");
    return;
  }
  const opts = await routeDialog(lists, blocks.length - 1);
  if (!opts) return;
  let info: RouteOutcome | null = null;
  const ok = await ed.runEdit(async () => {
    const r = await api.conveyorRoute(g, blocks, opts);
    info = r.route;
    return r;
  });
  const r = info as RouteOutcome | null;
  if (!ok || !r) return;
  const msg = t("conv.routeDone", { tubes: r.tubes, branches: r.branches, walls: r.wallsReplaced });
  ed.ev.onStatus(r.airWorse ? `${msg} ${t("conv.airWorse")}` : msg, r.airWorse ? "hint" : "ok");
}
