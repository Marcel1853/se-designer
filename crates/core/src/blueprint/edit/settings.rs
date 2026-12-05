//! Blockeinstellungen (Phase 6): Name, Custom Data, Skript der Programmierblöcke, Gruppen – lesen und mit
//! Undo/Redo ändern. Alles verlustfrei: Nur die betroffenen Knoten werden ersetzt.
//!
//! Aufbau aus echten Blaupausen bzw. dem Spielcode (docs/analyse/blockeinstellungen-quellen.md):
//! - Reihenfolge im Block: … ShareMode, ComponentContainer, CustomName, ShowOnHUD, ShowInTerminal, …, Enabled,
//!   Program, Storage, DefaultRunArgument, …
//! - Custom Data: ComponentContainer/Components/ComponentData (TypeId MyModStorageComponent)/Component/Storage/
//!   dictionary/item mit Key = `MyTerminalBlock.m_storageGuid` und `<Value>`.
//! - Gruppen: CubeGrid/BlockGroups/MyObjectBuilder_BlockGroup mit Name und Blocks/Vector3I (Spiel-Position), in groups.rs.
//!
//! XML-Hilfen (Felder setzen, Custom Data) in settings_xml.rs.

use super::history::{Edit, Op, Target};
use super::EditError;
use crate::blueprint::Blueprint;
use crate::xml::lossless::{element_from_snippet, LDoc, LElement, LNode};
use super::settings_xml::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Schlüssel der Custom Data im Mod-Speicher (`MyTerminalBlock.m_storageGuid`).
pub const CUSTOM_DATA_KEY: &str = "74de02b3-27f9-4960-b1c4-27351f2b06d1";

/// Felder, nach denen ein neues Element eingefügt wird (in Spielreihenfolge)
pub(super) const BEFORE_CONTAINER: &[&str] = &["SubtypeName", "EntityId", "Min", "BlockOrientation", "ColorMaskHSV", "SkinSubtypeId", "Owner", "BuiltBy", "ShareMode"];
pub(super) const BEFORE_NAME: &[&str] = &["SubtypeName", "EntityId", "Min", "BlockOrientation", "ColorMaskHSV", "SkinSubtypeId", "Owner", "BuiltBy", "ShareMode", "ComponentContainer"];
pub(super) const BEFORE_PROGRAM: &[&str] = &["ComponentContainer", "CustomName", "ShowOnHUD", "ShowInTerminal", "ShowInToolbarConfig", "ShowInInventory", "Enabled"];
pub(super) const BEFORE_ARGUMENT: &[&str] = &["ComponentContainer", "CustomName", "ShowOnHUD", "ShowInTerminal", "ShowInToolbarConfig", "ShowInInventory", "Enabled", "Program", "Storage"];

/// Reihenfolge der Blockfelder in echten Blaupausen (Lampen, Triebwerke, LCD-Panels), für neu eingefügte Felder.
pub(super) const FIELD_ORDER: &[&str] = &[
    "SubtypeName", "EntityId", "Min", "BlockOrientation", "ColorMaskHSV", "SkinSubtypeId", "Owner", "BuiltBy", "ShareMode",
    "ComponentContainer", "CustomName", "ShowOnHUD", "ShowInTerminal", "ShowInToolbarConfig", "ShowInInventory", "NumberInGrid",
    "Enabled", "ThrustOverride", "Radius", "ReflectorRadius", "ColorRed", "ColorGreen", "ColorBlue", "Falloff", "Intensity",
    "BlinkIntervalSeconds", "BlinkLenght", "BlinkOffset", "Offset", "Description", "Title", "AccessFlag", "ChangeInterval", "Font",
    "FontSize", "PublicDescription", "PublicTitle", "ShowText",
    // Radaufhängung (Reihenfolge wie vom Spiel gespeichert)
    "TopBlockId", "ShareInertiaTensor", "SafetyDetach", "RotorEntityId", "WeldedEntityId", "SteerAngle", "Steering", "Damping",
    "Strength", "Propulsion", "Friction", "Power", "Height", "MaxSteerAngle", "SteerSpeed", "SteerReturnSpeed", "InvertSteer",
    "InvertPropulsion", "SuspensionTravel", "SpeedLimit", "PowerNew", "StrengthNew", "FrictionNew", "AirShockEnabled",
    "BrakingEnabled", "SteeringOverride", "PropulsionOverride", "IsParkingEnabled",
];

