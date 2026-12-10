// Testmodus: nur aktiv, wenn die App mit SE_TEST_DIR gestartet wurde (tools/ui-test.py). Holt Befehle aus
// $SE_TEST_DIR/cmd.txt, bedient die Oberfläche über sichtbare Texte (keine Koordinaten) und schreibt Ergebnisse
// als Text zurück: log.txt (je Befehl ok/fehler), dump-Dateien (sichtbarer Inhalt).
//
// Befehle (eine Zeile je Befehl):
//   klick <Text>          Knopf/Reiter/Karte mit genau diesem Text, sonst der erste, der ihn enthält
//   wahl <Optionstext>    in der Auswahlliste mit dieser Option auswählen
//   feld <Beschriftung> = <Wert>   Eingabefeld (über Beschriftung oder Platzhalter) setzen
//   taste <Taste>         z. B. ArrowRight, Escape, ctrl+s
//   bis <Text>            warten, bis der Text sichtbar ist (max. 20 s)
//   warte <ms>            feste Pause
//   zeige <Text>          Element mit dem Text in den sichtbaren Bereich scrollen
//   dump [Datei]          sichtbaren Inhalt als Text schreiben (Standard ui.txt)
//   öffne <Pfad>          Blaupause über ihren Pfad im Editor öffnen (z. B. private/test-blöcke/bp.sbc)
//   wähle <Typ/Subtyp>    Block zum Platzieren wählen (wie Klick in der Blockauswahl)
//   maus <x%> <y%>        Mauszeiger über die 3D-Ansicht (Anteil der Breite/Höhe), z. B. für die Vorschau
//   zeiger <Grid> <Block> Mauszeiger über die Mitte eines Blocks
//   pfeil <x|y|z> <dx%> <dy%>  Verschiebe-Pfeil der Achse greifen und um dx/dy (% der Ansicht) ziehen
//   mausklick <x%> <y%>   Linksklick ohne Ziehen in die 3D-Ansicht
//   leiste <dy px>        Griff der Blockleiste unten ziehen (positiv = nach oben, also höher)
//   menü                  Kontextmenü des Editors öffnen (wie rechte Maustaste, ohne Block unter der Maus)
import { invoke } from "@tauri-apps/api/core";

const CLICKABLE = "button, a, summary, label, [role=tab], .bp-card, .tile, .slot, .outliner-row, tbody tr";

/** Einstiegspunkte, die main.ts setzt (nur im Testmodus benutzt) */
export const testHooks: {
  open?: (path: string) => Promise<void>;
  pick?: (key: string) => boolean;
  select?: (list: Array<[number, number]>) => void;
  /** Kontextmenü des Editors öffnen (Mitte der Ansicht, ohne Block unter der Maus) */
  /** Kontextmenü öffnen, Position in % der Ansicht (Standard Mitte) */
  menu?: (px?: number, py?: number) => void;
  /** eigene Kategorie anlegen/befüllen (ersetzt das Ziehen) */
  category?: (name: string, key: string) => boolean;
  /** Seitenleisten auf Standard (beide offen) */
  resetSides?: () => void;
  /** Blockmitte auf dem Bildschirm in % der Ansicht */
  blockPos?: (grid: number, block: number) => [number, number] | null;
  /** Verschiebe-Pfeil einer Achse in % der Ansicht */
  handlePos?: (axis: 0 | 1 | 2) => [number, number] | null;
  /** Auf-/Zuklappen der Abschnitte auf Standard (nur im Speicher, gespeicherter Stand bleibt) */
  resetSections?: () => void;
  /** Ziel für Exporte ohne Speichern-Dialog (Befehl „exportziel <Datei>“) */
  exportTarget?: string;
  /** Testmodus läuft (keine Ablage im Browser-Speicher) */
  active?: boolean;
} = {};

let log = "";
let count = 0;

function visible(el: Element): boolean {
  const r = (el as HTMLElement).getBoundingClientRect();
  return r.width > 0 && r.height > 0 && getComputedStyle(el).visibility !== "hidden";
}

const norm = (s: string | null | undefined) => (s ?? "").replace(/\s+/g, " ").trim();
/** Vergleich ohne Groß-/Kleinschreibung (Reiter erscheinen per CSS in Großbuchstaben) */
const low = (s: string | null | undefined) => norm(s).toLowerCase();

function find(selector: string, text: string, root: ParentNode = document): HTMLElement | null {
  const all = [...root.querySelectorAll<HTMLElement>(selector)].filter(visible);
  const t = low(text);
  return all.find((e) => low(e.innerText) === t || low(e.title) === t)
    ?? all.find((e) => low(e.innerText).includes(t))
    ?? all.find((e) => low(e.title).startsWith(t))
    ?? null;
}

