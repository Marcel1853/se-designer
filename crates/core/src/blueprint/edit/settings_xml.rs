//! XML-Hilfen der Blockeinstellungen: Text lesen, Kindknoten setzen/entfernen in Spielreihenfolge, Custom Data im
//! Mod-Speicher. Aufbau siehe settings.rs.

use super::history::remove_positions;
use super::settings::*;
use crate::xml::lossless::{element_from_snippet, LDoc, LElement, LNode};
use quick_xml::escape::escape;

pub(super) fn text_of(doc: &LDoc, el: Option<&LElement>) -> Option<String> {
    el.map(|e| doc.text(e)).filter(|t| !t.is_empty())
}

/// Ungekürzter Text (Skript, Custom Data); leeres Element = kein Wert
pub(super) fn exact_of(doc: &LDoc, el: Option<&LElement>) -> Option<String> {
    el.map(|e| doc.text_exact(e)).filter(|t| !t.is_empty())
}

/// Index-Pfad zum `dictionary` des Mod-Speichers: (Components-Kind ComponentData, darin Component → Storage → dictionary)
pub(super) fn dictionary_path(block: &LElement) -> Option<usize> {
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

pub(super) fn dictionary_mut(block: &mut LElement, cd_index: usize) -> Option<&mut LElement> {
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

pub(super) fn key_matches(doc: &LDoc, item: &LElement) -> bool {
    doc.child_text(item, "Key").is_some_and(|k| k.trim().eq_ignore_ascii_case(CUSTOM_DATA_KEY))
}

pub(super) fn mod_storage_item<'a>(doc: &LDoc, block: &'a LElement) -> Option<&'a LElement> {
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
pub(super) fn child_ws(doc: &LDoc, el: &LElement, fallback: &str) -> String {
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
pub(super) fn remove_child(doc: &LDoc, el: &mut LElement, name: &str) {
    if let Some(i) = el.child_index(name) {
        let mut pos = vec![i];
        if i > 0 && doc.raw_text(&el.children[i - 1]).is_some_and(|t| t.trim().is_empty()) {
            pos.insert(0, i - 1);
        }
        remove_positions(el, &pos);
    }
}

/// Neues Element nach dem letzten vorhandenen aus `after` einfügen (sonst am Ende vor dem Schluss-Leerraum).
pub(super) fn insert_child(el: &mut LElement, ws: &str, node: LElement, after: &[&str]) {
    let pos = after.iter().filter_map(|a| el.child_index(a)).max().map(|p| p + 1);
    let pos = pos.unwrap_or_else(|| {
        // vor abschließendem Leerraum
        let n = el.children.len();
        if n > 0 && matches!(&el.children[n - 1], LNode::Text(_)) { n - 1 } else { n }
    });
    el.children.splice(pos..pos, [LNode::raw_text(ws.to_string()), LNode::Element(node)]);
}

/// Textfeld setzen, einfügen oder (bei leerem Text) entfernen.
pub(super) fn set_field(doc: &LDoc, el: &mut LElement, name: &str, value: &str, after: &[&str]) {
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
pub(super) fn normalize(doc: &LDoc, s: &str) -> String {
    s.replace("\r\n", "\n").replace('\n', doc.line_ending())
}

/// Custom Data setzen (leer = Eintrag entfernen); fehlende Knoten werden wie in echten Blaupausen angelegt.
pub(super) fn set_custom_data(doc: &LDoc, block: &mut LElement, value: &str) {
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
