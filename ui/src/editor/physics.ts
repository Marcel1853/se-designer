// Physik der offenen Blaupause (Phase 4): Planet, Höhe, Fracht → Schub je Richtung, TWR, Schweben, Strom, Wasserstoff.
// Rechnet im Kern (analyze_flight); hier nur Eingaben, Darstellung und die offen gelegten Annahmen und Formeln.
import { api, type Cargo, type FlightReport, type ItemOption, type PlanetOption } from "../api";
import { testHooks } from "../testing";
import { clear, h } from "../dom";
import { fmtNumber, fmtUnit, lang, t } from "../i18n";
import { balanceSection, gyroSection, torque } from "./gyro";
import { roverSection } from "./rover";
import { altitudeChart } from "./altitude-chart";
import { JointsForm } from "./physics-joints";

const DIRS = ["forward", "backward", "up", "down", "left", "right"] as const;

/** Formeln, die im UI offen gezeigt werden (Schlüssel physics.formula.*) */
const FORMULAS = ["gravity", "gravityLimit", "density", "thrust", "power", "fuel", "consumption", "twr", "hover", "inertia", "gyroTorque", "gyroAccel", "gyroBrake", "thrustTorque", "tip", "wheelLoad", "wheelDrive", "wheelGrip", "wheelSlope", "wheelSpeed", "wheelPower"];

interface State {
  planet: string; // "" = Weltraum
  diameterKm: number;
  altitudeM: number;
  cargoKind: Cargo["kind"];
  cargoT: number;
  fillPct: number;
  item: string;
  invMult: number;
  up: string;
  ground: number;
  target180: number;
  /** Phase 31: angedockte Schiffe ausklammern, Gelenke verstellen */
  exclude: boolean;
  joints: Record<string, number>;
}

export class PhysicsPanel {
  readonly el = h("div", { class: "phys" });
  private form = h("div", { class: "phys-form" });
  private out = h("div", { class: "phys-out" });
  private planets: PlanetOption[] = [];
  private items: ItemOption[] = [];
  private report: FlightReport | null = null;
  private error = "";
  private loaded = false;
  private pending = 0;
  /** aufgeklappte Bereiche bleiben beim Neurechnen offen */
  private open = { notes: false, formulas: false };
  private s: State = { planet: "EarthLike", diameterKm: 120, altitudeM: 0, cargoKind: "none", cargoT: 0, fillPct: 100, item: "Ore/Stone", invMult: 1, up: "up", ground: 1, target180: 10, exclude: false, joints: {} };

  /** Art der Blaupause laut Nutzer (null = aus den Blöcken ableiten), setzt der Editor */
  kind: "ship" | "rover" | "station" | null = null;

  /** Blockname für Meldungen (setzt der Editor) */
  blockName: (grid: number, block: number) => string = () => "?";
  /** Eigene DLCs (setzt der Editor; null = alle) */
  owned: () => string[] | null = () => null;
  /** Neues Ergebnis (für das Overlay; setzt der Editor) */
  onReport: (r: FlightReport | null) => void = () => {};
  /** Blöcke auswählen und zeigen (setzt der Editor) */
  selectBlocks: (list: Array<[number, number]>) => void = () => {};

  /** Eingaben je Blaupause merken (Schlüssel = Pfad; nicht im Testmodus) */
  private bpKey: string | null = null;

  private jointsForm = new JointsForm({
    state: () => this.s,
    set: (patch) => { this.set(patch); this.jointsForm.render(); },
    blockName: (g, b) => this.blockName(g, b),
    selectBlocks: (list) => this.selectBlocks(list),
  });

  constructor() {
    this.el.append(this.form, this.out);
  }

  /** Andere Blaupause geöffnet: deren gemerkte Eingaben laden (neue Blaupausen behalten die aktuellen) */
  useBlueprint(path: string | null): void {
    this.bpKey = path && !testHooks.active ? `se-phys:${path}` : null;
    // Gelenke gehören zur jeweiligen Blaupause
    this.s.joints = {};
    this.s.exclude = false;
    if (!this.bpKey) return;
    try {
      const saved = localStorage.getItem(this.bpKey);
      if (saved) Object.assign(this.s, JSON.parse(saved) as Partial<State>);
    } catch { /* ohne Speicher oder kaputter Eintrag */ }
    this.renderForm();
  }

