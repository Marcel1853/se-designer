//! Förderstücke für den Förderweg (Phase 34, erweitert in Phase 42): gerade Rohre, Kurven, T-Stücke und Weichen.
//! - Kandidaten: Blöcke vom Typ `ConveyorConnector` bzw. `Conveyor` der Rastergröße, 1×1×1, öffentlich, mit
//!   mindestens zwei Anschlüssen derselben Leitungsart (Anschlüsse aus den Modell-Dummies, ports.rs). DLC-Stücke nur,
//!   wenn das DLC erlaubt ist (`EditRules::owned_dlcs`).
//! - Gerade = zwei Anschlüsse gegenüber, Kurve = zwei rechtwinklig (nur `ConveyorConnector`).
//! - „Verstärkt“ = mindestens eine Seite ohne Anschluss ist ganz dicht (gleiche Regel wie die Luftprüfung, seal.rs);
//!   offene Seiten = Seiten ohne Anschluss, die nicht dicht sind (bei der verstärkten Förderleitung die Rückseite).
//! - Standard ohne Auswahl: der alphabetisch erste Subtype ohne DLC (eigene Festlegung, wie in Phase 34).

use super::ports::block_ports;
use crate::air::seal::{Seal, SealMap, DIRS};
use crate::blueprint::edit::EditRules;
use crate::blueprint::orient::{Dir6, Orientation};
use crate::catalog::{Catalog, LocalizedName};
use crate::defs::{DefId, GridSize};
use serde::Serialize;

pub(super) type C = [i32; 3];

#[derive(Debug, Clone)]
pub struct Piece {
    pub id: DefId,
    /// Anschlussrichtungen in Blockachsen
    pub ports: Vec<C>,
    /// Seiten ohne Anschluss, die nicht dicht sind (Blockachsen)
    pub open: Vec<C>,
    pub small: bool,
    pub reinforced: bool,
    pub dlc: bool,
}

impl Piece {
    fn dot(&self) -> Option<i32> {
        (self.ports.len() == 2).then(|| (0..3).map(|k| self.ports[0][k] * self.ports[1][k]).sum())
    }
    pub fn is_straight(&self) -> bool {
        self.id.type_id == "ConveyorConnector" && self.dot() == Some(-1)
    }
    pub fn is_curve(&self) -> bool {
        self.id.type_id == "ConveyorConnector" && self.dot() == Some(0)
    }
}

/// Alle Förderstücke der Rastergröße (beide Leitungsarten), sortiert: ohne DLC zuerst, dann nach Subtype
pub fn pieces(cat: &Catalog, rules: &EditRules, gs: GridSize) -> Vec<Piece> {
    let mut out = Vec::new();
    for (id, (d, _)) in &cat.blocks {
        if !matches!(id.type_id.as_str(), "ConveyorConnector" | "Conveyor") || d.grid_size != Some(gs) || d.size.unwrap_or([1, 1, 1]) != [1, 1, 1] || d.public == Some(false) {
            continue;
        }
        if let Some(owned) = &rules.owned_dlcs {
            if d.dlcs.iter().any(|x| !owned.contains(x)) {
                continue;
            }
        }
        let Some(ps) = block_ports(cat, id, gs.cell_size_m()) else { continue };
        if ps.len() < 2 || ps.iter().any(|p| p.small != ps[0].small || p.cell != [0, 0, 0]) {
            continue;
        }
        let ports: Vec<C> = ps.iter().map(|p| p.dir).collect();
        let seal = SealMap::new(d);
        let side = |i: usize| seal.get([0, 0, 0], i) == Seal::Always;
        let free: Vec<usize> = (0..6).filter(|&i| !ports.contains(&DIRS[i])).collect();
        let reinforced = free.iter().any(|&i| side(i));
        let open = free.iter().filter(|&&i| !side(i)).map(|&i| DIRS[i]).collect();
        out.push(Piece { id: id.clone(), ports, open, small: ps[0].small, reinforced, dlc: !d.dlcs.is_empty() });
    }
    out.sort_by(|a, b| (a.dlc, &a.id.subtype_id).cmp(&(b.dlc, &b.id.subtype_id)));
    out
}

