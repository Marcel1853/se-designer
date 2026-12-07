// Fenster „Blöcke ersetzen“ (Phase 44, nach Marcels Rückmeldung): ein Paar – Knopf „Block, der ersetzt wird“ (Suche
// unter den Blocktypen im Bereich) und Knopf „Ersetzen durch“ (Suche unter den passenden Blöcken: gleiche Größe und
// Grid-Größe). Dazu Bereich und Maske (Farben, Auswahl schützen, Grids auslassen). Treffer sind in der Ansicht wie eine
// Auswahl markiert; Ersetzen ist ein Undo-Schritt. Das Fenster lässt sich an der Titelzeile verschieben.
import { api, type ReplaceReport, type ReplaceRequest, type ReplaceScope, type ReplaceTarget } from "../api";
import { h } from "../dom";
import { fmtNumber, lang, t } from "../i18n";
import type { Editor } from "./editor";
import { maskToRgb } from "./paint";

type Vec3 = [number, number, number];
interface Choice { key: string; name: string; note?: string; group?: string }
const colorKey = (c: number[]) => c.map((v) => v.toFixed(3)).join(",");

/** Blöcke im Bereich: (Grid, Index) */
function blocksIn(ed: Editor, scope: string): Array<[number, number]> {
  const bp = ed.bp!;
  if (scope === "sel") return ed.selectedList();
  const grids = scope === "all" ? bp.grids.map((_, i) => i) : [Number(scope.slice(2))];
  return grids.flatMap((g) => Array.from({ length: bp.grids[g].blockCount }, (_, i) => [g, i] as [number, number]));
}

function group(list: Array<[number, number]>): Array<[number, number[]]> {
  const m = new Map<number, number[]>();
  for (const [g, i] of list) { if (!m.has(g)) m.set(g, []); m.get(g)!.push(i); }
  return [...m];
}

/** Knopf mit aufklappender Suche; `items` liefert die Einträge (volle Namen, Zeilenumbruch statt Abschneiden) */
function picker(empty: string, items: () => Promise<Choice[]>, onPick: (c: Choice) => void) {
  const label = h("span", { class: "replace-pick-label" }, empty);
  const btn = h("button", { type: "button", class: "replace-pick" }, label) as HTMLButtonElement;
  const search = h("input", { type: "search", placeholder: t("replace.search") }) as HTMLInputElement;
  const list = h("div", { class: "replace-list" });
  const panel = h("div", { class: "replace-panel" }, search, list);
  panel.style.display = "none";
  let all: Choice[] = [];
  const render = () => {
    const q = search.value.trim().toLowerCase();
    const shown = all.filter((c) => !q || c.name.toLowerCase().includes(q) || c.key.toLowerCase().includes(q));
    let lastGroup: string | undefined;
    list.replaceChildren(...shown.flatMap((c) => {
      const head = c.group && c.group !== lastGroup ? [h("div", { class: "hint small replace-group" }, c.group)] : [];
      lastGroup = c.group;
      const item = h("button", { type: "button", class: "replace-item", title: c.key }, h("span", {}, c.name), c.note ? h("span", { class: "hint small" }, c.note) : "");
      item.addEventListener("click", () => { panel.style.display = "none"; label.textContent = c.name; onPick(c); });
      return [...head, item];
    }), ...(shown.length ? [] : [h("div", { class: "hint small" }, t("replace.nothingFound"))]));
  };
  btn.addEventListener("click", async () => {
    if (panel.style.display !== "none") { panel.style.display = "none"; return; }
    all = await items();
    search.value = "";
    render();
    panel.style.display = "";
    search.focus();
  });
  search.addEventListener("input", render);
  return { el: h("div", { class: "replace-picker" }, btn, panel), btn, set: (text: string) => { label.textContent = text; } };
}

