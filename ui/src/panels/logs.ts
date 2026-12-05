// Fenster „Logs“ (Phase 38): über der Arbeitsfläche, jederzeit über den Knopf oben. Programm-Log, MCP-Log und
// Absturzberichte, live (neue Zeilen jede Sekunde), Filter nach Stufe, Kopieren, Ordner öffnen, Fehlerbericht.
import { api, type CrashReport } from "../api";
import { h } from "../dom";
import { t } from "../i18n";

type Page = "app" | "mcp" | "crashes";
type Filter = "all" | "warn" | "error";

const ISSUES = "https://github.com/Marcel1853/se-designer/issues/new";
const MAX_LINES = 5000;

export class LogsWindow {
  readonly el = h("div", { class: "logs-overlay" });
  private page: Page = "app";
  private filter: Filter = "all";
  private text: Record<"app" | "mcp", string> = { app: "", mcp: "" };
  private offset: Record<"app" | "mcp", number> = { app: 0, mcp: 0 };
  private crashes: CrashReport[] = [];
  private message = "";
  private reportPath = "";
  private timer = 0;
  private pre = h("pre", { class: "logs-text" });
  private follow = true;

  constructor(private onCrashesSeen: () => void) {
    this.el.addEventListener("pointerdown", (e) => { if (e.target === this.el) this.close(); });
    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && this.isOpen) { e.stopPropagation(); e.preventDefault(); this.close(); }
    }, true);
    this.pre.addEventListener("scroll", () => {
      this.follow = this.pre.scrollTop + this.pre.clientHeight >= this.pre.scrollHeight - 20;
    });
  }

  get isOpen(): boolean {
    return this.el.isConnected;
  }

  async open(page: Page = this.page): Promise<void> {
    this.page = page;
    if (!this.isOpen) document.body.append(this.el);
    this.follow = true;
    await this.refresh();
    clearInterval(this.timer);
    this.timer = window.setInterval(() => void this.poll(), 1000);
  }

  close(): void {
    clearInterval(this.timer);
    this.el.remove();
  }

  private async poll(): Promise<void> {
    if (!this.isOpen) return clearInterval(this.timer);
    if (this.page === "crashes") return;
    const k = this.page;
    const r = await api.logRead(k, this.offset[k]);
    if (r.offset < this.offset[k]) this.text[k] = ""; // Datei gewechselt (.1)
    this.offset[k] = r.offset;
    if (!r.text) return;
    const lines = (this.text[k] + r.text).split("\n");
    this.text[k] = lines.slice(-MAX_LINES).join("\n");
    this.renderText();
  }

  private async refresh(): Promise<void> {
    if (this.page === "crashes") {
      this.crashes = await api.logCrashes();
      if (this.crashes.some((c) => !c.seen)) {
        await api.logCrashesSeen();
        this.onCrashesSeen();
      }
    } else {
      await this.poll();
    }
    this.render();
  }

  /** Zeilen mit Stufe; Folgezeilen (eingerückt) gehören zur Zeile davor */
  private entries(): Array<{ level: string; text: string }> {
    const out: Array<{ level: string; text: string }> = [];
    for (const line of this.text[this.page as "app" | "mcp"].split("\n")) {
      if (!line) continue;
      const m = /^\S+ \S+ (ERROR|WARN|INFO|DEBUG|TRACE)\s/.exec(line);
      if (m || !out.length) out.push({ level: m?.[1] ?? "INFO", text: line });
      else out[out.length - 1].text += "\n" + line;
    }
    const keep = (l: string) => this.filter === "all" || l === "ERROR" || (this.filter === "warn" && l === "WARN");
    return out.filter((e) => keep(e.level));
  }

  private renderText(): void {
    if (this.page === "crashes") return;
    const list = this.entries();
    this.pre.replaceChildren(...(list.length
      ? list.map((e) => h("span", { class: `log-line log-${e.level.toLowerCase()}` }, e.text + "\n"))
      : [h("span", { class: "hint" }, t("logs.empty"))]));
    if (this.follow) this.pre.scrollTop = this.pre.scrollHeight;
  }

  private visibleText(): string {
    if (this.page === "crashes") return this.crashes.map((c) => `--- ${c.name} ---\n${c.text}`).join("\n");
    return this.entries().map((e) => e.text).join("\n");
  }

  private async copy(): Promise<void> {
    try {
      await navigator.clipboard.writeText(this.visibleText());
      this.message = t("logs.copied");
    } catch (e) {
      this.message = String(e);
    }
    this.render();
  }

  private async report(): Promise<void> {
    try {
      const r = await api.logReport();
      this.reportPath = r.path;
      this.message = t("logs.reportSaved", { path: r.path });
    } catch (e) {
      this.message = String(e);
    }
    this.render();
  }

  private async github(): Promise<void> {
    const version = await api.appVersion().catch(() => "?");
    const file = this.reportPath.split(/[\\/]/).pop() ?? "";
    const body = t("logs.issueBody", { version, file: file || t("logs.issueNoFile") });
    await api.openUrl(`${ISSUES}?title=${encodeURIComponent(t("logs.issueTitle"))}&body=${encodeURIComponent(body)}`);
  }

  /** Idee oder neue Funktion vorschlagen: neue Meldung mit Vorlage (Markierung „enhancement“) */
  private async idea(): Promise<void> {
    const version = await api.appVersion().catch(() => "?");
    const body = t("logs.ideaBody", { version });
    await api.openUrl(`${ISSUES}?labels=enhancement&title=${encodeURIComponent(t("logs.ideaTitle"))}&body=${encodeURIComponent(body)}`);
  }

  render(): void {
    if (!this.isOpen) return;
    const tab = (p: Page, label: string) => h("button", {
      class: p === this.page ? "rtab active" : "rtab",
      onclick: () => { this.page = p; this.message = ""; void this.refresh(); },
    }, label);
    const unseen = this.crashes.filter((c) => !c.seen).length;
    const filter = h("select", { title: t("logs.filter") },
      ...(["all", "warn", "error"] as Filter[]).map((f) => h("option", { value: f, selected: f === this.filter }, t(`logs.filter_${f}`))));
    filter.addEventListener("change", () => { this.filter = filter.value as Filter; this.renderText(); });
    const body = this.page === "crashes"
      ? h("div", { class: "logs-crashes" }, ...(this.crashes.length
        ? this.crashes.map((c) => h("details", { open: this.crashes[0] === c }, h("summary", {}, c.name), h("pre", { class: "logs-text small" }, c.text)))
        : [h("p", { class: "hint" }, t("logs.noCrashes"))]))
      : this.pre;
    this.el.replaceChildren(h("div", { class: "logs-window" },
      h("div", { class: "logs-head" },
        h("strong", {}, t("logs.title")),
        tab("app", t("logs.app")), tab("mcp", t("logs.mcp")),
        tab("crashes", unseen ? `${t("logs.crashes")} (${unseen})` : `${t("logs.crashes")} (${this.crashes.length || "–"})`),
        h("span", { class: "spacer" }),
        this.page === "crashes" ? "" : filter,
        h("button", { class: "logs-close", title: t("logs.close"), onclick: () => this.close() }, "×")),
      body,
      h("div", { class: "logs-foot" },
        h("button", { onclick: () => void this.copy() }, t("logs.copy")),
        h("button", { onclick: async () => api.openPath(await api.logDir()) }, t("logs.openDir")),
        h("span", { class: "spacer" }),
        h("button", { title: t("logs.reportHint"), onclick: () => void this.report() }, t("logs.report")),
        h("button", { title: t("logs.githubHint"), onclick: () => void this.github() }, t("logs.github")),
        h("button", { title: t("logs.ideaHint"), onclick: () => void this.idea() }, t("logs.idea"))),
      this.message ? h("div", { class: "hint small logs-msg" }, this.message) : "",
    ));
    this.renderText();
  }

  /** Beim Start: ungesehene Absturzberichte? */
  async unseenCrashes(): Promise<number> {
    this.crashes = await api.logCrashes().catch(() => []);
    return this.crashes.filter((c) => !c.seen).length;
  }
}
