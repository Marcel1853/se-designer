// Datentypen der Tauri-Befehle: Planeten, Physik, Bauanleitung, Blockeinstellungen, Luft, Inventar, Terminal.
import type { BlockEntry, BlueprintKind, DlcRow, EditResponse, LocalizedName, Vec3 } from "./types";

export interface PlanetRow {
  subtypeId: string;
  surfaceGravityG: number | null;
  hasAtmosphere: boolean | null;
  modId: string | null;
}

export interface LoadReport {
  filesRead: number;
  errors: string[];
  overrides: Override[];
  millis: number;
}
export type DefSource = { kind: "vanilla" } | { kind: "mod"; workshopId: string };
/** Eine Definition hat eine frühere ersetzt (spätere Mods gewinnen) */
export interface Override { kind: string; id: string; previous: { source: DefSource; file: string }; by: { source: DefSource; file: string } }

export interface CatalogView {
  blocks: BlockEntry[];
  planets: PlanetRow[];
  componentCount: number;
  recipeCount: number;
  report: LoadReport;
  missingMods: string[];
  modNames: Record<string, string>;
  dlcs: DlcRow[];
  categories: Array<{ name: string; displayName: LocalizedName; items: string[] }>;
  groups: Array<{ id: string; name: LocalizedName; blocks: string[] }>;
  /** Funktionsgruppen (Phase 25): Schlüssel und Name der Spielkategorie */
  functions: Array<{ key: string; name: LocalizedName | null }>;
}

export interface PlanetOption {
  id: string;
  name: LocalizedName;
  modId: string | null;
  diameterM: number;
  diameterSource: "scenario" | "tie" | "assumed";
  surfaceG: number | null;
  hasAtmosphere: boolean;
}

export interface ItemOption {
  id: string;
  name: LocalizedName;
  kgPerL: number;
}

export type Cargo = { kind: "none" } | { kind: "mass"; kg: number } | { kind: "fill"; fraction: number; item: string } | { kind: "blueprint" };

export interface FlightInput {
  planet: string | null;
  diameterM: number;
  altitudeM: number;
  cargo: Cargo;
  inventoryMultiplier: number;
  up: string;
  /** Reibung des Bodens für Rover (1 = Standard) */
  groundFriction?: number;
  /** Gyros: Wunsch-Zeit für 180° (s) */
  target180S?: number;
  /** Art laut Nutzer; fehlt = aus den Blöcken ableiten */
  kind?: BlueprintKind | null;
  /** Phase 31: Grids ohne Gelenk-Verbindung zu Grid 0 nicht mitrechnen */
  excludeSeparate?: boolean;
  /** Phase 31: Gelenke verstellen (Grad bzw. Meter) */
  joints?: Array<{ grid: number; block: number; value: number }>;
}

/** Gelenk für die Physik (Phase 31) */
export interface PhysicsJoint {
  grid: number;
  block: number;
  topGrid: number;
  kind: "rotate" | "slide";
  current: number;
  limits: [number, number] | null;
}

export interface PhysicsLinks {
  joints: PhysicsJoint[];
  separate: number[];
  docked: number[];
}

/** Bezug „vorne“ (Phase 39), Richtungen in Achsen von Grid 0 */
export interface CockpitRef { grid: number; block: number; name: string; forward: Vec3; up: Vec3; main: boolean }
export interface PhysicsReference { forward: Vec3; up: Vec3; chosen: number | null; cockpits: CockpitRef[]; ambiguous: boolean }

export interface RoverReport {
  centerOfMass: Vec3;
  wheels: Array<{ grid: number; block: number; subtype: string; share: number; loadKg: number; driven: boolean; driveN: number; gripN: number; radiusM: number; mu: number; contact: Vec3 }>;
  driveN: number;
  driveFastN: number;
  accelMs2: number;
  accelFastMs2: number;
  maxSlopeDeg: number | null;
  holdSlopeDeg: number | null;
  maxSpeedMs: number;
  speedReason: string;
  powerIdleMw: number;
  powerFullMw: number;
  groundFriction: number;
  comHeightM: number;
  tipSideDeg: number | null;
  tipLongDeg: number | null;
  uprightSideNm: number | null;
  uprightLongNm: number | null;
  gyroRollNm: number | null;
  gyroPitchNm: number | null;
  notes: Note[];
}

export interface PlanetModel {
  id: string;
  radiusM: number;
  minRadiusM: number;
  maxRadiusM: number;
  surfaceG: number;
  falloff: number;
  hasAtmosphere: boolean;
  density: number;
  atmosphereAltitudeM: number;
  gravityLimitAltitudeM: number;
}

