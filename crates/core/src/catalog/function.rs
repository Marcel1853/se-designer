//! Funktionsgruppen (Phase 25): Blöcke nach Aufgabe einfärben (Waffen, Strom, Antrieb, Logistik …).
//!
//! Die Zuordnung kommt aus den Kategorien des Baumenüs (`BlockCategories.sbc` und Mods, gleiche `<Name>` werden
//! beim Laden zusammengeführt). Jede Gruppe fasst eine oder mehrere Spielkategorien zusammen; steht ein Block in
//! mehreren, gewinnt die Gruppe weiter oben in [`GROUPS`]. Blöcke ohne Gruppe zählen als „Sonstiges“ ("").
//! Einträge `TypeId/(null)` stehen im Spiel für einen leeren SubtypeId.

use super::{Catalog, LocalizedName};
use crate::defs::strip_ob;
use serde::Serialize;
use std::collections::HashMap;

pub struct FunctionGroup {
    pub key: &'static str,
    /// `<Name>` der Spielkategorien; die erste liefert auch den angezeigten Namen
    pub categories: &'static [&'static str],
}

/// Reihenfolge = Vorrang bei Blöcken in mehreren Kategorien (eigene Festlegung)
pub const GROUPS: &[FunctionGroup] = &[
    FunctionGroup { key: "weapons", categories: &["Section1_Position3_Weapons", "ShipWeapons"] },
    FunctionGroup { key: "power", categories: &["Section1_Position3_Power"] },
    FunctionGroup { key: "propulsion", categories: &["Section1_Position3_Propulsion"] },
    FunctionGroup { key: "logistics", categories: &["Section1_Position3_Logistics"] },
    FunctionGroup { key: "production", categories: &["Section1_Position3_Production"] },
    FunctionGroup { key: "control", categories: &["Section1_Position3_Control", "Section1_Position3_Automation"] },
    FunctionGroup { key: "armor", categories: &["Section1_Position2_Armorblocks"] },
];

/// Gruppe für die Anzeige: Schlüssel und Name der ersten vorhandenen Spielkategorie
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FunctionRow {
    pub key: &'static str,
    pub name: Option<LocalizedName>,
}

/// „TypeId/SubtypeId“ ohne `MyObjectBuilder_`, `(null)` als leerer Subtyp
pub fn item_key(item: &str) -> String {
    match item.split_once('/') {
        Some((t, s)) => format!("{}/{}", strip_ob(t), if s == "(null)" { "" } else { s }),
        None => format!("{}/", strip_ob(item)),
    }
}

impl Catalog {
    /// „TypeId/SubtypeId“ → Gruppenschlüssel (nur Blöcke mit Gruppe)
    pub fn function_map(&self) -> HashMap<String, &'static str> {
        let mut map = HashMap::new();
        // rückwärts eintragen: weiter oben stehende Gruppen überschreiben
        for g in GROUPS.iter().rev() {
            for c in self.categories.iter().filter(|c| g.categories.contains(&c.name.as_str())) {
                for i in &c.items {
                    map.insert(item_key(i), g.key);
                }
            }
        }
        map
    }

    pub fn function_rows(&self) -> Vec<FunctionRow> {
        GROUPS
            .iter()
            .map(|g| FunctionRow {
                key: g.key,
                name: g.categories.iter().find_map(|n| self.categories.iter().find(|c| c.name == *n)).map(|c| self.localized_name(c.display_name.as_deref(), &c.name)),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schluessel() {
        assert_eq!(item_key("MyObjectBuilder_SmallGatlingGun/(null)"), "SmallGatlingGun/");
        assert_eq!(item_key("CubeBlock/LargeBlockArmorBlock"), "CubeBlock/LargeBlockArmorBlock");
    }
}
