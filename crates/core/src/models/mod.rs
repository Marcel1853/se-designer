//! Blockmodelle (`.mwm`) lesen: Positionen, UV, Dreiecke und Texturen je Teil.
//!
//! Format aus dem Spielcode (`VRageRender.Import.MyModelImporter`, VRage.Render.dll), Fundstellen in
//! docs/analyse/mwm-machbarkeit.md:
//! - .NET-`BinaryReader`-Daten: Kopf (String „Debug“, Anzahl, Strings „Version:NNNNNNN“), Inhaltsverzeichnis
//!   (Anzahl, je Name + int32-Versatz). Am Versatz steht der Name noch einmal, dann die Daten.
//! - `Vertices`: Anzahl + HalfVector4; Position = (x, y, z) · w (`PositionPacker.UnpackPosition`).
//! - `TexCoords0`: Anzahl + HalfVector2.
//! - `MeshParts`: Anzahl; je Teil MaterialHash, (Version < 1052001: int), Anzahl + int32-Indizes,
//!   bool + `MyMaterialDescriptor` (Name, Texturen, …).
//! - Neuere Modelle: `GeometryDataAsset` = Pfad einer zweiten Datei mit der Geometrie.

pub mod chain;
pub mod cube;
pub mod texture;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ModelError {
    #[error("Datei nicht lesbar: {0}")]
    Io(#[from] std::io::Error),
    #[error("Modell beschädigt: {0}")]
    Broken(String),
    #[error("Abschnitt fehlt: {0}")]
    Missing(&'static str),
}

/// Ein Teil mit eigenem Material.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshPart {
    pub material: String,
    /// Indizes in die Eckpunkte (Dreiecke)
    pub indices: Vec<u32>,
    /// Texturen: Schlüssel wie `ColorMetalTexture` → Pfad relativ zu Content bzw. Mod
    pub textures: HashMap<String, String>,
    pub technique: String,
}

#[derive(Debug, Clone, Default)]
pub struct Model {
    pub version: i32,
    /// je Eckpunkt x, y, z (Meter)
    pub positions: Vec<f32>,
    /// je Eckpunkt u, v
    pub uvs: Vec<f32>,
    pub parts: Vec<MeshPart>,
}

struct Reader<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Reader<'a> {
    fn need(&self, n: usize) -> Result<(), ModelError> {
        if self.p + n > self.b.len() { Err(ModelError::Broken(format!("zu kurz bei {}", self.p))) } else { Ok(()) }
    }
    fn u8(&mut self) -> Result<u8, ModelError> {
        self.need(1)?;
        self.p += 1;
        Ok(self.b[self.p - 1])
    }
    fn i32(&mut self) -> Result<i32, ModelError> {
        self.need(4)?;
        let v = i32::from_le_bytes(self.b[self.p..self.p + 4].try_into().expect("4 Bytes"));
        self.p += 4;
        Ok(v)
    }
    fn u16(&mut self) -> Result<u16, ModelError> {
        self.need(2)?;
        let v = u16::from_le_bytes([self.b[self.p], self.b[self.p + 1]]);
        self.p += 2;
        Ok(v)
    }
    fn count(&mut self) -> Result<usize, ModelError> {
        let n = self.i32()?;
        usize::try_from(n).ok().filter(|&n| n < 50_000_000).ok_or_else(|| ModelError::Broken(format!("Anzahl {n}")))
    }
    /// .NET-String: Länge als 7-Bit-Zahl, dann UTF-8
    fn string(&mut self) -> Result<String, ModelError> {
        let mut n = 0usize;
        let mut shift = 0;
        loop {
            let c = self.u8()?;
            n |= usize::from(c & 0x7f) << shift;
            shift += 7;
            if c < 0x80 || shift > 28 {
                break;
            }
        }
        self.need(n)?;
        let s = String::from_utf8_lossy(&self.b[self.p..self.p + n]).into_owned();
        self.p += n;
        Ok(s)
    }
    fn skip(&mut self, n: usize) -> Result<(), ModelError> {
        self.need(n)?;
        self.p += n;
        Ok(())
    }
}

