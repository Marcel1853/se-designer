// Einstellungen: Sprache (sofort, ohne Neustart) und Pfade.
import { lodSetting } from "../viewport/lod";
import { cockpitHintSetting } from "../editor/cockpit-hint";
import { overwriteSetting } from "../editor/overwrite";
import { mcpBox } from "./settings-mcp";
import { ask, open } from "@tauri-apps/plugin-dialog";
import { api } from "../api";
import type { DlcRow, DlcSuggestion, EffectivePaths, Settings, UpdateInfo } from "../api";
import { clear, h } from "../dom";
import { fmtUnit, lang, t } from "../i18n";

export class SettingsPanel {
  readonly el = h("section", { class: "panel settings" });
  private settings: Settings | null = null;
  /** Version und Update (0.21) */
  private version = "";
  private update: UpdateInfo | null = null;
  private updateMsg = "";
  private updateBusy = false;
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
      // fester Aufbau je Eintrag: Name oben, Blockzahl und Fundstelle klein darunter (keine springenden Zeilen)
      list.append(h("label", { class: "check dlc-item" }, c,
        h("span", { class: "dlc-text" }, h("span", {}, d.name[l]),
          h("span", { class: "hint small" }, t("settings.dlcBlocks", { count: d.blockCount }), ev ? h("span", { class: "ok" }, ` · ${ev}`) : ""))));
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

    // Abschnitte als Karten im Raster (nutzt die ganze Breite; DLCs und Pfade über die volle Breite)
    const card = (title: string, wide: boolean, ...c: Array<Node | string | null>) =>
      h("div", { class: wide ? "set-card wide" : "set-card" }, h("h3", {}, title), ...c);
    this.el.append(h("div", { class: "set-grid" },
      card(t("settings.language"), false, h("div", { class: "field" }, langSel),
        h("h3", {}, t("settings.sessionTitle")), this.sessionBox(s),
        h("h3", {}, t("settings.mcp.title")), mcpBox(s, this.onSave),
        h("h3", {}, t("settings.updateTitle")), this.updateBox(s), lodSetting(), cockpitHintSetting(), overwriteSetting()),
      card(t("settings.paths"), false,
        h("p", { class: "hint" }, t("settings.pathsIntro")),
        field(t("settings.gameData"), gameInput, chooser(gameInput, false), detectedText(p.detected.gameData)),
        field(t("settings.workshop"), wsInput, chooser(wsInput, true), detectedText(p.detected.workshop)),
        field(t("settings.blueprints"), bpInput, chooser(bpInput, true), detectedText(p.detected.blueprints)),
        h("div", { class: "hint small" }, `${t("settings.libraries")}: `, h("span", { class: "mono" }, p.detected.libraries.join(", ") || "–")),
        h("p", { class: "hint small" }, t("app.windowsUntested")),
        h("div", { class: "row" }, save, this.message ? h("span", { class: "ok" }, this.message) : null)),
      card(t("settings.removeTitle"), false, this.removeBox()),
      card(t("settings.dlcs"), true, this.renderDlcs(s)),
    ));
  }

  /** Ergebnis der Update-Prüfung übernehmen (auch von der Prüfung beim Start) */
  setUpdate(info: UpdateInfo | null, message = ""): void {
    this.update = info;
    this.updateMsg = message;
    this.render();
  }

  /** Version, Prüfung auf GitHub, Installieren */
  /** Beim Start: nichts, letzte Blaupause öffnen oder mit Verlauf und ungespeicherten Änderungen */
  private sessionBox(s: Settings): HTMLElement {
    const sel = h("select", {});
    for (const v of ["full", "open", "off"]) sel.append(h("option", { value: v, selected: (s.restoreSession ?? "full") === v }, t(`settings.session.${v}`)));
    sel.addEventListener("change", () => { s.restoreSession = sel.value as Settings["restoreSession"]; void this.onSave(s); });
    return h("div", { class: "field" }, sel, h("p", { class: "hint small" }, t("settings.sessionHint")));
  }

  private updateBox(s: Settings): HTMLElement {
    if (!this.version) void api.appVersion().then((v) => { this.version = v; this.render(); });
    const box = h("div", { class: "update-box" }, h("p", {}, t("settings.version", { v: this.version || "…" })));
    const check = h("button", { disabled: this.updateBusy }, t("settings.updateCheck"));
    check.addEventListener("click", async () => {
      this.updateBusy = true; this.render();
      try { this.update = await api.checkUpdate(); this.updateMsg = ""; } catch (e) { this.updateMsg = t("settings.updateError", { error: String(e) }); }
      this.updateBusy = false; this.render();
    });
    box.append(h("div", { class: "row" }, check));
    const u = this.update;
    if (u && !u.newer) box.append(h("p", { class: "ok small" }, t("settings.updateNone", { v: u.current })));
    if (u?.newer) {
      const install = h("button", { class: "primary", disabled: this.updateBusy || !u.assetUrl }, t(`settings.updateInstall.${u.kind}`, { v: u.latest }));
      install.addEventListener("click", async () => {
        this.updateBusy = true; this.updateMsg = t("settings.updateLoading"); this.render();
        try {
          const r = await api.installUpdate(u.assetUrl!, u.assetName!);
          this.updateMsg = r === "restart" ? "" : t("settings.updateOpened", { path: r });
        } catch (e) { this.updateMsg = t("settings.updateError", { error: String(e) }); }
        this.updateBusy = false; this.render();
      });
      box.append(h("p", { class: "warn" }, t("settings.updateAvailable", { v: u.latest, current: u.current })),
        h("div", { class: "row" }, install, h("button", { onclick: () => void api.openPath(u.page) }, t("settings.updateNotes"))),
        u.assetUrl ? "" : h("p", { class: "hint small" }, t("settings.updateNoAsset")),
        u.kind === "deb" || u.kind === "rpm" ? h("p", { class: "hint small" }, t("settings.updatePackageHint")) : "");
    }
    if (this.updateMsg) box.append(h("p", { class: "hint small" }, this.updateMsg));
    const auto = h("input", { type: "checkbox", checked: s.checkUpdates !== false });
    auto.addEventListener("change", () => { s.checkUpdates = auto.checked; void this.onSave(s); });
    box.append(h("label", { class: "check" }, auto, t("settings.updateAuto")), h("p", { class: "hint small" }, t("settings.updatePrivacy")));
    return box;
  }

  /** SE Designer vollständig entfernen (0.21): eigene Ordner zeigen und nach Rückfrage löschen, dann beenden */
  private removeBox(): HTMLElement {
    const box = h("div", { class: "remove-box" }, h("p", { class: "hint" }, t("settings.removeIntro")));
    const list = h("div", { class: "hint small mono" }, "…");
    box.append(list);
    void api.appDataDirs().then((dirs) => {
      list.replaceChildren(...(dirs.length ? dirs.map((d) => h("div", {}, `${d.path} (${fmtUnit(d.bytes / 1048576, "MB", 1)})`)) : [t("settings.removeNothing")]));
    });
    const btn = h("button", { class: "danger" }, t("settings.removeButton"));
    btn.addEventListener("click", async () => {
      if (!(await ask(t("settings.removeAsk"), { title: t("app.title"), kind: "warning" }))) return;
      await api.removeAppData();
    });
    box.append(h("div", { class: "row" }, btn), h("p", { class: "hint small" }, t("settings.removeAfter")));
    return box;
  }
}
