// Mods: aktivieren, Ladereihenfolge festlegen, Mod-Liste aus einem Spielstand übernehmen.
import { api, type ModRow, type WorldInfo } from "../api";
import { clear, h } from "../dom";
import { fmtNumber, t } from "../i18n";

export class ModsPanel {
  readonly el = h("section", { class: "panel mods" });
  private rows: ModRow[] = [];
  private worlds: WorldInfo[] = [];
  private order: string[] = [];
  private applied: string[] = [];
  private text = "";
  private message = "";

  constructor(private onApply: (order: string[]) => void) {}

  setMods(rows: ModRow[], order: string[], worlds: WorldInfo[]): void {
    this.rows = rows;
    this.worlds = worlds;
    this.order = order.filter((id) => rows.some((r) => r.workshopId === id));
    this.applied = [...this.order];
    this.message = "";
    this.render();
  }

  render(): void {
    clear(this.el);
    if (!this.rows.length) {
      this.el.append(h("p", { class: "hint" }, t("mods.none")));
      return;
    }
    const lists = h("div", { class: "mod-lists" });
    const filter = h("input", { type: "search", placeholder: t("mods.filter"), value: this.text });
    filter.addEventListener("input", () => { this.text = filter.value; this.renderLists(lists); });

    const worldSel = h("select", {}, h("option", { value: "" }, t("mods.chooseWorld")));
    this.worlds.forEach((w, i) =>
      worldSel.append(h("option", { value: String(i) }, `${w.name} (${t("mods.worldMods", { count: w.mods.length })})`)));
    const take = h("button", {
      onclick: () => {
        const w = this.worlds[Number(worldSel.value)];
        if (!worldSel.value || !w) return;
        const installed = w.mods.filter((m) => this.rows.some((r) => r.workshopId === m.workshopId));
        const missing = w.mods.filter((m) => !installed.includes(m));
        this.order = installed.map((m) => m.workshopId);
        this.message = missing.length
          ? t("mods.takenWorld", { taken: installed.length, world: w.name, missing: missing.length,
              ids: missing.map((m) => m.name ?? m.workshopId).join(", ") })
          : t("mods.takenWorldAll", { taken: installed.length, world: w.name });
        this.render();
      },
    }, t("mods.takeWorld"));

    // Phase 28: fehlende Namen bei Steam abfragen (nur auf Knopfdruck, gesendet werden nur die Nummern)
    const unnamed = this.rows.filter((r) => !r.name).map((r) => r.workshopId);
    const fetchNames = unnamed.length ? h("button", { title: t("mods.fetchNamesHint"), onclick: async () => {
      if (fetchNames) fetchNames.disabled = true;
      try {
        const names = await api.fetchModNames(unnamed);
        for (const r of this.rows) r.name = r.name ?? names[r.workshopId] ?? null;
        const got = unnamed.filter((id) => names[id]).length;
        this.message = t("mods.fetchedNames", { n: fmtNumber(got, 0), of: fmtNumber(unnamed.length, 0) });
      } catch (e) {
        this.message = t("mods.fetchNamesFailed", { error: String(e) });
      }
      this.render();
    } }, t("mods.fetchNames", { n: fmtNumber(unnamed.length, 0) })) : null;

    const changed = this.order.join(",") !== this.applied.join(",");
    this.el.append(
      h("p", { class: "hint" }, t("mods.intro")),
      h("div", { class: "filters" },
        filter,
        this.worlds.length ? h("span", { class: "hint" }, `${t("mods.fromWorld")}:`) : null,
        this.worlds.length ? worldSel : null,
        this.worlds.length ? take : null,
        fetchNames,
        h("button", { class: "primary", onclick: () => this.onApply([...this.order]) }, t("mods.apply")),
      ),
      this.message ? h("p", { class: "ok" }, this.message) : "",
      changed ? h("p", { class: "warn" }, t("mods.notApplied")) : "",
      lists,
    );
    this.renderLists(lists);
  }

  private byId(id: string): ModRow | undefined {
    return this.rows.find((r) => r.workshopId === id);
  }

  private matches(m: ModRow): boolean {
    const q = this.text.trim().toLowerCase();
    if (!q) return true;
    return [m.workshopId, m.name ?? "", ...m.sampleFiles].some((s) => s.toLowerCase().includes(q));
  }

  private renderLists(box: HTMLElement): void {
    clear(box);
    const active = this.order.map((id) => this.byId(id)).filter((m): m is ModRow => !!m);
    const inactive = this.rows.filter((r) => !this.order.includes(r.workshopId) && this.matches(r));
    const rerender = () => this.render();

    const activeList = h("ol", { class: "mod-list" });
    active.forEach((m, i) => {
      const move = (d: number) => {
        const j = i + d;
        if (j < 0 || j >= this.order.length) return;
        [this.order[i], this.order[j]] = [this.order[j], this.order[i]];
        rerender();
      };
      activeList.append(h("li", {},
        this.label(m),
        h("span", { class: "actions" },
          h("button", { title: t("mods.up"), disabled: i === 0, onclick: () => move(-1) }, "▲"),
          h("button", { title: t("mods.down"), disabled: i === active.length - 1, onclick: () => move(1) }, "▼"),
          h("button", { onclick: () => { this.order.splice(i, 1); rerender(); } }, t("mods.disable")),
        )));
    });
    const inactiveList = h("ul", { class: "mod-list" });
    for (const m of inactive) {
      inactiveList.append(h("li", {}, this.label(m),
        h("span", { class: "actions" },
          h("button", { onclick: () => { this.order.push(m.workshopId); rerender(); } }, t("mods.enable")))));
    }
    box.append(
      h("div", {}, h("h3", {}, t("mods.active", { count: fmtNumber(active.length) })), activeList),
      h("div", {}, h("h3", {}, t("mods.inactive", { count: fmtNumber(inactive.length) })), inactiveList),
    );
  }

  private label(m: ModRow): HTMLElement {
    return h("span", { class: "mod-label", title: m.path },
      h("span", { class: "mod-name" }, m.name ?? h("span", { class: "hint", title: t("mods.unnamed") }, m.sampleFiles.join(", ") || "–")),
      h("span", { class: "mod-meta" },
        h("span", { class: "mono" }, m.workshopId),
        h("span", { class: "badge" }, t("mods.files", { count: m.sbcFiles })),
        m.hasScripts ? h("span", { class: "badge script", title: t("details.scripts") }, t("mods.scripts")) : null,
      ),
    );
  }
}
