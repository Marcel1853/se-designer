//! Wegsuche für den Förderweg (Phase 42): günstigster Weg durch Zellen von einem der Startenden zu einem der Zielenden.
//! Freie Zellen kosten 1, Wandzellen (nur mit „durch Wände“) [`WALL_COST`] – so führt der Weg nur durch die Wand,
//! wenn er dadurch deutlich kürzer wird (eigene Festlegung).

use super::tubes::C;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Kosten einer Wandzelle (eigene Festlegung)
pub const WALL_COST: u32 = 4;

/// Ende eines Wegs: Zelle des ersten bzw. letzten Rohrs und Richtung von dort zum Block
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct End {
    pub cell: C,
    pub dir: C,
    pub small: bool,
    /// Rohr an dieser Stelle, das zur Abzweigung (T-Stück/Weiche) wird (Blockindex)
    pub tap: Option<usize>,
}

const DIRS: [C; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

fn add(a: C, b: C) -> C {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// `cost(c)`: Kosten der Zelle, None = nicht begehbar. Ergebnis: Zellen vom Start- zum Zielende, beide Enden.
pub fn search(starts: &[End], goals: &[End], cost: impl Fn(C) -> Option<u32>) -> Option<(Vec<C>, End, End)> {
    let mut best: Option<(u32, Vec<C>, End, End)> = None;
    for small in [false, true] {
        let s: Vec<&End> = starts.iter().filter(|e| e.small == small).collect();
        let g: Vec<&End> = goals.iter().filter(|e| e.small == small).collect();
        if s.is_empty() || g.is_empty() {
            continue;
        }
        let mut dist: HashMap<C, u32> = HashMap::new();
        let mut prev: HashMap<C, C> = HashMap::new();
        let mut origin: HashMap<C, End> = HashMap::new();
        let mut heap = BinaryHeap::new();
        for e in &s {
            let Some(k) = cost(e.cell) else { continue };
            if dist.get(&e.cell).is_none_or(|&d| k < d) {
                dist.insert(e.cell, k);
                origin.insert(e.cell, **e);
                heap.push(Reverse((k, e.cell)));
            }
        }
        let mut found = None;
        while let Some(Reverse((d, c))) = heap.pop() {
            if dist.get(&c).is_some_and(|&x| d > x) {
                continue;
            }
            if let Some(ge) = g.iter().find(|e| e.cell == c) {
                found = Some((d, c, **ge));
                break;
            }
            for dv in DIRS {
                let n = add(c, dv);
                let Some(k) = cost(n) else { continue };
                let nd = d + k;
                if dist.get(&n).is_none_or(|&x| nd < x) {
                    dist.insert(n, nd);
                    prev.insert(n, c);
                    origin.remove(&n);
                    heap.push(Reverse((nd, n)));
                }
            }
        }
        let Some((d, end, ge)) = found else { continue };
        let mut path = vec![end];
        while let Some(p) = prev.get(path.last().unwrap()) {
            path.push(*p);
        }
        path.reverse();
        let se = origin[&path[0]];
        if best.as_ref().is_none_or(|b| d < b.0) {
            best = Some((d, path, se, ge));
        }
    }
    best.map(|(_, p, s, g)| (p, s, g))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end(cell: C, dir: C) -> End {
        End { cell, dir, small: false, tap: None }
    }

    #[test]
    fn wand_nur_wenn_viel_kuerzer() {
        // Wand bei x = 2 von y = −5 bis 5; Umweg kostet mehr als WALL_COST − 1 zusätzliche Zellen
        let wall = |c: C| c[0] == 2 && (-5..=5).contains(&c[1]) && c[2] == 0;
        let cost = |c: C| (c[2] == 0 && (-8..=8).contains(&c[1]) && (-1..=5).contains(&c[0])).then(|| if wall(c) { WALL_COST } else { 1 });
        let (p, _, _) = search(&[end([0, 0, 0], [-1, 0, 0])], &[end([4, 0, 0], [1, 0, 0])], cost).unwrap();
        assert!(p.contains(&[2, 0, 0]), "durch die Wand: {p:?}");
        assert_eq!(p.len(), 5);
        // ohne Wand-Zellen: Umweg
        let cost2 = |c: C| (c[2] == 0 && (-8..=8).contains(&c[1]) && (-1..=5).contains(&c[0]) && !wall(c)).then_some(1);
        let (p, _, _) = search(&[end([0, 0, 0], [-1, 0, 0])], &[end([4, 0, 0], [1, 0, 0])], cost2).unwrap();
        assert!(p.len() > 5 && !p.iter().any(|&c| wall(c)));
    }
}