  /** Planeten und Gegenstände laden (nach dem Katalog). */
  async loadOptions(): Promise<void> {
    try {
      const o = await api.physicsOptions();
      this.planets = o.planets;
      this.items = o.items;
      this.loaded = true;
      const p = this.planets.find((x) => x.id === this.s.planet) ?? this.planets[0];
      if (p && this.s.planet) { this.s.planet = p.id; this.s.diameterKm = p.diameterM / 1000; }
      if (!this.items.some((i) => i.id === this.s.item) && this.items[0]) this.s.item = this.items[0].id;
    } catch (e) {
      this.error = String(e);
    }
    this.render();
  }

  /** Neu rechnen (Blaupause oder Eingabe geändert); nur das letzte Ergebnis zählt. */
  async refresh(): Promise<void> {
    if (!this.loaded) await this.loadOptions();
    const id = ++this.pending;
    const s = this.s;
    const cargo: Cargo = s.cargoKind === "mass" ? { kind: "mass", kg: s.cargoT * 1000 }
      : s.cargoKind === "fill" ? { kind: "fill", fraction: s.fillPct / 100, item: s.item }
      : s.cargoKind === "blueprint" ? { kind: "blueprint" } : { kind: "none" };
    try {
      await this.jointsForm.reload();
      if (id !== this.pending) return;
      const r = await api.analyzeFlight({ planet: s.planet || null, diameterM: s.diameterKm * 1000, altitudeM: s.altitudeM, cargo, inventoryMultiplier: s.invMult, up: s.up, groundFriction: s.ground, target180S: s.target180, kind: this.kind, ...this.jointsForm.input() });
      if (id !== this.pending) return;
      this.report = r;
      this.error = "";
      this.onReport(r);
    } catch (e) {
      if (id !== this.pending) return;
      this.report = null;
      this.error = String(e);
    }
    this.renderOut();
  }

  render(): void {
    this.renderForm();
    this.renderOut();
  }

  // ---------- Eingaben ----------

  private set(patch: Partial<State>, redrawForm = false): void {
    Object.assign(this.s, patch);
    if (this.bpKey) try { localStorage.setItem(this.bpKey, JSON.stringify(this.s)); } catch { /* ohne Speicher */ }
    if (redrawForm) this.renderForm();
    void this.refresh();
  }

  private num(value: number, step: number, min: number, on: (v: number) => void, unit: string): HTMLElement {
    const input = h("input", { type: "number", value: String(value), step: String(step), min: String(min) });
    input.addEventListener("change", () => {
      const v = Number(input.value);
      if (Number.isFinite(v) && v >= min) on(v);
    });
    return h("span", { class: "phys-num" }, input, h("span", { class: "hint small" }, unit));
  }