async function waitFor(text: string, ms = 45000): Promise<void> {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    if (low(document.body.innerText).includes(low(text))) return;
    await new Promise((r) => setTimeout(r, 150));
  }
  throw new Error(`Text nicht erschienen: ${text}`);
}

/** Warten, bis ein Text nicht mehr zu sehen ist */
async function waitGone(text: string, ms = 15000): Promise<void> {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    if (!low(document.body.innerText).includes(low(text))) return;
    await new Promise((r) => setTimeout(r, 150));
  }
  throw new Error(`Text noch da: ${text}`);
}

function dumpText(): string {
  const txt = (sel: string) => norm(document.querySelector<HTMLElement>(sel)?.innerText);
  const block = (sel: string, max = 6000) => {
    const el = document.querySelector<HTMLElement>(sel);
    return el && visible(el) ? el.innerText.replace(/\n{2,}/g, "\n").trim().slice(0, max) : "";
  };
  const parts = [
    `TAB: ${txt(".tab.active")}`,
    `TITEL: ${txt(".tb-title")}`,
    `STATUS: ${txt(".ed-status")}`,
    `RECHTS-REITER: ${txt(".rtab.active")}`,
  ];
  // Werte der sichtbaren Eingaben (stehen nicht im innerText)
  const fields = [...document.querySelectorAll<HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement>("input, select, textarea")]
    .filter(visible)
    .map((i) => {
      const label = norm(i.closest("label")?.querySelector("span")?.innerText) || ("placeholder" in i ? i.placeholder : "") || i.type;
      const value = i instanceof HTMLSelectElement ? norm(i.selectedOptions[0]?.text) : i.type === "checkbox" ? String((i as HTMLInputElement).checked) : i.value;
      return `  ${label} = ${value}`;
    });
  if (fields.length) parts.push("FELDER:", ...fields);
  // Höhe der Blockleiste unten (Phase 46, ziehbar)
  const pal = document.querySelector<HTMLElement>(".palette.dock");
  if (pal && visible(pal)) parts.push(`LEISTE: ${Math.round(pal.getBoundingClientRect().height)} px`);
  const cat = block(".catmenu", 800);
  if (cat) parts.push("KATEGORIEN-MENÜ:", cat);
  // Legenden über der Ansicht (Funktion, Förder-Netz): aktive Einträge mit „[x]“
  const legends = [...document.querySelectorAll<HTMLElement>(".func-legend")].filter(visible)
    .map((l) => [...l.querySelectorAll<HTMLElement>(".func-title, .func-item")].map((i) => `  ${i.classList.contains("active") ? "[x] " : ""}${norm(i.innerText)}`).join("\n"));
  if (legends.length) parts.push("LEGENDE:", ...legends);
  const right = block(".ed-right");
  if (right) parts.push("RECHTS:", right);
  else parts.push("INHALT:", block("main", 4000));
  return parts.join("\n") + "\n";
}