/// Felder, die SE Designer ändern darf (Terminal-Einstellungen)
pub const EDITABLE_FIELDS: &[&str] = &[
    "Enabled", "ThrustOverride", "Radius", "ReflectorRadius", "ColorRed", "ColorGreen", "ColorBlue", "Falloff", "Intensity",
    "BlinkIntervalSeconds", "BlinkLenght", "BlinkOffset", "PublicDescription", "FontSize", "ContentType",
    // Radaufhängung
    "Height", "StrengthNew", "FrictionNew", "PowerNew", "SpeedLimit", "MaxSteerAngle", "Propulsion", "Steering", "InvertSteer",
    "InvertPropulsion", "BrakingEnabled", "AirShockEnabled", "IsParkingEnabled",
];

/// Alte Felder, die das Spiel mit den neuen verrechnet (`MyMotorSuspension.Init`): Stärke = min(Strength, StrengthNew),
/// Leistung = max(Power, PowerNew). Fehlen sie, gelten die OB-Standardwerte 0,06 bzw. 0,2 – dann wirkt der neue Wert
/// nicht voll. Das Spiel selbst speichert Strength = 3,40282347E+38 und Power = 0.
pub(super) const COMPANIONS: &[(&str, &str, &str)] = &[("StrengthNew", "Strength", "3.40282347E+38"), ("PowerNew", "Power", "0")];

pub(super) fn before(name: &str) -> Vec<&'static str> {
    match FIELD_ORDER.iter().position(|f| *f == name) {
        Some(i) => FIELD_ORDER[..i].to_vec(),
        None => FIELD_ORDER.to_vec(),
    }
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BlockSettings {
    /// vorhandene Terminal-Felder (`EDITABLE_FIELDS`) mit ihrem Text
    pub values: std::collections::BTreeMap<String, String>,
    pub custom_name: Option<String>,
    pub custom_data: Option<String>,
    /// Programmierblock (`MyObjectBuilder_MyProgrammableBlock`)
    pub programmable: bool,
    pub program: Option<String>,
    pub default_argument: Option<String>,
    /// gespeicherter Skriptzustand (`<Storage>` mit Inhalt)
    pub has_storage: bool,
}

/// Änderung: `Some("")` entfernt den Wert, `None` lässt ihn unverändert.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsChange {
    pub custom_name: Option<String>,
    pub custom_data: Option<String>,
    pub program: Option<String>,
    pub default_argument: Option<String>,
    /// gespeicherten Skriptzustand leeren
    #[serde(default)]
    pub clear_storage: bool,
}


impl Blueprint {
    pub(crate) fn block_element(&self, grid: usize, block: usize) -> Option<(usize, &LElement)> {
        let pos = *self.block_positions(grid).get(block)?;
        let el = self.target(Target::Blocks(grid))?.children.get(pos)?.as_element()?;
        Some((pos, el))
    }

    /// Einstellungen eines Blocks lesen.
    pub fn block_settings(&self, grid: usize, block: usize) -> Option<BlockSettings> {
        let (_, el) = self.block_element(grid, block)?;
        let doc = &self.doc;
        let programmable = el.xsi_type().is_some_and(|t| t.ends_with("MyProgrammableBlock"));
        let values = EDITABLE_FIELDS
            .iter()
            .filter_map(|f| el.child(f).map(|c| (f.to_string(), doc.text_exact(c))))
            .collect();
        Some(BlockSettings {
            values,
            custom_name: text_of(doc, el.child("CustomName")),
            custom_data: exact_of(doc, mod_storage_item(doc, el).and_then(|it| it.child("Value"))),
            programmable,
            program: exact_of(doc, el.child("Program")).filter(|_| programmable),
            default_argument: text_of(doc, el.child("DefaultRunArgument")).filter(|_| programmable),
            has_storage: programmable && el.child("Storage").is_some_and(|s| !doc.text(s).trim().is_empty()),
        })
    }

