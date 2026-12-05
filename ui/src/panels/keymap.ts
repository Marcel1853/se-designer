// Reiter „Tastenbelegung“ (Phase 36): Maus (Verschieben/Zoomen, Alt + links) und alle Aktionen des Editors mit bis zu
// zwei Belegungen. „Ändern“ = auf eine Belegung klicken und die neue Taste drücken; Doppelbelegungen sind rot.
import { ask } from "@tauri-apps/plugin-dialog";
import { h } from "../dom";
import { t } from "../i18n";
import {
  ACTIONS, comboOf, conflicts, FIXED, GROUPS, isDefault, keyLabel, keysOf, label, modLabel, mouse, resetAll, setKeys,
  setMouse,
} from "../keymap";

export class KeymapPanel {
  readonly el = h("section", { class: "panel settings keymap" });
  /** gerade aufgenommene Belegung: Aktion und Platz (0/1) */
  private capture: { id: string; slot: number } | null = null;

  constructor() {
    window.addEventListener("keydown", (e) => this.onKey(e), true);
  }

  private onKey(e: KeyboardEvent): void {
    if (!this.capture || !this.el.isConnected) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") { this.capture = null; this.render(); return; }
    const combo = comboOf(e);
    if (!combo) return; // nur Zusatztaste: weiter warten
    const { id, slot } = this.capture;
    const keys = [...keysOf(id)];
    keys[slot] = combo;
    this.capture = null;
    setKeys(id, keys.filter((k, i) => k && keys.indexOf(k) === i));
    this.render();
  }

  private slot(id: string, i: number): HTMLElement {
    const key = keysOf(id)[i];
    if (this.capture?.id === id && this.capture.slot === i) return h("span", { class: "key-slot capturing" }, t("keymap.press"));
    const other = key ? conflicts(id, key) : [];
    const btn = h("button", {
      class: `key-slot${other.length ? " conflict" : ""}`,
      title: other.length ? t("keymap.conflict", { names: other.map((o) => t(`keymap.actions.${o.id}`)).join(", ") }) : t("keymap.change"),
      onclick: () => { this.capture = { id, slot: Math.min(i, keysOf(id).length) }; this.render(); },
    }, key ? keyLabel(key) : "+");
    if (!key) return btn;
    const clear = h("button", {
      class: "key-clear", title: t("keymap.clear"),
      onclick: () => { setKeys(id, keysOf(id).filter((_, j) => j !== i)); this.render(); },
    }, "×");
    return h("span", { class: "key-cell" }, btn, clear);
  }

  private mouseCard(): HTMLElement {
    const m = mouse();
    const radio = (v: "Shift" | "Ctrl") => {
      const r = h("input", { type: "radio", name: "pan-mod", checked: m.pan === v });
      r.addEventListener("change", () => { setMouse({ pan: v }); this.render(); });
      return h("label", { class: "check" }, r, ` ${modLabel(v)}`);
    };
    const alt = h("input", { type: "checkbox", checked: m.altEmulate });
    alt.addEventListener("change", () => { setMouse({ altEmulate: alt.checked }); this.render(); });
    const zoom = m.pan === "Shift" ? "Ctrl" : "Shift";
    return h("div", { class: "set-card" },
      h("h3", {}, t("keymap.mouse")),
      h("p", { class: "hint" }, t("keymap.mouseRotate")),
      h("div", { class: "row" }, h("span", {}, t("keymap.panWith")), radio("Shift"), radio("Ctrl")),
      h("p", { class: "hint" }, t("keymap.zoomInfo", { key: modLabel(zoom) })),
      h("label", { class: "check" }, alt, ` ${t("keymap.altEmulate")}`),
      h("p", { class: "hint small" }, t("keymap.mouseButtons")),
    );
  }

  render(): void {
    const groups = GROUPS.map((g) => h("div", { class: "set-card" },
      h("h3", {}, t(`keymap.groups.${g}`)),
      h("table", { class: "keymap-table" }, ...ACTIONS.filter((a) => a.group === g).map((a) => h("tr", {},
        h("td", {}, t(`keymap.actions.${a.id}`)),
        h("td", {}, this.slot(a.id, 0)),
        h("td", {}, keysOf(a.id).length ? this.slot(a.id, 1) : ""),
        h("td", {}, isDefault(a.id) ? "" : h("button", {
          class: "key-reset", title: t("keymap.reset"),
          onclick: () => { setKeys(a.id, ACTIONS.find((x) => x.id === a.id)!.keys); this.render(); },
        }, "↺")),
      ))),
    ));
    const fixed = h("div", { class: "set-card" },
      h("h3", {}, t("keymap.fixedTitle")),
      h("ul", { class: "hint" }, ...FIXED.map((f) => h("li", {}, t(`keymap.fixed.${f}`)))),
    );
    const resetBtn = h("button", {
      onclick: async () => {
        if (await ask(t("keymap.resetAllConfirm"), { title: t("tabs.keymap"), kind: "warning" })) { resetAll(); this.render(); }
      },
    }, t("keymap.resetAll"));
    this.el.replaceChildren(
      h("div", { class: "row keymap-head" }, h("p", { class: "hint" }, t("keymap.intro")), resetBtn),
      h("div", { class: "set-grid" }, this.mouseCard(), ...groups, fixed),
    );
  }
}

/** Übersicht der Tasten für die Seitenleiste des Editors (folgt der Belegung) */
export function keysHelp(): string {
  const m = mouse();
  const zoom = m.pan === "Shift" ? "Ctrl" : "Shift";
  const lines = [
    t("keymap.helpMouse", { pan: modLabel(m.pan), zoom: modLabel(zoom) }),
    m.altEmulate ? t("keymap.helpAlt") : "",
    t("keymap.mouseButtons"),
  ].filter(Boolean);
  for (const g of GROUPS) {
    lines.push("", t(`keymap.groups.${g}`));
    for (const a of ACTIONS.filter((x) => x.group === g)) if (keysOf(a.id).length) lines.push(`${label(a.id)}: ${t(`keymap.actions.${a.id}`)}`);
  }
  lines.push("", t("keymap.fixedTitle"), ...FIXED.map((f) => t(`keymap.fixed.${f}`)));
  return lines.join("\n");
}
