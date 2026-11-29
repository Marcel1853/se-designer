//! Panzer aus Seitenplatten (`<CubeDefinition>`): Das Spiel legt jedes `<Side Model>` mit der Kachelmatrix seiner
//! Topologie an den Block (`MyCubeGrid.GetCubeParts`: Kachel.LocalMatrix · Blockausrichtung). Die Kachelmatrizen
//! stammen aus `MyCubeGridDefinitions..cctor` (tiles.json, Fundstelle siehe docs/analyse/mwm-machbarkeit.md).
//! Nicht nachgebildet: ausgerichtete Muster (`TileGridOrientations`, nur Texturlage) und die „eindeutige“
//! Ausrichtung symmetrischer Topologien.

use super::{read, Model, ModelError};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

fn table() -> &'static HashMap<String, Vec<[f32; 16]>> {
    static T: OnceLock<HashMap<String, Vec<[f32; 16]>>> = OnceLock::new();
    T.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(include_str!("tiles.json")).expect("tiles.json");
        v.as_object()
            .expect("Objekt")
            .iter()
            .filter(|(k, _)| !k.starts_with('_'))
            .map(|(k, tiles)| {
                let list = tiles
                    .as_array()
                    .expect("Liste")
                    .iter()
                    .map(|m| {
                        let mut a = [0f32; 16];
                        for (i, x) in m.as_array().expect("Matrix").iter().enumerate().take(16) {
                            a[i] = x.as_f64().unwrap_or(0.0) as f32;
                        }
                        a
                    })
                    .collect();
                (k.clone(), list)
            })
            .collect()
    })
}

/// Anzahl Kacheln einer Topologie (None = unbekannt).
pub fn tile_count(topology: &str) -> Option<usize> {
    table().get(topology).map(Vec::len)
}

/// Blockmodell aus den Seitenmodellen zusammensetzen. `resolve` findet Pfade relativ zu Content bzw. Mod.
pub fn build(topology: &str, sides: &[String], resolve: &dyn Fn(&str) -> Option<PathBuf>) -> Result<Model, ModelError> {
    let tiles = table().get(topology).ok_or(ModelError::Missing("Topologie"))?;
    let mut out = Model::default();
    let mut cache: HashMap<&str, Model> = HashMap::new();
    for (i, m) in tiles.iter().enumerate() {
        let Some(side) = sides.get(i).filter(|s| !s.is_empty()) else { continue };
        if !cache.contains_key(side.as_str()) {
            let Some(path) = resolve(side) else { continue };
            let Ok(model) = read(&path, resolve) else { continue };
            cache.insert(side.as_str(), model);
        }
        let sub = &cache[side.as_str()];
        out.version = sub.version;
        let base = (out.positions.len() / 3) as u32;
        for p in sub.positions.as_chunks::<3>().0 {
            let [x, y, z] = *p;
            out.positions.extend_from_slice(&[
                x * m[0] + y * m[4] + z * m[8] + m[12],
                x * m[1] + y * m[5] + z * m[9] + m[13],
                x * m[2] + y * m[6] + z * m[10] + m[14],
            ]);
        }
        out.uvs.extend_from_slice(&sub.uvs);
        for part in &sub.parts {
            let mut part = part.clone();
            part.indices.iter_mut().for_each(|i| *i += base);
            out.parts.push(part);
        }
    }
    if out.parts.is_empty() {
        return Err(ModelError::Missing("Seitenmodelle"));
    }
    Ok(out)
}
