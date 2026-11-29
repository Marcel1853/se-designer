// Aufrufe der Tauri-Befehle (crates/app/src/commands.rs) und ihre Typen.
import { invoke } from "@tauri-apps/api/core";

export interface Settings {
  language: string | null;
  gameDataDir: string | null;
  workshopDirs: string[] | null;
  blueprintDirs: string[] | null;
  modOrder: string[];
  /** null = noch nicht festgelegt */
  ownedDlcs: string[] | null;
  hotbar: string[];
  recentBlocks: string[];
  /** Montagepunkte nicht prüfen (freies Entwerfen) */
  freePlacement?: boolean;
  /** Eigene Ordnung der Blockauswahl (Phase 16) */
  paletteLayout?: unknown;
  /** Beim Start nach Updates suchen (null = ja) */
  checkUpdates?: boolean | null;
}
export interface UpdateInfo { current: string; latest: string; newer: boolean; page: string; assetName: string | null; assetUrl: string | null; kind: "appimage" | "deb" | "rpm" | "windows" }

export interface DetectedPaths {
  gameData: string | null;
  workshop: string[];
  blueprints: string[];
  libraries: string[];
}

export interface EffectivePaths {
  detected: DetectedPaths;
  gameData: string | null;
  workshop: string[];
  blueprints: string[];
}

export interface ModRow {
  workshopId: string;
  path: string;
  hasScripts: boolean;
  sbcFiles: number;
  sampleFiles: string[];
  enabled: boolean;
  name: string | null;
}

export interface WorldInfo {
  name: string;
  path: string;
  modified: number;
  mods: Array<{ workshopId: string; name: string | null }>;
}

export type NameSource = "localized" | "raw" | "subtype";

export interface LocalizedName {
  de: string;
  en: string;
  source: NameSource;
}

export interface ComponentLine {
  subtype: string;
  name: LocalizedName;
  count: number;
  massKg: number | null;
}

export interface BlockEntry {
  typeId: string;
  subtypeId: string;
  name: LocalizedName;
  gridSize: "Large" | "Small" | null;
  size: [number, number, number] | null;
  massKg: number | null;
  components: ComponentLine[];
  modId: string | null;
  modHasScripts: boolean;
  isThruster: boolean;
  guiVisible: boolean;
  dlcs: string[];
  file: string;
}

export interface DlcRow {
  id: string;
  name: LocalizedName;
  appId: number | null;
  blockCount: number;
}

export type Evidence = { kind: "steamDepot" } | { kind: "blueprint"; name: string };
export type DlcSuggestion = Record<string, Evidence[]>;

export interface BlueprintEntry {
  name: string;
  path: string;
  source: { kind: "local" } | { kind: "workshop"; workshopId: string };
  modified: number;
  sizeBytes: number;
  thumb: string | null;
}

/** Kurzübersicht für die Filter der Blaupausen-Liste */
export interface BpSummary { grids: number; large: boolean; small: boolean; isStatic: boolean; blocks: number; dlcs: string[]; unknownBlocks: number }

export interface Pose {
  position: [number, number, number];
  forward: [number, number, number];
  up: [number, number, number];
}

export interface GridView {
  displayName: string | null;
  gridSize: "Large" | "Small";
  cellM: number;
  isStatic: boolean;
  pose: Pose;
  blockCount: number;
  /** je Block: Mitte x,y,z und Größe x,y,z in Metern */
  boxes: number[];
  /** je Block: Ecke (Min) und gedrehte Größe in Zellen */
  cells: number[];
  colors: number[];
  defIndex: number[];
  customNames: string[];
  /** je Block Forward, Up als Index (Forward, Backward, Left, Right, Up, Down) */
  orient: number[];
  /** 1 = innen liegender Panzerwürfel (muss nicht gezeichnet werden) */
  enclosed?: number[];
  /** je Block ColorMaskHSV */
  hsv: number[];
  /** je Block SkinSubtypeId ("" = keiner) */
  skins: string[];
  /** Spiegelebenen X, Y, Z (null = keine) */
  symmetry: Array<SymPlane | null>;
}

/** Spiegelebene: Zelle auf der Achse, „zwischen zwei Zellen“ */
export interface SymPlane { cell: number; odd: boolean }

export interface DefView {
  typeId: string;
  subtypeId: string;
  name: LocalizedName;
  known: boolean;
  modId: string | null;
  dlcs: string[];
  massKg: number | null;
}

