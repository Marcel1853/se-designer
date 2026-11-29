// Blaupausen: Übersicht (lokal + Workshop) mit Vorschaubildern. Klick öffnet im Editor, „Neu“ legt eine an.
import { api, type BlueprintEntry, type BpSummary } from "../api";
import { clear, h } from "../dom";
import { fmtNumber, fmtUnit, t } from "../i18n";

export class BlueprintsPanel {
  readonly el = h("section", { class: "panel bp-overview" });
  private entries: BlueprintEntry[] = [];
  private filter = "";
  private sourceFilter: "" | "local" | "workshop" = "";
  private thumbs = new Map<string, string>();
  private observer: IntersectionObserver;
  private showNewForm = false;
  /** Inhaltsfilter (Phase 19) aus der Kurzübersicht je Blaupause, die im Hintergrund nachgeladen wird */
  private summaries = new Map<string, BpSummary>();
  private sizeFilter: "" | "Large" | "Small" = "";
  private kindFilter: "" | "ship" | "station" = "";
  private dlcOnly = false;
  private scanToken = 0;
  private cardsBox: HTMLElement | null = null;
  /** Pfad der Blaupause, die gerade im Editor offen ist */
  openedPath: string | null = null;

  constructor(
    private onOpen: (e: BlueprintEntry) => Promise<void>,
    private onNew: (name: string, size: "Large" | "Small") => Promise<void>,
    private owned: () => string[] | null = () => null,
    private dlcName: (id: string) => string = (id) => id,
  ) {
    this.observer = new IntersectionObserver((items) => {
      for (const it of items) {
        if (!it.isIntersecting) continue;
        const img = it.target as HTMLImageElement;
        this.observer.unobserve(img);
        void this.loadThumb(img);
      }
    }, { rootMargin: "300px" });
  }

  async refreshList(): Promise<void> {
    this.entries = await api.listBlueprints();
    this.render();
    void this.scan();
  }

  /** Kurzübersichten nacheinander holen (zwischengespeichert in der App); Karten werden laufend ergänzt */
  private async scan(): Promise<void> {
    const token = ++this.scanToken;
    for (const e of this.entries) {
      if (token !== this.scanToken) return;
      if (this.summaries.has(e.path)) continue;
      try {
        this.summaries.set(e.path, await api.blueprintSummary(e.path, e.modified));
      } catch (err) {
        // Katalog lädt noch: später weitermachen
        if (String(err).includes("catalog-not-loaded")) { setTimeout(() => { if (token === this.scanToken) void this.scan(); }, 2000); return; }
        continue;
      }
      if (this.cardsBox && (this.sizeFilter || this.kindFilter || this.dlcOnly)) this.renderCards(this.cardsBox);
      else this.cardsBox?.querySelector<HTMLElement>(`[data-path="${CSS.escape(e.path)}"] .bp-card-info`)?.replaceChildren(this.infoText(e));
    }
    if (this.cardsBox) this.renderCards(this.cardsBox);
  }

  private matchesContent(e: BlueprintEntry): boolean | null {
    if (!this.sizeFilter && !this.kindFilter && !this.dlcOnly) return true;
    const s = this.summaries.get(e.path);
    if (!s) return null; // noch nicht geprüft
    if (this.sizeFilter === "Large" && !s.large) return false;
    if (this.sizeFilter === "Small" && !s.small) return false;
    if (this.kindFilter === "station" && !s.isStatic) return false;
    if (this.kindFilter === "ship" && s.isStatic) return false;
    const own = this.owned();
    if (this.dlcOnly && own && s.dlcs.some((d) => !own.includes(d))) return false;
    return true;
  }

  private infoText(e: BlueprintEntry): string {
    const s = this.summaries.get(e.path);
    if (!s) return "";
    const parts = [t("blueprints.blocks", { count: s.blocks, n: fmtNumber(s.blocks, 0) }), [s.large ? "Large" : "", s.small ? "Small" : ""].filter(Boolean).join("/"),
      s.isStatic ? t("blueprints.station") : t("blueprints.ship")];
    if (s.dlcs.length) parts.push(`DLC: ${s.dlcs.map((d) => this.dlcName(d)).join(", ")}`);
    if (s.unknownBlocks) parts.push(t("blueprints.unknownBlocks", { n: fmtNumber(s.unknownBlocks, 0) }));
    return parts.join(" · ");
  }

