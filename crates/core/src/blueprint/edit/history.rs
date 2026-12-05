//! Änderungen am XML-Baum mit Undo/Redo.
//!
//! Jede Bearbeitung besteht aus wenigen Grundoperationen auf den Kindknoten eines Elements
//! (`<CubeBlocks>` eines Grids oder das `<CubeGrid>` selbst, z. B. für `<BlockGroups>`). Gemerkt werden nur
//! die betroffenen Knoten – auch bei 20.000 Blöcken bleibt der Verlauf klein.

use crate::blueprint::Blueprint;
use crate::xml::lossless::{LElement, LNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Target {
    /// Kindknoten von `<CubeBlocks>` des Grids
    Blocks(usize),
    /// Kindknoten von `<CubeGrid>`
    Grid(usize),
    /// Kindknoten von `<CubeGrids>` (ganze Grids, z. B. Räder)
    Grids,
    /// Kindknoten von `<ShipBlueprint>` (Kopf: Beschreibung)
    Ship,
}

impl Target {
    pub fn grid(self) -> usize {
        match self {
            Target::Blocks(g) | Target::Grid(g) => g,
            Target::Grids | Target::Ship => usize::MAX,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Op {
    /// Knoten an diesen (aufsteigenden, ursprünglichen) Positionen entfernen
    Remove { t: Target, items: Vec<(usize, LNode)> },
    /// Knoten zusammenhängend ab `at` einfügen
    Insert { t: Target, at: usize, nodes: Vec<LNode> },
    /// Knoten an `pos` ersetzen
    Replace { t: Target, pos: usize, old: Box<LNode>, new: Box<LNode> },
}

impl Op {
    fn target(&self) -> Target {
        match self {
            Op::Remove { t, .. } | Op::Insert { t, .. } | Op::Replace { t, .. } => *t,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Edit {
    pub label: &'static str,
    pub ops: Vec<Op>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct History {
    pub undo: Vec<Edit>,
    pub redo: Vec<Edit>,
    /// Ungespeicherte Änderungen
    pub dirty: bool,
}

/// Undo-Schritt beim Einlesen des Arbeitsstands (die Bezeichnung wird einmal statisch angelegt)
#[derive(serde::Deserialize)]
struct EditData {
    label: String,
    ops: Vec<Op>,
}

impl<'de> serde::Deserialize<'de> for Edit {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let e = EditData::deserialize(d)?;
        Ok(Edit { label: Box::leak(e.label.into_boxed_str()), ops: e.ops })
    }
}

/// Höchstzahl gemerkter Schritte
const MAX_UNDO: usize = 200;

fn nth_element_mut<'a>(parent: &'a mut LElement, name: &str, n: usize) -> Option<&'a mut LElement> {
    parent
        .children
        .iter_mut()
        .filter_map(LNode::as_element_mut)
        .filter(|e| e.name == name)
        .nth(n)
}

impl Blueprint {
    /// Element, dessen Kinder ein Ziel meint.
    pub(crate) fn target_mut(&mut self, t: Target) -> Option<&mut LElement> {
        if t == Target::Ship {
            return self.ship_mut();
        }
        let grids = self.ship_mut()?.child_mut("CubeGrids")?;
        if t == Target::Grids {
            return Some(grids);
        }
        let grid = nth_element_mut(grids, "CubeGrid", t.grid())?;
        match t {
            Target::Grid(_) => Some(grid),
            Target::Blocks(_) => grid.child_mut("CubeBlocks"),
            Target::Grids | Target::Ship => None,
        }
    }

    pub(crate) fn target(&self, t: Target) -> Option<&LElement> {
        if t == Target::Ship {
            return self.doc.root()?.path(&["ShipBlueprints", "ShipBlueprint"]);
        }
        let grids = self.doc.root()?.path(&["ShipBlueprints", "ShipBlueprint", "CubeGrids"])?;
        if t == Target::Grids {
            return Some(grids);
        }
        let grid = grids.children_named("CubeGrid").nth(t.grid())?;
        match t {
            Target::Grid(_) => Some(grid),
            Target::Blocks(_) => grid.child("CubeBlocks"),
            Target::Grids | Target::Ship => None,
        }
    }

    pub(crate) fn apply_op(&mut self, op: &Op, forward: bool) {
        let Some(el) = self.target_mut(op.target()) else { return };
        match (op, forward) {
            (Op::Remove { items, .. }, true) => {
                let positions: Vec<usize> = items.iter().map(|(p, _)| *p).collect();
                remove_positions(el, &positions);
            }
            (Op::Remove { items, .. }, false) => insert_positions(el, items),
            (Op::Insert { at, nodes, .. }, true) => {
                let at = (*at).min(el.children.len());
                el.children.splice(at..at, nodes.iter().cloned());
            }
            (Op::Insert { at, nodes, .. }, false) => {
                el.children.drain(*at..(*at + nodes.len()).min(el.children.len()));
            }
            (Op::Replace { pos, new, .. }, true) => {
                if let Some(slot) = el.children.get_mut(*pos) {
                    *slot = (**new).clone();
                }
            }
            (Op::Replace { pos, old, .. }, false) => {
                if let Some(slot) = el.children.get_mut(*pos) {
                    *slot = (**old).clone();
                }
            }
        }
    }

    /// Führt eine Bearbeitung aus und legt sie in den Verlauf.
    pub(crate) fn commit(&mut self, edit: Edit) {
        if edit.ops.is_empty() {
            return;
        }
        for op in &edit.ops {
            self.apply_op(op, true);
        }
        self.reparse_for(&edit);
        self.history.undo.push(edit);
        if self.history.undo.len() > MAX_UNDO {
            self.history.undo.remove(0);
        }
        self.history.redo.clear();
        self.history.dirty = true;
    }

    /// Letzten Schritt zurücknehmen. Gibt die Bezeichnung zurück.
    pub fn undo(&mut self) -> Option<&'static str> {
        let edit = self.history.undo.pop()?;
        for op in edit.ops.iter().rev() {
            self.apply_op(op, false);
        }
        self.reparse_for(&edit);
        let label = edit.label;
        self.history.redo.push(edit);
        self.history.dirty = true;
        Some(label)
    }

    pub fn redo(&mut self) -> Option<&'static str> {
        let edit = self.history.redo.pop()?;
        for op in &edit.ops {
            self.apply_op(op, true);
        }
        self.reparse_for(&edit);
        let label = edit.label;
        self.history.undo.push(edit);
        self.history.dirty = true;
        Some(label)
    }

    pub fn can_undo(&self) -> bool {
        !self.history.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.history.redo.is_empty()
    }
}

impl Blueprint {
    /// Nach Änderungen neu einlesen: nur betroffene Grids, bei geänderter Grid-Liste alle.
    pub(crate) fn reparse_for(&mut self, edit: &Edit) {
        if edit.ops.iter().any(|o| o.target() == Target::Grids) {
            self.reparse_all_grids();
        } else {
            self.reparse_grids(&grids_of(edit));
        }
    }

    /// Alle Undo-Schritte ab `start` zu einem zusammenfassen (z. B. Platzieren samt Spiegelkopien).
    pub(crate) fn merge_undo_since(&mut self, start: usize, label: &'static str) {
        let n = self.history.undo.len();
        if n <= start + 1 {
            if n == start + 1 {
                if let Some(last) = self.history.undo.last_mut() {
                    last.label = label;
                }
            }
            return;
        }
        let ops: Vec<Op> = self.history.undo.drain(start..).flat_map(|e| e.ops).collect();
        self.history.undo.push(Edit { label, ops });
    }

    /// Weitere Operationen an den letzten Undo-Schritt anhängen (z. B. Räder nachführen).
    pub(crate) fn commit_append(&mut self, ops: Vec<Op>) {
        if ops.is_empty() {
            return;
        }
        for op in &ops {
            self.apply_op(op, true);
        }
        let edit = Edit { label: "wheels", ops };
        self.reparse_for(&edit);
        match self.history.undo.last_mut() {
            Some(last) => last.ops.extend(edit.ops),
            None => self.history.undo.push(edit),
        }
        self.history.dirty = true;
    }
}

fn grids_of(edit: &Edit) -> Vec<usize> {
    let mut g: Vec<usize> = edit.ops.iter().map(|o| o.target().grid()).collect();
    g.sort_unstable();
    g.dedup();
    g
}

/// Entfernt Kindknoten an aufsteigenden Positionen in einem Durchlauf.
pub fn remove_positions(el: &mut LElement, positions: &[usize]) -> Vec<(usize, LNode)> {
    let old = std::mem::take(&mut el.children);
    let mut removed = Vec::with_capacity(positions.len());
    let mut next = positions.iter().peekable();
    for (i, n) in old.into_iter().enumerate() {
        if next.peek() == Some(&&i) {
            next.next();
            removed.push((i, n));
        } else {
            el.children.push(n);
        }
    }
    removed
}

/// Fügt Knoten wieder an ihren ursprünglichen Positionen ein (Gegenstück zu `remove_positions`).
pub fn insert_positions(el: &mut LElement, items: &[(usize, LNode)]) {
    let old = std::mem::take(&mut el.children);
    let mut rest = old.into_iter();
    let mut out = Vec::with_capacity(rest.len() + items.len());
    let mut it = items.iter().peekable();
    loop {
        if let Some((p, n)) = it.peek() {
            if *p == out.len() {
                out.push(n.clone());
                it.next();
                continue;
            }
        }
        match rest.next() {
            Some(n) => out.push(n),
            None => {
                out.extend(it.map(|(_, n)| n.clone()));
                break;
            }
        }
    }
    el.children = out;
}
