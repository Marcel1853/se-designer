// Rover-Physik (Phase 11 Teil B): Gewicht je Rad, Antrieb, Haftung, Steigung, Beschleunigung, Tempo, Strom.
// Rechnet im Kern (physics/rover.rs); hier nur Darstellung und die Wahl des Bodens.
import type { RoverReport } from "../api";
import { h } from "../dom";
import { fmtNumber, fmtUnit, t } from "../i18n";

/** Reibung der Bodenmaterialien (`<Friction>` in VoxelMaterials_*.sbc; ohne Angabe 1) */
export const GROUNDS: Array<[string, number]> = [["default", 1], ["sand", 0.85], ["snow", 0.75], ["ice", 0.65], ["tritonIce", 0.35], ["slick", 0.15]];

export interface RoverContext {
  ground: number;
  setGround: (v: number) => void;
  blockName: (grid: number, block: number) => string;
  selectBlocks: (list: Array<[number, number]>) => void;
  force: (n: number) => string;
  mw: (v: number) => string;
  torque: (v: number) => string;
}

export function roverSection(r: RoverReport, ctx: RoverContext): HTMLElement[] {
  const row = (k: string, v: string, cls = "") => h("tr", {}, h("th", {}, k), h("td", { class: cls }, v));
  const sel = h("select", {}, ...GROUNDS.map(([k, v]) => h("option", { value: String(v), selected: Math.abs(v - ctx.ground) < 1e-6 }, `${t(`physics.rover.ground.${k}`)} (${fmtNumber(v, 2)})`)));
  sel.addEventListener("change", () => ctx.setGround(Number(sel.value)));
  const deg = (v: number | null) => (v === null ? "–" : fmtUnit(v, "°", 0));
  const upright = (need: number, have: number | null) =>
    `${ctx.torque(need)} · ${t("physics.rover.gyrosHave")} ${have === null ? "–" : ctx.torque(have)}${have !== null && have >= need ? " ✓" : ""}`;
  const speed = `${fmtUnit(r.maxSpeedMs, "m/s", 1)} · ${fmtUnit(r.maxSpeedMs * 3.6, "km/h", 0)}`;
  const wheels = h("table", { class: "kv compact" },
    h("tr", {}, h("th", {}, t("physics.rover.wheel")), h("th", {}, t("physics.rover.load")), h("th", {}, t("physics.rover.drive")), h("th", {}, t("physics.rover.grip"))),
    ...r.wheels.map((w) => {
      const tr = h("tr", { class: "clickable", title: t("physics.rover.selectHint") },
        h("td", {}, ctx.blockName(w.grid, w.block)),
        h("td", { class: w.share < 0 ? "warn" : "" }, `${fmtUnit(w.loadKg / 1000, "t", 1)} (${fmtNumber(w.share * 100, 0)} %)`),
        h("td", {}, w.driven ? ctx.force(w.driveN) : t("physics.rover.notDriven")),
        h("td", {}, ctx.force(w.gripN)));
      tr.addEventListener("click", () => ctx.selectBlocks([[w.grid, w.block]]));
      return tr;
    }));
  return [
    h("div", { class: "phys-head" }, t("physics.rover.title", { count: r.wheels.length })),
    h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("physics.rover.groundLabel")), sel),
    h("table", { class: "kv compact" },
      row(t("physics.rover.driveTotal"), `${ctx.force(r.driveN)} · ${t("physics.rover.fast")} ${ctx.force(r.driveFastN)}`),
      row(t("physics.rover.accel"), `${fmtUnit(r.accelMs2, "m/s²", 1)} · ${t("physics.rover.fast")} ${fmtUnit(r.accelFastMs2, "m/s²", 1)}`),
      row(t("physics.rover.slope"), deg(r.maxSlopeDeg)),
      row(t("physics.rover.hold"), deg(r.holdSlopeDeg)),
      row(t("physics.rover.maxSpeed"), `${speed} (${t(`physics.rover.reason.${r.speedReason}`)})`),
      row(t("physics.rover.power"), `${ctx.mw(r.powerIdleMw)} · ${t("physics.rover.full")} ${ctx.mw(r.powerFullMw)}`)),
    wheels,
    h("table", { class: "kv compact" },
      row(t("physics.rover.comHeight"), fmtUnit(r.comHeightM, "m", 2)),
      row(t("physics.rover.tipSide"), deg(r.tipSideDeg)),
      row(t("physics.rover.tipLong"), deg(r.tipLongDeg)),
      r.uprightSideNm !== null ? row(t("physics.rover.uprightSide"), upright(r.uprightSideNm, r.gyroRollNm)) : "",
      r.uprightLongNm !== null ? row(t("physics.rover.uprightLong"), upright(r.uprightLongNm, r.gyroPitchNm)) : ""),
    h("p", { class: "hint small" }, t("physics.rover.note")),
  ];
}