export interface DirResult {
  dir: string;
  thrustN: number;
  accelMs2: number;
  twr: number | null;
  byKind: Array<[string, number]>;
  count: number;
}

export interface Note {
  key: string;
  value: string;
  assumed: boolean;
}

export interface FlightReport {
  emptyKg: number;
  cargoKg: number;
  massKg: number;
  blocks: number;
  unknownMass: number;
  cargoL: number;
  planet: PlanetModel | null;
  altitudeM: number;
  gravityG: number;
  airDensity: number;
  directions: DirResult[];
  up: string;
  traffic: "green" | "yellow" | "red" | "none";
  hover: { throttle: number | null; ranges: Array<[number, number]>; maxAltitudeM: number | null; everywhere: boolean;
    /** [Höhe m, Schub nach oben N, Gewicht N] */
    profile: Array<[number, number, number]> };
  power: {
    generators: Array<[string, number, number]>;
    generationMw: number;
    batteryMwh: number;
    idleMw: number;
    hoverMw: number | null;
    fullMw: number;
    h2HoverLps: number | null;
    h2FullLps: number;
    h2TankL: number;
    /** weitere Verbraucher laut Definition (Feldname je Zeile) */
    consumers: Array<{ name: LocalizedName; count: number; maxMw: number; idleMw: number; maxField: string; idleField: string | null }>;
    consumersMaxMw: number;
    consumersIdleMw: number;
  };
  thrusters: number;
  referenceCockpit: string | null;
  scriptMods: string[];
  notes: Note[];
  flameHits: Array<{ grid: number; thruster: number; block: number }>;
  rover: RoverReport | null;
  centerOfMass: Vec3;
  /** Mitte des Umrisses (Grid 0, m) */
  center: Vec3;
  /** Schwerpunkt minus Mitte: rechts, oben, vorn (m) */
  comOffset: Vec3;
  gyro: GyroReport | null;
  balance: Array<{ dir: string; forceN: number; torqueNm: Vec3; center: Vec3; forceDir: Vec3; gyrosOk: boolean | null }>;
  /** PCU der Blaupause */
  pcu: number;
  /** höchste Schwerkraft (g) zum Abheben ohne Luft bzw. in Luft; null = kein Schub nach oben */
  liftoffVacuumG: number | null;
  liftoffAirG: number | null;
  /** Probleme: Kennung, „error“/„warn“, Wert für den Text */
  issues: Array<{ code: string; severity: "error" | "warn"; value: string }>;
  /** Art, nach der geprüft wurde */
  kind: BlueprintKind;
}

export interface GyroReport {
  count: number;
  torqueNm: number;
  powerMw: number;
  maxSpeedRadS: number;
  /** Zeiten: null = nicht erreichbar (ohne Gyros) */
  axes: Array<{ axis: string; inertia: number; torqueNm: number; accelRadS2: number; timeToMaxS: number | null; time90S: number | null; time180S: number | null; stopFromMaxS: number | null }>;
  target180S: number;
  needs: Array<{ id: string; name: { de: string; en: string }; dlcs: string[]; forceNm: number; total: number | null; extra: number | null }>;
  notes: Note[];
}

export interface GuideLayer { coord: number; blocks: number[] }
export interface GuideStep { block: number; parent: number | null; island: number; depth: number }
export interface BomInput { assemblerEfficiency: number; refinery: string | null; yieldModules: number }
export interface BomLine { id: string; name: LocalizedName; amount: number; massKg: number | null }
export interface BomReport {
  components: BomLine[];
  ingots: BomLine[];
  ores: BomLine[];
  unknownBlocks: string[];
  noRecipe: string[];
  refinery: string | null;
  refineryYield: number;
}
export interface RefineryOption { id: string; name: LocalizedName; materialEfficiency: number }

export interface BlockSettings {
  values: Record<string, string>;
  typeId?: string;
  ranges?: Record<string, [number, number, number]>;
  forceMagnitude?: number | null;
  /** Radaufhängung: Grenzen aus der Definition (Höhe in m, Lenkwinkel in rad) */
  suspension?: { minHeight: number; maxHeight: number; maxSteer: number } | null;
  /** Alle Terminal-Einstellungen laut Tabelle (Phase 17) */
  terminal?: TermSetting[];
  /** Wirkbereich (Sensor, Safe Zone): Quader min/max bzw. Kugel radius, in Blockkoordinaten (m) */
  area?: BlockArea | null;
  customName: string | null;
  customData: string | null;
  programmable: boolean;
  program: string | null;
  defaultArgument: string | null;
  hasStorage: boolean;
}
export interface BlockArea { shape: "box" | "sphere"; min: [number, number, number]; max: [number, number, number]; radius: number; center: [number, number, number];
  second: [[number, number, number], number] | null; radiusDiscard: number | null; radiusLimits: [number, number] | null; kind: "sensor" | "safeZone" | "drill" | "antenna" | "beacon" | "oreDetector" | "gravity" | "gravitySphere" | "turret"; stored: boolean }
