//! Neue Block-Elemente erzeugen und bestehende anpassen (Lage, Ausrichtung, EntityId).
//!
//! Aufbau wie in echten Blaupausen: `<MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_<TypeId>">` mit
//! `<SubtypeName>`, bei Funktionsblöcken `<EntityId>`, dann `<Min>`, `<BlockOrientation>`, `<ColorMaskHSV>`.
//! Panzerblöcke (`MyObjectBuilder_CubeBlock`) haben in echten Dateien keine EntityId.
//! EntityIds im Spiel: oberste Bits = Objekttyp 1 (Entity), z. B. 74209798153572875 = 1·2⁵⁶ + …

use crate::blueprint::orient::Orientation;
use crate::xml::lossless::{element_from_snippet, LDoc, LElement, LNode};
use quick_xml::escape::escape;
use std::collections::HashSet;
use std::hash::{BuildHasher, Hasher};

/// Neue, in der Blaupause noch nicht vergebene EntityId.
pub fn new_entity_id(used: &mut HashSet<u64>) -> u64 {
    let state = std::collections::hash_map::RandomState::new();
    let mut n = 0u64;
    loop {
        let mut h = state.build_hasher();
        h.write_u64(n);
        h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
        let id = (1u64 << 56) | (h.finish() & ((1u64 << 56) - 1));
        if used.insert(id) {
            return id;
        }
        n += 1;
    }
}

/// Alle EntityIds der Blaupause (Grids und Blöcke).
pub fn used_entity_ids(doc: &LDoc) -> HashSet<u64> {
    fn walk(doc: &LDoc, el: &LElement, out: &mut HashSet<u64>) {
        for c in el.elements() {
            if c.name == "EntityId" {
                if let Ok(v) = doc.text(c).parse() {
                    out.insert(v);
                }
            } else {
                walk(doc, c, out);
            }
        }
    }
    let mut out = HashSet::new();
    if let Some(r) = doc.root() {
        walk(doc, r, &mut out);
    }
    out
}

fn fmt_f32(v: f32) -> String {
    // kürzeste eindeutige Darstellung, wie sie auch das Spiel schreibt (z. B. 0.55, -0.8)
    let s = format!("{v}");
    if s == "-0" { "0".into() } else { s }
}

pub struct BlockXml<'a> {
    pub type_id: &'a str,
    pub subtype: &'a str,
    pub entity_id: Option<u64>,
    pub min: [i32; 3],
    pub orientation: Orientation,
    pub color_mask: [f32; 3],
    pub skin: Option<&'a str>,
}

/// Erzeugt ein neues Block-Element. `indent` = Einrückung des Elements, `nl` = Zeilenende.
pub fn new_block_element(b: &BlockXml, indent: &str, nl: &str) -> LElement {
    let i2 = format!("{indent}  ");
    let mut s = format!("<MyObjectBuilder_CubeBlock xsi:type=\"MyObjectBuilder_{}\">", escape(b.type_id));
    if b.subtype.is_empty() {
        s.push_str(&format!("{nl}{i2}<SubtypeName />"));
    } else {
        s.push_str(&format!("{nl}{i2}<SubtypeName>{}</SubtypeName>", escape(b.subtype)));
    }
    if let Some(id) = b.entity_id {
        s.push_str(&format!("{nl}{i2}<EntityId>{id}</EntityId>"));
    }
    s.push_str(&format!("{nl}{i2}<Min x=\"{}\" y=\"{}\" z=\"{}\" />", b.min[0], b.min[1], b.min[2]));
    if b.orientation != Orientation::default() {
        s.push_str(&format!(
            "{nl}{i2}<BlockOrientation Forward=\"{}\" Up=\"{}\" />",
            b.orientation.forward.name(),
            b.orientation.up.name()
        ));
    }
    let c = b.color_mask;
    s.push_str(&format!("{nl}{i2}<ColorMaskHSV x=\"{}\" y=\"{}\" z=\"{}\" />", fmt_f32(c[0]), fmt_f32(c[1]), fmt_f32(c[2])));
    if let Some(skin) = b.skin {
        s.push_str(&format!("{nl}{i2}<SkinSubtypeId>{}</SkinSubtypeId>", escape(skin)));
    }
    s.push_str(&format!("{nl}{indent}</MyObjectBuilder_CubeBlock>"));
    element_from_snippet(&s).expect("selbst erzeugtes XML ist gültig")
}

/// Einrückung vor dem ersten Kind-Element (z. B. „\r\n              “), sonst Ersatz.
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

/// Kind-Element mit Attributen setzen (vorhandenes ändern oder neu nach `after` einfügen).
fn set_child_attrs(doc: &LDoc, el: &mut LElement, name: &str, attrs: &[(&str, String)], after: &[&str], nl: &str) {
    if let Some(c) = el.child_mut(name) {
        for (k, v) in attrs {
            c.set_attr(k, v);
        }
        return;
    }
    let ws = child_ws(doc, el, &format!("{nl}  "));
    let mut snippet = format!("<{name}");
    for (k, v) in attrs {
        snippet.push_str(&format!(" {k}=\"{}\"", escape(v.as_str())));
    }
    snippet.push_str(" />");
    let new = element_from_snippet(&snippet).expect("gültig");
    let pos = after
        .iter()
        .filter_map(|a| el.child_index(a))
        .max()
        .map_or(el.children.len(), |p| p + 1);
    el.children.splice(pos..pos, [LNode::raw_text(ws), LNode::Element(new)]);
}

/// Lage, Ausrichtung und ggf. Subtype eines (kopierten) Block-Elements setzen.
pub fn update_block(doc: &LDoc, el: &mut LElement, min: [i32; 3], o: Orientation, subtype: Option<&str>, entity_id: Option<u64>) {
    let nl = doc.line_ending();
    if let Some(sub) = subtype {
        match el.child_mut("SubtypeName") {
            Some(c) => c.set_text(sub),
            None => set_child_attrs(doc, el, "SubtypeName", &[], &[], nl),
        }
        if let Some(c) = el.child_mut("SubtypeName") {
            c.set_text(sub);
        }
    }
    if let (Some(id), Some(c)) = (entity_id, el.child_mut("EntityId")) {
        c.set_text(&id.to_string());
    }
    set_child_attrs(
        doc,
        el,
        "Min",
        &[("x", min[0].to_string()), ("y", min[1].to_string()), ("z", min[2].to_string())],
        &["SubtypeName", "EntityId"],
        nl,
    );
    if o != Orientation::default() || el.child("BlockOrientation").is_some() {
        set_child_attrs(
            doc,
            el,
            "BlockOrientation",
            &[("Forward", o.forward.name().to_string()), ("Up", o.up.name().to_string())],
            &["SubtypeName", "EntityId", "Min"],
            nl,
        );
    }
}

/// Einrückung und Einfügestelle für neue Blöcke in `<CubeBlocks>`: vor dem abschließenden Leerraum.
pub fn block_insert_point(doc: &LDoc, blocks: &LElement) -> (usize, String) {
    let nl = doc.line_ending();
    let last_is_ws = blocks.children.last().and_then(|n| doc.raw_text(n)).is_some_and(|t| t.trim().is_empty());
    let at = if last_is_ws { blocks.children.len() - 1 } else { blocks.children.len() };
    let closing = if last_is_ws { doc.raw_text(blocks.children.last().unwrap()).unwrap().to_string() } else { nl.to_string() };
    let ws = child_ws(doc, blocks, &format!("{closing}  "));
    (at, ws)
}
