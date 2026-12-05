//! Der Blockkatalog: alle Definitionen aus Spiel und Mods, aufgelöst und durchsuchbar.

mod entries;
pub mod function;
mod load;

pub use entries::{BlockEntry, ComponentLine, LocalizedName, NameSource};
pub use load::load;

use crate::defs::{BlockDef, CategoryDef, ComponentDef, DefId, DlcDef, Origin, PlanetDef, RecipeDef, Source, VariantGroupDef};
use std::path::{Path, PathBuf};
use crate::loc::Localization;
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Default)]
pub struct Catalog {
    pub blocks: HashMap<DefId, (BlockDef, Origin)>,
    /// Schlüssel: SubtypeId (Blöcke verweisen nur mit `Subtype` auf Komponenten)
    pub components: HashMap<String, (ComponentDef, Origin)>,
    pub recipes: HashMap<String, (RecipeDef, Origin)>,
    pub planets: HashMap<String, (PlanetDef, Origin)>,
    /// DLCs aus `Game/DLCs.sbc` in Dateireihenfolge
    pub dlcs: Vec<DlcDef>,
    /// Kategorien des Baumenüs
    pub categories: Vec<CategoryDef>,
    /// Variantengruppen mit Herkunft (für den Bildpfad)
    pub variant_groups: Vec<(VariantGroupDef, Origin)>,
    /// `…/Content/Data` des Spiels
    pub game_data: PathBuf,
    /// Inventarvolumen (m³) je SubtypeId des Blocks
    pub inventories: HashMap<String, f64>,
    /// Gegenstände (Erze, Barren, Munition …)
    pub items: Vec<crate::defs::ItemDef>,
    /// Inventar-Regeln (`<InputConstraint>`) je Inventar-Komponente (Phase 15)
    pub inventory_filters: HashMap<String, crate::defs::ItemFilter>,
    /// Blueprint-Klasse → Bauplan-Subtypen
    pub blueprint_classes: HashMap<String, Vec<String>>,
    /// Waffe (`WeaponDefinition`) → Munition
    pub weapon_ammo: HashMap<String, Vec<DefId>>,
    /// Block (TypeId, SubtypeId; Subtyp leer = alle) → Inventar-Komponente aus `EntityContainers`
    pub block_inventory: HashMap<DefId, String>,
    /// Skins (Panzer-Texturen) mit Herkunft
    pub skins: Vec<(crate::defs::SkinDef, Origin)>,
    /// Energiedichte (MWh/L) je Gas
    pub gas_energy: HashMap<String, f64>,
    pub localization: Localization,
    pub mods_with_scripts: BTreeSet<String>,
    pub report: LoadReport,
}

/// Eine Definition hat eine frühere ersetzt.
#[derive(Debug, Clone, Serialize)]
pub struct Override {
    pub kind: &'static str,
    pub id: String,
    pub previous: Origin,
    pub by: Origin,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadReport {
    pub files_read: usize,
    pub errors: Vec<String>,
    pub overrides: Vec<Override>,
    pub millis: u64,
}

/// Mod-Ordner zu einer Datei in `<Mod>/Data/…` (Elternordner von `Data`).
fn mod_root(file: &Path) -> Option<PathBuf> {
    file.ancestors().find(|a| a.file_name().is_some_and(|n| n.eq_ignore_ascii_case("Data"))).and_then(|d| d.parent()).map(Path::to_path_buf)
}

impl Catalog {
    /// Datei eines Bildpfads aus einer Definition: zuerst im Mod-Ordner, dann im Spiel (`Content/`).
    pub fn resolve_asset(&self, rel: &str, origin: &Origin) -> Option<PathBuf> {
        let content = self.game_data.parent()?;
        if let Source::Mod { .. } = origin.source {
            if let Some(found) = mod_root(&origin.file).and_then(|r| crate::icons::resolve(&r, rel)) {
                return Some(found);
            }
        }
        crate::icons::resolve(content, rel)
    }

    /// Blockmodell lesen: eigenes `<Model>` oder Panzer aus Seitenplatten (`<CubeDefinition>`).
    pub fn block_model(&self, id: &DefId) -> Option<Result<crate::models::Model, crate::models::ModelError>> {
        let (b, origin) = self.blocks.get(id)?;
        let resolve = |rel: &str| self.resolve_asset(rel, origin);
        if let Some(m) = &b.model {
            let path = self.resolve_asset(m, origin)?;
            return Some(crate::models::read(&path, &resolve));
        }
        let cube = b.cube.as_ref()?;
        Some(crate::models::cube::build(&cube.topology, &cube.sides, &resolve))
    }

    /// Modell einer LOD-Stufe (1 = erste Stufe nach dem Hauptmodell; gibt es weniger, die letzte vorhandene).
    /// Ohne LOD-Stufen oder bei Panzerwürfeln: das Hauptmodell.
    pub fn block_model_lod(&self, id: &DefId, lod: usize) -> Option<Result<crate::models::Model, crate::models::ModelError>> {
        if lod > 0 {
            if let Some((path, origin)) = self.block_model_path(id) {
                let lods = crate::models::lods(&path).unwrap_or_default();
                let resolve = |rel: &str| self.resolve_asset(rel, &origin);
                if let Some(p) = lods.get(lod.min(lods.len()).wrapping_sub(1)).and_then(|(_, m, _)| resolve(m)) {
                    return Some(crate::models::read(&p, &resolve));
                }
            }
        }
        self.block_model(id)
    }

    /// Modelldatei eines Blocks und ein Auflöser für weitere Pfade (Geometrie, Texturen) mit gleicher Herkunft.
    pub fn block_model_path(&self, id: &DefId) -> Option<(PathBuf, Origin)> {
        let (b, origin) = self.blocks.get(id)?;
        Some((self.resolve_asset(b.model.as_deref()?, origin)?, origin.clone()))
    }

    /// Bilddatei eines Blocks.
    pub fn block_icon_path(&self, id: &DefId) -> Option<PathBuf> {
        let (b, origin) = self.blocks.get(id)?;
        self.resolve_asset(b.icon.as_deref()?, origin)
    }

    /// Bilddatei einer Variantengruppe.
    pub fn group_icon_path(&self, group: &str) -> Option<PathBuf> {
        let (g, origin) = self.variant_groups.iter().find(|(g, _)| g.id == group)?;
        self.resolve_asset(g.icon.as_deref()?, origin)
    }

    /// Masse eines Blocks in kg = Summe der Komponentenmassen.
    /// `None`, wenn eine Komponente unbekannt ist oder keine Masse hat.
    pub fn block_mass_kg(&self, block: &BlockDef) -> Option<f64> {
        if block.components.is_empty() {
            return None;
        }
        block.components.iter().try_fold(0.0, |sum, c| {
            let (comp, _) = self.components.get(&c.subtype)?;
            Some(sum + comp.mass_kg? * f64::from(c.count))
        })
    }
}
