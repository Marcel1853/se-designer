//! Safe-Zone-Einstellungen setzen (0.21.1): Radius, Form, Größe der Zone im Block – gespeichert wie vom Spiel unter
//! `ComponentContainer/Components/ComponentData` (`TypeId` `MySafeZoneComponent`) →
//! `Component xsi:type="MyObjectBuilder_SafeZoneComponent"` → `SafeZoneOb xsi:type="MyObjectBuilder_SafeZone"`
//! (Aufbau aus `Content/Data/Prefabs/GlobalEncounters/GE_ListeningPostC.sbc`). Fehlt die Zone, wird sie angelegt
//! (`CreateSafeZoneOnSpawn` true, `Enabled` false wie im Prefab). Radius auf `MinSafeZoneRadius` … `MaxSafeZoneRadius`
//! begrenzt (`MySafeZoneComponent`: `MathHelper.Clamp`). Fundstellen: docs/analyse/bereiche-quellen.md.

use super::inventory::{indent_of, wrap_parse};
use super::EditError;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::xml::lossless::{LDoc, LElement, LNode};

/// Gewünschte Änderung; None = unverändert lassen
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SafeZoneChange {
    pub radius: Option<f64>,
    /// „Sphere“ oder „Box“
    pub shape: Option<String>,
    /// Kantenlängen X/Y/Z in Metern
    pub size: Option<[f64; 3]>,
}

fn num(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Kind-Element setzen bzw. am Ende anlegen (mit passender Einrückung); Textfelder behalten ihre Stelle
fn set_child(doc: &LDoc, el: &mut LElement, name: &str, xml: &str) {
    let node = wrap_parse(xml).expect("gültig");
    if let Some(i) = el.child_index(name) {
        el.children[i] = LNode::Element(node);
        return;
    }
    let first = el.children.iter().position(|n| n.as_element().is_some());
    let ind = first.map(|p| indent_of(doc, el, p)).unwrap_or_else(|| "\n".into());
    let pos = el.children.iter().rposition(|n| n.as_element().is_some()).map_or(el.children.len(), |p| p + 1);
    el.children.splice(pos..pos, [LNode::raw_text(ind), LNode::Element(node)]);
}

/// `SafeZoneOb` des Blocks finden oder (samt Komponente und Container) anlegen
fn zone_mut<'a>(doc: &LDoc, el: &'a mut LElement, default_radius: f64) -> Option<&'a mut LElement> {
    let base = el.children.iter().position(|n| n.as_element().is_some()).map(|p| indent_of(doc, el, p)).unwrap_or_else(|| "\n".into());
    let i = |n: usize| format!("{base}{}", "  ".repeat(n));
    if el.child("ComponentContainer").is_none() {
        let xml = format!("<ComponentContainer>{}<Components>{}</Components>{}</ComponentContainer>", i(1), i(1), i(0));
        let node = wrap_parse(&xml)?;
        let after = ["SubtypeName", "EntityId", "Min", "BlockOrientation", "ColorMaskHSV", "SkinSubtypeId", "Owner", "BuiltBy", "ShareMode"];
        let pos = after.iter().filter_map(|a| el.child_index(a)).max().map_or(el.children.len(), |p| p + 1);
        el.children.splice(pos..pos, [LNode::raw_text(base.clone()), LNode::Element(node)]);
    }
    let comps = el.child_mut("ComponentContainer")?.child_mut("Components")?;
    let has = comps.children_named("ComponentData").any(|cd| cd.child("TypeId").is_some_and(|t| doc.text(t).trim() == "MySafeZoneComponent"));
    if !has {
        let xml = format!(
            // Reihenfolge wie im Prefab; Größe = OB-Standard 100 (MyObjectBuilder_SafeZone..ctor)
            "<ComponentData>{}<TypeId>MySafeZoneComponent</TypeId>{}<Component xsi:type=\"MyObjectBuilder_SafeZoneComponent\">{}<CreateSafeZoneOnSpawn>true</CreateSafeZoneOnSpawn>{}<SafeZoneOb xsi:type=\"MyObjectBuilder_SafeZone\">{}<Radius>{}</Radius>{}<Enabled>false</Enabled>{}<Size>{}<X>100</X>{}<Y>100</Y>{}<Z>100</Z>{}</Size>{}<Shape>Sphere</Shape>{}</SafeZoneOb>{}</Component>{}</ComponentData>",
            i(3), i(3), i(4), i(4), i(5), num(default_radius), i(5), i(5), i(6), i(6), i(6), i(5), i(5), i(4), i(3), i(2)
        );
        let node = wrap_parse(&xml)?;
        // vor dem abschließenden Leerraum einfügen
        let n = comps.children.len();
        let pos = if n > 0 && matches!(&comps.children[n - 1], LNode::Text(_)) { n - 1 } else { n };
        comps.children.splice(pos..pos, [LNode::raw_text(i(2)), LNode::Element(node)]);
    }
    comps
        .children
        .iter_mut()
        .filter_map(|n| n.as_element_mut())
        .find(|cd| cd.name == "ComponentData" && cd.child("TypeId").is_some_and(|t| doc.text(t).trim() == "MySafeZoneComponent"))?
        .child_mut("Component")?
        .child_mut("SafeZoneOb")
}