export interface SettingsChange { customName?: string; customData?: string; program?: string; defaultArgument?: string; clearStorage?: boolean }
export interface GroupView { name: string; blocks: number[]; missing: number }

export interface VentInfo { block: number; capacity: number; cell: Vec3 }
export interface AirRoom { cells: Vec3[]; volumeM3: number; oxygen: number; vents: VentInfo[]; fillS: number | null; drainS: number | null; doors: number[]; airlock: boolean }
export interface OpenVent { vent: VentInfo; path: Vec3[]; leak: [Vec3, Vec3] | null }
export interface GridAir { grid: number; cellM: number; rooms: AirRoom[]; openVents: OpenVent[]; oxygenTanks: Array<{ name: LocalizedName; count: number; capacityL: number }> }
export interface AirReport { grids: GridAir[]; unknownBlocks: number }

export interface ItemInfo { typeId: string; subtypeId: string; name: { de: string; en: string }; massKg: number | null; volumeL: number | null }
export interface InvSlot {
  role: "main" | "input" | "output";
  volumeM3: number | null;
  fromFile: boolean;
  allowed: { kind: "any" } | { kind: "filter"; source: string };
  items: Array<{ typeId: string; subtypeId: string; amount: number; name: { de: string; en: string } | null; massKg: number | null; volumeL: number | null; editable: boolean }>;
  usedL: number;
  massKg: number;
  unknown: number;
}
export interface TermSetting {
  field: string;
  kind: "bool" | "float" | "int" | "enum" | "string" | "color";
  control: string;
  title: { de: string; en: string };
  /** Wert laut Blaupause (null = nicht gespeichert, Standard gilt) */
  value: string | null;
  default: number | null;
  min: number | null;
  max: number | null;
  items: Array<{ key: number; label: { de: string; en: string } }>;
  source: string;
  /** Vektor-Bestandteil (x/y/z) bzw. Umrechnung – dann über setTerminalValue schreiben */
  component: string | null;
  scale: number | null;
  /** über setTerminalValue schreiben (Umrechnung, Vektor, Farbe) */
  custom: boolean;
  /** leer = unbegrenzt */
  unlimited: boolean;
  /** Schrittweite der Anzeige (z. B. 90° beim Projektor) */
  step: number | null;
  /** Standard als Text (Farbe „#rrggbb“) */
  defaultText: string | null;
  /** Hinweis: Schlüssel terminal.hint.<hint> */
  hint: string | null;
}
export interface InventoryInfo { slots: InvSlot[]; choices: ItemInfo[][] }

/** Förder-Netz eines Grids (Phase 27): je Block Netz-Nummer (0 = größtes), −1 ohne Anschluss, −2 unbekannt */
export interface GridNet {
  net: number[];
  nets: number[];
  gaps: Array<{ block: number; cell: [number, number, number]; dir: [number, number, number]; other: number; reason: "size" | "blocked" }>;
  open: number;
}

/** Förderweg legen (Phase 42) */
export interface TubeChoice { typeId: string; subtypeId: string; name: LocalizedName; small: boolean; reinforced: boolean }
export interface TubeLists { straight: TubeChoice[]; curve: TubeChoice[] }
export type OpenSide = "room" | "outside" | "up" | "down";
export interface RouteOptions { straight: string | null; curve: string | null; openSide: OpenSide; throughWalls: boolean }
export interface RouteOutcome { tubes: number; wallsReplaced: number; branches: number; airWorse: boolean }
export interface RouteResponse extends EditResponse { route: RouteOutcome }

/** Blöcke ersetzen (Phase 44) */
export type ReplaceScope = { kind: "all" } | { kind: "grid"; grid: number } | { kind: "selection"; blocks: Array<[number, number[]]> };
export interface ReplaceRequest {
  pairs: Array<{ from: string; to: string }>;
  scope: ReplaceScope;
  mask: { colors: Array<[number, number, number]>; protect: Array<[number, number[]]>; grids: number[] };
}
export interface ReplaceReport {
  replaced: number;
  masked: number;
  skippedSize: number;
  skippedGridSize: number;
  skippedDlc: number;
  skippedUnknown: number;
  hits: Array<[number, number[]]>;
}
export interface ReplaceTarget {
  key: string;
  name: import("./types").LocalizedName;
  sameGroup: boolean;
  similar: boolean;
}