/// Gerades Stück und Kurve für eine Leitungsart: gewünschte Subtypes (wenn passend), sonst verstärkte bzw. Standard
pub fn pair<'a>(all: &'a [Piece], small: bool, want: (Option<&str>, Option<&str>), reinforced: bool) -> Option<(&'a Piece, &'a Piece)> {
    let pick = |f: fn(&Piece) -> bool, w: Option<&str>| {
        let ok = |p: &&Piece| f(p) && p.small == small && (!reinforced || p.reinforced);
        w.and_then(|w| all.iter().filter(ok).find(|p| p.id.subtype_id == w)).or_else(|| all.iter().filter(ok).find(|p| p.reinforced == reinforced))
    };
    Some((pick(Piece::is_straight, want.0)?, pick(Piece::is_curve, want.1)?))
}

/// Stück, das an einer Abzweigung die Anschlüsse `need` (Grid-Richtungen) hat: wenigste Anschlüsse zuerst
/// (T-Stück vor Weiche), möglichst gleich verstärkt wie das alte Stück
pub fn branch_piece<'a>(all: &'a [Piece], small: bool, need: &[C], reinforced: bool) -> Option<&'a Piece> {
    let mut c: Vec<&Piece> = all.iter().filter(|p| p.small == small && p.ports.len() > 2 && p.ports.len() >= need.len() && orient(p, need, false, &[]).is_some()).collect();
    c.sort_by_key(|p| (p.reinforced != reinforced, p.ports.len()));
    c.first().copied()
}

/// Ausrichtung, mit der die Anschlüsse des Stücks `need` abdecken (`exact`: genau diese). Unter mehreren passenden die,
/// bei der eine offene Seite in die früheste Richtung aus `prefer` zeigt.
pub fn orient(p: &Piece, need: &[C], exact: bool, prefer: &[C]) -> Option<Orientation> {
    let mut best: Option<(usize, Orientation)> = None;
    for &f in &Dir6::ALL {
        for &u in &Dir6::ALL {
            let o = Orientation { forward: f, up: u };
            if !o.is_valid() {
                continue;
            }
            let r: Vec<C> = p.ports.iter().map(|&d| o.rotate(d)).collect();
            if !need.iter().all(|n| r.contains(n)) || (exact && r.len() != need.len()) {
                continue;
            }
            let open: Vec<C> = p.open.iter().map(|&d| o.rotate(d)).collect();
            let score = prefer.iter().position(|d| open.contains(d)).unwrap_or(usize::MAX);
            if best.as_ref().is_none_or(|(s, _)| score < *s) {
                best = Some((score, o));
            }
        }
    }
    best.map(|(_, o)| o)
}

/// Auswahl für die Oberfläche
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TubeChoice {
    pub type_id: String,
    pub subtype_id: String,
    pub name: LocalizedName,
    pub small: bool,
    pub reinforced: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TubeLists {
    pub straight: Vec<TubeChoice>,
    pub curve: Vec<TubeChoice>,
}

pub fn tube_lists(cat: &Catalog, rules: &EditRules, gs: GridSize) -> TubeLists {
    let all = pieces(cat, rules, gs);
    let choice = |p: &Piece| TubeChoice {
        type_id: p.id.type_id.clone(),
        subtype_id: p.id.subtype_id.clone(),
        name: cat.blocks.get(&p.id).map_or_else(|| cat.localized_name(None, &p.id.subtype_id), |(d, _)| cat.localized_name(d.display_name.as_deref(), &p.id.subtype_id)),
        small: p.small,
        reinforced: p.reinforced,
    };
    TubeLists { straight: all.iter().filter(|p| p.is_straight()).map(choice).collect(), curve: all.iter().filter(|p| p.is_curve()).map(choice).collect() }
}
