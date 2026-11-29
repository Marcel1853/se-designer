// Blockkatalog: durchsuchbare Liste mit Detailansicht.
import type { BlockEntry, CatalogView } from "../api";
import { clear, h } from "../dom";
import { iconImg } from "../editor/icons";
import { ModelPreview } from "../editor/model-preview";
import type { DefSource, Override } from "../api";
import { fmtNumber, fmtUnit, lang, t } from "../i18n";

const MAX_ROWS = 400;

interface Filter {
  text: string;
  grid: "" | "Large" | "Small";
  source: "" | "vanilla" | "mods";
  onlyThrusters: boolean;
  onlyGuiVisible: boolean;
  onlyOwned: boolean;
}

export class CatalogPanel {
  /** 3D-Vorschau des gewählten Blocks (Phase 19) */
  private preview = new ModelPreview(240);
  readonly el = h("section", { class: "panel catalog" });
  private view: CatalogView | null = null;
  private status: { kind: "loading" | "error" | "ok"; message?: string } = { kind: "loading" };
  private filter: Filter = { text: "", grid: "", source: "", onlyThrusters: false, onlyGuiVisible: false, onlyOwned: false };
  private selected: BlockEntry | null = null;

  /** null = DLCs noch nicht festgelegt */
  owned: string[] | null = null;

  constructor(private onReload: () => void) {}

  private dlcName(id: string): string {
    return this.view?.dlcs.find((d) => d.id === id)?.name[lang()] ?? id;
  }

  setLoading(): void {
    this.status = { kind: "loading" };
    this.render();
  }

  setError(message: string): void {
    this.status = { kind: "error", message };
    this.render();
  }

  setView(view: CatalogView): void {
    this.view = view;
    this.status = { kind: "ok" };
    this.selected = null;
    this.render();
  }

  render(): void {
    clear(this.el);
    if (this.status.kind === "loading") {
      this.el.append(h("p", { class: "hint" }, t("app.loading")));
      return;
    }
    if (this.status.kind === "error") {
      const msg = this.status.message === "game-data-missing"
        ? t("catalog.noGame")
        : t("catalog.loadFailed", { error: this.status.message });
      this.el.append(h("p", { class: "error" }, msg), this.reloadButton());
      return;
    }
    const view = this.view!;
    this.el.append(this.renderSummary(view), this.renderFilters());
    if (this.owned === null) this.el.append(h("p", { class: "hint small" }, t("catalog.dlcNotSet")));
    const body = h("div", { class: "catalog-body" });
    const listBox = h("div", { class: "catalog-list" });
    const detail = h("aside", { class: "catalog-detail" });
    body.append(listBox, detail);
    this.el.append(body);
    this.renderList(listBox, detail);
    this.renderDetail(detail);
  }

  private reloadButton(): HTMLElement {
    return h("button", { onclick: () => this.onReload() }, t("catalog.reload"));
  }

  /** Wer ersetzt wen: nach ersetzendem Mod gruppiert, je Eintrag Art, ID und was vorher galt */
  private overridesList(view: CatalogView): HTMLElement {
    const name = (s: DefSource) => (s.kind === "vanilla" ? t("catalog.game") : view.modNames[s.workshopId] ?? s.workshopId);
    const groups = new Map<string, Override[]>();
    for (const o of view.report.overrides) {
      const k = name(o.by.source);
      if (!groups.has(k)) groups.set(k, []);
      groups.get(k)!.push(o);
    }
    const d = h("details", { class: "overrides" }, h("summary", {}, t("catalog.overrides", { count: view.report.overrides.length })));
    for (const [by, list] of [...groups.entries()].sort((a, b) => b[1].length - a[1].length)) {
      const g = h("details", { class: "ov-group" }, h("summary", {}, t("catalog.overridesBy", { mod: by, count: list.length })));
      // Zeilen erst beim Aufklappen anlegen (es können Tausende sein)
      g.addEventListener("toggle", () => {
        if (!g.open || g.children.length > 1) return;
        for (const o of list) {
          g.append(h("div", { class: "ov-row" }, h("span", { class: "mono" }, `${o.kind} ${o.id}`), " ← ",
            h("span", { class: "hint", title: o.previous.file }, t("catalog.overridesWas", { what: name(o.previous.source) }))));
        }
      });
      d.append(g);
    }
    return d;
  }

