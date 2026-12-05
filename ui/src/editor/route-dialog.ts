// Förderweg legen (Phase 42): Fenster mit Rohrart (gerades Stück, Kurve), offener Seite verstärkter Rohre und dem
// Schalter „Durch Wände“. Die Einstellungen bleiben gespeichert (view-prefs). Die Arbeit macht der Kern
// (crates/core/src/conveyor/route.rs).
import type { OpenSide, RouteOptions, TubeChoice, TubeLists } from "../api";
import { h } from "../dom";
import { lang, t } from "../i18n";
import { getPref, setPref } from "./view-prefs";

const SIDES: OpenSide[] = ["room", "outside", "up", "down"];
const KEY = { straight: "se-route-straight", curve: "se-route-curve", side: "se-route-open", walls: "se-route-walls" };

/** Zuletzt benutzte Einstellungen (Standard: Standardrohre, offene Seite zum Raum, nicht durch Wände) */
export function savedRouteOptions(): RouteOptions {
  const side = getPref(KEY.side) as OpenSide | null;
  return {
    straight: getPref(KEY.straight) || null,
    curve: getPref(KEY.curve) || null,
    openSide: side && SIDES.includes(side) ? side : "room",
    throughWalls: getPref(KEY.walls) === "1",
  };
}

function tubeSelect(list: TubeChoice[], value: string | null): HTMLSelectElement {
  const known = list.some((c) => c.subtypeId === value);
  return h("select", {},
    h("option", { value: "", selected: !known }, t("route.standard")),
    ...list.map((c) => h("option", { value: c.subtypeId, selected: c.subtypeId === value }, c.name[lang()] || c.subtypeId)));
}

/** Fenster zeigen; Ergebnis bei „Legen“, null bei Abbrechen. `targets` = Zahl der Ziele (ausgewählte Blöcke − 1) */
export function routeDialog(lists: TubeLists, targets: number): Promise<RouteOptions | null> {
  return new Promise((resolve) => {
    const saved = savedRouteOptions();
    const straight = tubeSelect(lists.straight, saved.straight);
    const curve = tubeSelect(lists.curve, saved.curve);
    const side = h("select", {}, ...SIDES.map((s) => h("option", { value: s, selected: s === saved.openSide }, t(`route.side.${s}`))));
    const walls = h("input", { type: "checkbox", checked: saved.throughWalls });
    const close = (r: RouteOptions | null) => { overlay.remove(); window.removeEventListener("keydown", keys, true); resolve(r); };
    const ok = () => {
      const r: RouteOptions = { straight: straight.value || null, curve: curve.value || null, openSide: side.value as OpenSide, throughWalls: walls.checked };
      setPref(KEY.straight, r.straight ?? "");
      setPref(KEY.curve, r.curve ?? "");
      setPref(KEY.side, r.openSide);
      setPref(KEY.walls, r.throughWalls ? "1" : "0");
      close(r);
    };
    const keys = (e: KeyboardEvent) => {
      if (e.key === "Escape") { e.stopPropagation(); close(null); }
      if (e.key === "Enter") { e.stopPropagation(); e.preventDefault(); ok(); }
      e.stopPropagation(); // Tasten nicht an den Editor weitergeben
    };
    const field = (label: string, el: HTMLElement) => h("label", { class: "phys-field" }, h("span", { class: "hint small" }, label), el);
    const overlay = h("div", { class: "nd-overlay" },
      h("div", { class: "nd-box route-box", role: "dialog", "aria-label": t("route.title") },
        h("div", { class: "nd-title" }, t("route.title")),
        h("p", { class: "hint small" }, targets > 1 ? t("route.introMulti", { n: targets }) : t("route.intro")),
        field(t("route.straight"), straight),
        field(t("route.curve"), curve),
        h("div", { class: "hint small" }, t("route.kindHint")),
        field(t("route.openSide"), side),
        h("label", { class: "check" }, walls, t("route.walls")),
        h("div", { class: "hint small" }, t("route.wallsHint")),
        h("div", { class: "row nd-buttons" },
          h("button", { type: "button", onclick: () => close(null) }, t("editor.cancel")),
          h("button", { class: "primary", type: "button", onclick: ok }, t("route.lay")))));
    overlay.addEventListener("pointerdown", (e) => { if (e.target === overlay) close(null); });
    window.addEventListener("keydown", keys, true);
    document.body.append(overlay);
  });
}
