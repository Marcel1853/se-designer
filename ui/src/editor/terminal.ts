// Terminal-Einstellungen (Phase 10/17): Ein/Aus, Schub-Override, Radaufhängung, LCD-Panel als Sonderansicht, dazu
// alle übrigen Einstellungen aus der Tabelle des Kerns (Lampen, Farben, Winkel, Projektor …) – für einen oder mehrere
// Blöcke. ThrustOverride in N (0 … ForceMagnitude, `MyThrust.Init`); Grenzen aus den Blockdefinitionen.
import { api, type BlockSettings, type EditResponse } from "../api";
import { h } from "../dom";
import { fmtNumber, lang, t } from "../i18n";

export interface TerminalContext {
  apply: (r: EditResponse, select: Array<[number, number]>) => void;
  status: (message: string, kind: "ok" | "error" | "hint") => void;
}

/** Eingabefelder je Blocktyp; `targets` = alle Blöcke, die geändert werden (gleicher Typ wie `s`). */
export function terminalBox(ctx: TerminalContext, targets: Array<[number, number]>, s: BlockSettings): HTMLElement | null {
  const v = s.values;
  const type = s.typeId ?? "";
  const byGrid = new Map<number, number[]>();
  for (const [g, b] of targets) { if (!byGrid.has(g)) byGrid.set(g, []); byGrid.get(g)!.push(b); }
  const sel = [...byGrid.entries()];
  const set = async (changes: Array<[string, string]>) => {
    try {
      ctx.apply(await api.setBlockFields(sel, changes), targets);
      ctx.status(t("blockset.saved"), "ok");
    } catch (e) {
      ctx.status(String(e), "error");
    }
  };
  const field = (label: string, c: HTMLElement) => h("label", { class: "phys-field" }, h("span", { class: "hint small" }, label), c);
  const num = (name: string, label: string, def: number, min?: number, max?: number, step = 0.1) => {
    const i = h("input", { type: "number", value: v[name] ?? String(def), step: String(step), ...(min !== undefined ? { min: String(min) } : {}), ...(max !== undefined ? { max: String(max) } : {}) });
    i.addEventListener("change", () => {
      let x = Number(i.value);
      if (!Number.isFinite(x)) return;
      if (min !== undefined) x = Math.max(min, x);
      if (max !== undefined) x = Math.min(max, x);
      void set([[name, String(x)]]);
    });
    return field(label + (min !== undefined && max !== undefined ? ` (${fmtNumber(min, 2)}–${fmtNumber(max, 2)})` : ""), i);
  };
  const parts: HTMLElement[] = [];
  if ("Enabled" in v || targets.length > 1) {
    const cb = h("input", { type: "checkbox", checked: (v.Enabled ?? "true") !== "false" });
    cb.addEventListener("change", () => void set([["Enabled", cb.checked ? "true" : "false"]]));
    parts.push(h("label", { class: "check" }, cb, t("terminal.enabled")));
  }
  if (type === "Thrust" && s.forceMagnitude) {
    const fm = s.forceMagnitude;
    const pct = Math.round((Number(v.ThrustOverride ?? 0) / fm) * 1000) / 10;
    const i = h("input", { type: "number", value: String(pct), min: "0", max: "100", step: "1" });
    i.addEventListener("change", () => {
      const p = Math.min(100, Math.max(0, Number(i.value) || 0));
      void set([["ThrustOverride", p > 0 ? String((p / 100) * fm) : ""]]);
    });
    parts.push(field(t("terminal.thrustOverride"), i), h("p", { class: "hint small" }, t("terminal.thrustNote", { n: fmtNumber(fm / 1000, 0) })));
  }
  if (type === "MotorSuspension" && s.suspension) parts.push(...suspensionFields(v, s.suspension, set, field, num));
  if (type === "TextPanel") {
    const ta = h("textarea", { rows: "4", class: "mono", spellcheck: "false" });
    ta.value = v.PublicDescription ?? "";
    const save = h("button", { onclick: () => void set([["PublicDescription", ta.value]]) }, t("blockset.apply"));
    const ct = h("select", {}, ...["NONE", "TEXT_AND_IMAGE"].map((c) => h("option", { value: c, selected: (v.ContentType ?? "NONE") === c }, t(`terminal.content.${c}`))));
    ct.addEventListener("change", () => void set([["ContentType", ct.value]]));
    parts.push(field(t("terminal.lcdText"), ta), h("div", { class: "row" }, save), num("FontSize", t("terminal.fontSize"), 1, 0.1, 10, 0.1), field(t("terminal.contentType"), ct));
  }
  // Einstellungen mit Umrechnung/Vektor-Bestandteil schreibt der Kern selbst um (Phase 17)
  const setTerm = async (field: string, component: string | null, value: string) => {
    try {
      ctx.apply(await api.setTerminalValue(sel, field, component, value), targets);
      ctx.status(t("blockset.saved"), "ok");
    } catch (e) {
      ctx.status(String(e), "error");
    }
  };
  parts.push(...allSettings(s, type, set, setTerm));
  if (!parts.length) return null;
  return h("div", { class: "bs-script" }, h("div", { class: "phys-head" }, targets.length > 1 ? t("terminal.titleMulti", { count: targets.length }) : t("terminal.title")), ...parts);
}

