// Luftdichtheit (Phase 8): Räume, Belüfter mit Füll-/Abpumpzeit, Schleusen, undichte Belüfter mit Leck.
// Rechnet der Kern (air_check); hier Darstellung und Markierung in der Ansicht.
import { api, type AirReport, type OpenedBlueprint, type Vec3 } from "../api";
import { clear, h } from "../dom";
import { fmtNumber, fmtUnit, lang, t } from "../i18n";
import type { Viewport } from "../viewport/scene";

export interface AirContext {
  viewport: Viewport;
  bp: () => OpenedBlueprint | null;
}

const ROOM_COLOR = 0x4fb3e8;
const LEAK_COLOR = 0xef6b6b;

export class AirPanel {
  readonly el = h("div", { class: "air" });
  private report: AirReport | null = null;
  private error = "";
  private doorsOpen = false;
  private active = false;
  /** markierter Eintrag: "r:grid:index" oder "v:grid:index" */
  private marked = "";
  private pending = 0;

  constructor(private ctx: AirContext) {}

  async setActive(on: boolean): Promise<void> {
    this.active = on;
    if (!on) { this.ctx.viewport.setOverlay(null, [], 0); return; }
    await this.refresh();
  }

  async refresh(): Promise<void> {
    if (!this.active) return;
    const id = ++this.pending;
    try {
      const r = await api.airCheck(this.doorsOpen);
      if (id !== this.pending) return;
      this.report = r;
      this.error = "";
    } catch (e) {
      if (id !== this.pending) return;
      this.report = null;
      this.error = String(e);
    }
    this.marked = "";
    this.ctx.viewport.setOverlay(null, [], 0);
    this.render();
  }

  private name(grid: number, block: number): string {
    const bp = this.ctx.bp();
    const g = bp?.grids[grid];
    if (!bp || !g) return "?";
    return g.customNames[block] || bp.defs[g.defIndex[block]]?.name[lang()] || "?";
  }

  private mark(key: string, grid: number, cells: Vec3[], color: number): void {
    if (this.marked === key) {
      this.marked = "";
      this.ctx.viewport.setOverlay(null, [], 0);
    } else {
      this.marked = key;
      this.ctx.viewport.setOverlay(grid, cells, color);
      this.ctx.viewport.focusCells(grid, cells);
    }
    this.render();
  }

