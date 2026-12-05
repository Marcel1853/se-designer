//! Kopfangaben der Blaupause (0.23): Beschreibung `<Description>` in `<ShipBlueprint>`. Das Feld stammt aus
//! `MyObjectBuilder_DefinitionBase` (Reihenfolge Id, DisplayName, Description, …, DLCs) – es steht also nach
//! `<DisplayName>` und vor den `<DLC>`-Einträgen. Fundstelle: docs/analyse/spieldaten.md.

use super::history::{Edit, Op, Target};
use crate::blueprint::Blueprint;
use crate::xml::lossless::{element_from_snippet, LNode};
use quick_xml::escape::escape;

impl Blueprint {
    /// Beschreibung (leer = keine)
    pub fn description(&self) -> Option<String> {
        let ship = self.target(Target::Ship)?;
        self.doc.child_text(ship, "Description").filter(|s| !s.trim().is_empty())
    }

    /// Beschreibung setzen bzw. entfernen (leer); ein Undo-Schritt
    pub fn set_description(&mut self, text: &str) {
        let text = text.trim();
        if self.description().as_deref().unwrap_or("") == text {
            return;
        }
        let Some(ship) = self.target(Target::Ship) else { return };
        let pos = ship.child_index("Description");
        let op = match (pos, text.is_empty()) {
            (None, true) => return,
            (Some(p), true) => {
                let mut items = Vec::new();
                if p > 0 && self.doc.raw_text(&ship.children[p - 1]).is_some_and(|s| s.trim().is_empty()) {
                    items.push((p - 1, ship.children[p - 1].clone()));
                }
                items.push((p, ship.children[p].clone()));
                Op::Remove { t: Target::Ship, items }
            }
            (pos, false) => {
                let new = LNode::Element(element_from_snippet(&format!("<Description>{}</Description>", escape(text))).expect("gültig"));
                match pos {
                    Some(p) => Op::Replace { t: Target::Ship, pos: p, old: Box::new(ship.children[p].clone()), new: Box::new(new) },
                    None => {
                        let at = ship.child_index("DisplayName").or_else(|| ship.child_index("Id")).map_or(0, |p| p + 1);
                        // Einrückung wie vor dem ersten Kind-Element
                        let ws = ship.children.iter().position(|n| n.as_element().is_some()).and_then(|p| p.checked_sub(1))
                            .and_then(|p| self.doc.raw_text(&ship.children[p])).filter(|s| s.trim().is_empty())
                            .unwrap_or("\n      ").to_string();
                        Op::Insert { t: Target::Ship, at, nodes: vec![LNode::raw_text(ws), new] }
                    }
                }
            }
        };
        self.commit(Edit { label: "description", ops: vec![op] });
    }
}