  private renderForm(): void {
    clear(this.form);
    const s = this.s;
    const l = lang();
    const field = (label: string, ...c: Array<Node | string>) => h("label", { class: "phys-field" }, h("span", { class: "hint small" }, label), ...c);

    const planetSel = h("select", {},
      h("option", { value: "", selected: !s.planet }, t("physics.space")),
      ...this.planets.map((p) => h("option", { value: p.id, selected: p.id === s.planet },
        `${p.name[l]}${p.modId ? ` (${t("physics.mod")})` : ""}`)));
    planetSel.addEventListener("change", () => {
      const p = this.planets.find((x) => x.id === planetSel.value);
      this.set({ planet: planetSel.value, diameterKm: p ? p.diameterM / 1000 : s.diameterKm }, true);
    });
    const planet = this.planets.find((p) => p.id === s.planet);
    const diaHint = planet ? h("span", { class: planet.diameterSource === "assumed" ? "warn small" : "hint small" },
      t(`physics.diameter.${planet.diameterSource}`, { value: fmtNumber(planet.diameterM / 1000, 3) })) : "";

    const upSel = h("select", {}, ...DIRS.map((d) => h("option", { value: d, selected: d === s.up }, t(`physics.dir.${d}`))));
    upSel.addEventListener("change", () => this.set({ up: upSel.value }));

    const cargoSel = h("select", {}, ...(["none", "mass", "fill", "blueprint"] as const).map((k) => h("option", { value: k, selected: k === s.cargoKind }, t(`physics.cargo.${k}`))));
    cargoSel.addEventListener("change", () => this.set({ cargoKind: cargoSel.value as Cargo["kind"] }, true));
    const itemSel = h("select", {}, ...this.items.map((i) => h("option", { value: i.id, selected: i.id === s.item }, `${i.name[l]} (${i.id.split("/")[0]})`)));
    itemSel.addEventListener("change", () => this.set({ item: itemSel.value }));

    this.form.append(
      field(t("physics.planet"), planetSel),
      s.planet ? h("div", { class: "phys-row" },
        field(t("physics.diameterLabel"), this.num(s.diameterKm, 1, 1, (v) => this.set({ diameterKm: v }), "km")),
        field(t("physics.altitude"), this.num(s.altitudeM, 100, 0, (v) => this.set({ altitudeM: v }), "m"))) : "",
      diaHint,
      h("div", { class: "phys-row" },
        field(t("physics.upDir"), upSel),
        field(t("physics.cargoLabel"), cargoSel)),
      s.cargoKind === "mass" ? field(t("physics.cargoMass"), this.num(s.cargoT, 1, 0, (v) => this.set({ cargoT: v }), "t")) : "",
      s.cargoKind === "fill" ? h("div", { class: "phys-row" },
        field(t("physics.fill"), this.num(s.fillPct, 5, 0, (v) => this.set({ fillPct: Math.min(v, 100) }), "%")),
        field(t("physics.invMult"), this.num(s.invMult, 1, 0, (v) => this.set({ invMult: v }), "×"))) : "",
      s.cargoKind === "fill" ? field(t("physics.item"), itemSel) : "",
      this.jointsForm.el,
    );
  }

  // ---------- Ergebnis ----------

  private details(key: "notes" | "formulas", important: boolean, ...children: Array<Node | string>): HTMLElement {
    const d = h("details", { class: "phys-notes", open: this.open[key] || important }, ...children);
    d.addEventListener("toggle", () => { this.open[key] = d.open; });
    return d;
  }