/// IEEE-754 half (16 Bit) → f32
fn half(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exp = i32::from((h >> 10) & 0x1f);
    let frac = f32::from(h & 0x3ff);
    match exp {
        0 => sign * frac * 2f32.powi(-24),
        31 => if frac == 0.0 { sign * f32::INFINITY } else { f32::NAN },
        e => sign * (1.0 + frac / 1024.0) * 2f32.powi(e - 15),
    }
}

/// Kopf und Inhaltsverzeichnis lesen: (Version, Abschnitt → Versatz).
fn read_index(b: &[u8]) -> Result<(i32, HashMap<String, usize>), ModelError> {
    let mut r = Reader { b, p: 0 };
    let _debug = r.string()?;
    let mut version = 0;
    for _ in 0..r.count()? {
        let s = r.string()?;
        if let Some(v) = s.strip_prefix("Version:") {
            version = v.trim().parse().unwrap_or(0);
        }
    }
    let mut index = HashMap::new();
    for _ in 0..r.count()? {
        let tag = r.string()?;
        let off = usize::try_from(r.i32()?).map_err(|_| ModelError::Broken("Versatz".into()))?;
        index.insert(tag, off);
    }
    Ok((version, index))
}

fn at<'a>(b: &'a [u8], index: &HashMap<String, usize>, tag: &'static str) -> Result<Option<Reader<'a>>, ModelError> {
    let Some(&off) = index.get(tag) else { return Ok(None) };
    let mut r = Reader { b, p: off };
    let name = r.string()?;
    if name != tag {
        return Err(ModelError::Broken(format!("Abschnitt {tag} zeigt auf {name}")));
    }
    Ok(Some(r))
}

/// `MyMaterialDescriptor.Read(reader, version)`
fn read_material(r: &mut Reader, version: i32) -> Result<(String, HashMap<String, String>, String), ModelError> {
    let name = r.string()?;
    let mut textures = HashMap::new();
    if version < 1_052_002 {
        for key in ["DiffuseTexture", "NormalTexture"] {
            let v = r.string()?;
            if !v.is_empty() {
                textures.insert(key.to_string(), v);
            }
        }
    } else {
        for _ in 0..r.count()? {
            let k = r.string()?;
            let v = r.string()?;
            textures.insert(k, v);
        }
    }
    if version >= 1_068_001 {
        for _ in 0..r.count()? {
            r.string()?;
            r.string()?;
        }
    }
    if version < 1_157_001 {
        r.skip(7 * 4)?; // alte Farb-/Glanzwerte
    }
    let technique = if version < 1_052_001 { r.i32()?.to_string() } else { r.string()? };
    if technique == "GLASS" && version >= 1_043_001 {
        r.string()?;
        r.string()?;
        r.u8()?;
    }
    Ok((name, textures, technique))
}

/// Unterteile (`subpart_…`-Dummies mit `file`): (Datei relativ zum Modellordner, Matrix zeilenweise M11…M44).
/// Spielcode: `ReadDummies` (Name, `ReadMatrix` = 16 float, Anzahl + Schlüssel/Wert-Strings) und
/// `MyEntitySubpart.GetSubpartFromDummy` (Ordner des Modells + file + „.mwm“, Lage `Matrix.Normalize`).
fn read_subparts(b: &[u8], index: &HashMap<String, usize>) -> Result<Vec<(String, [f32; 16])>, ModelError> {
    Ok(read_dummies(b, index)?
        .into_iter()
        .filter_map(|(name, m, file)| (name.starts_with("subpart_")).then_some(file).flatten().map(|f| (f, m)))
        .collect())
}

/// Alle Dummies eines Modells: (Name, Matrix M11…M44, Eintrag `file`).
/// Dummy: Name, Matrix M11…M44, Eintrag `file`
type Dummy = (String, [f32; 16], Option<String>);

fn read_dummies(b: &[u8], index: &HashMap<String, usize>) -> Result<Vec<Dummy>, ModelError> {
    let Some(mut r) = at(b, index, "Dummies")? else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for _ in 0..r.count()? {
        let name = r.string()?;
        let mut m = [0f32; 16];
        for v in &mut m {
            r.need(4)?;
            *v = f32::from_le_bytes(r.b[r.p..r.p + 4].try_into().expect("4 Bytes"));
            r.p += 4;
        }
        let mut file = None;
        for _ in 0..r.count()? {
            let k = r.string()?;
            let v = r.string()?;
            if k == "file" {
                file = Some(v);
            }
        }
        out.push((name, m, file));
    }
    Ok(out)
}

