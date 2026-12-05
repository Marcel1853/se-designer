// Subgrids im Kontextmenü (Phase 32): Oberteil an Rotor/Scharnier/Kolben anlegen oder lösen, Auswahl als eigenes
// Grid abtrennen, zwei Grids verbinden (anschweißen); Förderweg zwischen zwei Blöcken legen (Phase 34). Die Arbeit macht der Kern (blueprint/edit/tops.rs, merge.rs).
import { api } from "../api";
import { t } from "../i18n";
import type { MenuItem } from "./context-menu";
import type { Editor } from "./editor";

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
  // zwei Blöcke eines Grids: Förderweg dazwischen legen (Phase 34)
  if (list.length === 2 && grids.length === 1) {
    const [[g, a], [, b]] = list;
    items.push({ label: t("conv.route"), run: () => void ed.runEdit(() => api.conveyorRoute(g, a, b)).then((ok) => ok && ed.ev.onStatus(t("conv.routeDone"), "ok")) });
  }
  if (grids.length === 2) {
    const [dst, src] = grids;
    items.push({ label: t("subgrid.merge", { src: src + 1, dst: dst + 1 }), run: () => void ed.runEdit(() => api.mergeGrids(src, dst)).then((ok) => ok && ed.ev.onStatus(t("subgrid.merged", { src: src + 1, dst: dst + 1 }), "ok")) });
  }
  return items;
}