  private renderOut(): void {
    clear(this.out);
    if (this.error) { this.out.append(h("p", { class: "error small" }, this.error)); return; }
    const r = this.report;
    if (!r) { this.out.append(h("p", { class: "hint small" }, t("physics.calculating"))); return; }
    const row = (k: string, v: Node | string, cls = "") => h("tr", { class: cls }, h("th", {}, k), h("td", {}, v));
    const space = !r.planet || r.gravityG === 0;
    // Je nach Art ausblenden: Station ohne Flug und Räder; Fahrzeug zeigt Flugwerte erst, wenn Triebwerke dran sind
    const flight = r.kind === "ship" || (r.kind === "rover" && r.thrusters > 0);
    const moving = r.kind !== "station";

    // Ampel
    const up = r.directions.find((d) => d.dir === r.up);
    if (flight) this.out.append(h("div", { class: `traffic ${r.traffic}` },
      h("span", { class: "traffic-dot" }),
      h("div", {},
        h("strong", {}, t(`physics.traffic.${r.traffic}`)),
        h("div", { class: "small" }, up?.twr != null
          ? t("physics.trafficLine", { dir: t(`physics.dir.${r.up}`), twr: fmtNumber(up.twr, 2) })
          : t("physics.noGravity")))));

    // Probleme (Phase 23): rot = scheitert im Spiel, gelb = knapp bzw. Hinweis
    this.out.append(h("div", { class: "phys-head" }, t("physics.issuesTitle")),
      r.issues.length
        ? h("ul", { class: "phys-issues" }, ...r.issues.map((i) => {
          const [a, b] = i.value.split("|");
          return h("li", { class: i.severity }, t(`physics.issue.${i.code}`, { value: a, count: Number(a) || 0, n: a, s: b ? fmtNumber(Number(b), 0) : "" }));
        }))
        : h("p", { class: "ok small" }, t("physics.issuesNone")));

    // Masse und Umgebung
    this.out.append(h("table", { class: "kv compact" },
      row(t("physics.massEmpty"), fmtUnit(r.emptyKg / 1000, "t", 1)),
      r.cargoKg ? row(t("physics.massCargo"), fmtUnit(r.cargoKg / 1000, "t", 1)) : "",
      row(t("physics.massTotal"), h("strong", {}, fmtUnit(r.massKg / 1000, "t", 1))),
      row(t("physics.pcu"), fmtNumber(r.pcu, 0)),
      r.cargoL ? row(t("physics.cargoVolume"), fmtUnit(r.cargoL / 1000, "m³", 1)) : "",
      row(t("physics.comOffset"), comOffset(r.comOffset)),
      r.planet ? row(t("physics.gravity"), `${fmtNumber(r.gravityG, 3)} g · ${fmtUnit(r.gravityG * 9.81, "m/s²", 2)}`) : "",
      r.planet ? row(t("physics.airDensity"), fmtNumber(r.airDensity, 3)) : "",
      moving ? row(t("physics.reference"), r.referenceCockpit ?? t("physics.gridAxes")) : ""));

    if (flight) {
      // Schub je Richtung
      const weightN = r.massKg * r.gravityG * 9.81;
      const max = Math.max(1, weightN * 1.05, ...r.directions.map((d) => d.thrustN));
      const table = h("table", { class: "phys-dirs" },
        h("thead", {}, h("tr", {}, h("th", {}, t("physics.direction")), h("th", {}, t("physics.thrust")), h("th", {}, space ? "m/s²" : "TWR"))));
      const body = h("tbody");
      for (const d of DIRS) {
        const x = r.directions.find((e) => e.dir === d)!;
        const cls = x.twr == null ? "" : x.twr >= 1.5 ? "ok" : x.twr >= 1 ? "warn" : "error";
        body.append(h("tr", { class: d === r.up ? "is-up" : "", title: x.byKind.map(([k, n]) => `${t(`physics.kind.${k}`, { defaultValue: k })}: ${force(n)}`).join("\n") || t("physics.noThrusters") },
          h("td", {}, t(`physics.dir.${d}`), d === r.up ? h("span", { class: "badge" }, "↑") : ""),
          h("td", {}, h("div", { class: "bar" }, h("span", { style: `width:${(100 * x.thrustN) / max}%` }),
            // Bedarfsmarke: so viel braucht die Richtung nach oben, um das Gewicht zu tragen
            d === r.up && !space ? h("i", { class: "bar-need", title: t("physics.needMark", { force: force(weightN) }), style: `left:${(100 * weightN) / max}%` }) : ""), force(x.thrustN)),
          h("td", { class: space ? "" : cls }, space ? fmtNumber(x.accelMs2, 2) : x.twr == null ? "–" : fmtNumber(x.twr, 2))));
      }
      table.append(body);
      this.out.append(h("div", { class: "phys-head" }, t("physics.thrustTitle", { count: r.thrusters })), table,
        !space ? h("p", { class: "hint small" }, t("physics.needMarkHint")) : "");

      // Abheben: stärkste Schwerkraft, in der das Schiff noch abhebt
      const lift = (g: number | null) => (g == null ? h("span", { class: "error" }, t("physics.liftNo")) : h("span", {}, t("physics.liftUpTo", { g: fmtNumber(g, 2) })));
      this.out.append(h("div", { class: "phys-head" }, t("physics.liftTitle")), h("table", { class: "kv compact" },
        row(t("physics.liftVacuum"), lift(r.liftoffVacuumG)),
        row(t("physics.liftAir"), lift(r.liftoffAirG))),
        h("p", { class: "hint small" }, t("physics.liftHint")));

      // Schweben
      if (r.planet) {
        const hv = r.hover;
        const range = (a: number, b: number) => `${km(a)} – ${km(b)}`;
        this.out.append(h("div", { class: "phys-head" }, t("physics.hoverTitle")), h("table", { class: "kv compact" },
          row(t("physics.hoverHere"), hv.throttle != null ? t("physics.hoverThrottle", { pct: fmtNumber(hv.throttle * 100, 0) }) : t("physics.hoverNo"), hv.throttle != null ? "" : "error"),
          row(t("physics.hoverMax"), hv.everywhere ? t("physics.hoverEverywhere") : hv.maxAltitudeM != null ? km(hv.maxAltitudeM) : t("physics.hoverNotGround")),
          hv.ranges.length > 1 || (hv.ranges.length === 1 && hv.ranges[0][0] > 0)
            ? row(t("physics.hoverRanges"), hv.ranges.map(([a, b]) => range(a, b)).join(", ")) : "",
          row(t("physics.atmoTop"), r.planet.hasAtmosphere ? km(r.planet.atmosphereAltitudeM) : t("physics.noAtmo")),
          row(t("physics.gravityLimit"), km(r.planet.gravityLimitAltitudeM))));
        const chart = altitudeChart(hv.profile, r.altitudeM);
        if (chart) this.out.append(chart);
      }
    }

    // Strom und Wasserstoff
    const p = r.power;
    const balance = (need: number) => {
      const d = p.generationMw - need;
      return h("span", { class: d >= 0 ? "ok" : "error" }, `${d >= 0 ? "+" : ""}${mw(d)}`);
    };
    this.out.append(h("div", { class: "phys-head" }, t("physics.powerTitle")), h("table", { class: "kv compact" },
      row(t("physics.generation"), mw(p.generationMw)),
      ...p.generators.map(([k, n, v]) => row(`${t(`physics.gen.${k}`, { defaultValue: k })} ×${n}`, mw(v), "sub")),
      p.batteryMwh ? row(t("physics.battery"), fmtUnit(p.batteryMwh, "MWh", 2)) : "",
      r.thrusters ? row(t("physics.needIdle"), h("span", {}, mw(p.idleMw), " ", balance(p.idleMw))) : "",
      p.hoverMw != null ? row(t("physics.needHover"), h("span", {}, mw(p.hoverMw), " ", balance(p.hoverMw))) : "",
      r.thrusters ? row(t("physics.needFull"), h("span", {}, mw(p.fullMw), " ", balance(p.fullMw))) : "",
      p.batteryMwh && p.hoverMw ? row(t("physics.batteryTime"), duration((p.batteryMwh / p.hoverMw) * 3600)) : ""));
    if (p.consumers.length) {
      // weitere Verbraucher: Angaben laut Definition, nicht gemessen – Bedarf hängt vom Betrieb ab
      const l = lang();
      const list = h("details", { class: "phys-consumers" }, h("summary", {}, t("physics.consumersList", { count: p.consumers.length })),
        h("table", { class: "kv compact" }, ...p.consumers.map((c) => h("tr", { title: `${c.maxField}${c.idleField ? ` / ${c.idleField}` : ""}` },
          h("th", {}, `${c.name[l]} ×${c.count}`), h("td", {}, mw(c.maxMw), c.idleField ? h("span", { class: "hint" }, ` (${mw(c.idleMw)})`) : "")))));
      this.out.append(h("table", { class: "kv compact" },
        row(t("physics.consumersMax"), h("span", {}, mw(p.consumersMaxMw), " ", balance(p.consumersMaxMw))),
        row(t("physics.consumersIdle"), mw(p.consumersIdleMw)),
        row(t("physics.allMax"), h("span", {}, mw(p.consumersMaxMw + p.fullMw), " ", balance(p.consumersMaxMw + p.fullMw)))),
        list, h("p", { class: "hint small" }, t("physics.consumersNote")));
    }
    if (p.h2FullLps > 0 || p.h2TankL > 0) {
      this.out.append(h("div", { class: "phys-head" }, t("physics.h2Title")), h("table", { class: "kv compact" },
        row(t("physics.h2Tank"), fmtUnit(p.h2TankL, "L", 0)),
        p.h2HoverLps != null ? row(t("physics.h2Hover"), fmtUnit(p.h2HoverLps, "L/s", 1)) : "",
        row(t("physics.h2Full"), fmtUnit(p.h2FullLps, "L/s", 1)),
        p.h2HoverLps && p.h2TankL ? row(t("physics.h2HoverTime"), duration(p.h2TankL / p.h2HoverLps)) : "",
        p.h2FullLps && p.h2TankL ? row(t("physics.h2FullTime"), duration(p.h2TankL / p.h2FullLps)) : ""));
    }

    // Triebwerksflammen
    if (flight && r.flameHits.length) {
      const byThruster = new Map<string, number[]>();
      for (const fh of r.flameHits) {
        const k = `${fh.grid}:${fh.thruster}`;
        if (!byThruster.has(k)) byThruster.set(k, []);
        byThruster.get(k)!.push(fh.block);
      }
      this.out.append(h("div", { class: "phys-head" }, t("physics.flamesTitle")),
        h("p", { class: "warn small" }, t("physics.flameWarn", { count: byThruster.size })),
        ...[...byThruster.entries()].map(([k, blocks]) => {
          const [g, ti] = k.split(":").map(Number);
          return h("button", { class: "air-item open", onclick: () => this.selectBlocks([[g, ti], ...blocks.map((b) => [g, b] as [number, number])]) },
            h("strong", {}, this.blockName(g, ti)),
            h("span", { class: "small" }, t("physics.flameHits", { blocks: blocks.slice(0, 4).map((b) => this.blockName(g, b)).join(", ") + (blocks.length > 4 ? ` +${blocks.length - 4}` : "") })));
        }),
        h("p", { class: "hint small" }, t("physics.flameNote")));
    }

    // Drehen: Gyros und schiefer Schub
    const showGyro = !!r.gyro && (r.kind === "ship" || (r.kind === "rover" && r.gyro.count > 0));
    if (showGyro && r.gyro) this.out.append(...gyroSection(r.gyro, { target: this.s.target180, setTarget: (v) => this.set({ target180: v }), owned: this.owned, mw }));
    if (flight) this.out.append(...balanceSection(r));
    // Fahrzeug mit Rädern
    if (moving && r.rover) {
      this.out.append(...roverSection(r.rover, {
        ground: this.s.ground, setGround: (v) => this.set({ ground: v }), blockName: this.blockName,
        selectBlocks: this.selectBlocks, force, mw, torque,
      }));
    }

    // Annahmen und Formeln
    const hidden = new Set(flight ? [] : ["traffic", "staticGrid", ...(moving ? [] : ["noCockpit"])]);
    const notes = [...r.notes.filter((n) => !hidden.has(n.key)), ...(showGyro ? r.gyro?.notes ?? [] : []), ...(moving ? r.rover?.notes ?? [] : [])];
    this.out.append(
      notes.length ? this.details("notes", notes.some((n) => n.assumed && n.key !== "traffic" && n.key !== "otherConsumers"),
        h("summary", {}, t("physics.notesTitle", { count: notes.length })),
        ...notes.map((n) => h("div", { class: n.assumed ? "note assumed" : "note" },
          h("span", { class: "badge" }, n.assumed ? t("physics.assumed") : t("physics.info")),
          t(`physics.note.${n.key}`, { value: n.value })))) : "",
      this.details("formulas", false,
        h("summary", {}, t("physics.formulasTitle")),
        ...FORMULAS.map((f) => h("div", { class: "formula" }, h("strong", {}, t(`physics.formula.${f}.name`)), h("code", {}, t(`physics.formula.${f}.text`)))),
        h("p", { class: "hint small" }, t("physics.formulaSource"))),
    );
  }
}

