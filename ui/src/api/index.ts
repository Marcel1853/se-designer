// Aufrufe der Tauri-Befehle (crates/app/src/commands/) – Typen in types.ts und types-tools.ts.
import { invoke } from "@tauri-apps/api/core";
export * from "./types";
export * from "./types-tools";
import type { BugReport, CrashReport, LogChunk } from "./types";
import type { BlueprintEntry, BlueprintKind, BpSummary, ClipInfo, DlcSuggestion, Dock, EditResponse, EffectivePaths, Mat3, ModRow, ModuleEntry, ModuleInfo, ModuleKind, NewBlock, McpStatus, OpenedBlueprint, RestoredSession, SaveReport, Settings, SymPlane, UpdateInfo, Vec3, WorldInfo } from "./types";
import type { AirReport, BlockSettings, GridNet, BomInput, BomReport, CatalogView, FlightInput, FlightReport, GroupView, GuideLayer, GuideStep, InventoryInfo, ItemOption, PhysicsLinks, PlanetOption, RefineryOption, ReplaceReport, ReplaceRequest, ReplaceTarget, RouteOptions, RouteResponse, SettingsChange, TubeLists } from "./types-tools";

export const api = {
  /** Safe Zone: Radius, Form („Sphere“/„Box“), Kantenlängen setzen */
  setSafeZone: (selection: Array<[number, number[]]>, change: { radius?: number; shape?: string; size?: [number, number, number] }) =>
    invoke<EditResponse>("set_safe_zone", { selection, change }),
  appVersion: () => invoke<string>("app_version"),
  /** Protokolle (Phase 38): neuer Teil ab `offset`, Abstürze, Meldung der Oberfläche, Ordner, Fehlerbericht */
  logRead: (kind: "app" | "mcp", offset: number) => invoke<LogChunk>("log_read", { kind, offset }),
  logCrashes: () => invoke<CrashReport[]>("log_crashes"),
  logCrashesSeen: () => invoke<void>("log_crashes_seen"),
  logUi: (level: "error" | "warn" | "info", message: string) => invoke<void>("log_ui", { level, message }),
  logDir: () => invoke<string>("log_dir"),
  logReport: () => invoke<BugReport>("log_report"),
  /** Seite des GitHub-Projekts öffnen (Meldung, Idee) */
  openUrl: (url: string) => invoke<void>("open_url", { url }),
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
  /** Mod-Namen bei Steam abfragen (Phase 28); Ergebnis: alle bekannten Namen */
  fetchModNames: (ids: string[]) => invoke<Record<string, string>>("fetch_mod_names", { ids }),
  getWorlds: () => invoke<WorldInfo[]>("get_worlds"),
  loadCatalog: () => invoke<CatalogView>("load_catalog"),
  suggestDlcs: () => invoke<DlcSuggestion>("suggest_dlcs"),
  blockIcon: (key: string) => invoke<string>("block_icon", { key }),
  listBlueprints: () => invoke<BlueprintEntry[]>("list_blueprints"),
  blueprintThumb: (path: string) => invoke<string>("blueprint_thumb", { path }),
  openBlueprint: (path: string) => invoke<OpenedBlueprint>("open_blueprint", { path }),
  currentBlueprint: () => invoke<OpenedBlueprint | null>("current_blueprint"),
  restoreSession: () => invoke<RestoredSession | null>("restore_session"),
  mcpStatus: () => invoke<McpStatus>("mcp_status"),
  saveBlueprint: () => invoke<SaveReport>("save_blueprint"),
  saveBlueprintAs: (name: string) => invoke<SaveReport>("save_blueprint_as", { name }),
  newBlueprint: (name: string, gridSize: "Large" | "Small", kind: BlueprintKind, description = "") =>
    invoke<OpenedBlueprint>("new_blueprint", { name, gridSize, kind, description }),
  setDescription: (text: string) => invoke<EditResponse>("set_description", { text }),
  /** PNG-Bytes merken (beim Speichern als thumb.png geschrieben); null verwirft */
  setThumbnail: (png: number[] | null) => invoke<void>("set_thumbnail", { png }),
  readImage: (path: string) => invoke<string>("read_image", { path }),
  /** Grid fest (Station) bzw. beweglich machen */
  setGridStatic: (grid: number, on: boolean) => invoke<EditResponse>("set_grid_static", { grid, on }),
  /** Grid an die erste Stelle setzen (Hauptgrid) */
  setMainGrid: (grid: number) => invoke<EditResponse>("set_main_grid", { grid }),
  /** Leere Grids entfernen (das einzige Grid bleibt), ein Undo-Schritt */
  replacePreview: (req: ReplaceRequest) => invoke<ReplaceReport>("replace_preview", { req }),
  replaceBlocks: (req: ReplaceRequest) => invoke<EditResponse & { report: ReplaceReport }>("replace_blocks", { req }),
  replaceTargets: (from: string) => invoke<ReplaceTarget[]>("replace_targets", { from }),
  deleteGrid: (grid: number) => invoke<EditResponse>("delete_grid", { grid }),
  renameGrid: (grid: number, name: string) => invoke<EditResponse>("rename_grid", { grid, name }),
  removeEmptyGrids: () => invoke<{ blueprint: OpenedBlueprint; removed: number }>("remove_empty_grids"),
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
  editMove: (grid: number, blocks: number[], offset: Vec3, overwrite = false) => invoke<EditResponse>("edit_move", { grid, blocks, offset, overwrite }),
  editCut: (grid: number, blocks: number[]) => invoke<EditResponse & { clip: ClipInfo }>("edit_cut", { grid, blocks }),
  editClipMirror: (axis: number) => invoke<ClipInfo>("edit_clip_mirror", { axis }),
  editCopy: (grid: number, blocks: number[]) => invoke<ClipInfo>("edit_copy", { grid, blocks }),
  moduleList: () => invoke<ModuleEntry[]>("module_list"),
  moduleSave: (grid: number, blocks: number[], name: string, kind: ModuleKind) => invoke<ModuleEntry>("module_save", { grid, blocks, name, kind }),
  modulePick: (id: string) => invoke<{ clip: ClipInfo; docks: Dock[] }>("module_pick", { id }),
  moduleInfo: (path: string) => invoke<ModuleInfo | null>("module_info", { path }),
  moduleToggleDock: (path: string, cell: Vec3, dir: Vec3) => invoke<Dock[]>("module_toggle_dock", { path, cell, dir }),
  moduleRedetect: (path: string) => invoke<Dock[]>("module_redetect", { path }),
  moduleSetKind: (id: string, kind: ModuleKind) => invoke<void>("module_set_kind", { id, kind }),
  moduleDelete: (id: string) => invoke<void>("module_delete", { id }),
  editPaste: (grid: number, targetMin: Vec3, rot: Mat3, symmetric = false, overwrite = false, loose = false) => invoke<EditResponse>("edit_paste", { grid, targetMin, rot, symmetric, overwrite, loose }),
  editUndo: () => invoke<EditResponse>("edit_undo"),
  editRedo: () => invoke<EditResponse>("edit_redo"),
  physicsOptions: () => invoke<{ planets: PlanetOption[]; items: ItemOption[] }>("physics_options"),
  analyzeFlight: (input: FlightInput) => invoke<FlightReport>("analyze_flight", { input }),
  physicsLinks: () => invoke<PhysicsLinks>("physics_links"),
  /** Hauptcockpit festlegen, bei den anderen den Haken entfernen */
  setMainCockpit: (grid: number, block: number) => invoke<EditResponse>("set_main_cockpit", { grid, block }),
  attachTop: (grid: number, block: number) => invoke<EditResponse>("attach_top", { grid, block }),
  detachTop: (grid: number, block: number) => invoke<EditResponse>("detach_top", { grid, block }),
  splitBlocks: (grid: number, blocks: number[]) => invoke<EditResponse>("split_blocks", { grid, blocks }),
  mergeGrids: (src: number, dst: number) => invoke<EditResponse>("merge_grids", { src, dst }),
  /** Förderweg vom ersten Block zu allen weiteren */
  conveyorRoute: (grid: number, blocks: number[], opts: RouteOptions | null = null) => invoke<RouteResponse>("conveyor_route", { grid, blocks, opts }),
  conveyorTubes: (grid: number) => invoke<TubeLists>("conveyor_tubes", { grid }),
  guidePlan: (grid: number, axis: number, negative: boolean, order?: { fromBottom: boolean; mounts: boolean }) =>
    invoke<{ layers: GuideLayer[]; steps: GuideStep[] }>("guide_plan", { grid, axis, negative, order: order ?? null }),
  guideBom: (scope: { grid: number | null; blocks: number[] | null }, input: BomInput) => invoke<BomReport>("guide_bom", { scope, input }),
  guideRefineries: () => invoke<RefineryOption[]>("guide_refineries"),
  paintBlocks: (selection: Array<[number, number[]]>, color: Vec3 | null, skin: string | null, ownedDlcs: string[] | null, symmetric = false) =>
    invoke<EditResponse>("paint_blocks", { selection, color, skin, ownedDlcs, symmetric }),
  skins: () => invoke<Array<{ id: string; name: string; dlcs: string[] }>>("skins"),
  airCheck: (doorsOpen: boolean) => invoke<AirReport>("air_check", { doorsOpen }),
  /** Förder-Netz je Grid (Phase 27) */
  conveyorNet: () => invoke<GridNet[]>("conveyor_net"),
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
