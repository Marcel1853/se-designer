//! Datentypen der Spiel-Definitionen. Felder, die in einer Datei fehlen können, sind `Option`:
//! Fehlende Werte werden nie still durch geratene Standardwerte ersetzt.

use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// `<Id><TypeId>…</TypeId><SubtypeId>…</SubtypeId></Id>`
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct DefId {
    pub type_id: String,
    pub subtype_id: String,
}

impl DefId {
    pub fn new(type_id: impl Into<String>, subtype_id: impl Into<String>) -> Self {
        Self { type_id: type_id.into(), subtype_id: subtype_id.into() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, serde::Deserialize)]
pub enum GridSize {
    Large,
    Small,
}

impl GridSize {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim() {
            "Large" => Some(Self::Large),
            "Small" => Some(Self::Small),
            _ => None,
        }
    }

    /// Kantenlänge einer Zelle in Metern (aus dem Prompt: Large 2,5 m, Small 0,5 m).
    pub fn cell_size_m(self) -> f64 {
        match self {
            Self::Large => 2.5,
            Self::Small => 0.5,
        }
    }
}

/// Woher eine Definition stammt.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Source {
    Vanilla,
    Mod { workshop_id: String },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Origin {
    pub source: Source,
    pub file: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ComponentAmount {
    pub subtype: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BlockDef {
    pub id: DefId,
    pub xsi_type: Option<String>,
    /// Text-ID für die Lokalisierung oder direkter Name (bei Mods üblich).
    pub display_name: Option<String>,
    pub grid_size: Option<GridSize>,
    /// Größe in Zellen (`<Size x y z>`).
    pub size: Option<[i32; 3]>,
    /// `<Center>`; fehlt er, nimmt das Spiel (Größe − 1) / 2
    pub center: Option<[i32; 3]>,
    /// `<Components>` in Dateireihenfolge (= Bauaufbau). Einträge können mehrfach vorkommen.
    pub components: Vec<ComponentAmount>,
    pub critical_component: Option<ComponentAmount>,
    pub pair_name: Option<String>,
    pub public: Option<bool>,
    pub gui_visible: Option<bool>,
    /// Bild (`<Icon>`, relativ zu `Content/` bzw. zum Mod-Ordner)
    pub icon: Option<String>,
    /// Modell (`<Model>`, relativ zu `Content/` bzw. zum Mod-Ordner)
    pub model: Option<String>,
    /// Werte mit Grenzen (`<LightRadius Min Max Default>` usw.): Name → (Min, Max, Default)
    pub ranges: BTreeMap<String, (f64, f64, f64)>,
    /// `<IsAirTight>`: gilt für den ganzen Block (sonst entscheiden die Montagepunkte)
    pub is_airtight: Option<bool>,
    /// `<MountPoints>`
    pub mount_points: Vec<MountPoint>,
    /// `<MountPoints>` steht in der Definition (fehlt es, erzeugt das Spiel volle Flächen auf allen Seiten)
    pub mount_points_defined: bool,
    /// Inventar-Angaben (Phase 15)
    pub inventory: BlockInventoryDef,
    /// Panzer aus Seitenplatten (`<CubeDefinition>`): Topologie und Seitenmodelle in Reihenfolge
    pub cube: Option<CubeDef>,
    /// Versatz des Modells in Metern (`<ModelOffset x y z>`), Blockachsen
    pub model_offset: Option<[f64; 3]>,
    /// Gas eines Tanks (`<StoredGasId><SubtypeId>`), z. B. „Hydrogen“
    pub stored_gas: Option<String>,
    /// `<DLC>`-Einträge: Ohne diese DLCs darf der Block nicht gebaut werden
    pub dlcs: Vec<String>,
    pub thrust: Option<ThrustDef>,
    /// Upgrade-Module: (`UpgradeType`, `Modifier`, `ModifierType`), z. B. („Effectiveness“, 1,0905077, „Multiplicative“)
    pub upgrades: Vec<(String, f64, String)>,
    /// Einfache Felder (nur Text) der Definition, für spätere Phasen und die Anzeige.
    pub fields: BTreeMap<String, String>,
}

impl BlockDef {
    /// Komponenten zusammengezählt, Reihenfolge des ersten Auftretens.
    pub fn component_totals(&self) -> Vec<ComponentAmount> {
        let mut out: Vec<ComponentAmount> = Vec::new();
        for c in &self.components {
            match out.iter_mut().find(|o| o.subtype == c.subtype) {
                Some(o) => o.count += c.count,
                None => out.push(c.clone()),
            }
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ThrustDef {
    pub thruster_type: Option<String>,
    pub force_magnitude_n: Option<f64>,
    pub max_power_mw: Option<f64>,
    pub min_power_mw: Option<f64>,
    pub min_planetary_influence: Option<f64>,
    pub max_planetary_influence: Option<f64>,
    pub effectiveness_at_min_influence: Option<f64>,
    pub effectiveness_at_max_influence: Option<f64>,
    pub needs_atmosphere_for_influence: Option<bool>,
    pub consumption_factor_per_g: Option<f64>,
    pub fuel: Option<FuelConverter>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FuelConverter {
    pub fuel_id: Option<DefId>,
    pub efficiency: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ComponentDef {
    pub id: DefId,
    pub display_name: Option<String>,
    pub mass_kg: Option<f64>,
    pub volume_l: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ItemAmount {
    pub type_id: String,
    pub subtype_id: String,
    pub amount: f64,
}

/// Rezept (`<Blueprint>` in Blueprints.sbc).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RecipeDef {
    pub id: DefId,
    pub display_name: Option<String>,
    pub inputs: Vec<ItemAmount>,
    pub outputs: Vec<ItemAmount>,
    pub time_s: Option<f64>,
    /// `<IgnoreEfficiencyMultiplier>`: Assembler-Effizienz der Welt gilt nicht (`MyAssembler.GetEfficiencyMultiplierForBlueprint`)
    pub ignore_efficiency: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Atmosphere {
    pub breathable: Option<bool>,
    pub oxygen_density: Option<f64>,
    pub density: Option<f64>,
    pub limit_altitude: Option<f64>,
    pub max_wind_speed: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlanetDef {
    pub id: DefId,
    pub display_name: Option<String>,
    pub surface_gravity_g: Option<f64>,
    /// Fehlt in allen Vanilla-Planeten; das Spiel nimmt dann 7 (siehe docs/analyse/physik-quellen.md).
    pub gravity_falloff_power: Option<f64>,
    pub has_atmosphere: Option<bool>,
    pub atmosphere: Option<Atmosphere>,
    pub hill_params: Option<(f64, f64)>,
}

/// DLC (`Game/DLCs.sbc`): Name, wie er in `<DLC>` von Blöcken und Blaupausen steht, und Steam-AppId.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DlcDef {
    pub id: String,
    pub app_id: Option<u64>,
    pub display_name: Option<String>,
}

/// Kategorie des Baumenüs (`BlockCategories.sbc`, `<Category xsi:type="MyObjectBuilder_GuiBlockCategoryDefinition">`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CategoryDef {
    /// `<Name>`, z. B. „Section1_Position2_Armorblocks“ – bestimmt auch die Reihenfolge
    pub name: String,
    pub display_name: Option<String>,
    pub is_tool: bool,
    /// Einträge „TypeId/SubtypeId“
    pub items: Vec<String>,
}

/// Variantengruppe (`BlockVariantGroups.sbc`): ein Feld im Baumenü für mehrere Blöcke.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VariantGroupDef {
    pub id: String,
    pub display_name: Option<String>,
    pub icon: Option<String>,
    pub blocks: Vec<DefId>,
}

/// Montagepunkt (`<MountPoint Side StartX StartY EndX EndY PressurizedWhenOpen PressurizedWhenClosed>`).
/// `side` = `BlockSideEnum` (0 Right, 1 Top, 2 Front, 3 Left, 4 Bottom, 5 Back) = Wandindex.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MountPoint {
    pub side: u8,
    pub start: [f32; 2],
    pub end: [f32; 2],
    pub pressurized_when_open: bool,
    pub pressurized_when_closed: bool,
    /// Verbindung (Phase 14, `MyCubeGrid.CheckMountsExclusionMask`/`CheckCouplingTags`)
    pub exclusion_mask: u8,
    pub properties_mask: u8,
    pub coupling_tag: Option<String>,
    pub allow_coupling_with_itself: bool,
}

/// `<CubeDefinition>`: Topologie (`MyCubeTopology`) und `<Side Model>` je Kachel
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CubeDef {
    pub topology: String,
    pub sides: Vec<String>,
}

/// Inventar (`EntityComponents.sbc`, `MyObjectBuilder_InventoryComponentDefinition`), Schlüssel = SubtypeId des Blocks.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InventoryDef {
    pub subtype: String,
    /// m³: `<Volume>` oder Produkt aus `<Size x y z>`
    pub volume_m3: f64,
    /// `<InputConstraint>`: erlaubte (Whitelist) bzw. verbotene Gegenstände (Phase 15)
    pub constraint: Option<ItemFilter>,
}

/// Inventar-Regel wie `MyInventoryConstraint`: Einträge „TypeId“ (alle Subtypen) oder „TypeId/SubtypeId“
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemFilter {
    pub whitelist: bool,
    pub types: Vec<String>,
    pub items: Vec<DefId>,
}

impl ItemFilter {
    pub fn allows(&self, id: &DefId) -> bool {
        let hit = self.types.contains(&id.type_id) || self.items.contains(id);
        hit == self.whitelist
    }
}

/// Angaben eines Blocks zu seinem Inventar (Phase 15)
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockInventoryDef {
    /// `<BlueprintClasses>` (Raffinerie, Assembler, Gas-Generator, Gastank …)
    pub blueprint_classes: Vec<String>,
    /// `<FuelInfos>` (Reaktor u. a.)
    pub fuels: Vec<DefId>,
    /// `<WeaponDefinitionId Subtype>` (Waffen, Geschütze)
    pub weapon: Option<String>,
    /// `<InventoryMaxVolume>` bzw. `<InventorySize>` (m³)
    pub max_volume_m3: Option<f64>,
}

/// Gegenstand (`PhysicalItems.sbc`): Erze, Barren …
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ItemDef {
    pub id: DefId,
    pub display_name: Option<String>,
    pub mass_kg: Option<f64>,
    pub volume_l: Option<f64>,
}

/// Gas (`GasProperties.sbc`): Energiedichte in MWh/L
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GasDef {
    pub subtype: String,
    pub energy_density: Option<f64>,
}

/// Skin (`AssetModifiers` → `<AssetModifier>`): ersetzt Texturen je `Location` (Materialname) und `Type`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SkinDef {
    pub subtype: String,
    pub icon: Option<String>,
    pub dlcs: Vec<String>,
    /// (Location, Type, Pfad), Type z. B. „ColorMetal“, „NormalGloss“, „Extensions“
    pub textures: Vec<(String, String, String)>,
}

/// Alles, was in einer Datei gefunden wurde.
#[derive(Debug, Default)]
pub struct DefsFile {
    pub blocks: Vec<BlockDef>,
    pub components: Vec<ComponentDef>,
    pub recipes: Vec<RecipeDef>,
    pub planets: Vec<PlanetDef>,
    pub dlcs: Vec<DlcDef>,
    pub categories: Vec<CategoryDef>,
    pub variant_groups: Vec<VariantGroupDef>,
    pub inventories: Vec<InventoryDef>,
    pub items: Vec<ItemDef>,
    pub gases: Vec<GasDef>,
    pub skins: Vec<SkinDef>,
    /// `<BlueprintClassEntries>`: (Klasse, Bauplan-Subtyp)
    pub blueprint_classes: Vec<(String, String)>,
    /// `<Weapons>`: Waffe → Munition
    pub weapons: Vec<(String, Vec<DefId>)>,
    /// `<EntityContainers>`: Block → Inventar-Komponente (Subtyp, leer = Standard)
    pub containers: Vec<(DefId, String)>,
}

impl DefsFile {
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
            && self.components.is_empty()
            && self.recipes.is_empty()
            && self.planets.is_empty()
            && self.dlcs.is_empty()
            && self.categories.is_empty()
            && self.variant_groups.is_empty()
            && self.inventories.is_empty()
            && self.items.is_empty()
            && self.gases.is_empty()
            && self.skins.is_empty()
            && self.blueprint_classes.is_empty()
            && self.weapons.is_empty()
            && self.containers.is_empty()
    }
}