/// Triebwerksflamme aus einem Dummy `thruster_flame…` (`MyThrust.LoadFlameDummies`): Lage, Richtung
/// (Vorwärtsachse des Dummys), Radius = 0,5 · max(Skalierung X, Y); `…_nodamage` ohne Schaden, `…_glare` nur Schein.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct Flame {
    pub position: [f32; 3],
    pub direction: [f32; 3],
    pub radius: f32,
    pub damage: bool,
}

pub fn thrust_flames(path: &Path) -> Result<Vec<Flame>, ModelError> {
    let mut out = Vec::new();
    for (name, m) in dummies(path)? {
        let lower = name.to_lowercase();
        if !lower.starts_with("thruster_flame") || lower.ends_with("_glare") {
            continue;
        }
        let len = |r: usize| (m[r * 4] * m[r * 4] + m[r * 4 + 1] * m[r * 4 + 1] + m[r * 4 + 2] * m[r * 4 + 2]).sqrt();
        // Forward = −(dritte Zeile)
        let f = [-m[8], -m[9], -m[10]];
        let fl = (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt().max(1e-9);
        out.push(Flame {
            position: [m[12], m[13], m[14]],
            direction: [f[0] / fl, f[1] / fl, f[2] / fl],
            radius: len(0).max(len(1)) * 0.5,
            damage: !lower.contains("_nodamage"),
        });
    }
    Ok(out)
}

/// Dummies eines Modells (Name → Matrix, zeilenweise M11…M44), z. B. `vent_001` des Belüfters.
pub fn dummies(path: &Path) -> Result<Vec<(String, [f32; 16])>, ModelError> {
    let b = std::fs::read(path)?;
    let (_, index) = read_index(&b)?;
    Ok(read_dummies(&b, &index)?.into_iter().map(|(n, m, _)| (n, m)).collect())
}

/// LOD-Stufen eines Modells (Abschnitt `LODs`, `MyLODDescriptor.Read`): je Stufe Entfernung (m), Modellpfad
/// (relativ zu Content bzw. Mod, `.mwm` wird ergänzt, `GetModelAbsoluteFilePath`) und Qualitätsstufe.
pub fn lods(path: &Path) -> Result<Vec<(f32, String, String)>, ModelError> {
    let b = std::fs::read(path)?;
    let (_, index) = read_index(&b)?;
    let Some(mut r) = at(&b, &index, "LODs")? else { return Ok(Vec::new()) };
    let n = r.i32()?.max(0) as usize;
    let mut out = Vec::with_capacity(n.min(16));
    for _ in 0..n {
        let d = f32::from_bits(r.i32()? as u32);
        let model = r.string()?;
        let quality = r.string()?;
        if !model.is_empty() {
            let model = if model.to_lowercase().contains(".mwm") { model } else { format!("{model}.mwm") };
            out.push((d, model, quality));
        }
    }
    Ok(out)
}

/// `Matrix.Normalize`: die drei Achsen (Zeilen) auf Länge 1, Verschiebung bleibt.
fn normalize(m: &mut [f32; 16]) {
    for row in 0..3 {
        let r = &mut m[row * 4..row * 4 + 3];
        let len = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        if len > 1e-6 {
            r.iter_mut().for_each(|v| *v /= len);
        }
    }
}

/// Liest ein Modell samt Unterteilen. `resolve` findet den Pfad einer ausgelagerten Geometrie
/// (`GeometryDataAsset`, relativ zu Content bzw. Mod, mit `.mwm`).
pub fn read(path: &Path, resolve: &dyn Fn(&str) -> Option<PathBuf>) -> Result<Model, ModelError> {
    read_depth(path, resolve, 0)
}

fn read_depth(path: &Path, resolve: &dyn Fn(&str) -> Option<PathBuf>, depth: usize) -> Result<Model, ModelError> {
    let mut model = read_one(path, resolve)?;
    if depth >= 3 {
        return Ok(model);
    }
    let b = std::fs::read(path)?;
    let (_, index) = read_index(&b)?;
    let dir = path.parent().unwrap_or(Path::new("."));
    for (file, mut m) in read_subparts(&b, &index)? {
        let Some(sub_path) = crate::icons::resolve(dir, &format!("{file}.mwm")) else { continue };
        let Ok(sub) = read_depth(&sub_path, resolve, depth + 1) else { continue };
        normalize(&mut m);
        let base = (model.positions.len() / 3) as u32;
        for p in sub.positions.as_chunks::<3>().0 {
            let [x, y, z] = *p;
            // XNA-Zeilenvektor: v · M
            model.positions.extend_from_slice(&[
                x * m[0] + y * m[4] + z * m[8] + m[12],
                x * m[1] + y * m[5] + z * m[9] + m[13],
                x * m[2] + y * m[6] + z * m[10] + m[14],
            ]);
        }
        model.uvs.extend_from_slice(&sub.uvs);
        for mut part in sub.parts {
            part.indices.iter_mut().for_each(|i| *i += base);
            model.parts.push(part);
        }
    }
    Ok(model)
}

fn read_one(path: &Path, resolve: &dyn Fn(&str) -> Option<PathBuf>) -> Result<Model, ModelError> {
    let b = std::fs::read(path)?;
    let (version, index) = read_index(&b)?;
    if !index.contains_key("Vertices") {
        if let Some(mut r) = at(&b, &index, "GeometryDataAsset")? {
            let rel = r.string()?;
            let target = resolve(&format!("{rel}.mwm")).ok_or_else(|| ModelError::Broken(format!("Geometrie fehlt: {rel}")))?;
            if target != path {
                return read_one(&target, resolve);
            }
        }
    }
    let mut r = at(&b, &index, "Vertices")?.ok_or(ModelError::Missing("Vertices"))?;
    let n = r.count()?;
    let mut positions = Vec::with_capacity(n * 3);
    for _ in 0..n {
        let (x, y, z, w) = (half(r.u16()?), half(r.u16()?), half(r.u16()?), half(r.u16()?));
        positions.extend_from_slice(&[x * w, y * w, z * w]);
    }
    let mut uvs = vec![0.0; n * 2];
    if let Some(mut r) = at(&b, &index, "TexCoords0")? {
        let m = r.count()?;
        for i in 0..m.min(n) {
            uvs[i * 2] = half(r.u16()?);
            uvs[i * 2 + 1] = half(r.u16()?);
        }
    }
    // DirectX-Modelle: Dreiecke im Uhrzeigersinn (gemessen: Volumen negativ). Für WebGL umdrehen, außer das
    // Modell verlangt selbst `SwapWindingOrder` (dann dreht schon das Spiel um).
    let swap_flag = match at(&b, &index, "SwapWindingOrder")? {
        Some(mut r) => r.u8()? != 0,
        None => false,
    };
    let mut parts = Vec::new();
    if let Some(mut r) = at(&b, &index, "MeshParts")? {
        for _ in 0..r.count()? {
            let _hash = r.i32()?;
            if version < 1_052_001 {
                r.i32()?;
            }
            let ni = r.count()?;
            let mut indices = Vec::with_capacity(ni);
            for _ in 0..ni {
                let i = r.i32()?;
                let i = u32::try_from(i).ok().filter(|&i| (i as usize) < n).ok_or_else(|| ModelError::Broken(format!("Index {i}")))?;
                indices.push(i);
            }
            if !swap_flag {
                for t in indices.as_chunks_mut::<3>().0 {
                    t.swap(1, 2);
                }
            }
            let (material, textures, technique) = if r.u8()? != 0 { read_material(&mut r, version)? } else { Default::default() };
            parts.push(MeshPart { material, indices, textures, technique });
        }
    }
    Ok(Model { version, positions, uvs, parts })
}


impl Model {
    /// Achsenparalleler Quader (min, max) der Eckpunkte.
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for p in self.positions.as_chunks::<3>().0 {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        (lo, hi)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn half_werte() {
        assert_eq!(super::half(0x3c00), 1.0);
        assert_eq!(super::half(0xc000), -2.0);
        assert_eq!(super::half(0x3800), 0.5);
        assert_eq!(super::half(0), 0.0);
    }
}
