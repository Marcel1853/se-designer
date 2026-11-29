//! Fertig aufbereitete Katalogzeilen für die Oberfläche (Namen in DE und EN).

use super::Catalog;
use crate::defs::{GridSize, Source};
use serde::Serialize;

/// Name in beiden UI-Sprachen.
#[derive(Debug, Clone, Serialize)]
pub struct LocalizedName {
    pub de: String,
    pub en: String,
    pub source: NameSource,
}

/// Woher der angezeigte Name kommt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NameSource {
    /// Text-ID über die Lokalisierung aufgelöst
    Localized,
    /// `DisplayName` ist schon der Name (bei Mods üblich)
    Raw,
    /// kein `DisplayName`, SubtypeId als Ersatz
    Subtype,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentLine {
    pub subtype: String,
    pub name: LocalizedName,
    pub count: u32,
    pub mass_kg: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockEntry {
    pub type_id: String,
    pub subtype_id: String,
    pub name: LocalizedName,
    pub grid_size: Option<GridSize>,
    pub size: Option<[i32; 3]>,
    pub mass_kg: Option<f64>,
    pub components: Vec<ComponentLine>,
    /// `null` = Spiel, sonst Workshop-ID
    pub mod_id: Option<String>,
    pub mod_has_scripts: bool,
    pub is_thruster: bool,
    pub gui_visible: bool,
    /// Ohne diese DLCs darf der Block nicht gebaut werden
    pub dlcs: Vec<String>,
    pub file: String,
}

impl Catalog {
    /// Name in DE und EN mit Quelle (Lokalisierung, direkter Name, SubtypeId).
    pub fn localized_name(&self, display_name: Option<&str>, fallback: &str) -> LocalizedName {
        let loc = &self.localization;
        let source = match loc.resolve(display_name, "en") {
            None => NameSource::Subtype,
            Some((_, true)) => NameSource::Localized,
            Some((_, false)) => NameSource::Raw,
        };
        LocalizedName {
            de: loc.display(display_name, fallback, "de"),
            en: loc.display(display_name, fallback, "en"),
            source,
        }
    }

    pub fn block_entries(&self) -> Vec<BlockEntry> {
        let mut out: Vec<BlockEntry> = self
            .blocks
            .values()
            .map(|(b, origin)| {
                let mod_id = match &origin.source {
                    Source::Vanilla => None,
                    Source::Mod { workshop_id } => Some(workshop_id.clone()),
                };
                let components = b
                    .component_totals()
                    .into_iter()
                    .map(|c| {
                        let def = self.components.get(&c.subtype).map(|(d, _)| d);
                        ComponentLine {
                            name: self.localized_name(def.and_then(|d| d.display_name.as_deref()), &c.subtype),
                            mass_kg: def.and_then(|d| d.mass_kg),
                            subtype: c.subtype,
                            count: c.count,
                        }
                    })
                    .collect();
                BlockEntry {
                    type_id: b.id.type_id.clone(),
                    subtype_id: b.id.subtype_id.clone(),
                    name: self.localized_name(b.display_name.as_deref(), &b.id.subtype_id),
                    grid_size: b.grid_size,
                    size: b.size,
                    mass_kg: self.block_mass_kg(b),
                    components,
                    mod_has_scripts: mod_id.as_ref().is_some_and(|id| self.mods_with_scripts.contains(id)),
                    mod_id,
                    is_thruster: b.thrust.is_some(),
                    gui_visible: b.gui_visible.unwrap_or(true),
                    dlcs: b.dlcs.clone(),
                    file: origin.file.display().to_string(),
                }
            })
            .collect();
        out.sort_by(|a, b| a.name.en.to_lowercase().cmp(&b.name.en.to_lowercase()).then(a.subtype_id.cmp(&b.subtype_id)));
        out
    }
}