type Field = (label: string, c: HTMLElement) => HTMLElement;
type Num = (name: string, label: string, def: number, min?: number, max?: number, step?: number) => HTMLElement;

/** Radaufhängung. Standardwerte ohne Eintrag aus `MyObjectBuilder_MotorSuspension` bzw. `MyMotorSuspension.Init`:
 *  Stärke = min(Strength 0,06; StrengthNew 0,1), Leistung = max(Power 0,2; PowerNew 0,6), Reibung 50 %,
 *  Höhe −0,458 m (auf Min/Max begrenzt), Lenkwinkel 0,349 rad, Tempolimit 180 km/h (0–360). Das Terminal zeigt
 *  Stärke, Leistung und Reibung als Wert × 100 (`GetStrengthForTerminal`). */
function suspensionFields(v: Record<string, string>, lim: { minHeight: number; maxHeight: number; maxSteer: number },
  set: (c: Array<[string, string]>) => Promise<void>, field: Field, num: Num): HTMLElement[] {
  const pct = (name: string, label: string, def: number) => {
    const i = h("input", { type: "number", value: String(Math.round(Number(v[name] ?? def) * 1000) / 10), min: "0", max: "100", step: "1" });
    i.addEventListener("change", () => {
      const p = Math.min(100, Math.max(0, Number(i.value) || 0));
      void set([[name, String(p / 100)]]);
    });
    return field(label, i);
  };
  const strength = v.StrengthNew !== undefined ? Number(v.StrengthNew) : 0.06;
  const power = v.PowerNew !== undefined ? Number(v.PowerNew) : 0.6;
  const deg = (r: number) => Math.round((r * 180) / Math.PI * 10) / 10;
  const steer = h("input", { type: "number", value: String(deg(Number(v.MaxSteerAngle ?? 0.349066))), min: "0", max: String(deg(lim.maxSteer)), step: "1" });
  steer.addEventListener("change", () => {
    const d = Math.min(deg(lim.maxSteer), Math.max(0, Number(steer.value) || 0));
    void set([["MaxSteerAngle", String(Math.round(((d * Math.PI) / 180) * 1e6) / 1e6)]]);
  });
  const check = (name: string, label: string) => {
    const cb = h("input", { type: "checkbox", checked: (v[name] ?? "true") !== "false" });
    cb.addEventListener("change", () => void set([[name, cb.checked ? "true" : "false"]]));
    return h("label", { class: "check" }, cb, label);
  };
  const checkOff = (name: string, label: string) => {
    const cb = h("input", { type: "checkbox", checked: v[name] === "true" });
    cb.addEventListener("change", () => void set([[name, cb.checked ? "true" : "false"]]));
    return h("label", { class: "check" }, cb, label);
  };
  const height = Math.min(lim.maxHeight, Math.max(lim.minHeight, Number(v.Height ?? -0.458)));
  return [
    h("div", { class: "phys-head" }, t("terminal.wheel.title")),
    num("Height", t("terminal.wheel.height"), Math.round(height * 1000) / 1000, lim.minHeight, lim.maxHeight, 0.01),
    h("div", { class: "phys-row" },
      pct("StrengthNew", t("terminal.wheel.strength"), strength),
      pct("FrictionNew", t("terminal.wheel.friction"), 0.5)),
    h("div", { class: "phys-row" },
      pct("PowerNew", t("terminal.wheel.power"), power),
      num("SpeedLimit", t("terminal.wheel.speedLimit"), 180, 0, 360, 1)),
    field(t("terminal.wheel.steerAngle", { max: fmtNumber(deg(lim.maxSteer), 1) }), steer),
    check("Propulsion", t("terminal.wheel.propulsion")),
    check("Steering", t("terminal.wheel.steering")),
    checkOff("InvertPropulsion", t("terminal.wheel.invertPropulsion")),
    checkOff("InvertSteer", t("terminal.wheel.invertSteer")),
    check("BrakingEnabled", t("terminal.wheel.braking")),
    check("AirShockEnabled", t("terminal.wheel.airShock")),
    check("IsParkingEnabled", t("terminal.wheel.parking")),
    h("p", { class: "hint small" }, t("terminal.wheel.note")),
  ];
}

