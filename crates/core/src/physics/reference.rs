//! Bezug „vorne“ (Phase 39): Welches Cockpit gibt der Physik die Richtung vor? Hauptcockpit (`IsMainCockpit`) vor
//! Cockpit auf Grid 0 vor anderen (Rang 2 / 1 / 0, bei Gleichstand gewinnt das erste in der Datei). Ohne Cockpit gelten
//! die Achsen von Grid 0 (vorn −Z, oben +Y). Sitze ohne Steuerung (`EnableShipControl` = false in der Definition,
//! z. B. Passagiersitz) zählen nicht. Alle Richtungen im Bezugssystem von Grid 0.

use super::{vec, V3};
use crate::blueprint::{Blueprint, Pose};
use crate::catalog::Catalog;
use serde::Serialize;

/// Ein Cockpit bzw. eine Fernsteuerung, das die Richtung vorgeben kann
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CockpitRef {
    pub grid: usize,
    pub block: usize,
    /// Eigener Name, sonst SubtypeId
    pub name: String,
    pub forward: V3,
    pub up: V3,
    /// `IsMainCockpit` gesetzt
    pub main: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reference {
    pub forward: V3,
    pub up: V3,
    /// Index in `cockpits` des Cockpits, das die Richtung vorgibt
    pub chosen: Option<usize>,
    pub cockpits: Vec<CockpitRef>,
    /// Kein Hauptcockpit, aber Cockpits mit verschiedenen Blickrichtungen → „vorne“ hängt von der Reihenfolge ab
    pub ambiguous: bool,
}

/// Grid-Achsen in Welt: (rechts, oben, vorn)
pub(super) fn basis(p: &Pose) -> [V3; 3] {
    let f = vec::norm(p.forward);
    let u = vec::norm(p.up);
    [vec::cross(f, u), u, f]
}

/// Lokaler Vektor (x rechts, y oben, −z vorn) → Welt
pub(super) fn to_world(b: &[V3; 3], v: V3) -> V3 {
    vec::add(vec::add(vec::scale(b[0], v[0]), vec::scale(b[1], v[1])), vec::scale(b[2], -v[2]))
}

pub(super) fn to_local(b: &[V3; 3], w: V3) -> V3 {
    [vec::dot(w, b[0]), vec::dot(w, b[1]), -vec::dot(w, b[2])]
}

/// Kann dieser Block das Schiff steuern? Ohne Katalog bzw. Definition: ja
fn controls(cat: Option<&Catalog>, id: &crate::defs::DefId) -> bool {
    let def = cat.and_then(|c| c.blocks.get(id)).map(|d| &d.0);
    def.and_then(|d| d.fields.get("EnableShipControl")).is_none_or(|v| !v.trim().eq_ignore_ascii_case("false"))
}

pub fn reference(bp: &Blueprint, cat: Option<&Catalog>) -> Reference {
    let mut r = Reference { forward: [0.0, 0.0, -1.0], up: [0.0, 1.0, 0.0], chosen: None, cockpits: Vec::new(), ambiguous: false };
    let Some(g0) = bp.grids.first() else { return r };
    let base0 = basis(&g0.pose);
    let mut best: Option<(u8, usize)> = None;
    for (gi, g) in bp.grids.iter().enumerate() {
        let bg = basis(&g.pose);
        let into0 = |v: [i32; 3]| vec::norm(to_local(&base0, to_world(&bg, v.map(f64::from))));
        for (bi, b) in g.blocks.iter().enumerate() {
            let id = b.def_id();
            if !matches!(id.type_id.as_str(), "Cockpit" | "RemoteControl") || !controls(cat, &id) {
                continue;
            }
            let rank = if b.main_cockpit { 2 } else { u8::from(gi == 0) };
            if best.is_none_or(|(br, _)| rank > br) {
                best = Some((rank, r.cockpits.len()));
            }
            r.cockpits.push(CockpitRef {
                grid: gi,
                block: bi,
                name: b.custom_name.clone().unwrap_or_else(|| id.subtype_id.clone()),
                forward: into0(b.orientation.forward.vector()),
                up: into0(b.orientation.up.vector()),
                main: b.main_cockpit,
            });
        }
    }
    if let Some((_, i)) = best {
        let c = &r.cockpits[i];
        r.forward = c.forward;
        r.up = c.up;
        r.chosen = Some(i);
    }
    let differs = r.cockpits.iter().any(|c| vec::dot(c.forward, r.forward) < 0.999);
    r.ambiguous = !r.cockpits.iter().any(|c| c.main) && differs;
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cockpit(fwd: &str, main: bool, name: &str) -> String {
        let m = if main { "<IsMainCockpit>true</IsMainCockpit>" } else { "" };
        format!(
            r#"<MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_Cockpit"><SubtypeName>LargeBlockCockpit</SubtypeName><Min x="0" y="0" z="0" /><BlockOrientation Forward="{fwd}" Up="Up" /><CustomName>{name}</CustomName>{m}</MyObjectBuilder_CubeBlock>"#
        )
    }

    fn bp(blocks: &str) -> Blueprint {
        let xml = format!(
            r#"<?xml version="1.0"?><Definitions xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><ShipBlueprints><ShipBlueprint><Id Type="MyObjectBuilder_ShipBlueprintDefinition" Subtype="t" /><CubeGrids><CubeGrid><GridSizeEnum>Large</GridSizeEnum><CubeBlocks>{blocks}</CubeBlocks></CubeGrid></CubeGrids></ShipBlueprint></ShipBlueprints></Definitions>"#
        );
        Blueprint::parse(xml.as_bytes()).unwrap()
    }

    #[test]
    fn zwei_cockpits_ohne_hauptcockpit_sind_mehrdeutig() {
        let b = bp(&(cockpit("Forward", false, "Vorn") + &cockpit("Backward", false, "Hinten")));
        let r = reference(&b, None);
        assert_eq!(r.cockpits.len(), 2);
        assert_eq!(r.chosen, Some(0));
        assert!(r.ambiguous);
        assert!((r.forward[2] + 1.0).abs() < 1e-9);
    }

    #[test]
    fn hauptcockpit_gewinnt_und_ist_eindeutig() {
        let b = bp(&(cockpit("Forward", false, "Vorn") + &cockpit("Backward", true, "Hinten")));
        let r = reference(&b, None);
        assert_eq!(r.chosen, Some(1));
        assert!(!r.ambiguous);
        assert!((r.forward[2] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn gleiche_richtung_ist_eindeutig_und_ohne_cockpit_grid_achsen() {
        let b = bp(&(cockpit("Forward", false, "A") + &cockpit("Forward", false, "B")));
        assert!(!reference(&b, None).ambiguous);
        let leer = reference(&bp(""), None);
        assert_eq!((leer.chosen, leer.forward, leer.ambiguous), (None, [0.0, 0.0, -1.0], false));
    }
}
