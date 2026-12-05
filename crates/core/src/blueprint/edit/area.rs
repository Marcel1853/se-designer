//! Wirkbereiche von Blöcken für die Anzeige (0.21), im Koordinatensystem des Blocks (Mitte, Ausrichtung):
//! - Sensor: Quader `FieldMin` … `FieldMax` (Attribute x/y/z; `MySensorBlock`, OB-Standard −5 … 5).
//! - Safe Zone: im Block unter `ComponentContainer/…/MySafeZoneComponent/SafeZoneOb` gespeichert – `Shape`
//!   (Sphere/Box), `Radius`, `Size` (Kantenlängen; `MySafeZone.GetHkShape`: Kugel `Radius`, Quader `Size / 2`).
//!   Die Zone sitzt auf der Blockmitte mit der Blockausrichtung (`MySafeZoneComponent`: `CrateSafeZone` mit
//!   `WorldMatrix` des Blocks); der Radius wird auf `MinSafeZoneRadius` … `MaxSafeZoneRadius` begrenzt. Fehlt die
//!   Zone, gilt `DefaultSafeZoneRadius` der Definition.
//! - Bohrer: Abbau-Kugel `CutOutRadius` und Erkennungs-Kugel `SensorRadius`, Mitte = Blockmitte + Vorwärts ·
//!   `CutOutOffset` bzw. `SensorOffset` (`MyDrillCutOut.UpdatePosition`: Translation + Forward · CenterOffset).
//!   Ohne Einsammeln (Rechtsklick) ist die Abbau-Kugel `DiscardingMultiplier`-mal so groß
//!   (`MyDrillBase.GetCutoutSphere`, `MyShipMiningSystem`; OB-Standard 3).
//! - Weitere Reichweiten (Phase 26), alle als Kugel bzw. Quader auf der Blockmitte:
//!   Antenne/Bake `BroadcastRadius` (> 0, sonst `MaxBroadcastRadius` / 10; begrenzt auf 1 … `MaxBroadcastRadius`),
//!   Erzdetektor `DetectionRadius` (≠ 0: 1 … `MaximumRange`, sonst `MaximumRange`), Schwerkraftgenerator Quader
//!   `FieldSize` (Kantenlängen, `MyGravityGenerator.UpdateFieldShape`: halbe Größe um die Blockmitte, Blockausrichtung),
//!   Kugel-Schwerkraft `Radius` (`MinRadius` … `MaxRadius`), Geschützturm `Range` (min(`MaxRangeMeters`, max(0, Range))).
//!
//! Fundstellen: docs/analyse/bereiche-quellen.md.

use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::xml::lossless::{LDoc, LElement};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockArea {
    /// „box“ oder „sphere“
    pub shape: &'static str,
    /// Quader: Ecken in Metern (Blockkoordinaten: x rechts, y oben, z hinten)
    pub min: [f64; 3],
    pub max: [f64; 3],
    /// Kugel: Radius in Metern und Mitte (Blockkoordinaten)
    pub radius: f64,
    pub center: [f64; 3],
    /// zweite, dünn gezeichnete Kugel (Bohrer: Erkennungsbereich): Mitte, Radius
    pub second: Option<([f64; 3], f64)>,
    /// Bohrer: Radius beim Abbauen ohne Einsammeln (Rechtsklick)
    pub radius_discard: Option<f64>,
    /// Safe Zone: Grenzen des Radius (Größe X/Y/Z: Min … Max · 2), `MySafeZoneBlock.InitControlsStatic`
    pub radius_limits: Option<(f64, f64)>,
    /// „sensor“ oder „safeZone“
    pub kind: &'static str,
    /// Wert stammt aus der Blaupause (false = Standard der Definition)
    pub stored: bool,
}

fn vec3_attr(el: &LElement, name: &str) -> Option<[f64; 3]> {
    let c = el.child(name)?;
    let g = |k: &str| c.attr(k).and_then(|v| v.trim().parse::<f64>().ok());
    Some([g("x")?, g("y")?, g("z")?])
}

/// Erstes Nachfahren-Element mit diesem Namen (Tiefensuche)
fn find<'a>(el: &'a LElement, name: &str) -> Option<&'a LElement> {
    for c in el.children.iter().filter_map(|n| n.as_element()) {
        if c.name == name {
            return Some(c);
        }
        if let Some(x) = find(c, name) {
            return Some(x);
        }
    }
    None
}

fn sphere(kind: &'static str, radius: f64, stored: bool) -> BlockArea {
    BlockArea { shape: "sphere", min: [0.0; 3], max: [0.0; 3], radius, center: [0.0; 3], second: None, radius_discard: None, radius_limits: None, kind, stored }
}

fn num(doc: &LDoc, el: &LElement, name: &str) -> Option<f64> {
    doc.child_text(el, name)?.trim().parse().ok()
}