  private async loadThumb(img: HTMLImageElement): Promise<void> {
    const path = img.dataset.thumb!;
    let url = this.thumbs.get(path);
    if (!url) {
      try {
        url = await api.blueprintThumb(path);
        this.thumbs.set(path, url);
      } catch {
        return;
      }
    }
    img.src = url;
  }

  render(): void {
    clear(this.el);
    const items = h("div", { class: "bp-cards" });
    const search = h("input", { type: "search", placeholder: t("blueprints.search"), value: this.filter });
    search.addEventListener("input", () => { this.filter = search.value; this.renderCards(items); });
    const src = h("select", {});
    for (const [v, label] of [["", t("blueprints.sourceAll")], ["local", t("blueprints.sourceLocal")], ["workshop", t("blueprints.sourceWorkshop")]]) {
      src.append(h("option", { value: v, selected: v === this.sourceFilter }, label));
    }
    src.addEventListener("change", () => { this.sourceFilter = src.value as typeof this.sourceFilter; this.renderCards(items); });
    const size = h("select", { title: t("blueprints.filterSize") },
      ...([["", t("blueprints.sizeAll")], ["Large", "Large"], ["Small", "Small"]] as const).map(([v, l]) => h("option", { value: v, selected: v === this.sizeFilter }, l)));
    size.addEventListener("change", () => { this.sizeFilter = size.value as typeof this.sizeFilter; this.renderCards(items); });
    const kind = h("select", { title: t("blueprints.filterKind") },
      ...([["", t("blueprints.kindAll")], ["ship", t("blueprints.ship")], ["station", t("blueprints.station")]] as const).map(([v, l]) => h("option", { value: v, selected: v === this.kindFilter }, l)));
    kind.addEventListener("change", () => { this.kindFilter = kind.value as typeof this.kindFilter; this.renderCards(items); });
    const dlc = h("input", { type: "checkbox", checked: this.dlcOnly });
    dlc.addEventListener("change", () => { this.dlcOnly = dlc.checked; this.renderCards(items); });
    this.el.append(
      h("div", { class: "filters" }, search, src, size, kind, h("label", { class: "check", title: t("blueprints.dlcOnlyHint") }, dlc, t("blueprints.dlcOnly")),
        h("button", { class: "primary", onclick: () => { this.showNewForm = !this.showNewForm; this.render(); } }, t("editor.new"))),
      this.showNewForm ? this.newForm() : "",
      h("p", { class: "hint small" }, t("blueprints.openHint")),
      items,
    );
    this.renderCards(items);
  }

  private newForm(): HTMLElement {
    const name = h("input", { type: "text", value: t("editor.newName") });
    const size = h("select", {}, h("option", { value: "Large" }, "Large (2,5 m)"), h("option", { value: "Small" }, "Small (0,5 m)"));
    const create = async () => {
      await this.onNew(name.value, size.value as "Large" | "Small");
      this.showNewForm = false;
      this.render();
    };
    return h("div", { class: "filters new-form-row" }, name, size, h("button", { onclick: () => void create() }, t("editor.create")));
  }

  private renderCards(box: HTMLElement): void {
    this.cardsBox = box;
    clear(box);
    const q = this.filter.trim().toLowerCase();
    let pending = 0;
    const list = this.entries.filter((e) => {
      if ((this.sourceFilter && e.source.kind !== this.sourceFilter) || (q && !e.name.toLowerCase().includes(q))) return false;
      const m = this.matchesContent(e);
      if (m === null) pending++;
      return m === true;
    });
    if (pending) box.append(h("p", { class: "hint small bp-pending" }, t("blueprints.pending", { n: fmtNumber(pending, 0) })));
    if (!list.length && !pending) box.append(h("p", { class: "hint" }, t("blueprints.none")));
    for (const e of list) {
      const img = h("img", { class: "card-thumb", alt: "" });
      if (e.thumb) {
        img.dataset.thumb = e.thumb;
        this.observer.observe(img);
      }
      const card = h("button", { class: e.path === this.openedPath ? "bp-card active" : "bp-card", title: e.path, "data-path": e.path },
        img,
        h("span", { class: "bp-name" }, e.name),
        h("span", { class: "hint small" },
          e.source.kind === "local" ? t("blueprints.sourceLocal") : `Workshop ${e.source.workshopId}`,
          " · ", fmtUnit(e.sizeBytes / 1024 / 1024, "MB", 1)),
        h("span", { class: "hint small bp-card-info" }, this.infoText(e)),
      );
      card.addEventListener("click", () => void this.onOpen(e));
      box.append(card);
    }
  }
}