/** Namen in Serie: Muster mit {n}, Nummer nach Lage (unten→oben, links→rechts, vorn→hinten) oder Auswahl-Reihenfolge. */
export function renameBox(ctx: TerminalContext, targets: Array<[number, number]>, cellsOf: (g: number, b: number) => number[]): HTMLElement {
  const pattern = h("input", { type: "text", value: `${t("terminal.defaultPattern")} {n}` });
  const start = h("input", { type: "number", value: "1", step: "1" });
  const order = h("select", {}, h("option", { value: "pos" }, t("terminal.orderPos")), h("option", { value: "sel" }, t("terminal.orderSel")));
  const run = async () => {
    const list = [...targets];
    if (order.value === "pos") list.sort((a, b) => { const p = cellsOf(...a), q = cellsOf(...b); return p[1] - q[1] || p[0] - q[0] || p[2] - q[2] || a[0] - b[0]; });
    const s0 = Number(start.value) || 1;
    const items = list.map(([g, b], i) => [g, b, pattern.value.replace(/\{n\}/g, String(s0 + i))] as [number, number, string]);
    try {
      ctx.apply(await api.setBlockNames(items), targets);
      ctx.status(t("terminal.renamed", { count: items.length }), "ok");
    } catch (e) {
      ctx.status(String(e), "error");
    }
  };
  return h("div", { class: "bs-script" },
    h("div", { class: "phys-head" }, t("terminal.renameTitle", { count: targets.length })),
    h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("terminal.pattern")), pattern),
    h("div", { class: "phys-row" },
      h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("terminal.start")), start),
      h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("terminal.order")), order)),
    h("button", { onclick: () => void run() }, t("terminal.renameApply")));
}

/** Felder, die die Sonderansichten oben schon zeigen (je Blocktyp) */
function shownAbove(type: string): Set<string> {
  // DefaultRunArgument steht beim Programmierblock im Skript-Abschnitt
  const f = new Set(["Enabled", "DefaultRunArgument"]);
  if (type === "Thrust") f.add("ThrustOverride");
  if (type === "TextPanel") ["PublicDescription", "FontSize", "ContentType"].forEach((x) => f.add(x));
  if (type === "MotorSuspension") ["Height", "StrengthNew", "FrictionNew", "PowerNew", "SpeedLimit", "MaxSteerAngle", "Propulsion", "Steering", "InvertSteer", "InvertPropulsion", "BrakingEnabled", "AirShockEnabled", "IsParkingEnabled"].forEach((x) => f.add(x));
  return f;
}