export function openReplaceDialog(ed: Editor): void {
  const bp = ed.bp;
  if (!bp) return;
  const selection = ed.selectedList();
  const l = lang();
  const defName = (di: number) => bp.defs[di].name[l] || bp.defs[di].subtypeId;
  const keyOf = (di: number) => `${bp.defs[di].typeId}/${bp.defs[di].subtypeId}`;
  let from: string | null = null;
  let to: string | null = null;
  const colorsOff = new Set<string>(); // geschützte Farben
  const gridsOff = new Set<number>();
  let last: ReplaceReport | null = null;
  let timer = 0;

  const scopeSel = h("select", {},
    h("option", { value: "all" }, t("replace.scopeAll")),
    ...(selection.length ? [h("option", { value: "sel", selected: true }, t("replace.scopeSelection", { n: selection.length }))] : []),
    ...(bp.grids.length > 1 ? bp.grids.map((g, i) => h("option", { value: `g:${i}` }, `${t("blueprints.grid")} ${i + 1}: ${g.displayName ?? ""}`)) : [])) as HTMLSelectElement;

  // Blocktypen im Bereich mit Anzahl
  const typesInScope = () => {
    const m = new Map<number, number>();
    for (const [g, i] of blocksIn(ed, scopeSel.value)) { const di = bp.grids[g].defIndex[i]; m.set(di, (m.get(di) ?? 0) + 1); }
    return m;
  };
  const source = picker(t("replace.pickSource"), async () => [...typesInScope()].sort((a, b) => b[1] - a[1])
    .map(([di, n]) => ({ key: keyOf(di), name: defName(di), note: `× ${fmtNumber(n, 0)}` })), (c) => {
    from = c.key;
    to = null;
    target.set(t("replace.pickTarget"));
    target.btn.disabled = false;
    preview();
  });
  const target = picker(t("replace.pickTarget"), async () => {
    if (!from) return [];
    const list: ReplaceTarget[] = await api.replaceTargets(from).catch(() => []);
    // Reihenfolge vom Kern: ähnliche, gleiche Variantengruppe, dann der Rest (hier nach Sprache sortiert)
    const of = (x: ReplaceTarget, group: string) => ({ key: x.key, name: x.name[l] || x.key, group });
    const similar = list.filter((x) => x.similar), same = list.filter((x) => !x.similar && x.sameGroup);
    const rest = list.filter((x) => !x.similar && !x.sameGroup).sort((a, b) => a.name[l].localeCompare(b.name[l]));
    return [...similar.map((x) => of(x, t("replace.similar"))), ...same.map((x) => of(x, t("replace.sameGroup"))), ...rest.map((x) => of(x, t("replace.otherFitting")))];
  }, (c) => { to = c.key; preview(); });
  target.btn.disabled = true;

  const colors = h("div", { class: "replace-colors" });
  const protect = h("input", { type: "checkbox" }) as HTMLInputElement;
  const protectRow = h("label", { class: "check" }, protect, t("replace.protectSelection", { n: selection.length }));
  const gridBox = h("div", { class: "replace-grids" });
  const info = h("p", { class: "small" });
  const okBtn = h("button", { class: "primary", type: "button", disabled: true }, t("replace.run")) as HTMLButtonElement;

  const request = (): ReplaceRequest => {
    const s = scopeSel.value;
    const scope: ReplaceScope = s === "all" ? { kind: "all" } : s === "sel" ? { kind: "selection", blocks: group(selection) } : { kind: "grid", grid: Number(s.slice(2)) };
    return {
      pairs: from && to ? [{ from, to }] : [],
      scope,
      mask: {
        colors: [...colorsOff].map((k) => k.split(",").map(Number) as Vec3),
        protect: protect.checked && s !== "sel" ? group(selection) : [],
        grids: s === "all" ? [...gridsOff] : [],
      },
    };
  };

  const preview = () => {
    window.clearTimeout(timer);
    timer = window.setTimeout(async () => {
      const req = request();
      if (!req.pairs.length) {
        last = null;
        info.textContent = from ? t("replace.noTarget") : t("replace.noSource");
        okBtn.disabled = true;
        ed.viewport.setSelection(new Set());
        return;
      }
      try {
        const r = await api.replacePreview(req);
        last = r;
        info.textContent = [t("replace.count", { n: fmtNumber(r.replaced, 0) }),
          r.masked ? t("replace.masked", { n: fmtNumber(r.masked, 0) }) : "",
          r.skippedSize ? t("replace.skipSize", { n: r.skippedSize }) : "",
          r.skippedGridSize ? t("replace.skipGridSize", { n: r.skippedGridSize }) : "",
          r.skippedDlc ? t("replace.skipDlc", { n: r.skippedDlc }) : "",
          r.skippedUnknown ? t("replace.skipUnknown", { n: r.skippedUnknown }) : ""].filter(Boolean).join(" · ");
        okBtn.disabled = r.replaced === 0;
        ed.viewport.setSelection(new Set(r.hits.flatMap(([g, list]) => list.map((i) => `${g}:${i}`))));
      } catch (e) {
        info.textContent = ed.ev.describeError(String(e));
      }
    }, 150);
  };

  /** Maske neu aufbauen (Farben im Bereich, Auswahl schützen, Grids) */
  const rebuild = () => {
    const cols = new Map<string, { c: number[]; n: number }>();
    for (const [g, i] of blocksIn(ed, scopeSel.value)) {
      const c = bp.grids[g].hsv.slice(i * 3, i * 3 + 3);
      const k = colorKey(c);
      const e = cols.get(k);
      if (e) e.n++; else cols.set(k, { c, n: 1 });
    }
    colors.replaceChildren(...[...cols].sort((a, b) => b[1].n - a[1].n).slice(0, 32).map(([k, { c, n }]) => {
      const [r, g, b] = maskToRgb(c as Vec3);
      const sw = h("button", { type: "button", class: `replace-swatch${colorsOff.has(k) ? " off" : ""}`, title: t("replace.colorHint", { n: fmtNumber(n, 0) }), style: `background: rgb(${r}, ${g}, ${b})` });
      sw.addEventListener("click", () => {
        if (colorsOff.has(k)) colorsOff.delete(k); else colorsOff.add(k);
        sw.classList.toggle("off", colorsOff.has(k));
        preview();
      });
      return sw;
    }));
    protectRow.style.display = selection.length && scopeSel.value !== "sel" ? "" : "none";
    gridBox.replaceChildren(...(scopeSel.value === "all" && bp.grids.length > 1 ? bp.grids.map((g, i) => {
      const cb = h("input", { type: "checkbox", checked: gridsOff.has(i) }) as HTMLInputElement;
      cb.addEventListener("change", () => { if (cb.checked) gridsOff.add(i); else gridsOff.delete(i); preview(); });
      return h("label", { class: "check" }, cb, t("replace.skipGrid", { name: `${i + 1}. ${g.displayName ?? t("blueprints.grid")}` }));
    }) : []));
    preview();
  };

  const close = () => {
    window.clearTimeout(timer);
    overlay.remove();
    window.removeEventListener("keydown", keys, true);
    ed.syncSelection();
  };
  okBtn.addEventListener("click", async () => {
    const req = request();
    if (!last?.replaced) return;
    try {
      const r = await api.replaceBlocks(req);
      close();
      ed.setBlueprint(r.blueprint, true, selection);
      ed.ev.onStatus(t("replace.done", { n: fmtNumber(r.report.replaced, 0) }), "ok");
    } catch (e) {
      info.textContent = ed.ev.describeError(String(e));
    }
  });
  const keys = (e: KeyboardEvent) => {
    if (e.key === "Escape") close();
    e.stopPropagation(); // Tasten nicht an den Editor weitergeben
  };
  scopeSel.addEventListener("change", rebuild);
  protect.addEventListener("change", preview);

  // Vorbelegung: Auswahl aus nur einem Blocktyp = Quelle
  const selTypes = new Set(selection.map(([g, i]) => bp.grids[g].defIndex[i]));
  if (selTypes.size === 1) {
    const di = [...selTypes][0];
    from = keyOf(di);
    source.set(defName(di));
    target.btn.disabled = false;
  }

  const title = h("div", { class: "nd-title replace-title", title: t("replace.moveHint") }, t("replace.title"));
  const section = (head: string, ...body: Array<HTMLElement | string>) => h("div", { class: "replace-section" }, h("div", { class: "hint small" }, head), ...body);
  const box = h("div", { class: "nd-box replace-box", role: "dialog", "aria-label": t("replace.title") },
    title,
    section(t("replace.scope"), scopeSel),
    section(t("replace.source"), source.el),
    section(t("replace.target"), target.el, h("div", { class: "hint small" }, t("replace.keeps"))),
    section(t("replace.mask"), h("div", { class: "hint small" }, t("replace.colors")), colors, protectRow, gridBox),
    info,
    h("div", { class: "row nd-buttons" },
      h("button", { type: "button", onclick: close }, t("editor.cancel")),
      okBtn));
  const overlay = h("div", { class: "nd-overlay replace-overlay" }, box);
  // an der Titelzeile verschieben
  let off = { x: 0, y: 0 };
  title.addEventListener("pointerdown", (e) => {
    const start = { x: e.clientX - off.x, y: e.clientY - off.y };
    title.setPointerCapture(e.pointerId);
    const move = (m: PointerEvent) => { off = { x: m.clientX - start.x, y: m.clientY - start.y }; box.style.transform = `translate(${off.x}px, ${off.y}px)`; };
    const up = () => { title.removeEventListener("pointermove", move); title.removeEventListener("pointerup", up); };
    title.addEventListener("pointermove", move);
    title.addEventListener("pointerup", up);
  });
  window.addEventListener("keydown", keys, true);
  document.body.append(overlay);
  rebuild();
}
