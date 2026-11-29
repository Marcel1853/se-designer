//! Blockeinstellungen (Phase 6): Name, Custom Data, Skript der Programmierblöcke, Gruppen – lesen und mit
//! Undo/Redo ändern. Alles verlustfrei: Nur die betroffenen Knoten werden ersetzt.
//!
//! Aufbau aus echten Blaupausen bzw. dem Spielcode (docs/analyse/blockeinstellungen-quellen.md):
//! - Reihenfolge im Block: … ShareMode, ComponentContainer, CustomName, ShowOnHUD, ShowInTerminal, …, Enabled,
//!   Program, Storage, DefaultRunArgument, …
//! - Custom Data: ComponentContainer/Components/ComponentData (TypeId MyModStorageComponent)/Component/Storage/
//!   dictionary/item mit Key = `MyTerminalBlock.m_storageGuid` und `<Value>`.
//! - Gruppen: CubeGrid/BlockGroups/MyObjectBuilder_BlockGroup mit Name und Blocks/Vector3I (Spiel-Position).

use super::history::{remove_positions, Edit, Op, Target};
use super::EditError;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::xml::lossless::{element_from_snippet, LDoc, LElement, LNode};
use quick_xml::escape::escape;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Schlüssel der Custom Data im Mod-Speicher (`MyTerminalBlock.m_storageGuid`).
pub const CUSTOM_DATA_KEY: &str = "74de02b3-27f9-4960-b1c4-27351f2b06d1";

/// Felder, nach denen ein neues Element eingefügt wird (in Spielreihenfolge)
const BEFORE_CONTAINER: &[&str] = &["SubtypeName", "EntityId", "Min", "BlockOrientation", "ColorMaskHSV", "SkinSubtypeId", "Owner", "BuiltBy", "ShareMode"];
const BEFORE_NAME: &[&str] = &["SubtypeName", "EntityId", "Min", "BlockOrientation", "ColorMaskHSV", "SkinSubtypeId", "Owner", "BuiltBy", "ShareMode", "ComponentContainer"];
const BEFORE_PROGRAM: &[&str] = &["ComponentContainer", "CustomName", "ShowOnHUD", "ShowInTerminal", "ShowInToolbarConfig", "ShowInInventory", "Enabled"];
const BEFORE_ARGUMENT: &[&str] = &["ComponentContainer", "CustomName", "ShowOnHUD", "ShowInTerminal", "ShowInToolbarConfig", "ShowInInventory", "Enabled", "Program", "Storage"];

/// Reihenfolge der Blockfelder in echten Blaupausen (Lampen, Triebwerke, LCD-Panels), für neu eingefügte Felder.
const FIELD_ORDER: &[&str] = &[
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
const COMPANIONS: &[(&str, &str, &str)] = &[("StrengthNew", "Strength", "3.40282347E+38"), ("PowerNew", "Power", "0")];

fn before(name: &str) -> Vec<&'static str> {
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

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GroupView {
    pub name: String,
    /// Blöcke (Index im Grid)
    pub blocks: Vec<usize>,
    /// Verweise ohne passenden Block
    pub missing: usize,
}

fn text_of(doc: &LDoc, el: Option<&LElement>) -> Option<String> {
    el.map(|e| doc.text(e)).filter(|t| !t.is_empty())
}

/// Ungekürzter Text (Skript, Custom Data); leeres Element = kein Wert
fn exact_of(doc: &LDoc, el: Option<&LElement>) -> Option<String> {
    el.map(|e| doc.text_exact(e)).filter(|t| !t.is_empty())
}

/// Index-Pfad zum `dictionary` des Mod-Speichers: (Components-Kind ComponentData, darin Component → Storage → dictionary)
fn dictionary_path(block: &LElement) -> Option<usize> {
    let comps = block.path(&["ComponentContainer", "Components"])?;
    comps.children.iter().position(|n| {
        n.as_element().is_some_and(|cd| {
            cd.name == "ComponentData"
                && cd.child("Component").is_some_and(|c| {
                    c.xsi_type().is_some_and(|t| t.ends_with("ModStorageComponent")) && c.path(&["Storage", "dictionary"]).is_some()
                })
        })
    })
}

fn dictionary_mut(block: &mut LElement, cd_index: usize) -> Option<&mut LElement> {
    block
        .child_mut("ComponentContainer")?
        .child_mut("Components")?
        .children
        .get_mut(cd_index)?
        .as_element_mut()?
        .child_mut("Component")?
        .child_mut("Storage")?
        .child_mut("dictionary")
}

fn key_matches(doc: &LDoc, item: &LElement) -> bool {
    doc.child_text(item, "Key").is_some_and(|k| k.trim().eq_ignore_ascii_case(CUSTOM_DATA_KEY))
}

fn mod_storage_item<'a>(doc: &LDoc, block: &'a LElement) -> Option<&'a LElement> {
    let cd = dictionary_path(block)?;
    block
        .path(&["ComponentContainer", "Components"])?
        .children
        .get(cd)?
        .as_element()?
        .path(&["Component", "Storage", "dictionary"])?
        .children_named("item")
        .find(|it| key_matches(doc, it))
}