impl Blueprint {
    pub fn block_area(&self, cat: &Catalog, grid: usize, block: usize) -> Option<BlockArea> {
        let (_, el) = self.block_element(grid, block)?;
        let id = self.grids.get(grid)?.blocks.get(block)?.def_id();
        let def = cat.blocks.get(&id).map(|(d, _)| d);
        let field = |k: &str| def.and_then(|d| d.fields.get(k)).and_then(|v| v.trim().parse::<f64>().ok());
        match id.type_id.as_str() {
            "SensorBlock" => {
                let (lo, hi) = (vec3_attr(el, "FieldMin"), vec3_attr(el, "FieldMax"));
                Some(BlockArea {
                    shape: "box",
                    stored: lo.is_some() || hi.is_some(),
                    min: lo.unwrap_or([-5.0; 3]),
                    max: hi.unwrap_or([5.0; 3]),
                    radius: 0.0,
                    center: [0.0; 3],
                    second: None,
                    radius_discard: None,
                    radius_limits: None,
                    kind: "sensor",
                })
            }
            "SafeZoneBlock" => {
                let (rmin, rmax) = (field("MinSafeZoneRadius").unwrap_or(1.0), field("MaxSafeZoneRadius").unwrap_or(500.0));
                let zone = find(el, "SafeZoneOb");
                let radius = zone.and_then(|z| num(&self.doc, z, "Radius")).or(field("DefaultSafeZoneRadius")).unwrap_or(100.0).clamp(rmin, rmax);
                let shape = zone.and_then(|z| self.doc.child_text(z, "Shape")).filter(|s| s.trim() == "Box").map_or("sphere", |_| "box");
                let size = zone.and_then(|z| z.child("Size")).and_then(|s| Some([num(&self.doc, s, "X")?, num(&self.doc, s, "Y")?, num(&self.doc, s, "Z")?]));
                let half = size.unwrap_or([radius * 2.0; 3]).map(|v| v / 2.0);
                Some(BlockArea { shape, min: half.map(|v| -v), max: half, radius, center: [0.0; 3], second: None, radius_discard: None, radius_limits: Some((rmin, rmax)), kind: "safeZone", stored: zone.is_some() })
            }
            "Drill" => {
                // vorn = −Z in Blockkoordinaten
                let (r, o) = (field("CutOutRadius")?, field("CutOutOffset").unwrap_or(0.0));
                let sensor = field("SensorRadius").map(|sr| ([0.0, 0.0, -field("SensorOffset").unwrap_or(0.0)], sr));
                let discard = r * field("DiscardingMultiplier").unwrap_or(3.0);
                Some(BlockArea { shape: "sphere", min: [0.0; 3], max: [0.0; 3], radius: r, center: [0.0, 0.0, -o], second: sensor, radius_discard: Some(discard), radius_limits: None, kind: "drill", stored: false })
            }
            "RadioAntenna" | "Beacon" => {
                // OB-Definition: MaxBroadcastRadius 50000
                let max = field("MaxBroadcastRadius").unwrap_or(50000.0);
                let v = num(&self.doc, el, "BroadcastRadius").filter(|v| *v > 0.0);
                let kind = if id.type_id == "Beacon" { "beacon" } else { "antenna" };
                Some(sphere(kind, v.unwrap_or(max / 10.0).clamp(1.0_f64.min(max), max), v.is_some()))
            }
            "OreDetector" => {
                let max = field("MaximumRange")?;
                let v = num(&self.doc, el, "DetectionRadius").filter(|v| *v != 0.0);
                Some(sphere("oreDetector", v.map_or(max, |v| v.clamp(1.0_f64.min(max), max)), v.is_some()))
            }
            "GravityGenerator" => {
                // OB-Standard 150 je Achse, Grenzen MinFieldSize/MaxFieldSize (OB-Definition 1 … 150)
                let stored = vec3_attr(el, "FieldSize");
                let size = stored.unwrap_or([150.0; 3]);
                let axis = ["x", "y", "z"];
                let half: [f64; 3] = std::array::from_fn(|k| {
                    let lo = field(&format!("MinFieldSize.{}", axis[k])).unwrap_or(1.0);
                    let hi = field(&format!("MaxFieldSize.{}", axis[k])).unwrap_or(150.0).max(lo);
                    size[k].clamp(lo, hi) / 2.0
                });
                Some(BlockArea { shape: "box", min: half.map(|v| -v), max: half, radius: 0.0, center: [0.0; 3], second: None, radius_discard: None, radius_limits: None, kind: "gravity", stored: stored.is_some() })
            }
            "GravityGeneratorSphere" => {
                let v = num(&self.doc, el, "Radius");
                let mut r = v.unwrap_or(150.0);
                if let (Some(lo), Some(hi)) = (field("MinRadius"), field("MaxRadius")) {
                    r = r.clamp(lo, hi.max(lo));
                }
                Some(sphere("gravitySphere", r, v.is_some()))
            }
            "LargeGatlingTurret" | "LargeMissileTurret" | "InteriorTurret" => {
                // OB-Standard Range 600, OB-Definition MaxRangeMeters 800
                let v = num(&self.doc, el, "Range");
                Some(sphere("turret", field("MaxRangeMeters").unwrap_or(800.0).min(v.unwrap_or(600.0).max(0.0)), v.is_some()))
            }
            _ => None,
        }
    }
}
