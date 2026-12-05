//! Alle Terminal-Einstellungen eines Blocks (Phase 17). Grundlage ist die Datentabelle `data/terminal.json`, per
//! Skript aus den Spiel-DLLs abgeleitet (Fundstelle je Eintrag in `source`; erlaubt laut CLAUDE.md, Marcel 29.11.2026):
//! je ObjectBuilder-Typ die Steuerelemente aus `CreateTerminalControls`, das gespeicherte Feld aus
//! `GetObjectBuilderCubeBlock`, Grenzen (Zahl oder Definitionsfeld), Listeneinträge, Standardwert aus dem
//! ObjectBuilder-Konstruktor. Umgerechnete Fälle (Vektor-Bestandteile, Prozent, Winkel, Farben …) stehen von Hand
//! geprüft in `tools/terminal-zusatz.json` und werden beim Erzeugen eingemischt.

use crate::blueprint::Blueprint;
use crate::catalog::{Catalog, LocalizedName};
use crate::defs::BlockDef;
use crate::xml::lossless::{LDoc, LElement};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum Limit {
    Value { value: f64 },
    Def { def: String, fallback: Option<f64> },
    Unknown {},
}

/// Grenzen und Standard aus `<Name Min Max Default>` der Definition; `fallback` = Standard des Definitions-Konstruktors
#[derive(Debug, Clone, Deserialize)]
struct RangeRef {
    name: String,
    fallback: Option<[f64; 3]>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    field: String,
    #[serde(rename = "type")]
    kind: String,
    control: String,
    title: Option<String>,
    source: String,
    min: Option<Limit>,
    max: Option<Limit>,
    items: Option<Vec<(i64, String)>>,
    default: Option<f64>,
    /// Bestandteil eines Vektorfelds: x/y/z = Attribut, X/Y/Z = Kind-Element, „rgba“ = Farbattribute 0–255
    component: Option<String>,
    /// gespeichert = angezeigt × scale (z. B. ms = s × 1000, Vorzeichen −1)
    scale: Option<f64>,
    /// zusätzlich durch dieses Definitionsfeld geteilt (z. B. Drehschritt des Projektors)
    div_def: Option<Limit>,
    range: Option<RangeRef>,
    /// leer = unbegrenzt (Nullable-Feld)
    #[serde(default)]
    unlimited: bool,
    /// Farbe aus drei Feldern 0–1 (Rot, Grün, Blau)
    fields: Option<Vec<String>>,
    /// Standard als Text bzw. aus einem Definitionsfeld (z. B. `ColorMinimalPower.Hex`)
    default_text: Option<String>,
    default_def: Option<String>,
    /// Hinweistext im UI (`terminal.hint.<hint>`)
    hint: Option<String>,
}

impl Entry {
    fn numeric(&self) -> bool {
        self.kind == "float" || self.kind == "int"
    }
    /// gespeichert = angezeigt × Faktor
    fn factor(&self, def: Option<&BlockDef>) -> f64 {
        let div = self.div_def.as_ref().and_then(|l| def_num(def, l)).filter(|d| *d != 0.0).unwrap_or(1.0);
        self.scale.unwrap_or(1.0) / div
    }
    fn element_component(&self) -> Option<&str> {
        self.component.as_deref().filter(|c| c.len() == 1 && c.chars().all(|ch| ch.is_ascii_uppercase()))
    }
}

fn def_num(def: Option<&BlockDef>, l: &Limit) -> Option<f64> {
    match l {
        Limit::Value { value } => Some(*value),
        Limit::Def { def: f, fallback } => def.and_then(|d| d.fields.get(f)).and_then(|v| v.trim().parse().ok()).or(*fallback),
        Limit::Unknown {} => None,
    }
}

#[derive(Debug, Deserialize)]
struct Table {
    parents: HashMap<String, String>,
    order: HashMap<String, Vec<String>>,
    types: HashMap<String, Vec<Entry>>,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(include_str!("../../../data/terminal.json")).expect("terminal.json gültig"))
}

/// Typenkette eines Blocks, vom Block bis `CubeBlock` (z. B. Thrust, FunctionalBlock, TerminalBlock, CubeBlock)
fn chain(xsi: &str) -> Vec<String> {
    let t = table();
    let mut out = Vec::new();
    let mut cur = Some(xsi.trim_start_matches("MyObjectBuilder_").to_string());
    while let Some(c) = cur {
        if out.contains(&c) {
            break;
        }
        cur = t.parents.get(&c).cloned();
        out.push(c);
    }
    out
}