  render(): void {
    clear(this.el);
    const doors = h("label", { class: "check" }, h("input", { type: "checkbox", checked: this.doorsOpen }), t("air.doorsOpen"));
    doors.querySelector("input")!.addEventListener("change", (e) => { this.doorsOpen = (e.target as HTMLInputElement).checked; void this.refresh(); });
    const form = h("div", { class: "phys-form" }, doors, h("p", { class: "hint small" }, t("air.intro")));
    this.el.append(form);
    const out = h("div", { class: "phys-out" });
    this.el.append(out);
    if (this.error) { out.append(h("p", { class: "error small" }, this.error)); return; }
    const r = this.report;
    if (!r) { out.append(h("p", { class: "hint small" }, t("physics.calculating"))); return; }

    const rooms = r.grids.reduce((n, g) => n + g.rooms.length, 0);
    const ventsIn = r.grids.reduce((n, g) => n + g.rooms.reduce((m, x) => m + x.vents.length, 0), 0);
    const ventsOpen = r.grids.reduce((n, g) => n + g.openVents.length, 0);
    const state = ventsOpen ? "red" : ventsIn ? "green" : "none";
    out.append(h("div", { class: `traffic ${state}` }, h("span", { class: "traffic-dot" }),
      h("div", {}, h("strong", {}, t(`air.state.${state}`)),
        h("div", { class: "small" }, t("air.summary", { rooms, ventsIn, ventsOpen })))));

    const multi = r.grids.filter((g) => g.rooms.length || g.openVents.length).length > 1;
    for (const g of r.grids) {
      if (!g.rooms.length && !g.openVents.length) continue;
      if (multi) out.append(h("div", { class: "phys-head" }, `${t("blueprints.grid")} ${g.grid + 1}`));
      // Sauerstofftanks (Phase 19): Inhalt in L = Raum-Einheiten
      const tankL = g.oxygenTanks.reduce((s, x) => s + x.count * x.capacityL, 0);
      const biggest = g.oxygenTanks.reduce((m, x) => Math.max(m, x.capacityL), 0);
      const allRooms = g.rooms.reduce((s, x) => s + x.oxygen, 0);
      out.append(h("div", { class: "air-tanks small" }, g.oxygenTanks.length
        ? t("air.tanks", { list: g.oxygenTanks.map((x) => `${x.name[lang()]} ×${x.count}`).join(", "), l: fmtUnit(tankL, "L", 0) })
        : t("air.noTanks"),
        allRooms > 0 && tankL > 0 ? h("div", { class: "hint" }, t("air.allRoomsFills", { n: fmtNumber(tankL / allRooms, 1) })) : ""));
      // undichte Belüfter zuerst
      g.openVents.forEach((v, i) => {
        const key = `v:${g.grid}:${i}`;
        const leak = v.leak ? t("air.leakAt", { cell: v.leak[0].join(", "), dir: t(`air.dir.${dirName(v.leak[1])}`) }) : t("air.noLeakFound");
        out.append(h("button", { class: `air-item open${this.marked === key ? " active" : ""}`, onclick: () => this.mark(key, g.grid, v.path, LEAK_COLOR) },
          h("strong", {}, `⚠ ${this.name(g.grid, v.vent.block)}`),
          h("span", { class: "small" }, t("air.ventOpen")),
          h("span", { class: "hint small" }, leak)));
      });
      g.rooms.forEach((room, i) => {
        const key = `r:${g.grid}:${i}`;
        const times = room.fillS != null
          ? t("air.times", { fill: dur(room.fillS), drain: dur(room.drainS ?? 0) })
          : t("air.noVent");
        out.append(h("button", { class: `air-item${this.marked === key ? " active" : ""}`, onclick: () => this.mark(key, g.grid, room.cells, ROOM_COLOR) },
          h("strong", {}, `${t("air.room", { n: i + 1 })}${room.airlock ? ` · ${t("air.airlock")}` : ""}`),
          h("span", { class: "small" }, t("air.roomLine", { cells: fmtNumber(room.cells.length, 0), volume: fmtUnit(room.volumeM3, "m³", 0), vents: room.vents.length, doors: room.doors.length })),
          h("span", { class: room.fillS != null ? "small" : "hint small" }, times),
          room.airlock && room.fillS != null ? h("span", { class: "small" }, t("air.cycle", { s: dur((room.fillS ?? 0) + (room.drainS ?? 0)) })) : "",
          h("span", { class: "hint small" }, t("air.oxygen", { amount: fmtNumber(room.oxygen, 0) })),
          tankL > 0 ? h("span", { class: "small" }, t(room.airlock ? "air.cyclesFromTanks" : "air.fillsFromTanks", { n: fmtNumber(tankL / room.oxygen, 1) })) : "",
          biggest > 0 && room.oxygen > biggest ? h("span", { class: "warn small" }, t("air.needTanks", { n: Math.ceil(room.oxygen / biggest) })) : ""));
      });
    }
    if (!rooms && !ventsOpen) out.append(h("p", { class: "hint small" }, t("air.nothing")));
    out.append(h("details", { class: "phys-notes" }, h("summary", {}, t("air.notesTitle")),
      ...["rule", "doors", "volume", "vent", "airlock", "grids", "check"].map((k) => h("div", { class: "note assumed" }, t(`air.note.${k}`))),
      r.unknownBlocks ? h("div", { class: "note assumed" }, t("air.note.unknown", { count: r.unknownBlocks })) : ""));
  }
}

function dirName(d: Vec3): string {
  if (d[1] > 0) return "up";
  if (d[1] < 0) return "down";
  if (d[0] > 0) return "right";
  if (d[0] < 0) return "left";
  return d[2] < 0 ? "forward" : "backward";
}

function dur(s: number): string {
  return s < 120 ? fmtUnit(s, "s", 1) : fmtUnit(s / 60, "min", 1);
}
