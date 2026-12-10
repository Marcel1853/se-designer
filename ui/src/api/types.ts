// Datentypen der Tauri-Befehle: Einstellungen, Katalog, Blaupausen, Editor, Bausteine.
import type { BomLine, PhysicsReference } from "./types-tools";
import type { Orientation } from "../editor/orient";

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
  /** Tastenbelegung (Phase 36): nur Abweichungen vom Standard */
  keymap?: unknown;
  /** Beim Start nach Updates suchen (null = ja) */
  checkUpdates?: boolean | null;
  /** Beim Start: off, open (letzte Blaupause öffnen), full (mit Verlauf); null = full */
  restoreSession?: "off" | "open" | "full" | null;
  /** MCP-Server live in der App (HTTP auf 127.0.0.1) */
  mcpEnabled?: boolean;
  mcpPort?: number | null;
}
/** Art einer Blaupause: Raumschiff, Fahrzeug mit Rädern, Station (feste Basis) */
export type BlueprintKind = "ship" | "rover" | "station";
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
export interface BpSummary { grids: number; large: boolean; small: boolean; mainSize: "Large" | "Small" | null; isStatic: boolean; blocks: number; dlcs: string[]; unknownBlocks: number }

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
  /** Funktionsgruppe (Phase 25), "" = Sonstiges */
  function: string;
}

/** Protokolle (Phase 38) */
export interface LogChunk {
  text: string;
  offset: number;
}

export interface CrashReport {
  name: string;
  text: string;
  seen: boolean;
}

export interface BugReport {
  path: string;
  text: string;
}

/** Zustand des MCP-Servers in der App */
export interface McpStatus {
  running: boolean;
  port: number;
  url: string;
  error: string | null;
  exe: string | null;
}

/** Arbeitsstand beim Start (Einstellung „Beim Start“) */
export interface RestoredSession {
  blueprint: OpenedBlueprint;
  /** full = mit Verlauf, open = neu geöffnet, changed = Datei war geändert, broken = Verlauf passte nicht */
  kind: "full" | "open" | "changed" | "broken";
  steps: number;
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
  /** Beschreibung (`<Description>`) */
  description: string | null;
  /** vorhandenes thumb.png */
  thumb: string | null;
  /** neues Vorschaubild gemerkt, wird beim Speichern geschrieben */
  thumbPending: boolean;
  /** Bezug „vorne“ (Phase 39/40) */
  reference: PhysicsReference;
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
  result: { blocks: number[]; approximated: string[]; symmetrySkipped: number; unattached: number; overwritten?: number; grid?: number | null };
}

export interface ClipInfo {
  count: number;
  gridSize: "Large" | "Small";
  size: Vec3;
  boxes: Array<[number, number, number, number, number, number]>;
  /** je Block (gleiche Reihenfolge wie `boxes`): Typ und Ausrichtung für die Modelle im Einfüge-Geist */
  blocks?: Array<{ key: string; orientation: Orientation }>;
}

// Bausteine (Phase 24)
export type ModuleKind = "cockpit" | "drive" | "hull" | "cargo" | "power" | "other";
export const MODULE_KINDS: ModuleKind[] = ["cockpit", "drive", "hull", "cargo", "power", "other"];

export interface Dock {
  cell: Vec3;
  dir: Vec3;
}

export interface ModuleEntry {
  id: string;
  name: string;
  /** Anzeigename je Sprache (mitgelieferte Beispiele) */
  names?: { de: string; en: string } | null;
  path: string;
  kind: ModuleKind;
  gridSize: "Large" | "Small";
  blocks: number;
  size: Vec3;
  docks: number;
  massKg: number;
  pcu: number;
  components: BomLine[];
}

export interface ModuleInfo {
  id: string;
  kind: ModuleKind;
  docks: Dock[];
}

export interface SaveReport {
  path: string;
  backup: string | null;
  deletedCaches: string[];
  bytes: number;
  /** lose Teile ohne Montagepunkt-Verbindung (Phase 46) */
  looseParts?: number;
}