function force(n: number): string {
  if (n >= 1e6) return fmtUnit(n / 1e6, "MN", 2);
  if (n >= 1e3) return fmtUnit(n / 1e3, "kN", 1);
  return fmtUnit(n, "N", 0);
}

function mw(v: number): string {
  return Math.abs(v) >= 1 ? fmtUnit(v, "MW", 2) : fmtUnit(v * 1000, "kW", 1);
}

function km(m: number): string {
  return m >= 1000 ? fmtUnit(m / 1000, "km", 2) : fmtUnit(m, "m", 0);
}

function duration(s: number): string {
  if (!Number.isFinite(s)) return "∞";
  if (s < 120) return fmtUnit(s, "s", 0);
  if (s < 7200) return fmtUnit(s / 60, "min", 1);
  return fmtUnit(s / 3600, "h", 1);
}

/** Abstand Schwerpunkt → Mitte in Worten: „1,2 m hinten · 0,4 m unten“ */
function comOffset(v: [number, number, number]): string {
  const parts: string[] = [];
  const names: Array<[string, string]> = [["right", "left"], ["up", "down"], ["forward", "backward"]];
  v.forEach((x, k) => { if (Math.abs(x) >= 0.05) parts.push(`${fmtUnit(Math.abs(x), "m", 1)} ${t(`physics.dir.${x > 0 ? names[k][0] : names[k][1]}`)}`); });
  return parts.length ? parts.join(" · ") : t("physics.comCentered");
}
