// Tastenbelegung (Phase 36): aktuelle Belegung aus Standard + eigenen Änderungen, Tastendruck erkennen, Anzeige der
// Tasten in der eingestellten Sprache. Gespeichert in den Einstellungen (`keymap`); gilt sofort.
import { lang } from "../i18n";
import { ACTIONS, type Action } from "./actions";

export { ACTIONS, FIXED, GROUPS, type Action, type Group, type Scope } from "./actions";

/** Maus: Zusatztaste der mittleren Taste zum Verschieben (die andere zoomt), Alt + links wie mittlere Taste */
export interface MouseMap {
  pan: "Shift" | "Ctrl";
  altEmulate: boolean;
}

/** In den Einstellungen gespeichert: nur Abweichungen vom Standard */
export interface KeymapSettings {
  keys?: Record<string, string[]>;
  mouse?: Partial<MouseMap>;
}

const BY_ID = new Map(ACTIONS.map((x) => [x.id, x]));
let custom: Record<string, string[]> = {};
let mouseMap: MouseMap = { pan: "Shift", altEmulate: true };
const listeners: Array<() => void> = [];

export function loadKeymap(s: KeymapSettings | null | undefined): void {
  custom = {};
  for (const [id, keys] of Object.entries(s?.keys ?? {})) {
    if (BY_ID.has(id) && Array.isArray(keys)) custom[id] = keys.filter((k) => typeof k === "string" && k).slice(0, 2);
  }
  mouseMap = { pan: s?.mouse?.pan === "Ctrl" ? "Ctrl" : "Shift", altEmulate: s?.mouse?.altEmulate !== false };
  listeners.forEach((f) => f());
}

export function keymapSettings(): KeymapSettings {
  const out: KeymapSettings = {};
  if (Object.keys(custom).length) out.keys = { ...custom };
  if (mouseMap.pan !== "Shift" || !mouseMap.altEmulate) out.mouse = { ...mouseMap };
  return out;
}

export function onKeymapChange(f: () => void): void {
  listeners.push(f);
}

export function mouse(): MouseMap {
  return mouseMap;
}

export function setMouse(m: Partial<MouseMap>): void {
  mouseMap = { ...mouseMap, ...m };
  listeners.forEach((f) => f());
}

/** Aktuelle Belegung einer Aktion (höchstens zwei) */
export function keysOf(id: string): string[] {
  return custom[id] ?? BY_ID.get(id)?.keys ?? [];
}

export function isDefault(id: string): boolean {
  return !(id in custom);
}

export function setKeys(id: string, keys: string[]): void {
  const def = BY_ID.get(id)?.keys ?? [];
  const k = keys.filter(Boolean).slice(0, 2);
  if (k.length === def.length && k.every((x, i) => x === def[i])) delete custom[id];
  else custom[id] = k;
  listeners.forEach((f) => f());
}

export function resetAll(): void {
  custom = {};
  mouseMap = { pan: "Shift", altEmulate: true };
  listeners.forEach((f) => f());
}

const MODIFIERS = ["Control", "Shift", "Alt", "Meta", "AltGraph", "CapsLock", "NumLock"];

/** Belegung eines Tastendrucks als Text; null = nur eine Zusatztaste */
export function comboOf(e: KeyboardEvent): string | null {
  if (MODIFIERS.includes(e.key)) return null;
  let key: string;
  if (e.code.startsWith("Numpad")) key = e.code;
  else if (/^Digit\d$/.test(e.code)) key = e.code.slice(5);
  else if (e.key.length === 1) key = e.key === " " ? "Space" : e.key === "+" ? "Plus" : e.key.toUpperCase();
  else key = e.key;
  const mods = [e.ctrlKey || e.metaKey ? "Ctrl" : "", e.altKey ? "Alt" : "", e.shiftKey ? "Shift" : ""].filter(Boolean);
  return [...mods, key].join("+");
}

/** Gehört der Tastendruck zur Aktion? */
export function matches(id: string, e: KeyboardEvent): boolean {
  const c = comboOf(e);
  return c !== null && keysOf(id).includes(c);
}