/** Alle übrigen Terminal-Einstellungen wie im Spiel (Phase 17): Schalter, Schieber, Auswahl, Text */
function allSettings(s: BlockSettings, type: string, setFields: (c: Array<[string, string]>) => Promise<void>,
  setTerm: (field: string, component: string | null, value: string) => Promise<void>): HTMLElement[] {
  const list = (s.terminal ?? []).filter((x) => !shownAbove(type).has(x.field));
  if (!list.length) return [];
  const l = lang();
  const rows = list.map((x) => {
    // Werte mit Umrechnung oder als Vektor-Bestandteil über den eigenen Befehl, sonst als Feld
    const set = (c: Array<[string, string]>) => (x.custom ? setTerm(x.field, x.component, c[0][1]) : setFields(c));
    const def = x.default;
    const isDefault = x.value === null
      || (x.kind === "color" ? x.value === x.defaultText : def !== null && Number(x.value === "true" ? 1 : x.value === "false" ? 0 : x.value) === def);
    const reset = h("button", { class: "icon-btn", title: t("terminal.resetDefault"), disabled: x.value === null }, "↺");
    reset.addEventListener("click", () => void set([[x.field, ""]]));
    const mark = isDefault ? "" : h("span", { class: "term-changed", title: t("terminal.changed") }, "●");
    const label = h("span", { class: "term-label", title: x.source }, x.title[l], mark);
    let input: HTMLElement;
    if (x.kind === "bool") {
      const on = x.value !== null ? x.value === "true" : def === 1;
      const cb = h("input", { type: "checkbox", checked: on });
      cb.addEventListener("change", () => void set([[x.field, cb.checked ? "true" : "false"]]));
      return h("div", { class: "term-row" }, h("label", { class: "check" }, cb, label), reset);
    }
    const hint = x.hint ? h("p", { class: "hint small" }, t(`terminal.hint.${x.hint}`)) : "";
    if (x.kind === "color") {
      const c = h("input", { type: "color", value: x.value ?? x.defaultText ?? "#ffffff" });
      c.addEventListener("change", () => void set([[x.field, c.value]]));
      return h("div", { class: "term-row" }, h("label", { class: "check" }, c, label), reset);
    }
    if (x.items.length) {
      const cur = x.value ?? (def !== null ? String(def) : "");
      input = h("select", {}, ...x.items.map((it) => h("option", { value: String(it.key), selected: String(it.key) === cur }, it.label[l])));
      input.addEventListener("change", () => void set([[x.field, (input as HTMLSelectElement).value]]));
    } else if (x.kind === "string") {
      input = h("input", { type: "text", value: x.value ?? "" });
      input.addEventListener("change", () => void set([[x.field, (input as HTMLInputElement).value]]));
    } else {
      // „unbegrenzt“: ohne Wert bleibt das Feld leer (z. B. Rotorwinkel)
      const free = x.unlimited && x.value === null;
      const cur = Number(x.value ?? def ?? x.min ?? 0);
      const stepN = x.step ?? (x.kind === "int" ? 1 : null);
      const snap = (v: number) => (stepN ? Math.round(v / stepN) * stepN : v);
      const step = stepN ? String(stepN) : x.max !== null && x.min !== null && x.max - x.min <= 2 ? "0.01" : "any";
      const num = h("input", { type: "number", value: free ? "" : String(cur), step, class: "term-num", ...(free ? { placeholder: t("terminal.unlimited") } : {}),
        ...(x.min !== null ? { min: String(x.min) } : {}), ...(x.max !== null ? { max: String(x.max) } : {}) });
      const clamp = (v: number) => Math.min(x.max ?? Infinity, Math.max(x.min ?? -Infinity, v));
      num.addEventListener("change", () => {
        if (x.unlimited && num.value.trim() === "") return void set([[x.field, ""]]);
        const v = Number(num.value);
        if (Number.isFinite(v)) void set([[x.field, String(snap(clamp(v)))]]);
      });
      if (x.min !== null && x.max !== null) {
        const range = h("input", { type: "range", min: String(x.min), max: String(x.max), step: stepN ? String(stepN) : String((x.max - x.min) / 200), value: String(cur), class: "term-range" });
        range.addEventListener("input", () => { num.value = range.value; });
        range.addEventListener("change", () => void set([[x.field, range.value]]));
        input = h("div", { class: "term-slider" }, range, num);
      } else {
        input = h("div", { class: "term-slider" }, num, h("span", { class: "hint small", title: t("terminal.noLimitsHint") }, t("terminal.noLimits")));
      }
    }
    return h("div", { class: "term-row column" }, h("div", { class: "term-row" }, label, reset), input, hint);
  });
  return [h("div", { class: "phys-head" }, t("terminal.allTitle", { count: list.length })), ...rows, h("p", { class: "hint small" }, t("terminal.allNote"))];
}
