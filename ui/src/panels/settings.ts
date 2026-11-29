// Einstellungen: Sprache (sofort, ohne Neustart) und Pfade.
import { open } from "@tauri-apps/plugin-dialog";
import type { DlcRow, DlcSuggestion, EffectivePaths, Settings } from "../api";
import { clear, h } from "../dom";
import { lang, t } from "../i18n";

export class SettingsPanel {
  readonly el = h("section", { class: "panel settings" });
  private settings: Settings | null = null;
  private paths: EffectivePaths | null = null;
  private message = "";
  private dlcs: DlcRow[] = [];
  private suggestion: DlcSuggestion = {};

  constructor(
    private onLanguage: (language: string | null) => void,
    private onSave: (settings: Settings) => Promise<void>,
    private onDlcs: (owned: string[] | null) => void,
  ) {}

  setDlcs(dlcs: DlcRow[], suggestion: DlcSuggestion): void {
    this.dlcs = dlcs;
    this.suggestion = suggestion;
    this.render();
  }

  private renderDlcs(s: Settings): HTMLElement {
    const box = h("div", { class: "dlc-settings" });
    const set = (owned: string[] | null) => {
      s.ownedDlcs = owned;
      this.onDlcs(owned);
      this.render();
    };
    const evidence = (id: string) => (this.suggestion[id] ?? [])
      .map((e) => e.kind === "steamDepot" ? t("settings.evidenceDepot") : t("settings.evidenceBlueprint", { name: e.name }))
      .filter((v, i, a) => a.indexOf(v) === i)
      .join(", ");
    const l = lang();
    const list = h("div", { class: "dlc-list" });
    for (const d of this.dlcs) {
      const c = h("input", { type: "checkbox", checked: !!s.ownedDlcs?.includes(d.id) });
      c.addEventListener("change", () => {
        const owned = new Set(s.ownedDlcs ?? []);
        if (c.checked) owned.add(d.id); else owned.delete(d.id);
        set(this.dlcs.map((x) => x.id).filter((id) => owned.has(id)));
      });
      const ev = evidence(d.id);
      list.append(h("label", { class: "check" }, c,
        h("span", {}, d.name[l],
          h("span", { class: "hint small" }, ` · ${t("settings.dlcBlocks", { count: d.blockCount })}`),
          ev ? h("span", { class: "ok small" }, ` · ${ev}`) : "")));
    }
    const suggested = this.dlcs.map((d) => d.id).filter((id) => this.suggestion[id]);
    box.append(
      h("p", { class: "hint" }, t("settings.dlcIntro")),
      s.ownedDlcs === null ? h("p", { class: "warn" }, t("settings.dlcNotSet")) : "",
      h("div", { class: "row" },
        h("button", { class: "primary", onclick: () => set(suggested), title: t("settings.dlcSuggestHint") }, t("settings.dlcSuggest")),
        h("button", { onclick: () => set(this.dlcs.map((d) => d.id)) }, t("settings.dlcAll")),
        h("button", { onclick: () => set([]) }, t("settings.dlcNone")),
      ),
      h("p", { class: "hint small" }, t("settings.dlcSuggestHint")),
      list,
    );
    return box;
  }

  set(settings: Settings, paths: EffectivePaths): void {
    this.settings = structuredClone(settings);
    this.paths = paths;
    this.render();
  }

  render(): void {
    clear(this.el);
    const s = this.settings;
    const p = this.paths;
    if (!s || !p) return;

    const langSel = h("select", {});
    for (const [v, label] of [["", t("settings.languageSystem")], ["de", "Deutsch"], ["en", "English"]]) {
      langSel.append(h("option", { value: v, selected: (s.language ?? "") === v }, label));
    }
    langSel.addEventListener("change", () => {
      s.language = langSel.value || null;
      this.onLanguage(s.language);
    });

    const detectedText = (v: string | string[] | null) => {
      const list = Array.isArray(v) ? v : v ? [v] : [];
      return t("settings.detected", { value: list.length ? list.join(", ") : t("settings.notDetected") });
    };

    const gameInput = h("input", { type: "text", class: "mono", value: s.gameDataDir ?? "", placeholder: p.detected.gameData ?? "" });
    const multi = (value: string[] | null, placeholder: string[]) =>
      h("textarea", { class: "mono", rows: 3, placeholder: placeholder.join("\n") }, (value ?? []).join("\n"));
    const wsInput = multi(s.workshopDirs, p.detected.workshop);
    const bpInput = multi(s.blueprintDirs, p.detected.blueprints);
    const chooser = (target: HTMLInputElement | HTMLTextAreaElement, append: boolean) =>
      h("button", {
        onclick: async () => {
          const dir = await open({ directory: true, multiple: false });
          if (typeof dir !== "string") return;
          target.value = append && target.value.trim() ? `${target.value.trim()}\n${dir}` : dir;
        },
      }, t("settings.choose"));

    const lines = (v: string) => v.split("\n").map((x) => x.trim()).filter(Boolean);
    const save = h("button", {
      class: "primary",
      onclick: async () => {
        s.gameDataDir = gameInput.value.trim() || null;
        const ws = lines(wsInput.value);
        const bp = lines(bpInput.value);
        s.workshopDirs = ws.length ? ws : null;
        s.blueprintDirs = bp.length ? bp : null;
        await this.onSave(s);
        this.message = t("settings.saved");
        this.render();
      },
    }, t("settings.save"));

    const field = (label: string, input: HTMLElement, button: HTMLElement, hint: string) =>
      h("div", { class: "field" }, h("label", {}, label), h("div", { class: "row" }, input, button), h("div", { class: "hint small mono" }, hint));

    this.el.append(
      h("h3", {}, t("settings.language")),
      h("div", { class: "field" }, langSel),
      h("h3", {}, t("settings.dlcs")),
      this.renderDlcs(s),
      h("h3", {}, t("settings.paths")),
      h("p", { class: "hint" }, t("settings.pathsIntro")),
      field(t("settings.gameData"), gameInput, chooser(gameInput, false), detectedText(p.detected.gameData)),
      field(t("settings.workshop"), wsInput, chooser(wsInput, true), detectedText(p.detected.workshop)),
      field(t("settings.blueprints"), bpInput, chooser(bpInput, true), detectedText(p.detected.blueprints)),
      h("div", { class: "hint small" }, `${t("settings.libraries")}: `, h("span", { class: "mono" }, p.detected.libraries.join(", ") || "–")),
      h("p", { class: "hint small" }, t("app.windowsUntested")),
      h("div", { class: "row" }, save, this.message ? h("span", { class: "ok" }, this.message) : null),
    );
  }
}