export interface OpenedBlueprint {
  name: string;
  author: string | null;
  path: string | null;
  dlcs: string[];
  grids: GridView[];
  defs: DefView[];
  blockCount: number;
  unknown: string[];
  sizeMissing: string[];
  massKg: number;
  overlappingCells: number;
  writable: boolean;
  canUndo: boolean;
  canRedo: boolean;
  dirty: boolean;
  emptyGrids: number[];
  /** beim Öffnen ergänzte Räder (Aufhängungen ohne Rad) */
  wheelsAdded?: number;
}

export type Vec3 = [number, number, number];
export type Mat3 = [Vec3, Vec3, Vec3];

export interface NewBlock {
  typeId: string;
  subtypeId: string;
  min: Vec3;
  orientation: { forward: string; up: string };
  colorMask: Vec3;
}

export interface EditResponse {
  blueprint: OpenedBlueprint;
  result: { blocks: number[]; approximated: string[]; symmetrySkipped: number; unattached: number };
}

export interface ClipInfo {
  count: number;
  gridSize: "Large" | "Small";
  size: Vec3;
  boxes: Array<[number, number, number, number, number, number]>;
}

export interface SaveReport {
  path: string;
  backup: string | null;
  deletedCaches: string[];
  bytes: number;
}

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
}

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
  second: [[number, number, number], number] | null; radiusDiscard: number | null; radiusLimits: [number, number] | null; kind: "sensor" | "safeZone" | "drill"; stored: boolean }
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