    /// Einstellungen eines Blocks ändern (ein Undo-Schritt).
    pub fn set_block_settings(&mut self, grid: usize, block: usize, change: &SettingsChange) -> Result<(), EditError> {
        let (pos, el) = self.block_element(grid, block).ok_or(EditError::NoSuchBlock)?;
        let old = LNode::Element(el.clone());
        let mut new = el.clone();
        let doc = &self.doc;
        let programmable = el.xsi_type().is_some_and(|t| t.ends_with("MyProgrammableBlock"));
        if let Some(v) = &change.custom_name {
            set_field(doc, &mut new, "CustomName", v, BEFORE_NAME);
        }
        if let Some(v) = &change.custom_data {
            set_custom_data(doc, &mut new, &normalize(doc, v));
        }
        if programmable {
            if let Some(v) = &change.program {
                set_field(doc, &mut new, "Program", &normalize(doc, v), BEFORE_PROGRAM);
            }
            if let Some(v) = &change.default_argument {
                set_field(doc, &mut new, "DefaultRunArgument", v, BEFORE_ARGUMENT);
            }
            if change.clear_storage {
                if let Some(s) = new.child_mut("Storage") {
                    // wie im Spiel bei leerem Zustand: <Storage />
                    *s = element_from_snippet("<Storage />").expect("gültig");
                }
            }
        }
        let new = LNode::Element(new);
        if format!("{:?}", new) == format!("{:?}", old) {
            return Ok(());
        }
        self.commit(Edit { label: "settings", ops: vec![Op::Replace { t: Target::Blocks(grid), pos, old: Box::new(old), new: Box::new(new) }] });
        Ok(())
    }

    /// Blöcke anmalen (ein Undo-Schritt): `color` = ColorMaskHSV, `skin` = Some(Some(id)) setzen,
    /// Some(None) entfernen, None unverändert. Reihenfolge wie in echten Blaupausen: … BlockOrientation,
    /// ColorMaskHSV, SkinSubtypeId, Owner … Gibt die Zahl geänderter Blöcke zurück.
    pub fn paint_blocks(&mut self, selection: &[(usize, Vec<usize>)], color: Option<[f32; 3]>, skin: Option<Option<&str>>) -> Result<usize, EditError> {
        let mut ops = Vec::new();
        for (grid, blocks) in selection {
            let positions = self.block_positions(*grid);
            let parent = self.target(Target::Blocks(*grid)).ok_or(EditError::NoSuchGrid)?;
            for &bi in blocks {
                let pos = *positions.get(bi).ok_or(EditError::NoSuchBlock)?;
                let Some(el) = parent.children.get(pos).and_then(LNode::as_element) else { continue };
                let doc = &self.doc;
                let mut new = el.clone();
                if let Some(c) = color {
                    let fmt = |v: f32| format!("{v}");
                    match new.child_mut("ColorMaskHSV") {
                        Some(e) => {
                            e.set_attr("x", &fmt(c[0]));
                            e.set_attr("y", &fmt(c[1]));
                            e.set_attr("z", &fmt(c[2]));
                        }
                        None => {
                            let ws = child_ws(doc, &new, &format!("{}  ", doc.line_ending()));
                            let node = element_from_snippet(&format!("<ColorMaskHSV x=\"{}\" y=\"{}\" z=\"{}\" />", fmt(c[0]), fmt(c[1]), fmt(c[2]))).expect("gültig");
                            insert_child(&mut new, &ws, node, &["SubtypeName", "EntityId", "Min", "BlockOrientation"]);
                        }
                    }
                }
                if let Some(sk) = skin {
                    set_field(doc, &mut new, "SkinSubtypeId", sk.unwrap_or(""), &["SubtypeName", "EntityId", "Min", "BlockOrientation", "ColorMaskHSV"]);
                }
                let old = LNode::Element(el.clone());
                let new = LNode::Element(new);
                if format!("{new:?}") != format!("{old:?}") {
                    ops.push(Op::Replace { t: Target::Blocks(*grid), pos, old: Box::new(old), new: Box::new(new) });
                }
            }
        }
        let n = ops.len();
        if n > 0 {
            self.commit(Edit { label: "paint", ops });
        }
        Ok(n)
    }