  private renderSummary(view: CatalogView): HTMLElement {
    const r = view.report;
    const parts: Array<Node | string> = [
      t("catalog.summary", {
        blocks: fmtNumber(view.blocks.length),
        components: fmtNumber(view.componentCount),
        recipes: fmtNumber(view.recipeCount),
        planets: fmtNumber(view.planets.length),
        files: fmtNumber(r.filesRead),
        seconds: fmtNumber(r.millis / 1000, 1),
      }),
    ];
    const extra = h("span", { class: "summary-extra" });
    if (r.overrides.length) extra.append(this.overridesList(view));
    if (r.errors.length) {
      const d = h("details", { class: "errors" }, h("summary", {}, t("catalog.errors", { count: r.errors.length })));
      r.errors.forEach((e) => d.append(h("div", { class: "mono" }, e)));
      extra.append(d);
    }
    if (view.missingMods.length) {
      extra.append(h("span", { class: "warn" }, t("catalog.missingMods", { ids: view.missingMods.join(", ") })));
    }
    return h("div", { class: "summary" }, ...parts, extra, this.reloadButton());
  }

  private renderFilters(): HTMLElement {
    const f = this.filter;
    const rerender = () => {
      const listBox = this.el.querySelector(".catalog-list") as HTMLElement;
      const detail = this.el.querySelector(".catalog-detail") as HTMLElement;
      this.renderList(listBox, detail);
    };
    const search = h("input", { type: "search", placeholder: t("catalog.search"), value: f.text });
    search.addEventListener("input", () => { f.text = search.value; rerender(); });
    const select = (value: string, options: Array<[string, string]>, set: (v: string) => void) => {
      const s = h("select", {});
      for (const [v, label] of options) s.append(h("option", { value: v, selected: v === value }, label));
      s.addEventListener("change", () => { set(s.value); rerender(); });
      return s;
    };
    const check = (value: boolean, label: string, set: (v: boolean) => void) => {
      const c = h("input", { type: "checkbox", checked: value });
      c.addEventListener("change", () => { set(c.checked); rerender(); });
      return h("label", { class: "check" }, c, label);
    };
    return h("div", { class: "filters" },
      search,
      select(f.grid, [["", t("catalog.gridAll")], ["Large", t("catalog.gridLarge")], ["Small", t("catalog.gridSmall")]],
        (v) => (f.grid = v as Filter["grid"])),
      select(f.source, [["", t("catalog.sourceAll")], ["vanilla", t("catalog.sourceVanilla")], ["mods", t("catalog.sourceMods")]],
        (v) => (f.source = v as Filter["source"])),
      check(f.onlyThrusters, t("catalog.onlyThrusters"), (v) => (f.onlyThrusters = v)),
      check(f.onlyGuiVisible, t("catalog.onlyGuiVisible"), (v) => (f.onlyGuiVisible = v)),
      this.owned ? check(f.onlyOwned, t("catalog.onlyOwned"), (v) => (f.onlyOwned = v)) : "",
    );
  }

  private sourceLabel(b: BlockEntry): string {
    if (!b.modId) return t("catalog.vanilla");
    return this.view?.modNames[b.modId] ?? t("catalog.mod", { id: b.modId });
  }

  private matches(b: BlockEntry): boolean {
    const f = this.filter;
    if (f.grid && b.gridSize !== f.grid) return false;
    if (f.source === "vanilla" && b.modId) return false;
    if (f.source === "mods" && !b.modId) return false;
    if (f.onlyThrusters && !b.isThruster) return false;
    if (f.onlyGuiVisible && !b.guiVisible) return false;
    if (f.onlyOwned && this.owned && b.dlcs.some((d) => !this.owned!.includes(d))) return false;
    const q = f.text.trim().toLowerCase();
    if (!q) return true;
    const modName = b.modId ? this.view?.modNames[b.modId] ?? "" : "";
    const dlcs = b.dlcs.flatMap((d) => [d, this.dlcName(d)]);
    return [b.name.de, b.name.en, b.subtypeId, b.typeId, b.modId ?? "", modName, ...dlcs].some((s) => s.toLowerCase().includes(q));
  }