export const api = {
  /** Safe Zone: Radius, Form („Sphere“/„Box“), Kantenlängen setzen */
  setSafeZone: (selection: Array<[number, number[]]>, change: { radius?: number; shape?: string; size?: [number, number, number] }) =>
    invoke<EditResponse>("set_safe_zone", { selection, change }),
  appVersion: () => invoke<string>("app_version"),
  checkUpdate: () => invoke<UpdateInfo>("check_update"),
  /** Update installieren; Ergebnis „restart“ (beendet sich) oder Pfad der geladenen Datei */
  installUpdate: (url: string, name: string) => invoke<string>("install_update", { url, name }),
  /** Ordner, die SE Designer selbst anlegt (Pfad, Bytes) */
  appDataDirs: () => invoke<Array<{ path: string; bytes: number }>>("app_data_dirs"),
  /** alle eigenen Ordner löschen und beenden */
  removeAppData: () => invoke<void>("remove_app_data"),
  blueprintSummary: (path: string, modified: number) => invoke<BpSummary>("blueprint_summary", { path, modified }),
  /** Platzier-Vorschau einer Radaufhängung: Rad-Modell und Mitte des Radblocks relativ zur Zelle 0 (m) */
  wheelPreview: (typeId: string, subtypeId: string, orientation: { forward: string; up: string }) =>
    invoke<{ key: string; center: Vec3 } | null>("wheel_preview", { typeId, subtypeId, orientation }),
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  getPaths: () => invoke<EffectivePaths>("get_paths"),
  getMods: () => invoke<ModRow[]>("get_mods"),
  getWorlds: () => invoke<WorldInfo[]>("get_worlds"),
  loadCatalog: () => invoke<CatalogView>("load_catalog"),
  suggestDlcs: () => invoke<DlcSuggestion>("suggest_dlcs"),
  blockIcon: (key: string) => invoke<string>("block_icon", { key }),
  listBlueprints: () => invoke<BlueprintEntry[]>("list_blueprints"),
  blueprintThumb: (path: string) => invoke<string>("blueprint_thumb", { path }),
  openBlueprint: (path: string) => invoke<OpenedBlueprint>("open_blueprint", { path }),
  currentBlueprint: () => invoke<OpenedBlueprint | null>("current_blueprint"),
  saveBlueprint: () => invoke<SaveReport>("save_blueprint"),
  saveBlueprintAs: (name: string) => invoke<SaveReport>("save_blueprint_as", { name }),
  newBlueprint: (name: string, gridSize: "Large" | "Small") => invoke<OpenedBlueprint>("new_blueprint", { name, gridSize }),
  editPlace: (grid: number, blocks: NewBlock[], symmetric = false) => invoke<EditResponse>("edit_place", { grid, blocks, symmetric }),
  editRemove: (selection: Array<[number, number[]]>, symmetric = false) => invoke<EditResponse>("edit_remove", { selection, symmetric }),
  editSymmetry: (grid: number, axis: number, plane: SymPlane | null) => invoke<EditResponse>("edit_symmetry", { grid, axis, plane }),
  /** Platzier-Vorschau: hält der Block? Montageflächen im Grid (Zelle i von i bis i + 1) */
  setTerminalValue: (selection: Array<[number, number[]]>, field: string, component: string | null, value: string) =>
    invoke<EditResponse>("set_terminal_value", { selection, field, component, value }),
  blockInventory: (grid: number, block: number) => invoke<InventoryInfo>("block_inventory", { grid, block }),
  setInventoryAmount: (selection: Array<[number, number]>, slot: number, typeId: string, subtypeId: string, amount: number) =>
    invoke<EditResponse>("set_inventory_amount", { selection, slot, typeId, subtypeId, amount }),
  placementCheck: (grid: number, block: NewBlock) =>
    invoke<{ attached: boolean; mounts: Array<{ normal: Vec3; lo: Vec3; hi: Vec3 }> }>("placement_check", { grid, block }),
  editRotate: (grid: number, blocks: number[], rot: Mat3) => invoke<EditResponse>("edit_rotate", { grid, blocks, rot }),
  editMirror: (grid: number, blocks: number[], axis: number, plane2: number, copy: boolean) =>
    invoke<EditResponse>("edit_mirror", { grid, blocks, axis, plane2, copy }),
  editMove: (grid: number, blocks: number[], offset: Vec3) => invoke<EditResponse>("edit_move", { grid, blocks, offset }),
  editCopy: (grid: number, blocks: number[]) => invoke<ClipInfo>("edit_copy", { grid, blocks }),
  editPaste: (grid: number, targetMin: Vec3, rot: Mat3, symmetric = false) => invoke<EditResponse>("edit_paste", { grid, targetMin, rot, symmetric }),
  editUndo: () => invoke<EditResponse>("edit_undo"),
  editRedo: () => invoke<EditResponse>("edit_redo"),
  physicsOptions: () => invoke<{ planets: PlanetOption[]; items: ItemOption[] }>("physics_options"),
  analyzeFlight: (input: FlightInput) => invoke<FlightReport>("analyze_flight", { input }),
  guidePlan: (grid: number, axis: number, negative: boolean, order?: { fromBottom: boolean; mounts: boolean }) =>
    invoke<{ layers: GuideLayer[]; steps: GuideStep[] }>("guide_plan", { grid, axis, negative, order: order ?? null }),
  guideBom: (scope: { grid: number | null; blocks: number[] | null }, input: BomInput) => invoke<BomReport>("guide_bom", { scope, input }),
  guideRefineries: () => invoke<RefineryOption[]>("guide_refineries"),
  paintBlocks: (selection: Array<[number, number[]]>, color: Vec3 | null, skin: string | null, ownedDlcs: string[] | null, symmetric = false) =>
    invoke<EditResponse>("paint_blocks", { selection, color, skin, ownedDlcs, symmetric }),
  skins: () => invoke<Array<{ id: string; name: string; dlcs: string[] }>>("skins"),
  airCheck: (doorsOpen: boolean) => invoke<AirReport>("air_check", { doorsOpen }),
  blockSettings: (grid: number, block: number) => invoke<BlockSettings>("block_settings", { grid, block }),
  setBlockSettings: (grid: number, block: number, change: SettingsChange) => invoke<EditResponse>("set_block_settings", { grid, block, change }),
  setBlockFields: (selection: Array<[number, number[]]>, changes: Array<[string, string]>) => invoke<EditResponse>("set_block_fields", { selection, changes }),
  setBlockNames: (items: Array<[number, number, string]>) => invoke<EditResponse>("set_block_names", { items }),
  gridGroups: (grid: number) => invoke<GroupView[]>("grid_groups", { grid }),
  setGroup: (grid: number, name: string | null, newName: string | null, blocks: number[] | null) => invoke<EditResponse>("set_group", { grid, name, newName, blocks }),
  programmableBlocks: () => invoke<Array<{ grid: number; block: number; chars: number }>>("programmable_blocks"),
  readTextFile: (path: string) => invoke<string>("read_text_file", { path }),
  writeExport: (path: string, content: string) => invoke<void>("write_export", { path, content }),
  openPath: (path: string) => invoke<void>("open_path", { path }),
};
