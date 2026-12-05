//! Oberteile an Rotoren, Scharnieren und Kolben anlegen bzw. lösen (Phase 32). Das Oberteil ist im Spiel ein
//! eigenes Grid, verbunden über `<TopBlockId>` des Fußes. Lage aus dem Spielcode (docs/analyse/physik-quellen.md,
//! Abschnitt 9), geprüft an Scharnieren, Rotoren und einem Kolben aus echten Blaupausen:
//! - `MyMechanicalConnectionBlockBase.CreateTopPart`: Oberteil = Definition der Gruppe `TopPart`/`RotorPart` in
//!   gleicher Rastergröße, Block bei Min 0 ohne Drehung, Grid-Lage = `GetTopGridMatrix`, verschoben um
//!   −Center · Zellgröße, wenn die Mitte des Oberteils nicht 0 ist.
//! - Rotor/Scharnier (`MyMotorBase.GetTopGridMatrix`): Ursprung = `DummyPosition` (Dummy `electric_motor…`,
//!   Verschiebung 0 ohne `<DummyDisplacement>`), Ausrichtung = die des Fußes.
//! - Kolben (`MyPistonBase.GetTopGridMatrix`, `LoadSubparts`): Dummy `TopBlock` am Ende der Unterteile
//!   `PistonSubpart1` … `3`, plus `<CurrentPosition>` entlang „Oben“; Ausrichtung = die des Fußes.

use super::history::{Edit, Op, Target};
use super::wheels::xml::{set_top, top_grid_xml, unwrap, wrap};
use super::xmlgen::{new_entity_id, used_entity_ids};
use super::{EditError, EditResult};
use crate::blueprint::{Blueprint, Pose};
use crate::catalog::Catalog;
use crate::defs::{BlockDef, DefId};
use crate::xml::lossless::{element_from_snippet, LNode};

type V = [f64; 3];

/// Fuß-Arten mit Oberteil (Räder haben ihren eigenen Abgleich, wheels.rs)
pub fn is_mechanical_base(type_id: &str) -> bool {
    matches!(type_id, "MotorStator" | "MotorAdvancedStator" | "PistonBase" | "ExtendedPistonBase")
}

/// Oberteil zu einem Fuß: Gruppe `TopPart` (bzw. älter `RotorPart`) = `BlockPairName`, gleiche Rastergröße.
pub fn top_def(cat: &Catalog, base: &BlockDef) -> Option<DefId> {
    let part = base.fields.get("TopPart").or_else(|| base.fields.get("RotorPart"))?;
    cat.blocks
        .iter()
        .filter(|(id, (d, _))| d.pair_name.as_deref() == Some(part.as_str()) && d.grid_size == base.grid_size && !is_mechanical_base(&id.type_id))
        .map(|(id, _)| id.clone())
        .min_by(|a, b| a.subtype_id.cmp(&b.subtype_id))
}

fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Spalten (rechts, oben, hinten) · v
fn rot(cols: &[V; 3], v: V) -> V {
    [0, 1, 2].map(|k| cols[0][k] * v[0] + cols[1][k] * v[1] + cols[2][k] * v[2])
}

/// Anschlusspunkt des Oberteils im Modell des Fußes (Modellkoordinaten)
fn attach_point(cat: &Catalog, id: &DefId, current_position: f64) -> V {
    let Some((path, _)) = cat.block_model_path(id) else { return [0.0; 3] };
    if id.type_id.ends_with("PistonBase") {
        let chain = ["subpart_PistonSubpart1", "subpart_PistonSubpart2", "subpart_PistonSubpart3"];
        let p = crate::models::chain::subpart_point(&path, &chain, "TopBlock").unwrap_or([0.0; 3]);
        return add(p, [0.0, current_position, 0.0]);
    }
    crate::models::dummies(&path)
        .ok()
        .and_then(|d| d.into_iter().find(|(n, _)| n.to_lowercase().starts_with("electric_motor")))
        .map_or([0.0; 3], |(_, m)| [f64::from(m[12]), f64::from(m[13]), f64::from(m[14])])
}

/// Lage des Oberteil-Grids (Welt) für den Fuß `block` in Grid `grid`
fn top_pose(bp: &Blueprint, cat: &Catalog, grid: usize, block: usize, top: &BlockDef, current_position: f64) -> Option<Pose> {
    let g = bp.grids.get(grid)?;
    let b = g.blocks.get(block)?;
    let id = b.def_id();
    let (def, _) = cat.blocks.get(&id)?;
    let cs = g.grid_size.cell_size_m();
    let rb: [V; 3] = b.orientation.basis().map(|c| c.map(f64::from));
    let center = crate::physics::inertia::block_center(b, def.size.unwrap_or([1, 1, 1]), cs);
    let model = add(def.model_offset.unwrap_or([0.0; 3]), attach_point(cat, &id, current_position));
    let mut local = add(center, rot(&rb, model));
    // Mitte des Oberteils (Definition, sonst (Größe − 1) / 2) liegt auf dem Anschluss
    let ts = top.size.unwrap_or([1, 1, 1]);
    let tc = top.center.unwrap_or([(ts[0] - 1) / 2, (ts[1] - 1) / 2, (ts[2] - 1) / 2]);
    local = add(local, rot(&rb, tc.map(|c| -f64::from(c) * cs)));
    let f = crate::physics::vec::norm(g.pose.forward);
    let u = crate::physics::vec::norm(g.pose.up);
    let gcols: [V; 3] = [crate::physics::vec::cross(f, u), u, f.map(|v| -v)];
    Some(Pose {
        position: add(g.pose.position, rot(&gcols, local)),
        forward: rot(&gcols, rot(&rb, [0.0, 0.0, -1.0])),
        up: rot(&gcols, rot(&rb, [0.0, 1.0, 0.0])),
    })
}

