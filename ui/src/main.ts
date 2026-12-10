// Einstieg: Einstellungen laden, Sprache setzen, Bereiche aufbauen, Katalog laden.
import "./style.css";
import "./styles/editor.css";
import "./styles/werkzeuge.css";
import "./styles/werft.css";
import "./styles/keymap.css";
import { hideSplash, showSplash, withLoading } from "./loading";
import { api, type BlueprintEntry, type CatalogView, type Settings } from "./api";
import { h } from "./dom";
import { initI18n, lang, onLanguageChange, setLanguage, t } from "./i18n";
import { BlueprintsPanel } from "./panels/blueprints";
import { EditorPanel } from "./panels/editor";
import { CatalogPanel } from "./panels/catalog";
import { ModsPanel } from "./panels/mods";
import { SettingsPanel } from "./panels/settings";
import { KeymapPanel } from "./panels/keymap";
import { LogsWindow } from "./panels/logs";
import { ask } from "@tauri-apps/plugin-dialog";
import { keymapSettings, loadKeymap, onKeymapChange } from "./keymap";
import { startScrollIndicator } from "./scroll-indicator";
import { startTestMode, testHooks } from "./testing";
import { listen } from "@tauri-apps/api/event";

type Tab = "blueprints" | "editor" | "catalog" | "mods" | "keymap" | "settings";
const TABS: Tab[] = ["blueprints", "editor", "catalog", "mods", "keymap", "settings"];

let settings: Settings;
let tab: Tab = "blueprints";
let catalogView: CatalogView | null = null;

const catalog = new CatalogPanel(() => void reloadCatalog());
// Der Editor fragt das schon beim Aufbau ab – dann sind die Einstellungen noch nicht geladen (Standardwerte)
const editor = new EditorPanel(() => ({
  owned: settings?.ownedDlcs ?? null,
  name: (id) => catalogView?.dlcs.find((d) => d.id === id)?.name[lang()] ?? id,
  lists: { hotbar: settings?.hotbar ?? [], recent: settings?.recentBlocks ?? [] },
  saveLists: (hotbar, recent) => {
    settings.hotbar = hotbar;
    settings.recentBlocks = recent;
    void api.saveSettings(settings);
  },
  freePlacement: settings?.freePlacement ?? false,
  paletteLayout: settings?.paletteLayout ?? null,
  savePaletteLayout: (l) => {
    settings.paletteLayout = l;
    void api.saveSettings(settings);
  },
  setFreePlacement: (v) => {
    settings.freePlacement = v;
    void api.saveSettings(settings);
  },
}));
const blueprints = new BlueprintsPanel(
  async (entry) => {
    if (await editor.open(entry)) {
      blueprints.openedPath = entry.path;
      showTab("editor");
    }
  },
  async (r) => {
    if (await editor.createNew(r)) {
      blueprints.openedPath = null;
      showTab("editor");
    }
  },
  () => settings?.ownedDlcs ?? null,
  (id) => catalogView?.dlcs.find((d) => d.id === id)?.name[lang()] ?? id,
);
editor.onOpenList = () => showTab("blueprints");
testHooks.pick = (key) => editor.pickKey(key);
testHooks.select = (list) => editor.selectBlocks(list);
testHooks.menu = (px, py) => editor.openMenu(px, py);
testHooks.category = (name, key) => editor.testCategory(name, key);
testHooks.resetSides = () => editor.resetSides();
testHooks.blockPos = (g, b) => editor.blockScreenPct(g, b);
testHooks.handlePos = (axis) => editor.moveHandleScreenPct(axis);
testHooks.resetSections = () => editor.resetSections();
testHooks.open = async (path) => {
  showTab("editor");
  await editor.open({ path, name: path.split(/[\\/]/).slice(-2, -1)[0] ?? path } as BlueprintEntry, true);
};
editor.onSaved = (path) => {
  blueprints.openedPath = path;
  void blueprints.refreshList();
};
const mods = new ModsPanel(async (order) => {
  settings.modOrder = order;
  await api.saveSettings(settings);
  await refreshPathsAndMods();
  showTab("catalog");
  await reloadCatalog();
});
const settingsPanel = new SettingsPanel(
  (language) => {
    settings.language = language;
    void api.saveSettings(settings);
    void setLanguage(language);
  },
  async (s) => {
    // Schnellleiste/Zuletzt/Tastenbelegung kommen aus Editor bzw. eigenem Reiter, nicht aus dem (älteren) Stand der
    // Einstellungsseite
    settings = { ...s, hotbar: settings.hotbar, recentBlocks: settings.recentBlocks, keymap: keymapSettings() };
    await api.saveSettings(settings);
    await refreshPathsAndMods();
    await blueprints.refreshList();
    await reloadCatalog();
  },
  (owned) => {
    settings.ownedDlcs = owned;
    void api.saveSettings(settings);
    catalog.owned = owned;
    catalog.render();
    editor.catalogChanged();
    editor.render();
  },
);

const keymapPanel = new KeymapPanel();
/** Fenster „Logs“ (Phase 38); Zahl der ungesehenen Absturzberichte für den Punkt am Knopf */
let unseenCrashes = 0;
const logs = new LogsWindow(() => { unseenCrashes = 0; renderShell(); });