async function run(cmd: string): Promise<void> {
  const [word, ...rest] = cmd.split(" ");
  const arg = rest.join(" ").trim();
  switch (word) {
    case "exportziel": {
      testHooks.exportTarget = await invoke<string>("test_path", { name: arg });
      break;
    }
    case "klick": {
      // ist ein Fenster offen, zuerst darin suchen (gleiche Beschriftung gibt es oft auch dahinter)
      const dialog = [...document.querySelectorAll<HTMLElement>(".nd-overlay")].filter(visible).pop();
      const el = (dialog && find(CLICKABLE, arg, dialog)) || find(CLICKABLE, arg);
      if (!el) throw new Error(`nicht gefunden: ${arg}`);
      el.click();
      break;
    }
    case "rechtsklick": {
      // Kontextmenü eines Elements (z. B. Zeile der Grid-Liste)
      const el = find(".outliner-row, tbody tr, .tile, .slot, .bp-card", arg);
      if (!el) throw new Error(`nicht gefunden: ${arg}`);
      const r = el.getBoundingClientRect();
      el.dispatchEvent(new MouseEvent("contextmenu", { clientX: r.left + r.width / 2, clientY: r.top + r.height / 2, bubbles: true, cancelable: true }));
      break;
    }
    case "wahl": {
      const sel = [...document.querySelectorAll<HTMLSelectElement>("select")].filter(visible)
        .find((s) => [...s.options].some((o) => norm(o.text) === arg || norm(o.text).includes(arg)));
      if (!sel) throw new Error(`keine Auswahl mit: ${arg}`);
      const opt = [...sel.options].find((o) => norm(o.text) === arg) ?? [...sel.options].find((o) => norm(o.text).includes(arg))!;
      sel.value = opt.value;
      sel.dispatchEvent(new Event("change", { bubbles: true }));
      break;
    }
    case "feld": {
      const [label, value = ""] = arg.split(" = ");
      const match = (root: ParentNode) => [...root.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>("input, textarea")].filter(visible)
        .find((i) => i.placeholder?.includes(label) || norm(i.closest("label")?.innerText).includes(label));
      const dialog = [...document.querySelectorAll<HTMLElement>(".nd-overlay")].filter(visible).pop();
      const input = (dialog && match(dialog)) || match(document);
      if (!input) throw new Error(`kein Feld: ${label}`);
      input.focus();
      input.value = value;
      input.dispatchEvent(new Event("input", { bubbles: true }));
      input.dispatchEvent(new Event("change", { bubbles: true }));
      input.blur();
      break;
    }
    case "taste": {
      const parts = arg.split("+");
      const key = parts.pop()!;
      window.dispatchEvent(new KeyboardEvent("keydown", { key, ctrlKey: parts.includes("ctrl"), shiftKey: parts.includes("shift"), altKey: parts.includes("alt"), bubbles: true }));
      break;
    }
    case "bis": await waitFor(arg); break;
    case "ohne": await waitGone(arg); break;
    case "warte": await new Promise((r) => setTimeout(r, Number(arg) || 500)); break;
    case "zeige": {
      const el = find("*", arg);
      el?.scrollIntoView({ block: "center" });
      break;
    }
    case "öffne": {
      if (!testHooks.open) throw new Error("öffnen nicht verfügbar");
      await testHooks.open(arg);
      break;
    }
    case "wähle": {
      if (!testHooks.pick?.(arg)) throw new Error(`Block nicht wählbar: ${arg}`);
      break;
    }
    case "kategorie": {
      const [name, key] = arg.split("=").map((s) => s.trim());
      if (!testHooks.category?.(name, key)) throw new Error("kategorie <Name> = <TypeId/SubtypeId>");
      break;
    }
    case "auswahl": {
      const n = arg.split(/\s+/).map(Number);
      if (!testHooks.select || n.length < 2 || n.length % 2 || !n.every(Number.isInteger)) throw new Error("auswahl <Grid> <Block> [<Grid> <Block> …]");
      testHooks.select(n.flatMap((v, i) => (i % 2 ? [] : [[v, n[i + 1]] as [number, number]])));
      break;
    }
    case "menü": {
      if (!testHooks.menu) throw new Error("kein Editor");
      const [px, py] = arg ? arg.split(" ").map(Number) : [];
      testHooks.menu(px, py);
      break;
    }
    case "maus": {
      const [px, py] = arg.split(" ").map(Number);
      const canvas = document.querySelector<HTMLCanvasElement>(".viewport canvas");
      if (!canvas) throw new Error("keine Ansicht");
      const r = canvas.getBoundingClientRect();
      canvas.dispatchEvent(new PointerEvent("pointermove", { clientX: r.left + r.width * px / 100, clientY: r.top + r.height * py / 100, bubbles: true }));
      break;
    }
    case "zeiger": {
      // Maus über die Mitte eines Blocks: zeiger <Grid> <Block> (Zählung ab 0)
      const [g, b] = arg.split(/\s+/).map(Number);
      const pos = testHooks.blockPos?.(g, b);
      const canvas = document.querySelector<HTMLCanvasElement>(".viewport canvas");
      if (!pos || !canvas) throw new Error(`Block ${g}:${b} nicht im Bild`);
      const r = canvas.getBoundingClientRect();
      canvas.dispatchEvent(new PointerEvent("pointermove", { clientX: r.left + r.width * pos[0] / 100, clientY: r.top + r.height * pos[1] / 100, bubbles: true }));
      break;
    }
    case "ziehen": {
      // Umschalt + Ziehen mit links in der Ansicht: ziehen <x%> <y%> <x%> <y%>
      const [x1, y1, x2, y2] = arg.split(" ").map(Number);
      const canvas = document.querySelector<HTMLCanvasElement>(".viewport canvas");
      if (!canvas) throw new Error("keine Ansicht");
      const r = canvas.getBoundingClientRect();
      const at = (px: number, py: number) => ({ clientX: r.left + r.width * px / 100, clientY: r.top + r.height * py / 100, bubbles: true, shiftKey: true, button: 0, pointerId: 1 });
      canvas.dispatchEvent(new PointerEvent("pointermove", at(x1, y1)));
      canvas.dispatchEvent(new PointerEvent("pointerdown", at(x1, y1)));
      for (let i = 1; i <= 10; i++) canvas.dispatchEvent(new PointerEvent("pointermove", at(x1 + (x2 - x1) * i / 10, y1 + (y2 - y1) * i / 10)));
      canvas.dispatchEvent(new PointerEvent("pointerup", at(x2, y2)));
      break;
    }
    case "pfeil": {
      // Verschiebe-Pfeil ziehen: pfeil <x|y|z> <dx%> <dy%> (Maus vom Pfeil aus um so viel verschieben)
      const [ax, dx, dy] = arg.split(" ");
      const axis = "xyz".indexOf(ax) as 0 | 1 | 2;
      const pos = axis >= 0 ? testHooks.handlePos?.(axis) : null;
      const canvas = document.querySelector<HTMLCanvasElement>(".viewport canvas");
      if (!pos || !canvas) throw new Error(`kein Pfeil ${ax} im Bild`);
      const r = canvas.getBoundingClientRect();
      const at = (px: number, py: number) => ({ clientX: r.left + r.width * px / 100, clientY: r.top + r.height * py / 100, bubbles: true, button: 0, pointerId: 1 });
      const [x2, y2] = [pos[0] + Number(dx), pos[1] + Number(dy)];
      canvas.dispatchEvent(new PointerEvent("pointermove", at(pos[0], pos[1])));
      canvas.dispatchEvent(new PointerEvent("pointerdown", at(pos[0], pos[1])));
      for (let i = 1; i <= 10; i++) canvas.dispatchEvent(new PointerEvent("pointermove", at(pos[0] + (x2 - pos[0]) * i / 10, pos[1] + (y2 - pos[1]) * i / 10)));
      canvas.dispatchEvent(new PointerEvent("pointerup", at(x2, y2)));
      break;
    }
    case "mausklick": {
      // Linksklick ohne Ziehen in die Ansicht: mausklick <x%> <y%>
      const [px, py] = arg.split(" ").map(Number);
      const canvas = document.querySelector<HTMLCanvasElement>(".viewport canvas");
      if (!canvas) throw new Error("keine Ansicht");
      const r = canvas.getBoundingClientRect();
      const at = { clientX: r.left + r.width * px / 100, clientY: r.top + r.height * py / 100, bubbles: true, button: 0, pointerId: 1 };
      canvas.dispatchEvent(new PointerEvent("pointermove", at));
      canvas.dispatchEvent(new PointerEvent("pointerdown", at));
      canvas.dispatchEvent(new PointerEvent("pointerup", at));
      break;
    }
    case "leiste": {
      const grip = document.querySelector<HTMLElement>(".dock-grip");
      if (!grip) throw new Error("kein Griff an der Blockleiste");
      const r = grip.getBoundingClientRect();
      const x = r.left + r.width / 2, y = r.top + r.height / 2, dy = Number(arg) || 0;
      const ev = (type: string, cy: number) => grip.dispatchEvent(new PointerEvent(type, { clientX: x, clientY: cy, bubbles: true, button: 0, pointerId: 1 }));
      ev("pointerdown", y);
      for (let i = 1; i <= 5; i++) ev("pointermove", y - dy * i / 5);
      ev("pointerup", y - dy);
      break;
    }
    case "dump": await invoke("test_write", { name: arg || "ui.txt", content: dumpText() }); break;
    default: throw new Error(`unbekannter Befehl: ${word}`);
  }
}

/** Startet die Abfrage, wenn der Testmodus aktiv ist. */
export async function startTestMode(): Promise<void> {
  if (!(await invoke<boolean>("test_enabled"))) return;
  // Testläufe teilen sich den Browser-Speicher mit der normalen App: Seitenleisten-Zustand nicht speichern und
  // einen von früheren Testläufen hinterlassenen Eintrag entfernen (beide Seiten wieder offen).
  testHooks.active = true;
  try { localStorage.removeItem("se-sides"); } catch { /* ohne Speicher */ }
  testHooks.resetSides?.();
  testHooks.resetSections?.();
  const loop = async () => {
    try {
      const cmds = await invoke<string[]>("test_take_commands");
      for (const c of cmds) {
        count++;
        try {
          await run(c);
          log += `ok ${count} ${c}\n`;
        } catch (e) {
          log += `fehler ${count} ${c}: ${e instanceof Error ? e.message : String(e)}\n`;
        }
        await invoke("test_write", { name: "log.txt", content: log });
      }
    } catch { /* weiter versuchen */ }
    setTimeout(() => void loop(), 150);
  };
  void loop();
}