impl Blueprint {
    /// Radius/Form/Größe der Safe Zone der gewählten Blöcke setzen (ein Undo-Schritt)
    pub fn set_safe_zone(&mut self, cat: &Catalog, selection: &[(usize, Vec<usize>)], change: &SafeZoneChange) -> Result<usize, EditError> {
        let targets: Vec<(usize, usize)> = selection.iter().flat_map(|(g, bs)| bs.iter().map(move |b| (*g, *b))).collect();
        let mut limits = std::collections::HashMap::new();
        for &(g, b) in &targets {
            let id = self.grids.get(g).and_then(|x| x.blocks.get(b)).ok_or(EditError::NoSuchBlock)?.def_id();
            if id.type_id != "SafeZoneBlock" {
                return Err(EditError::FieldNotEditable("SafeZone".into()));
            }
            let f = |k: &str| cat.blocks.get(&id).and_then(|(d, _)| d.fields.get(k)).and_then(|v| v.trim().parse::<f64>().ok());
            limits.insert((g, b), (f("MinSafeZoneRadius").unwrap_or(1.0), f("MaxSafeZoneRadius").unwrap_or(500.0), f("DefaultSafeZoneRadius").unwrap_or(50.0)));
        }
        let change = change.clone();
        self.edit_blocks(targets, "safezone", move |doc, el, key| {
            let (rmin, rmax, rdef) = limits[&key];
            let Some(zone) = zone_mut(doc, el, rdef.clamp(rmin, rmax)) else { return };
            if let Some(r) = change.radius {
                set_child(doc, zone, "Radius", &format!("<Radius>{}</Radius>", num(r.clamp(rmin, rmax))));
            }
            if let Some(s) = change.shape.as_deref().filter(|s| *s == "Sphere" || *s == "Box") {
                set_child(doc, zone, "Shape", &format!("<Shape>{s}</Shape>"));
            }
            if let Some(sz) = change.size {
                // Regler „SafeZoneXSlider“ usw.: MinSafeZoneRadius … MaxSafeZoneRadius · 2 (MySafeZoneBlock.InitControlsStatic)
                let c = sz.map(|v| num(v.clamp(rmin, rmax * 2.0)));
                // Werte der vorhandenen <X>/<Y>/<Z> ersetzen (Einrückung bleibt)
                if let Some(size) = zone.child_mut("Size") {
                    for (k, v) in ["X", "Y", "Z"].iter().zip(c) {
                        if let Some(x) = size.child_mut(k) {
                            x.set_text(&v);
                        }
                    }
                } else {
                    set_child(doc, zone, "Size", &format!("<Size><X>{}</X><Y>{}</Y><Z>{}</Z></Size>", c[0], c[1], c[2]));
                }
            }
        })
    }
}
