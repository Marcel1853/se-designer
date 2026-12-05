//! Punkt am Ende einer Kette von Unterteilen (Phase 32, Kolben): Spielcode `MyPistonBase.LoadSubparts` hängt
//! `PistonSubpart1` … `3` über die Dummies `subpart_PistonSubpart1` … `3` aneinander, der Dummy `TopBlock` im
//! letzten Unterteil ist der Anschluss des Kolbenkopfs (`m_constraintBasePos`).

use super::{read_dummies, read_index};
use std::path::Path;

/// Zeilenvektor · Matrix (XNA), nur Drehung + Verschiebung
fn apply(m: &[f32; 16], p: [f64; 3]) -> [f64; 3] {
    let m: Vec<f64> = m.iter().map(|&v| f64::from(v)).collect();
    // Achsen normieren wie `Matrix.Normalize`
    let len = |r: usize| (m[r] * m[r] + m[r + 1] * m[r + 1] + m[r + 2] * m[r + 2]).sqrt().max(1e-12);
    let (lx, ly, lz) = (len(0), len(4), len(8));
    [0, 1, 2].map(|k| p[0] * m[k] / lx + p[1] * m[4 + k] / ly + p[2] * m[8 + k] / lz + m[12 + k])
}

/// Lage des Dummys `end` (Modellkoordinaten des ersten Modells), erreicht über die Unterteil-Dummies `chain`.
pub fn subpart_point(path: &Path, chain: &[&str], end: &str) -> Option<[f64; 3]> {
    let mut mats: Vec<[f32; 16]> = Vec::new();
    let mut cur = path.to_path_buf();
    for name in chain {
        let b = std::fs::read(&cur).ok()?;
        let (_, index) = read_index(&b).ok()?;
        let (_, m, file) = read_dummies(&b, &index).ok()?.into_iter().find(|(n, _, _)| n.eq_ignore_ascii_case(name))?;
        let dir = cur.parent()?.to_path_buf();
        cur = crate::icons::resolve(&dir, &format!("{}.mwm", file?))?;
        mats.push(m);
    }
    let b = std::fs::read(&cur).ok()?;
    let (_, index) = read_index(&b).ok()?;
    let (_, m, _) = read_dummies(&b, &index).ok()?.into_iter().find(|(n, _, _)| n.eq_ignore_ascii_case(end))?;
    let mut p = [f64::from(m[12]), f64::from(m[13]), f64::from(m[14])];
    for m in mats.iter().rev() {
        p = apply(m, p);
    }
    Some(p)
}
