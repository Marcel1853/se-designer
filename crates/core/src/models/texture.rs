//! Textur für die Ansicht: Farbe aus `ColorMetalTexture` (`_cm`, RGB), Lackmaske aus dem Alphakanal der
//! Zusatztextur (`_add`; im Spiel `extras.w` in `FeedOutputInternal` → `ColorizeGray`). Klein dekodiert
//! (passende Mip-Stufe), damit auch große Blaupausen schnell laden.

use super::MeshPart;
use crate::icons::{decode_dds_max, IconError};
use std::path::Path;

/// Pfade der zwei Texturen eines Teils (relativ), falls vorhanden: (Farbe, Zusatz).
pub fn part_textures(part: &MeshPart) -> (Option<&str>, Option<&str>) {
    let find = |key: &str, suffix: &str| {
        part.textures
            .get(key)
            .or_else(|| part.textures.values().find(|v| v.to_lowercase().ends_with(suffix)))
            .map(String::as_str)
            .filter(|v| !v.is_empty())
    };
    (find("ColorMetalTexture", "_cm.dds"), find("AddMapsTexture", "_add.dds"))
}

/// Normal-Map eines Teils (`NormalGlossTexture`, `_ng`; RGB = Normale, A = Glanz), falls vorhanden (Phase 19)
pub fn part_normal(part: &MeshPart) -> Option<&str> {
    part.textures
        .get("NormalGlossTexture")
        .or_else(|| part.textures.values().find(|v| v.to_lowercase().ends_with("_ng.dds")))
        .map(String::as_str)
        .filter(|v| !v.is_empty())
}

/// Normal-Map dekodiert (RGBA, klein wie die Farbtextur)
pub fn normal_map(ng: &Path, max_side: usize) -> Result<(usize, usize, Vec<u8>), IconError> {
    let t = decode_dds_max(&std::fs::read(ng)?, max_side)?;
    Ok((t.width, t.height, t.pixels))
}

/// RGBA: Farbe aus `cm`, Alpha = Lackmaske aus `add` (ohne Zusatztextur 0 = nicht lackierbar).
pub fn combine(cm: &Path, add: Option<&Path>, max_side: usize) -> Result<(usize, usize, Vec<u8>), IconError> {
    let base = decode_dds_max(&std::fs::read(cm)?, max_side)?;
    let mut pixels = base.pixels;
    let mask = add.and_then(|p| std::fs::read(p).ok()).and_then(|b| decode_dds_max(&b, max_side).ok());
    match mask {
        Some(m) if m.width == base.width && m.height == base.height => {
            for i in 0..base.width * base.height {
                pixels[i * 4 + 3] = m.pixels[i * 4 + 3];
            }
        }
        Some(m) => {
            // andere Größe: nächstgelegenes Pixel
            for y in 0..base.height {
                for x in 0..base.width {
                    let (mx, my) = (x * m.width / base.width, y * m.height / base.height);
                    pixels[(y * base.width + x) * 4 + 3] = m.pixels[(my * m.width + mx) * 4 + 3];
                }
            }
        }
        None => {
            for i in 0..base.width * base.height {
                pixels[i * 4 + 3] = 0;
            }
        }
    }
    Ok((base.width, base.height, pixels))
}