/** Erste Aktion (aus `ids`), zu der der Tastendruck gehört */
export function actionFor(e: KeyboardEvent, ids: string[]): string | null {
  const c = comboOf(e);
  if (!c) return null;
  return ids.find((id) => keysOf(id).includes(c)) ?? null;
}

/** Wie actionFor, aber ohne Zusatztasten (gedrückt gehaltene Flugtasten; Umschalt = schneller) */
export function baseActionFor(e: KeyboardEvent, ids: string[]): string | null {
  const c = comboOf(e);
  if (!c) return null;
  const base = (k: string) => k.split("+").pop()!;
  return ids.find((id) => keysOf(id).some((k) => base(k) === base(c))) ?? null;
}

/** Andere Aktionen, die dieselbe Taste im selben Bereich haben (Doppelbelegung) */
export function conflicts(id: string, key: string): Action[] {
  const me = BY_ID.get(id);
  if (!me) return [];
  const clash = (o: Action) => o.scope === me.scope || ((o.scope === "editor" || me.scope === "editor") && o.scope !== "fly" && me.scope !== "fly");
  return ACTIONS.filter((o) => o.id !== id && keysOf(o.id).includes(key) && clash(o));
}

const NAMES: Record<"de" | "en", Record<string, string>> = {
  de: {
    Ctrl: "Strg", Shift: "Umschalt", Alt: "Alt", Delete: "Entf", Escape: "Esc", Home: "Pos1", End: "Ende",
    PageUp: "Bild↑", PageDown: "Bild↓", ArrowLeft: "←", ArrowRight: "→", ArrowUp: "↑", ArrowDown: "↓", Space: "Leertaste",
    Tab: "Tab", Enter: "Enter", Backspace: "Rücktaste", Plus: "+", Insert: "Einfg", Numpad: "Ziffernblock ",
    NumpadAdd: "Ziffernblock +", NumpadSubtract: "Ziffernblock −", NumpadDecimal: "Ziffernblock ,",
    NumpadMultiply: "Ziffernblock *", NumpadDivide: "Ziffernblock /", NumpadEnter: "Ziffernblock Enter",
  },
  en: {
    Ctrl: "Ctrl", Shift: "Shift", Alt: "Alt", Delete: "Del", Escape: "Esc", Home: "Home", End: "End",
    PageUp: "PgUp", PageDown: "PgDn", ArrowLeft: "←", ArrowRight: "→", ArrowUp: "↑", ArrowDown: "↓", Space: "Space",
    Tab: "Tab", Enter: "Enter", Backspace: "Backspace", Plus: "+", Insert: "Ins", Numpad: "Numpad ",
    NumpadAdd: "Numpad +", NumpadSubtract: "Numpad −", NumpadDecimal: "Numpad .",
    NumpadMultiply: "Numpad *", NumpadDivide: "Numpad /", NumpadEnter: "Numpad Enter",
  },
};

/** Eine Belegung zum Anzeigen, z. B. „Strg+Umschalt+B“ */
export function keyLabel(key: string): string {
  const n = NAMES[lang() === "de" ? "de" : "en"];
  return key.split("+").map((p) => n[p] ?? (/^Numpad\d$/.test(p) ? n.Numpad + p.slice(6) : p)).join("+");
}

/** Belegung einer Aktion zum Anzeigen („R“, „X / Entf“); leer = „–“ */
export function label(id: string): string {
  const k = keysOf(id);
  return k.length ? k.map(keyLabel).join(" / ") : "–";
}

/** Nur die erste Belegung (für kurze Hinweise) */
export function short(id: string): string {
  const k = keysOf(id)[0];
  return k ? keyLabel(k) : "–";
}

/** Name der Zusatztaste der Maus zum Anzeigen */
export function modLabel(m: "Shift" | "Ctrl"): string {
  return keyLabel(m);
}

/** Tasten für Hinweistexte (Platzhalter in den Sprachdateien) */
export function hintKeys(): Record<string, string> {
  return {
    rotate: ["rotateY", "rotateX", "rotateZ"].map(short).join("/"),
    cancel: short("cancel"),
    dock: short("nextDock"),
    docking: short("toggleDocking"),
    paste: short("paste"),
    mirror: short("mirrorPaste"),
  };
}