impl Blueprint {
    /// Hat der Fuß ein angehängtes Oberteil (TopBlockId zeigt auf einen Block der Blaupause)?
    pub fn has_top(&self, grid: usize, block: usize) -> bool {
        let Some((_, el)) = self.block_element(grid, block) else { return false };
        let Some(top) = self.doc.child_text(el, "TopBlockId").filter(|t| !t.is_empty()) else { return false };
        let Some(list) = self.target(Target::Grids) else { return false };
        list.children_named("CubeGrid").any(|g| {
            g.child("CubeBlocks").is_some_and(|cb| cb.children_named("MyObjectBuilder_CubeBlock").any(|b| self.doc.child_text(b, "EntityId").as_deref() == Some(top.as_str())))
        })
    }

    /// Oberteil (Rotorkopf, Scharnierkopf, Kolbenkopf) als neues Grid anlegen und mit dem Fuß verbinden.
    pub fn attach_top(&mut self, cat: &Catalog, grid: usize, block: usize) -> Result<EditResult, EditError> {
        let b = self.grids.get(grid).ok_or(EditError::NoSuchGrid)?.blocks.get(block).ok_or(EditError::NoSuchBlock)?;
        let id = b.def_id();
        if !is_mechanical_base(&id.type_id) {
            return Err(EditError::NotMechanical);
        }
        if self.has_top(grid, block) {
            return Err(EditError::TopExists);
        }
        let (def, _) = cat.blocks.get(&id).ok_or_else(|| EditError::UnknownBlock(format!("{}/{}", id.type_id, id.subtype_id)))?;
        let tid = top_def(cat, def).ok_or(EditError::NotMechanical)?;
        let (tdef, _) = cat.blocks.get(&tid).ok_or_else(|| EditError::UnknownBlock(format!("{}/{}", tid.type_id, tid.subtype_id)))?;
        let (pos, el) = self.block_element(grid, block).ok_or(EditError::NoSuchBlock)?;
        let current = self.doc.child_text(el, "CurrentPosition").and_then(|v| v.trim().parse().ok()).unwrap_or(0.0);
        let pose = top_pose(self, cat, grid, block, tdef, current).ok_or(EditError::NoSuchBlock)?;
        let color = el.child("ColorMaskHSV").map(|c| format!("<ColorMaskHSV x=\"{}\" y=\"{}\" z=\"{}\" />", c.attr("x").unwrap_or("0"), c.attr("y").unwrap_or("-1"), c.attr("z").unwrap_or("0"))).unwrap_or_default();
        let skin = self.doc.child_text(el, "SkinSubtypeId");
        let mut used = used_entity_ids(&self.doc);
        let (grid_id, block_id) = (new_entity_id(&mut used), new_entity_id(&mut used));
        let list = self.target(Target::Grids).ok_or(EditError::NoSuchGrid)?;
        let ind = list
            .children
            .iter()
            .position(|n| n.as_element().is_some_and(|e| e.name == "CubeGrid"))
            .and_then(|p| p.checked_sub(1))
            .and_then(|p| self.doc.raw_text(&list.children[p]))
            .filter(|t| t.trim().is_empty())
            .unwrap_or("\n        ")
            .to_string();
        let xml = top_grid_xml(&ind, grid_id, block_id, self.grids[grid].grid_size, &tid.type_id, &tid.subtype_id, &pose, &color, skin.as_deref());
        let new_grid = element_from_snippet(&wrap(&xml)).map_err(|_| EditError::NoSuchGrid)?;
        let n = list.children.len();
        let at = if n > 0 && matches!(list.children[n - 1], LNode::Text(_)) { n - 1 } else { n };
        let mut new_el = el.clone();
        set_top(&self.doc, &mut new_el, block_id);
        let ops = vec![
            Op::Replace { t: Target::Blocks(grid), pos, old: Box::new(LNode::Element(el.clone())), new: Box::new(LNode::Element(new_el)) },
            Op::Insert { t: Target::Grids, at, nodes: vec![LNode::raw_text(ind), LNode::Element(unwrap(new_grid))] },
        ];
        self.commit(Edit { label: "attachTop", ops });
        Ok(EditResult { blocks: vec![block], ..Default::default() })
    }

    /// Verbindung zum Oberteil lösen: `<TopBlockId>` entfernen, das Oberteil-Grid bleibt als eigenes Grid.
    pub fn detach_top(&mut self, grid: usize, block: usize) -> Result<EditResult, EditError> {
        let (pos, el) = self.block_element(grid, block).ok_or(EditError::NoSuchBlock)?;
        let Some(i) = el.child_index("TopBlockId") else { return Err(EditError::NotMechanical) };
        let mut new_el = el.clone();
        // Leerraum davor mit entfernen
        let from = if i > 0 && self.doc.raw_text(&new_el.children[i - 1]).is_some_and(|t| t.trim().is_empty()) { i - 1 } else { i };
        new_el.children.drain(from..=i);
        let op = Op::Replace { t: Target::Blocks(grid), pos, old: Box::new(LNode::Element(el.clone())), new: Box::new(LNode::Element(new_el)) };
        self.commit(Edit { label: "detachTop", ops: vec![op] });
        Ok(EditResult { blocks: vec![block], ..Default::default() })
    }
}