/// Einrückung (Zeilenumbruch + Leerzeichen) vor dem ersten Kind-Element, sonst `fallback`.
fn child_ws(doc: &LDoc, el: &LElement, fallback: &str) -> String {
    for (i, c) in el.children.iter().enumerate() {
        if c.as_element().is_some() {
            if let Some(ws) = i.checked_sub(1).and_then(|p| doc.raw_text(&el.children[p])) {
                if ws.trim().is_empty() {
                    return ws.to_string();
                }
            }
            break;
        }
    }
    fallback.to_string()
}

/// Kind entfernen (samt Leerraum davor).
fn remove_child(doc: &LDoc, el: &mut LElement, name: &str) {
    if let Some(i) = el.child_index(name) {
        let mut pos = vec![i];
        if i > 0 && doc.raw_text(&el.children[i - 1]).is_some_and(|t| t.trim().is_empty()) {
            pos.insert(0, i - 1);
        }
        remove_positions(el, &pos);
    }
}

/// Neues Element nach dem letzten vorhandenen aus `after` einfügen (sonst am Ende vor dem Schluss-Leerraum).
fn insert_child(el: &mut LElement, ws: &str, node: LElement, after: &[&str]) {
    let pos = after.iter().filter_map(|a| el.child_index(a)).max().map(|p| p + 1);
    let pos = pos.unwrap_or_else(|| {
        // vor abschließendem Leerraum
        let n = el.children.len();
        if n > 0 && matches!(&el.children[n - 1], LNode::Text(_)) { n - 1 } else { n }
    });
    el.children.splice(pos..pos, [LNode::raw_text(ws.to_string()), LNode::Element(node)]);
}

/// Textfeld setzen, einfügen oder (bei leerem Text) entfernen.
fn set_field(doc: &LDoc, el: &mut LElement, name: &str, value: &str, after: &[&str]) {
    if value.is_empty() {
        remove_child(doc, el, name);
        return;
    }
    if let Some(c) = el.child_mut(name) {
        c.set_text(value);
        return;
    }
    let ws = child_ws(doc, el, &format!("{}  ", doc.line_ending()));
    let node = element_from_snippet(&format!("<{name}>{}</{name}>", escape(value))).expect("gültig");
    insert_child(el, &ws, node, after);
}

/// Für andere Module: Textfeld setzen/entfernen, Feld entfernen, Vektorfeld `<Name x y z />` einfügen.
pub(super) fn set_text_field(doc: &LDoc, el: &mut LElement, name: &str, value: &str, after: &[&str]) {
    set_field(doc, el, name, value, after);
}

pub(super) fn remove_field(doc: &LDoc, el: &mut LElement, name: &str) {
    remove_child(doc, el, name);
}

pub(super) fn insert_vector(doc: &LDoc, el: &mut LElement, name: &str, xyz: &[String; 3], after: &[&str]) {
    let ws = child_ws(doc, el, &format!("{}  ", doc.line_ending()));
    let node = element_from_snippet(&format!("<{name} x=\"{}\" y=\"{}\" z=\"{}\" />", xyz[0], xyz[1], xyz[2])).expect("gültig");
    insert_child(el, &ws, node, after);
}

/// Element aus Text einfügen; `build` bekommt den Leerraum vor den Geschwistern (Zeilenumbruch + Einrückung).
pub(super) fn insert_snippet(doc: &LDoc, el: &mut LElement, build: impl FnOnce(&str) -> String, after: &[&str]) {
    let ws = child_ws(doc, el, &format!("{}  ", doc.line_ending()));
    let node = element_from_snippet(&build(&ws)).expect("gültig");
    insert_child(el, &ws, node, after);
}

/// Zeilenumbrüche an die Datei anpassen.
fn normalize(doc: &LDoc, s: &str) -> String {
    s.replace("\r\n", "\n").replace('\n', doc.line_ending())
}

