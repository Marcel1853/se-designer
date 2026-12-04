// Schnellleiste unten in der Ansicht (wie die Werkzeugleiste im Spiel): 9 angeheftete Blöcke (Tasten 1–9)
// und die zuletzt platzierten Blöcke. Rechtsklick auf einen Platz löst ihn.
import { clear, h } from "../dom";
import { t } from "../i18n";
import type { PaletteBlock } from "./editor";
import { iconImg } from "./icons";
import { DRAG_BLOCK } from "./palette-layout";
import { keyOf } from "./palette";

export const SLOTS = 9;
const RECENT_MAX = 8;

export interface HotbarContext {
  block: (key: string) => PaletteBlock | undefined;
  active: () => string | null;
  pick: (b: PaletteBlock) => void;
  /** gespeicherte Listen lesen/schreiben (Einstellungen) */
  lists: () => { hotbar: string[]; recent: string[] };
  save: (hotbar: string[], recent: string[]) => void;
}

export class Hotbar {
  readonly el = h("div", { class: "hotbar" });

  constructor(private ctx: HotbarContext) {}

  private slots(): string[] {
    const hb = [...this.ctx.lists().hotbar];
    while (hb.length < SLOTS) hb.push("");
    return hb.slice(0, SLOTS);
  }

  /** Block auf den ersten freien Platz heften (oder den letzten ersetzen). */
  pin(b: PaletteBlock): void {
    const hb = this.slots();
    const key = keyOf(b);
    if (hb.includes(key)) return;
    const free = hb.indexOf("");
    hb[free >= 0 ? free : SLOTS - 1] = key;
    this.ctx.save(hb, this.ctx.lists().recent);
    this.render();
  }

  /** Angeheftete Blöcke (ohne freie Plätze) */
  pinned(): string[] {
    return this.slots().filter((k) => k);
  }

  /** Block von der Schnellleiste lösen */
  unpin(key: string): void {
    this.ctx.save(this.slots().map((k) => (k === key ? "" : k)), this.ctx.lists().recent);
  }

  /** Nach dem Platzieren: in „zuletzt benutzt“ aufnehmen. */
  used(b: PaletteBlock): void {
    const key = keyOf(b);
    const recent = [key, ...this.ctx.lists().recent.filter((k) => k !== key)].slice(0, RECENT_MAX);
    this.ctx.save(this.slots(), recent);
    this.render();
  }

  /** Taste 1–9 */
  pickSlot(i: number): boolean {
    const b = this.ctx.block(this.slots()[i] ?? "");
    if (!b) return false;
    this.ctx.pick(b);
    return true;
  }

  render(): void {
    clear(this.el);
    const active = this.ctx.active();
    const slot = (key: string, label: string | null, onRemove: (() => void) | null) => {
      const b = key ? this.ctx.block(key) : undefined;
      const el = h("button", {
        class: `slot${b && keyOf(b) === active ? " active" : ""}${b?.locked ? " locked" : ""}${b ? "" : " empty"}`,
        title: b ? `${b.name}${label ? ` (${label})` : ""}${b.locked ? `\n${b.locked}` : ""}` : t("palette.emptySlot"),
      }, b ? iconImg(key, "icon") : "", label ? h("span", { class: "slot-key" }, label) : "");
      if (b) el.addEventListener("click", () => this.ctx.pick(b));
      // Block aus der Blockauswahl hierher ziehen (nur Plätze 1–9)
      if (label) {
        el.addEventListener("dragover", (ev) => { if (ev.dataTransfer?.types.includes(DRAG_BLOCK)) { ev.preventDefault(); el.classList.add("drop"); } });
        el.addEventListener("dragleave", () => el.classList.remove("drop"));
        el.addEventListener("drop", (ev) => {
          ev.preventDefault();
          el.classList.remove("drop");
          const k = ev.dataTransfer?.getData(DRAG_BLOCK)?.split("|")[1];
          if (!k || !this.ctx.block(k)) return;
          const next = this.slots().map((x) => (x === k ? "" : x));
          next[Number(label) - 1] = k;
          this.ctx.save(next, this.ctx.lists().recent);
          this.render();
        });
      }
      el.addEventListener("contextmenu", (ev) => { ev.preventDefault(); onRemove?.(); });
      return el;
    };
    const hb = this.slots();
    const recent = this.ctx.lists().recent.filter((k) => this.ctx.block(k));
    this.el.append(
      h("div", { class: "hotbar-group" }, ...hb.map((k, i) => slot(k, String(i + 1), () => {
        const next = this.slots();
        next[i] = "";
        this.ctx.save(next, this.ctx.lists().recent);
        this.render();
      }))),
      recent.length ? h("div", { class: "hotbar-group recent", title: t("palette.recent") },
        h("span", { class: "hotbar-label" }, t("palette.recent")),
        ...recent.map((k) => slot(k, null, () => {
          this.ctx.save(this.slots(), this.ctx.lists().recent.filter((x) => x !== k));
          this.render();
        }))) : "",
    );
  }
}
