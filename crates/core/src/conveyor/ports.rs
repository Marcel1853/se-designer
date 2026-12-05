//! Förder-Anschlüsse eines Blocks aus den Dummies seines Modells (Spielcode `MyConveyorLine.GetBlockLinePositions`,
//! Fundstelle docs/analyse/foerder-quellen.md):
//! - Dummy-Name klein geschrieben, an `_` geteilt: mindestens zwei Teile, Teil 0 = `detector`, Teil 1 beginnt mit
//!   `conveyor`. Teil 2 = `small` → kleine Leitung, sonst große.
//! - Zelle: (Translation + `ModelOffset` + halbe Blockgröße) / Zellgröße, abgerundet und auf den Block begrenzt.
//! - Richtung: dominante Achse von (Punkt − Zellmitte) / Zellgröße, Zellmitte = (Zelle + ½) · Zellgröße.

use crate::catalog::Catalog;
use crate::defs::DefId;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

/// Anschluss in Blockkoordinaten: Zelle ab der Blockecke (0 … Größe − 1), Richtung (x rechts, y oben, z hinten)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Port {
    pub cell: [i32; 3],
    pub dir: [i32; 3],
    pub small: bool,
}

/// Ist das ein Förder-Dummy? Ergebnis: Some(klein)
pub fn port_kind(name: &str) -> Option<bool> {
    let lower = name.to_lowercase();
    let parts: Vec<&str> = lower.split('_').collect();
    (parts.len() >= 2 && parts[0] == "detector" && parts[1].starts_with("conveyor")).then(|| parts.get(2) == Some(&"small"))
}

/// Anschluss aus der Dummy-Lage (Modellkoordinaten, Meter)
pub fn port_from(t: [f64; 3], offset: [f64; 3], size: [i32; 3], cs: f64, small: bool) -> Option<Port> {
    let p: [f64; 3] = std::array::from_fn(|k| t[k] + offset[k] + f64::from(size[k]) * 0.5 * cs);
    let cell: [i32; 3] = std::array::from_fn(|k| ((p[k] / cs).floor() as i32).clamp(0, size[k] - 1));
    let d: [f64; 3] = std::array::from_fn(|k| (p[k] - (f64::from(cell[k]) + 0.5) * cs) / cs);
    let k = (0..3).max_by(|&a, &b| d[a].abs().total_cmp(&d[b].abs()))?;
    if d[k] == 0.0 {
        return None;
    }
    let mut dir = [0; 3];
    dir[k] = if d[k] > 0.0 { 1 } else { -1 };
    Some(Port { cell, dir, small })
}

type Dummies = Vec<(String, [f32; 16])>;

/// Dummies je Modelldatei (einmal gelesen)
fn dummies(path: &PathBuf) -> Dummies {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Dummies>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(d) = cache.lock().ok().and_then(|c| c.get(path).cloned()) {
        return d;
    }
    let d = crate::models::dummies(path).unwrap_or_default();
    if let Ok(mut c) = cache.lock() {
        c.insert(path.clone(), d.clone());
    }
    d
}

/// Anschlüsse einer Blockdefinition; None = Modell nicht lesbar (Anschlüsse unbekannt)
/// `cs`: Zellgröße des Grids (m)
pub fn block_ports(cat: &Catalog, id: &DefId, cs: f64) -> Option<Vec<Port>> {
    let (def, _) = cat.blocks.get(id)?;
    // ohne Modell (z. B. Panzerwürfel) keine Dummies, also keine Anschlüsse
    if def.model.is_none() {
        return Some(Vec::new());
    }
    let (path, _) = cat.block_model_path(id)?;
    if !path.is_file() {
        return None;
    }
    let size = def.size.unwrap_or([1, 1, 1]).map(|s| s.max(1));
    let offset = def.model_offset.unwrap_or([0.0; 3]);
    let mut out: Vec<Port> = Vec::new();
    for (name, m) in dummies(&path) {
        let Some(small) = port_kind(&name) else { continue };
        let t = [f64::from(m[12]), f64::from(m[13]), f64::from(m[14])];
        if let Some(p) = port_from(t, offset, size, cs, small).filter(|p| !out.contains(p)) {
            out.push(p);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen() {
        assert_eq!(port_kind("detector_conveyor_001"), Some(false));
        assert_eq!(port_kind("Detector_ConveyorLine_small_02"), Some(true));
        assert_eq!(port_kind("detector_terminal"), None);
        assert_eq!(port_kind("conveyor"), None);
    }

    #[test]
    fn lage() {
        // 1×1×1 groß (2,5 m): Dummy am vorderen Rand (z = −1,25) → Zelle 0, Richtung −Z
        let p = port_from([0.0, 0.0, -1.25], [0.0; 3], [1, 1, 1], 2.5, false).unwrap();
        assert_eq!((p.cell, p.dir), ([0, 0, 0], [0, 0, -1]));
        // 1×1×3: Dummy hinten am Ende → Zelle z = 2, Richtung +Z
        let p = port_from([0.0, 0.0, 3.75], [0.0; 3], [1, 1, 3], 2.5, false).unwrap();
        assert_eq!((p.cell, p.dir), ([0, 0, 2], [0, 0, 1]));
    }
}