  private renderList(listBox: HTMLElement, detail: HTMLElement): void {
    clear(listBox);
    const view = this.view!;
    const l = lang();
    const matching = view.blocks.filter((b) => this.matches(b));
    matching.sort((a, b) => a.name[l].localeCompare(b.name[l], l));
    const shown = matching.slice(0, MAX_ROWS);
    const tbody = h("tbody");
    for (const b of shown) {
      const tr = h("tr", { class: b === this.selected ? "selected" : null },
        h("td", {}, h("div", { class: "cat-name" }, iconImg(`${b.typeId}/${b.subtypeId}`, "icon cat-icon"), b.name[l],
          b.modHasScripts ? h("span", { class: "badge script", title: t("details.scripts") }, "C#") : null,
          ...b.dlcs.map((d) => h("span", { class: this.owned && !this.owned.includes(d) ? "badge missing" : "badge dlc" }, this.dlcName(d))))),
        h("td", {}, b.gridSize ?? "–"),
        h("td", { class: "num" }, b.size ? b.size.join("×") : "–"),
        h("td", { class: "num" }, b.massKg === null ? "?" : fmtUnit(b.massKg, "kg")),
        h("td", { class: "source" }, this.sourceLabel(b)),
      );
      tr.addEventListener("click", () => {
        this.selected = b;
        listBox.querySelectorAll("tr.selected").forEach((r) => r.classList.remove("selected"));
        tr.classList.add("selected");
        this.renderDetail(detail);
      });
      tbody.append(tr);
    }
    const table = h("table", {},
      h("thead", {}, h("tr", {},
        h("th", {}, t("catalog.colName")), h("th", {}, t("catalog.colGrid")),
        h("th", { class: "num" }, t("catalog.colSize")), h("th", { class: "num", title: t("catalog.massNote") }, t("catalog.colMass")),
        h("th", {}, t("catalog.colSource")))),
      tbody);
    const countKey = matching.length > MAX_ROWS ? "catalog.shownLimited" : "catalog.shown";
    listBox.append(h("div", { class: "count" }, t(countKey, { shown: fmtNumber(shown.length), total: fmtNumber(matching.length) })), table);
  }

  private renderDetail(detail: HTMLElement): void {
    clear(detail);
    const b = this.selected;
    if (!b) {
      detail.append(h("p", { class: "hint" }, t("catalog.selectHint")));
      return;
    }
    const l = lang();
    const sourceText = { localized: t("details.nameLocalized"), raw: t("details.nameRaw"), subtype: t("details.nameSubtype") }[b.name.source];
    const row = (k: string, v: Node | string) => h("tr", {}, h("th", {}, k), h("td", {}, v));
    detail.append(
      h("div", { class: "cat-detail-head" }, iconImg(`${b.typeId}/${b.subtypeId}`, "icon cat-icon-big"), h("h2", {}, b.name[l])),
      this.preview.el,
      b.modHasScripts ? h("p", { class: "warn" }, t("details.scripts")) : "",
      this.owned && b.dlcs.some((d) => !this.owned!.includes(d)) ? h("p", { class: "warn" }, t("details.dlcMissing")) : "",
      h("table", { class: "kv" },
        row(t("details.nameDe"), b.name.de),
        row(t("details.nameEn"), b.name.en),
        row(t("details.nameSource"), sourceText),
        row(t("details.typeId"), h("span", { class: "mono" }, b.typeId)),
        row(t("details.subtypeId"), h("span", { class: "mono" }, b.subtypeId)),
        row(t("catalog.colGrid"), b.gridSize ?? "–"),
        row(t("catalog.colSize"), b.size ? b.size.join(" × ") : "–"),
        row(t("catalog.colMass"), b.massKg === null ? t("catalog.massUnknown") : fmtUnit(b.massKg, "kg")),
        row(t("catalog.colSource"), b.modId ? `${this.sourceLabel(b)} (${b.modId})` : this.sourceLabel(b)),
        b.dlcs.length ? row(t("details.dlcs"), b.dlcs.map((d) => this.dlcName(d)).join(", ")) : "",
        row(t("details.file"), h("span", { class: "mono small" }, b.file)),
      ),
      h("h3", {}, t("details.components")),
      h("table", { class: "components" },
        h("thead", {}, h("tr", {}, h("th", {}, t("catalog.colName")), h("th", { class: "num" }, t("details.count")), h("th", { class: "num" }, t("catalog.colMass")))),
        h("tbody", {}, ...b.components.map((c) => h("tr", {},
          h("td", {}, c.name[l]),
          h("td", { class: "num" }, fmtNumber(c.count, 0)),
          h("td", { class: "num" }, c.massKg === null ? "?" : fmtUnit(c.massKg * c.count, "kg")),
        ))),
      ),
      h("p", { class: "hint small" }, t("catalog.massNote")),
    );
    void this.preview.show(`${b.typeId}/${b.subtypeId}`);
  }
}
