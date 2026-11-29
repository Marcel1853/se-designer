// Drehen (Phase 12): Gyros, Drehzeiten je Achse, „wie viele Gyros?“ und Drehmoment durch schiefen Schub.
// Rechnet im Kern (physics/gyro.rs, balance.rs); hier nur Darstellung und die Wunsch-Zeit.
import type { FlightReport, GyroReport } from "../api";
import { h } from "../dom";
import { fmtNumber, fmtUnit, lang, t } from "../i18n";

export interface GyroContext {
  target: number;
  setTarget: (s: number) => void;
  owned: () => string[] | null;
  mw: (v: number) => string;
}

/** Drehmoment lesbar: N·m, kN·m, MN·m */
export function torque(v: number): string {
  if (v >= 1e6) return fmtUnit(v / 1e6, "MN·m", 2);
  if (v >= 1e3) return fmtUnit(v / 1e3, "kN·m", 1);
  return fmtUnit(v, "N·m", 0);
}

function secs(v: number | null): string {
  if (v === null || !Number.isFinite(v)) return "–";
  return v < 100 ? fmtUnit(v, "s", 1) : fmtUnit(v / 60, "min", 1);
}

export function gyroSection(g: GyroReport, ctx: GyroContext): HTMLElement[] {
  const row = (k: string, v: string) => h("tr", {}, h("th", {}, k), h("td", {}, v));
  const head = (...c: string[]) => h("tr", {}, ...c.map((x) => h("th", {}, x)));
  const axes = h("table", { class: "kv compact" },
    head(t("physics.gyro.axis"), "90°", "180°", t("physics.gyro.toMax"), t("physics.gyro.stop")),
    ...g.axes.map((a) => h("tr", {},
      h("td", { title: `${t("physics.gyro.inertia")}: ${fmtNumber(a.inertia, 0)} kg·m² · ${torque(a.torqueNm)}` }, t(`physics.gyro.${a.axis}`)),
      h("td", {}, secs(a.time90S)), h("td", {}, secs(a.time180S)), h("td", {}, secs(a.timeToMaxS)), h("td", {}, secs(a.stopFromMaxS)))));
  const target = h("input", { type: "number", value: String(ctx.target), min: "0.5", step: "1" });
  target.addEventListener("change", () => { const v = Number(target.value); if (Number.isFinite(v) && v > 0) ctx.setTarget(v); });
  const owned = ctx.owned();
  const l = lang();
  const needs = g.needs.map((n) => {
    const locked = owned ? n.dlcs.some((d) => !owned.includes(d)) : false;
    const text = n.total === null ? t("physics.gyro.unreachable") : t("physics.gyro.needLine", { total: n.total, extra: n.extra ?? 0 });
    return h("tr", { class: locked ? "muted" : "" }, h("td", {}, `${n.name[l]}${locked ? " 🔒" : ""}`), h("td", {}, torque(n.forceNm)), h("td", {}, text));
  });
  return [
    h("div", { class: "phys-head" }, t("physics.gyro.title", { count: g.count })),
    h("table", { class: "kv compact" },
      row(t("physics.gyro.torque"), torque(g.torqueNm)),
      row(t("physics.gyro.power"), ctx.mw(g.powerMw)),
      row(t("physics.gyro.maxSpeed"), `${fmtUnit((g.maxSpeedRadS * 180) / Math.PI, "°/s", 0)}`)),
    axes,
    h("label", { class: "phys-field" }, h("span", { class: "hint small" }, t("physics.gyro.target")), h("span", { class: "phys-num" }, target, h("span", { class: "hint small" }, "s"))),
    h("table", { class: "kv compact" }, head(t("physics.gyro.type"), t("physics.gyro.torque"), t("physics.gyro.needed")), ...needs),
  ];
}

/** Drehmoment durch schiefen Schub je Richtung */
export function balanceSection(r: FlightReport): HTMLElement[] {
  if (!r.balance.length) return [];
  const rows = r.balance.map((b) => {
    const total = Math.hypot(...b.torqueNm);
    const cls = b.gyrosOk === false ? "warn" : "";
    const state = total < 1 ? t("physics.balance.none") : b.gyrosOk === null ? "" : b.gyrosOk ? t("physics.balance.ok") : t("physics.balance.bad");
    return h("tr", {}, h("td", {}, t(`physics.dir.${b.dir}`)), h("td", { class: cls, title: ["yaw", "pitch", "roll"].map((a, k) => `${t(`physics.gyro.${a}`)} ${torque(b.torqueNm[k])}`).join(" · ") }, torque(total)), h("td", { class: cls }, state));
  });
  return [
    h("div", { class: "phys-head" }, t("physics.balance.title")),
    h("table", { class: "kv compact" }, h("tr", {}, h("th", {}, t("physics.balance.dir")), h("th", {}, t("physics.balance.torque")), h("th", {}, "")), ...rows),
    h("p", { class: "hint small" }, t("physics.balance.note")),
  ];
}