/// Custom Data setzen (leer = Eintrag entfernen); fehlende Knoten werden wie in echten Blaupausen angelegt.
fn set_custom_data(doc: &LDoc, block: &mut LElement, value: &str) {
    let nl = doc.line_ending();
    let base = child_ws(doc, block, &format!("{nl}  ")); // Zeilenumbruch + Einrückung der Blockfelder
    let ind = |lvl: usize| format!("{base}{}", "  ".repeat(lvl));
    let item = |lvl: usize| {
        format!(
            "<item>{}<Key>{CUSTOM_DATA_KEY}</Key>{}<Value>{}</Value>{}</item>",
            ind(lvl + 1),
            ind(lvl + 1),
            escape(value),
            ind(lvl)
        )
    };
    // 1. Mod-Speicher vorhanden → Wert ersetzen, Eintrag entfernen oder anhängen
    if let Some(cd) = dictionary_path(block) {
        let idx = {
            let d = dictionary_mut(block, cd).expect("eben gefunden");
            d.children.iter().position(|n| n.as_element().is_some_and(|e| e.name == "item" && key_matches(doc, e)))
        };
        let dict = dictionary_mut(block, cd).expect("eben gefunden");
        match (idx, value.is_empty()) {
            (Some(i), true) => {
                let mut pos = vec![i];
                if i > 0 && matches!(&dict.children[i - 1], LNode::Text(_)) {
                    pos.insert(0, i - 1);
                }
                remove_positions(dict, &pos);
            }
            (Some(i), false) => {
                if let Some(v) = dict.children[i].as_element_mut().and_then(|e| e.child_mut("Value")) {
                    v.set_text(value);
                }
            }
            (None, true) => {}
            (None, false) => {
                let node = element_from_snippet(&item(6)).expect("gültig");
                insert_child(dict, &ind(6), node, &["item"]);
            }
        }
        return;
    }
    if value.is_empty() {
        return;
    }
    let component_data = |lvl: usize| {
        format!(
            "<ComponentData>{i1}<TypeId>MyModStorageComponent</TypeId>{i1}<Component xsi:type=\"MyObjectBuilder_ModStorageComponent\">{i2}<Storage>{i3}<dictionary>{i4}{item}{i3}</dictionary>{i2}</Storage>{i1}</Component>{i0}</ComponentData>",
            i0 = ind(lvl),
            i1 = ind(lvl + 1),
            i2 = ind(lvl + 2),
            i3 = ind(lvl + 3),
            i4 = ind(lvl + 4),
            item = item(lvl + 4)
        )
    };
    // 2. Components vorhanden → ComponentData anhängen
    if let Some(comps) = block.child_mut("ComponentContainer").and_then(|c| c.child_mut("Components")) {
        let snippet = component_data(2);
        let node = element_from_snippet(&snippet).expect("gültig");
        insert_child(comps, &ind(2), node, &["ComponentData"]);
        return;
    }
    // 3. Kein Container → ganz neu
    let snippet = format!("<ComponentContainer>{}<Components>{}{}{}</Components>{}</ComponentContainer>", ind(1), ind(2), component_data(2), ind(1), ind(0));
    let node = element_from_snippet(&snippet).expect("gültig");
    remove_child(doc, block, "ComponentContainer");
    insert_child(block, &base, node, BEFORE_CONTAINER);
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

    /// Spiel-Position → Blockindex für ein Grid.
    fn position_index(&self, cat: &Catalog, grid: usize) -> HashMap<[i32; 3], usize> {
        self.grids[grid]
            .blocks
            .iter()
            .enumerate()
            .map(|(i, b)| (self.position_of(cat, &b.def_id(), b.min, b.orientation), i))
            .collect()
    }

    /// Gruppen eines Grids.
    pub fn groups(&self, cat: &Catalog, grid: usize) -> Vec<GroupView> {
        let Some(g) = self.target(Target::Grid(grid)) else { return Vec::new() };
        let Some(groups) = g.child("BlockGroups") else { return Vec::new() };
        let index = self.position_index(cat, grid);
        let doc = &self.doc;
        groups
            .children_named("MyObjectBuilder_BlockGroup")
            .map(|gr| {
                let mut blocks = Vec::new();
                let mut missing = 0;
                for v in gr.child("Blocks").into_iter().flat_map(|b| b.children_named("Vector3I")) {
                    let p = (|| Some([doc.child_text(v, "X")?.parse().ok()?, doc.child_text(v, "Y")?.parse().ok()?, doc.child_text(v, "Z")?.parse().ok()?]))();
                    match p.and_then(|p| index.get(&p)) {
                        Some(&i) => blocks.push(i),
                        None => missing += 1,
                    }
                }
                GroupView { name: doc.child_text(gr, "Name").unwrap_or_default(), blocks, missing }
            })
            .collect()
    }

    /// Gruppe anlegen, ändern oder löschen (ein Undo-Schritt).
    /// `name`: bestehende Gruppe (None = neu); `new_name`: neuer Name (None = löschen); `blocks`: neue Mitglieder
    /// (None = unverändert lassen).
    pub fn set_group(&mut self, cat: &Catalog, grid: usize, name: Option<&str>, new_name: Option<&str>, blocks: Option<&[usize]>) -> Result<(), EditError> {
        let g = self.target(Target::Grid(grid)).ok_or(EditError::NoSuchGrid)?;
        let doc = &self.doc;
        let nl = doc.line_ending();
        let grid_ws = child_ws(doc, g, &format!("{nl}          "));
        let ind = |lvl: usize| format!("{grid_ws}{}", "  ".repeat(lvl));
        let positions: Option<Vec<[i32; 3]>> = blocks.map(|list| {
            list.iter()
                .filter_map(|&i| self.grids[grid].blocks.get(i))
                .map(|b| self.position_of(cat, &b.def_id(), b.min, b.orientation))
                .collect()
        });
        let vectors = |ps: &[[i32; 3]], lvl: usize| -> String {
            ps.iter()
                .map(|p| format!("{}<Vector3I>{}<X>{}</X>{}<Y>{}</Y>{}<Z>{}</Z>{}</Vector3I>", ind(lvl), ind(lvl + 1), p[0], ind(lvl + 1), p[1], ind(lvl + 1), p[2], ind(lvl)))
                .collect()
        };
        let existing = g.child_index("BlockGroups");
        let old_groups = existing.map(|i| g.children[i].clone());
        let mut groups = match &old_groups {
            Some(n) => n.as_element().cloned().ok_or(EditError::NoSuchGrid)?,
            None => element_from_snippet(&format!("<BlockGroups>{}</BlockGroups>", ind(0))).expect("gültig"),
        };
        let found = name.and_then(|n| {
            groups.children.iter().position(|c| c.as_element().is_some_and(|e| e.name == "MyObjectBuilder_BlockGroup" && doc.child_text(e, "Name").as_deref() == Some(n)))
        });
        match (found, new_name) {
            (Some(i), None) => {
                let mut pos = vec![i];
                if i > 0 && matches!(&groups.children[i - 1], LNode::Text(_)) {
                    pos.insert(0, i - 1);
                }
                remove_positions(&mut groups, &pos);
            }
            (Some(i), Some(nn)) => {
                let gr = groups.children[i].as_element_mut().ok_or(EditError::NoSuchGrid)?;
                if let Some(n) = gr.child_mut("Name") {
                    n.set_text(nn);
                }
                if let Some(ps) = &positions {
                    let snippet = format!("<Blocks>{}{}</Blocks>", vectors(ps, 3), ind(2));
                    let node = element_from_snippet(&snippet).expect("gültig");
                    match gr.child_index("Blocks") {
                        Some(bi) => gr.children[bi] = LNode::Element(node),
                        None => insert_child(gr, &ind(2), node, &["Name"]),
                    }
                }
            }
            (None, Some(nn)) => {
                let ps = positions.unwrap_or_default();
                let snippet = format!(
                    "<MyObjectBuilder_BlockGroup>{}<Name>{}</Name>{}<Blocks>{}{}</Blocks>{}</MyObjectBuilder_BlockGroup>",
                    ind(2),
                    escape(nn),
                    ind(2),
                    vectors(&ps, 3),
                    ind(2),
                    ind(1)
                );
                let node = element_from_snippet(&snippet).expect("gültig");
                insert_child(&mut groups, &ind(1), node, &["MyObjectBuilder_BlockGroup"]);
            }
            (None, None) => return Ok(()),
        }
        let op = match (existing, old_groups) {
            (Some(i), Some(old)) => Op::Replace { t: Target::Grid(grid), pos: i, old: Box::new(old), new: Box::new(LNode::Element(groups)) },
            _ => {
                // neu: nach ConveyorLines bzw. CubeBlocks einfügen (Spielreihenfolge)
                let at = ["ConveyorLines", "CubeBlocks"].iter().filter_map(|n| g.child_index(n)).max().map_or(g.children.len(), |p| p + 1);
                Op::Insert { t: Target::Grid(grid), at, nodes: vec![LNode::raw_text(grid_ws.clone()), LNode::Element(groups)] }
            }
        };
        self.commit(Edit { label: "group", ops: vec![op] });
        Ok(())
    }
}