const tabsBar = h("nav", { class: "tabs" });
const main = h("main", {});

function renderShell(): void {
  document.title = t("app.title");
  tabsBar.replaceChildren(
    h("span", { class: "brand" }, t("app.title")),
    ...TABS.map((id) => h("button", { class: id === tab ? "tab active" : "tab", onclick: () => showTab(id) }, t(`tabs.${id}`))),
    newVersion ? h("button", { class: "update-badge", title: t("settings.updateTitle"), onclick: () => showTab("settings") }, t("settings.updateBadge", { v: newVersion })) : "",
    h("button", { class: `logs-btn${newVersion ? "" : " push"}`, title: t("logs.buttonHint"), onclick: () => void logs.open(unseenCrashes ? "crashes" : undefined) },
      t("logs.button"), unseenCrashes ? h("span", { class: "logs-dot" }, String(unseenCrashes)) : ""),
  );
}

/** Neuere Version auf GitHub (Prüfung beim Start), für den Hinweis oben */
let newVersion: string | null = null;

function showTab(id: Tab): void {
  tab = id;
  renderShell();
  main.replaceChildren({ blueprints: blueprints.el, editor: editor.el, catalog: catalog.el, mods: mods.el, keymap: keymapPanel.el, settings: settingsPanel.el }[id]);
  if (id === "keymap") keymapPanel.render();
}

async function reloadCatalog(): Promise<void> {
  catalog.setLoading();
  try {
    catalogView = await withLoading(t("loading.catalog"), api.loadCatalog());
    catalog.owned = settings.ownedDlcs;
    catalog.setView(catalogView);
    editor.catalog = catalogView;
    editor.catalogChanged();
    settingsPanel.setDlcs(catalogView.dlcs, await api.suggestDlcs());
    await editor.refreshOpened();
  } catch (e) {
    catalog.setError(String(e));
  }
}

async function refreshPathsAndMods(): Promise<void> {
  const [paths, modRows, worlds] = await Promise.all([api.getPaths(), api.getMods(), api.getWorlds()]);
  settingsPanel.set(settings, paths);
  mods.setMods(modRows, settings.modOrder, worlds);
}

// Fehler der Oberfläche ins Programm-Log (Phase 38)
window.addEventListener("error", (e) => void api.logUi("error", `${e.message} (${e.filename}:${e.lineno})`).catch(() => {}));
window.addEventListener("unhandledrejection", (e) => {
  const r = e.reason as { stack?: string } | string;
  void api.logUi("error", typeof r === "string" ? r : r?.stack ?? String(r)).catch(() => {});
});

async function start(): Promise<void> {
  settings = await api.getSettings();
  await initI18n(settings.language);
  loadKeymap(settings.keymap as never);
  // Tastenbelegung geändert: speichern, Hinweise im Editor neu zeichnen
  onKeymapChange(() => {
    settings.keymap = keymapSettings();
    void api.saveSettings(settings);
    editor.render();
  });
  document.documentElement.lang = lang();
  // Startbild deckt den Aufbau ab, bis Mods, Blaupausen und Spieldaten geladen sind
  showSplash("SE Designer");
  document.body.append(h("header", {}, tabsBar), main);
  onLanguageChange(() => {
    renderShell();
    catalog.render();
    blueprints.render();
    editor.languageChanged();
    mods.render();
    settingsPanel.render();
    keymapPanel.render();
    logs.render();
  });
  showTab("blueprints");
  try {
    await withLoading(t("loading.mods"), refreshPathsAndMods());
    await Promise.all([withLoading(t("loading.blueprints"), blueprints.refreshList()), reloadCatalog()]);
    // letzten Arbeitsstand wiederherstellen (Einstellung „Beim Start“)
    const restored = await withLoading(t("loading.session"), editor.restoreSession());
    if (restored) {
      blueprints.openedPath = restored.path;
      showTab("editor");
    }
  } finally {
    hideSplash(); // auch bei Fehlern, sonst bliebe das Startbild stehen
  }
  // Änderungen einer KI über den MCP-Server sofort zeigen
  void listen<string>("mcp-change", async (e) => {
    const bp = await editor.mcpChanged(e.payload);
    if (bp && e.payload === "opened") {
      blueprints.openedPath = bp.path;
      showTab("editor");
    }
  });
  startScrollIndicator();
  await startTestMode();
  // Absturz beim letzten Mal? Punkt am Knopf „Logs“ und (außer im Testmodus) Hinweis mit Bericht
  void logs.unseenCrashes().then(async (n) => {
    unseenCrashes = n;
    renderShell();
    if (n && !testHooks.active && (await ask(t("logs.crashNotice"), { title: t("app.title"), kind: "warning", okLabel: t("logs.crashShow") }))) {
      void logs.open("crashes");
    }
  });
  // Update-Prüfung beim Start (abschaltbar, nicht im Testmodus): Hinweis oben, Einzelheiten unter Einstellungen
  if (settings.checkUpdates !== false && !testHooks.active) {
    void api.checkUpdate().then((u) => {
      settingsPanel.setUpdate(u);
      if (!u.newer) return;
      newVersion = u.latest;
      renderShell();
    }).catch(() => { /* offline: still */ });
  }
}

void start();
