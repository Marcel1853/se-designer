//! Standard-Durchmesser der Vanilla-Planeten: aus den Dateinamen der Planeten in den mitgelieferten Welten
//! (`Content/CustomWorlds`, `Content/Scenarios`, Muster `<Name>-<Seed>d<Durchmesser>.vx2`). Je Planet gilt der
//! häufigste Wert; bei Gleichstand der größere (wird als Gleichstand gemeldet).

use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiameterDefault {
    pub diameter_m: f64,
    /// Anzahl Welten mit diesem Wert
    pub count: usize,
    /// andere Werte mit gleicher Anzahl
    pub tie: bool,
}

/// `EarthLike-1779144428d120000.vx2` → („EarthLike“, 120000)
pub fn parse_name(file: &str) -> Option<(String, f64)> {
    let stem = file.strip_suffix(".vx2").or_else(|| file.strip_suffix(".VX2"))?;
    let (name, rest) = stem.split_once('-')?;
    let (seed, d) = rest.rsplit_once('d')?;
    if name.is_empty() || seed.is_empty() || !seed.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let d: f64 = d.parse().ok().filter(|d: &f64| *d > 0.0)?;
    Some((name.to_string(), d))
}

fn walk(dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if let Some(n) = p.file_name().and_then(|n| n.to_str()) {
            out.push(n.to_string());
        }
    }
}

/// `content` = `…/SpaceEngineers/Content`
pub fn scan(content: &Path) -> HashMap<String, DiameterDefault> {
    let mut files = Vec::new();
    for sub in ["CustomWorlds", "Scenarios"] {
        walk(&content.join(sub), &mut files);
    }
    let mut counts: HashMap<String, HashMap<u64, usize>> = HashMap::new();
    for f in &files {
        if let Some((name, d)) = parse_name(f) {
            *counts.entry(name.to_lowercase()).or_default().entry(d as u64).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .filter_map(|(name, m)| {
            let best = m.iter().max_by_key(|(d, c)| (**c, **d))?;
            let tie = m.iter().any(|(d, c)| c == best.1 && d != best.0);
            Some((name, DiameterDefault { diameter_m: *best.0 as f64, count: *best.1, tie }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dateinamen() {
        assert_eq!(parse_name("EarthLike-1779144428d120000.vx2"), Some(("EarthLike".into(), 120000.0)));
        assert_eq!(parse_name("Pertam-12345d60133.vx2"), Some(("Pertam".into(), 60133.0)));
        assert_eq!(parse_name("BaseAsteroid1.vx2"), None);
        assert_eq!(parse_name("ProcAsteroid-0r0-103862878859920051.vx2"), None);
        assert_eq!(parse_name("Stones-0-111518941089536864.vx2"), None);
    }
}