    /// Terminal-Felder für mehrere Blöcke setzen (ein Undo-Schritt). Leerer Wert entfernt das Feld (Standard des Spiels).
    pub fn set_fields(&mut self, selection: &[(usize, Vec<usize>)], changes: &[(String, String)]) -> Result<usize, EditError> {
        // erlaubt: bekannte Sonderfelder oder Terminal-Einstellungen laut Tabelle (Phase 17) für jeden gewählten Block
        for (name, _) in changes {
            if EDITABLE_FIELDS.contains(&name.as_str()) {
                continue;
            }
            let ok = selection.iter().all(|(g, bs)| {
                bs.iter().all(|b| self.block_element(*g, *b).and_then(|(_, el)| el.xsi_type()).is_some_and(|x| super::terminal::is_terminal_field(x, name)))
            });
            if !ok {
                return Err(EditError::FieldNotEditable(name.clone()));
            }
        }
        self.edit_blocks(selection.iter().flat_map(|(g, bs)| bs.iter().map(move |b| (*g, *b))).collect(), "fields", |doc, el, _| {
            for (name, value) in changes {
                if let Some((_, old, v)) = COMPANIONS.iter().find(|(n, _, _)| n == name) {
                    if el.xsi_type().is_some_and(|t| t.ends_with("_MotorSuspension")) {
                        set_field(doc, el, old, v, &before(old));
                    }
                }
                if EDITABLE_FIELDS.contains(&name.as_str()) {
                    set_field(doc, el, name, value, &before(name));
                } else {
                    // Reihenfolge laut Tabelle (wie das Spiel speichert)
                    let order = el.xsi_type().map(super::terminal::field_order).unwrap_or_default();
                    let pos = order.iter().position(|f| f == name).unwrap_or(order.len());
                    let prev: Vec<&str> = order[..pos].iter().map(String::as_str).collect();
                    set_field(doc, el, name, value, &prev);
                }
            }
        })
    }

    /// Namen setzen, je Block ein eigener (z. B. „Triebwerk 1 … n“), ein Undo-Schritt.
    pub fn set_names(&mut self, items: &[(usize, usize, String)]) -> Result<usize, EditError> {
        let names: HashMap<(usize, usize), &str> = items.iter().map(|(g, b, n)| ((*g, *b), n.as_str())).collect();
        self.edit_blocks(items.iter().map(|(g, b, _)| (*g, *b)).collect(), "names", |doc, el, key| {
            set_field(doc, el, "CustomName", names[&key], BEFORE_NAME);
        })
    }

    /// Gemeinsamer Rahmen: Block-Elemente kopieren, ändern, als ein Undo-Schritt ersetzen.
    pub(super) fn edit_blocks(&mut self, targets: Vec<(usize, usize)>, label: &'static str, f: impl Fn(&LDoc, &mut LElement, (usize, usize))) -> Result<usize, EditError> {
        let mut ops = Vec::new();
        let mut positions: HashMap<usize, Vec<usize>> = HashMap::new();
        for (grid, bi) in targets {
            let pos_list = positions.entry(grid).or_insert_with(|| self.block_positions(grid));
            let pos = *pos_list.get(bi).ok_or(EditError::NoSuchBlock)?;
            let parent = self.target(Target::Blocks(grid)).ok_or(EditError::NoSuchGrid)?;
            let Some(el) = parent.children.get(pos).and_then(LNode::as_element) else { continue };
            let mut new = el.clone();
            f(&self.doc, &mut new, (grid, bi));
            let old = LNode::Element(el.clone());
            let new = LNode::Element(new);
            if format!("{new:?}") != format!("{old:?}") {
                ops.push(Op::Replace { t: Target::Blocks(grid), pos, old: Box::new(old), new: Box::new(new) });
            }
        }
        let n = ops.len();
        if n > 0 {
            self.commit(Edit { label, ops });
        }
        Ok(n)
    }

    /// Programmierblöcke der Blaupause: (Grid, Block, Skriptlänge in Zeichen).
    pub fn programmable_blocks(&self) -> Vec<(usize, usize, usize)> {
        let mut out = Vec::new();
        for (gi, g) in self.grids.iter().enumerate() {
            for (bi, b) in g.blocks.iter().enumerate() {
                if b.xsi_type.ends_with("MyProgrammableBlock") {
                    let len = self.block_settings(gi, bi).and_then(|s| s.program).map_or(0, |p| p.chars().count());
                    out.push((gi, bi, len));
                }
            }
        }
        out
    }

}