/// Felder in Speicher-Reihenfolge (Basistypen zuerst)
pub(super) fn field_order(xsi: &str) -> Vec<String> {
    let t = table();
    chain(xsi).iter().rev().flat_map(|c| t.order.get(c).cloned().unwrap_or_default()).collect()
}

/// Darf SE Designer dieses Feld bei diesem Blocktyp setzen?
pub(super) fn is_terminal_field(xsi: &str, field: &str) -> bool {
    let t = table();
    chain(xsi).iter().any(|c| t.types.get(c).is_some_and(|v| v.iter().any(|e| e.field == field)))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermItem {
    pub key: i64,
    pub label: LocalizedName,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermSetting {
    pub field: String,
    /// „bool“, „float“, „int“, „enum“, „string“
    pub kind: String,
    /// Steuerelement im Spiel (OnOffSwitch, Checkbox, Slider, Combobox …)
    pub control: String,
    pub title: LocalizedName,
    /// Wert laut Blaupause (None = nicht gespeichert, Standard gilt)
    pub value: Option<String>,
    pub default: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub items: Vec<TermItem>,
    pub source: String,
    /// Vektor-Bestandteil (x/y/z) bzw. Umrechnung – für das Schreiben über `set_terminal_value`
    pub component: Option<String>,
    pub scale: Option<f64>,
    /// über `set_terminal_value` schreiben (Umrechnung, Vektor, Farbe)
    pub custom: bool,
    /// leer = unbegrenzt
    pub unlimited: bool,
    /// Schrittweite der Anzeige (z. B. 90° beim Projektor)
    pub step: Option<f64>,
    /// Standard als Text (Farbe „#rrggbb“)
    pub default_text: Option<String>,
    pub hint: Option<String>,
}

impl Blueprint {
    /// Terminal-Einstellungen eines Blocks laut Tabelle (Basistypen zuerst, wie im Terminal des Spiels)
    pub fn terminal_settings(&self, cat: &Catalog, grid: usize, block: usize) -> Vec<TermSetting> {
        let Some((_, el)) = self.block_element(grid, block) else { return Vec::new() };
        let Some(xsi) = el.xsi_type() else { return Vec::new() };
        let b = &self.grids[grid].blocks[block];
        let def = cat.blocks.get(&b.def_id()).map(|(d, _)| d);
        let range = |e: &Entry| -> Option<(f64, f64, f64)> {
            let r = e.range.as_ref()?;
            def.and_then(|d| d.ranges.get(&r.name).copied()).or(r.fallback.map(|f| (f[0], f[1], f[2])))
        };
        let t = table();
        let mut out = Vec::new();
        for c in chain(xsi).iter().rev() {
            for e in t.types.get(c).into_iter().flatten() {
                let title = e.title.as_deref().unwrap_or(&e.field);
                let r = range(e);
                let f = e.factor(def);
                let default_text = e.default_text.clone().or_else(|| e.default_def.as_ref().and_then(|k| def?.fields.get(k).map(|v| v.trim().to_lowercase())));
                out.push(TermSetting {
                    field: e.field.clone(),
                    kind: e.kind.clone(),
                    control: e.control.clone(),
                    title: cat.localized_name(Some(title), &e.field),
                    value: read_value(&self.doc, el, e, f),
                    default: e.default.or(r.map(|r| r.2)),
                    min: e.min.as_ref().and_then(|l| def_num(def, l)).or(r.map(|r| r.0)),
                    max: e.max.as_ref().and_then(|l| def_num(def, l)).or(r.map(|r| r.1)),
                    items: e.items.iter().flatten().map(|(k, l)| TermItem { key: *k, label: cat.localized_name(Some(l), l) }).collect(),
                    source: e.source.clone(),
                    component: e.component.clone(),
                    scale: e.scale,
                    custom: e.component.is_some() || e.scale.is_some() || e.div_def.is_some() || e.kind == "color",
                    unlimited: e.unlimited,
                    step: (e.kind == "int" && f.abs() < 1.0 && f != 0.0).then(|| (1.0 / f).abs()),
                    default_text,
                    hint: e.hint.clone(),
                });
            }
        }
        out
    }
}

/// Angezeigter Wert aus der Blaupause (Vektor-Bestandteil, Umrechnung, Farbe „#rrggbb“)
fn read_value(doc: &LDoc, el: &LElement, e: &Entry, factor: f64) -> Option<String> {
    if e.kind == "color" {
        let rgb: [Option<f64>; 3] = match &e.fields {
            Some(fs) => [0, 1, 2].map(|i| fs.get(i).and_then(|f| doc.child_text(el, f)).and_then(|v| v.trim().parse::<f64>().ok()).map(|v| v * 255.0)),
            None => {
                let c = el.child(&e.field)?;
                ["R", "G", "B"].map(|k| c.attr(k).and_then(|v| v.trim().parse::<f64>().ok()))
            }
        };
        if rgb.iter().all(Option::is_none) {
            return None;
        }
        // fehlender Kanal: Standard 1 (`MyObjectBuilder_LightingBlock`) bzw. 0
        let fill = if e.fields.is_some() { 255.0 } else { 0.0 };
        return Some(hex(rgb.map(|v| v.unwrap_or(fill))));
    }
    let raw = match (&e.component, e.element_component()) {
        (_, Some(c)) => doc.child_text(el.child(&e.field)?, c)?,
        (Some(c), None) => el.child(&e.field)?.attr(c)?.to_string(),
        (None, _) => doc.child_text(el, &e.field)?,
    };
    if e.numeric() && factor != 1.0 && factor != 0.0 {
        // angezeigt auf 4 Stellen: gespeicherte Werte haben nur 6 Nachkommastellen (z. B. −45° = −0,785399 rad)
        return raw.trim().parse::<f64>().ok().map(|v| fmt_num((v / factor * 1e4).round() / 1e4));
    }
    Some(raw)
}

fn hex(rgb: [f64; 3]) -> String {
    let b = rgb.map(|v| v.round().clamp(0.0, 255.0) as u8);
    format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2])
}

fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let c = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
    Some([c(0)?, c(2)?, c(4)?])
}

fn fmt_num(v: f64) -> String {
    let s = format!("{:.6}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.to_string() }
}

/// Felder, nach denen `field` laut Speicher-Reihenfolge des Typs steht
fn prev_fields(el: &LElement, field: &str) -> Vec<String> {
    let order = el.xsi_type().map(field_order).unwrap_or_default();
    let pos = order.iter().position(|f| f == field).unwrap_or(order.len());
    order[..pos].to_vec()
}

/// Gespeicherten Wert aus der Anzeige berechnen (None = Feld entfernen, Err = ungültig)
fn stored_value(e: &Entry, factor: f64, shown: &str) -> Result<Option<String>, super::EditError> {
    let bad = || super::EditError::FieldNotEditable(format!("{} = {shown}", e.field));
    if shown.trim().is_empty() {
        return Ok(None);
    }
    if e.kind == "color" {
        return parse_hex(shown).map(|c| Some(hex(c.map(f64::from)))).ok_or_else(bad);
    }
    if !e.numeric() {
        return Ok(Some(shown.to_string()));
    }
    let v: f64 = shown.trim().parse().map_err(|_| bad())?;
    let s = v * factor;
    Ok(Some(if e.kind == "int" { format!("{}", s.round() as i64) } else { fmt_num(s) }))
}

/// Wert eines Eintrags in ein Block-Element schreiben
fn write_entry(doc: &LDoc, el: &mut LElement, e: &Entry, factor: f64, val: Option<String>) {
    let prev = prev_fields(el, &e.field);
    let prev: Vec<&str> = prev.iter().map(String::as_str).collect();
    let f = &e.field;
    match val {
        None => match &e.fields {
            Some(fs) => fs.iter().for_each(|x| super::settings_xml::remove_field(doc, el, x)),
            None => super::settings_xml::remove_field(doc, el, f),
        },
        Some(v) if e.kind == "color" => {
            let c = parse_hex(&v).unwrap_or([255; 3]);
            if let Some(fs) = &e.fields {
                // drei Felder 0–1 hintereinander in Speicher-Reihenfolge
                for (i, x) in fs.iter().enumerate() {
                    let p = prev_fields(el, x);
                    let p: Vec<&str> = p.iter().map(String::as_str).collect();
                    super::settings_xml::set_text_field(doc, el, x, &fmt_num((f64::from(c[i]) / 255.0 * 1e6).round() / 1e6), &p);
                }
            } else if let Some(x) = el.child_mut(f) {
                for (k, ch) in ["R", "G", "B"].iter().zip(c) {
                    x.set_attr(k, &ch.to_string());
                }
            } else {
                super::settings_xml::insert_snippet(doc, el, |_| format!("<{f} R=\"{}\" G=\"{}\" B=\"{}\" A=\"255\" />", c[0], c[1], c[2]), &prev);
            }
        }
        Some(v) => {
            // übrige Bestandteile eines neuen Vektors: Standard des Spiels (angezeigter Standard × Faktor)
            let d = fmt_num(e.default.unwrap_or(0.0) * factor);
            let d = if e.kind == "int" { format!("{}", d.parse::<f64>().unwrap_or(0.0).round() as i64) } else { d };
            match (&e.component, e.element_component()) {
                (_, Some(c)) => {
                    if let Some(x) = el.child_mut(f) {
                        let before: Vec<&str> = ["X", "Y", "Z"].into_iter().take_while(|k| *k != c).collect();
                        super::settings_xml::set_text_field(doc, x, c, &v, &before);
                    } else {
                        let comp = |k: &str| if k == c { v.clone() } else { d.clone() };
                        super::settings_xml::insert_snippet(doc, el, |ws| format!("<{f}>{ws}  <X>{}</X>{ws}  <Y>{}</Y>{ws}  <Z>{}</Z>{ws}</{f}>", comp("X"), comp("Y"), comp("Z")), &prev);
                    }
                }
                (Some(c), None) => {
                    if let Some(x) = el.child_mut(f) {
                        x.set_attr(c, &v);
                    } else {
                        let comps = ["x", "y", "z"].map(|k| if k == c { v.clone() } else { d.clone() });
                        super::settings_xml::insert_vector(doc, el, f, &comps, &prev);
                    }
                }
                (None, _) => super::settings_xml::set_text_field(doc, el, f, &v, &prev),
            }
        }
    }
}

impl Blueprint {
    /// Eine Terminal-Einstellung mit Umrechnung, als Vektor-Bestandteil oder Farbe setzen (für alle gewählten Blöcke).
    /// `shown` = Wert wie im Terminal; leer = Feld entfernen (Standard des Spiels bzw. unbegrenzt). Ein Undo-Schritt.
    pub fn set_terminal_value(&mut self, cat: &Catalog, selection: &[(usize, Vec<usize>)], field: &str, component: Option<&str>, shown: &str) -> Result<usize, super::EditError> {
        let targets: Vec<(usize, usize)> = selection.iter().flat_map(|(g, bs)| bs.iter().map(move |b| (*g, *b))).collect();
        // Eintrag, Faktor und gespeicherter Wert je Block (Grenzen/Schritt können je Definition abweichen)
        let mut per = HashMap::new();
        for &(g, b) in &targets {
            let xsi = self.block_element(g, b).and_then(|(_, el)| el.xsi_type().map(str::to_string)).ok_or(super::EditError::NoSuchBlock)?;
            let t = table();
            let e = chain(&xsi).iter().find_map(|c| t.types.get(c).and_then(|v| v.iter().find(|e| e.field == field && e.component.as_deref() == component).cloned()));
            let e = e.ok_or_else(|| super::EditError::FieldNotEditable(field.to_string()))?;
            let def = cat.blocks.get(&self.grids[g].blocks[b].def_id()).map(|(d, _)| d);
            let f = e.factor(def);
            let v = stored_value(&e, f, shown)?;
            per.insert((g, b), (e, f, v));
        }
        self.edit_blocks(targets, "terminal", |doc, el, key| {
            let (e, f, v) = &per[&key];
            write_entry(doc, el, e, *f, v.clone());
        })
    }
}

impl Blueprint {
    /// Hauptcockpit festlegen (Phase 39): `<IsMainCockpit>true</IsMainCockpit>` an der Stelle wie im Spiel (nach
    /// `SelectedGunId`), bei allen anderen Cockpits und Fernsteuerungen entfernen. Ein Undo-Schritt.
    pub fn set_main_cockpit(&mut self, grid: usize, block: usize) -> Result<usize, super::EditError> {
        let b = self.grids.get(grid).ok_or(super::EditError::NoSuchGrid)?.blocks.get(block).ok_or(super::EditError::NoSuchBlock)?;
        if !matches!(b.def_id().type_id.as_str(), "Cockpit" | "RemoteControl") {
            return Err(super::EditError::FieldNotEditable("IsMainCockpit".into()));
        }
        let targets: Vec<(usize, usize)> = self.grids.iter().enumerate()
            .flat_map(|(g, gr)| gr.blocks.iter().enumerate().filter(move |(i, b)| b.main_cockpit || (g, *i) == (grid, block)).map(move |(i, _)| (g, i)))
            .collect();
        self.edit_blocks(targets, "mainCockpit", |doc, el, key| {
            if key == (grid, block) {
                let prev = prev_fields(el, "IsMainCockpit");
                let prev: Vec<&str> = prev.iter().map(String::as_str).collect();
                super::settings_xml::set_text_field(doc, el, "IsMainCockpit", "true", &prev);
            } else {
                super::settings_xml::remove_field(doc, el, "IsMainCockpit");
            }
        })
    }
}
