// Fahrtrichtung und Hauptcockpit (Phase 39): holt den Bezug „vorne“ aus dem Kern, zeigt ihn als Pfeil und weist darauf
// hin, wenn Cockpits in verschiedene Richtungen schauen und keins Hauptcockpit ist. Im Hinweis lässt sich das
// Hauptcockpit festlegen; „Nicht mehr zeigen“ schaltet ihn ab (auch in den Einstellungen).
import { api, type EditResponse, type OpenedBlueprint, type PhysicsReference } from "../api";
import { h } from "../dom";
import { t } from "../i18n";
import { getPref, setPref } from "./view-prefs";
import type { Viewport } from "../viewport/scene";

const HINT_KEY = "se-cockpit-hint";
const ARROW_KEY = "se-heading";
const CHANGED = "se-cockpit-hint-changed";

const stored = (key: string) => getPref(key) !== "0";
const store = (key: string, on: boolean) => setPref(key, on ? "1" : "0");

export function cockpitHintEnabled(): boolean {
  return stored(HINT_KEY);
}

/** Häkchen der Einstellungsseite (zuletzt gebaut; die Seite hängt nicht immer im DOM) */
let settingBox: HTMLInputElement | null = null;

export function setCockpitHint(on: boolean): void {
  store(HINT_KEY, on);
  if (settingBox) settingBox.checked = on;
  window.dispatchEvent(new Event(CHANGED));
}

/** Schalter für die Einstellungen */
export function cockpitHintSetting(): HTMLElement {
  const cb = h("input", { type: "checkbox", checked: cockpitHintEnabled() });
  cb.addEventListener("change", () => setCockpitHint(cb.checked));
  settingBox = cb;
  return h("div", { class: "field" }, h("label", { class: "check" }, cb, t("cockpitHint.setting")), h("div", { class: "hint small" }, t("cockpitHint.settingHint")));
}

/** Richtung (Achsen von Grid 0) als Wort */
function dirName(f: [number, number, number]): string {
  const k = f.map(Math.abs);
  const i = k.indexOf(Math.max(...k));
  const name = [["left", "right"], ["down", "up"], ["front", "back"]][i][f[i] > 0 ? 1 : 0];
  return t(`cockpitHint.dir.${name}`);
}

export interface CockpitHintCtx {
  viewport: Viewport;
  /** Pfad der offenen Blaupause (Schließen gilt bis zur nächsten) */
  path: () => string | null;
  apply: (r: EditResponse, select: Array<[number, number]>) => void;
  focus: (grid: number, block: number) => void;
  status: (msg: string, kind: "hint" | "error") => void;
  describeError: (raw: string) => string;
}

export class CockpitHint {
  readonly el = h("div", { class: "cockpit-hint" });
  private ref: PhysicsReference | null = null;
  private closedFor: string | null = null;
  private pick = 0;

  constructor(private ctx: CockpitHintCtx) {
    ctx.viewport.el.append(this.el);
    ctx.viewport.heading.setEnabled(stored(ARROW_KEY));
    window.addEventListener(CHANGED, () => this.render());
  }

  get arrowEnabled(): boolean {
    return this.ctx.viewport.heading.enabled;
  }

  toggleArrow(): void {
    const on = !this.arrowEnabled;
    this.ctx.viewport.heading.setEnabled(on);
    store(ARROW_KEY, on);
  }

  /** Nach Öffnen und jeder Änderung der Blaupause */
  refresh(bp: OpenedBlueprint | null): void {
    this.ref = bp?.reference ?? null;
    const r = this.ref;
    const chosen = r?.chosen != null ? r.cockpits[r.chosen] : null;
    this.ctx.viewport.setHeading(r ? {
      forward: r.forward,
      title: t("cockpitHint.front"),
      caption: chosen ? chosen.name : t("cockpitHint.gridAxis"),
    } : null);
    this.pick = r?.chosen ?? 0;
    if (this.closedFor !== null && this.closedFor !== this.ctx.path()) this.closedFor = null;
    this.render();
  }

  private async setMain(): Promise<void> {
    const c = this.ref?.cockpits[this.pick];
    if (!c) return;
    try {
      this.ctx.apply(await api.setMainCockpit(c.grid, c.block), [[c.grid, c.block]]);
      this.ctx.status(t("cockpitHint.done", { name: c.name }), "hint");
    } catch (e) {
      this.ctx.status(this.ctx.describeError(String(e)), "error");
    }
  }

  render(): void {
    const r = this.ref;
    const show = !!r?.ambiguous && r.chosen != null && cockpitHintEnabled() && this.closedFor !== this.ctx.path();
    if (!show) {
      this.el.replaceChildren();
      this.el.hidden = true;
      return;
    }
    this.el.hidden = false;
    const chosen = r.cockpits[r.chosen!];
    const sel = h("select", { title: t("cockpitHint.pick") },
      ...r.cockpits.map((c, i) => h("option", { value: String(i), selected: i === this.pick }, `${c.name} – ${dirName(c.forward)}`)));
    sel.addEventListener("change", () => { this.pick = Number(sel.value); });
    this.el.replaceChildren(
      h("div", { class: "cockpit-hint-head" },
        h("strong", {}, t("cockpitHint.title")),
        h("button", { class: "cockpit-hint-close", title: t("cockpitHint.close"), onclick: () => { this.closedFor = this.ctx.path(); this.render(); } }, "×")),
      h("p", {}, t("cockpitHint.text", { n: r.cockpits.length, name: chosen.name, dir: dirName(chosen.forward) })),
      h("div", { class: "row" },
        sel,
        h("button", { title: t("cockpitHint.showHint"), onclick: () => { const c = r.cockpits[this.pick]; if (c) this.ctx.focus(c.grid, c.block); } }, t("cockpitHint.show")),
        h("button", { class: "primary", onclick: () => void this.setMain() }, t("cockpitHint.setMain"))),
      h("button", { class: "link small", onclick: () => setCockpitHint(false) }, t("cockpitHint.never")),
    );
  }
}
