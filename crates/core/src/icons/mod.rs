//! Blockbilder: DDS-Dateien des Spiels (`<Icon>` in den Definitionen) lesen und als PNG ausgeben.
//!
//! Vanilla-Bilder sind BC7 (DX10-Kopf, DXGI 98/99), ältere DXT5. Pfade in den Definitionen sind relativ zu
//! `Content/` (Spiel) bzw. zum Mod-Ordner, mit `\` und Windows-Schreibweise – unter Linux muss die
//! Groß-/Kleinschreibung nicht passen, daher wird sie beim Suchen ignoriert.

use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum IconError {
    #[error("keine DDS-Datei")]
    NotDds,
    #[error("DDS-Format wird nicht unterstützt: {0}")]
    Unsupported(String),
    #[error("DDS beschädigt: {0}")]
    Broken(&'static str),
    #[error("Datei nicht lesbar: {0}")]
    Io(#[from] std::io::Error),
}

pub struct Rgba {
    pub width: usize,
    pub height: usize,
    /// RGBA, 4 Bytes je Pixel, Zeile für Zeile
    pub pixels: Vec<u8>,
}

fn u32_at(b: &[u8], off: usize) -> Result<u32, IconError> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).ok_or(IconError::Broken("zu kurz"))
}

/// Oberste Mip-Stufe einer DDS-Datei dekodieren.
pub fn decode_dds(bytes: &[u8]) -> Result<Rgba, IconError> {
    decode_dds_max(bytes, usize::MAX)
}

/// Größte Mip-Stufe dekodieren, deren Kanten höchstens `max_side` Pixel haben (sonst die kleinste vorhandene).
pub fn decode_dds_max(bytes: &[u8], max_side: usize) -> Result<Rgba, IconError> {
    if bytes.get(0..4) != Some(b"DDS ") {
        return Err(IconError::NotDds);
    }
    let height = u32_at(bytes, 12)? as usize;
    let width = u32_at(bytes, 16)? as usize;
    let pf_flags = u32_at(bytes, 80)?;
    let fourcc = bytes.get(84..88).ok_or(IconError::Broken("zu kurz"))?;
    let bit_count = u32_at(bytes, 88)?;
    if width == 0 || height == 0 || width > 8192 || height > 8192 {
        return Err(IconError::Broken("Größe"));
    }
    let mut data_off = 128;
    // Komprimierte Formate: (Dekoder, Bytes je 4×4-Block)
    type Decoder = fn(&[u8], usize, usize, &mut [u32]) -> Result<(), &'static str>;
    let block: Option<(Decoder, usize)> = if fourcc == b"DX10" {
        data_off = 148;
        let dxgi = u32_at(bytes, 128)?;
        match dxgi {
            70..=72 => Some((texture2ddecoder::decode_bc1, 8)),
            73..=75 => Some((texture2ddecoder::decode_bc2, 16)),
            76..=78 => Some((texture2ddecoder::decode_bc3, 16)),
            79..=81 => Some((texture2ddecoder::decode_bc4, 8)),
            82..=84 => Some((texture2ddecoder::decode_bc5, 16)),
            97..=99 => Some((texture2ddecoder::decode_bc7, 16)),
            27..=29 | 87 | 88 | 90 | 91 => None, // unkomprimiert, unten
            other => return Err(IconError::Unsupported(format!("DXGI {other}"))),
        }
    } else if pf_flags & 0x4 != 0 {
        match fourcc {
            b"DXT1" => Some((texture2ddecoder::decode_bc1, 8)),
            b"DXT2" | b"DXT3" => Some((texture2ddecoder::decode_bc2, 16)),
            b"DXT4" | b"DXT5" => Some((texture2ddecoder::decode_bc3, 16)),
            b"ATI1" | b"BC4U" => Some((texture2ddecoder::decode_bc4, 8)),
            b"ATI2" | b"BC5U" => Some((texture2ddecoder::decode_bc5, 16)),
            other => return Err(IconError::Unsupported(String::from_utf8_lossy(other).into_owned())),
        }
    } else {
        None
    };
    // Mip-Stufe wählen: Stufe i hat max(1, Kante >> i); komprimiert in 4×4-Blöcken, sonst 4 Bytes je Pixel
    let mips = (u32_at(bytes, 28)? as usize).max(1);
    let (mut width, mut height) = (width, height);
    let level_bytes = |w: usize, h: usize| match block {
        Some((_, bb)) => w.div_ceil(4) * h.div_ceil(4) * bb,
        None => w * h * 4,
    };
    let mut level = 0;
    while level + 1 < mips && width.max(height) > max_side {
        data_off += level_bytes(width, height);
        width = (width / 2).max(1);
        height = (height / 2).max(1);
        level += 1;
    }
    let data = bytes.get(data_off..).ok_or(IconError::Broken("keine Bilddaten"))?;
    let mut pixels = vec![0u8; width * height * 4];
    match block {
        Some((decode, block_bytes)) => {
            let need = width.div_ceil(4) * height.div_ceil(4) * block_bytes;
            let data = data.get(..need).ok_or(IconError::Broken("Bilddaten zu kurz"))?;
            let mut out = vec![0u32; width * height];
            decode(data, width, height, &mut out).map_err(IconError::Broken)?;
            for (i, px) in out.iter().enumerate() {
                let [b, g, r, a] = px.to_le_bytes();
                pixels[i * 4..i * 4 + 4].copy_from_slice(&[r, g, b, a]);
            }
        }
        None => {
            // unkomprimiert 32 Bit: Masken aus dem Kopf (Legacy) bzw. RGBA/BGRA (DX10)
            if bit_count != 32 && fourcc != b"DX10" {
                return Err(IconError::Unsupported(format!("{bit_count} Bit")));
            }
            let bgra = if fourcc == b"DX10" {
                matches!(u32_at(bytes, 128)?, 87 | 88 | 90 | 91)
            } else {
                u32_at(bytes, 92)? == 0x00ff_0000 // Rotmaske im dritten Byte → BGRA
            };
            let src = data.get(..width * height * 4).ok_or(IconError::Broken("Bilddaten zu kurz"))?;
            for (i, c) in src.as_chunks::<4>().0.iter().enumerate() {
                let rgba = if bgra { [c[2], c[1], c[0], c[3]] } else { [c[0], c[1], c[2], c[3]] };
                pixels[i * 4..i * 4 + 4].copy_from_slice(&rgba);
            }
        }
    }
    Ok(Rgba { width, height, pixels })
}

/// RGBA als PNG kodieren.
pub fn to_png(img: &Rgba) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, img.width as u32, img.height as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().expect("PNG-Kopf");
        w.write_image_data(&img.pixels).expect("PNG-Daten");
    }
    out
}

/// Pfad aus der Definition (`Textures\GUI\Icons\…`) unter `base` finden, Groß-/Kleinschreibung egal.
pub fn resolve(base: &Path, rel: &str) -> Option<PathBuf> {
    let mut cur = base.to_path_buf();
    for part in rel.split(['\\', '/']).filter(|p| !p.is_empty()) {
        let exact = cur.join(part);
        if exact.exists() {
            cur = exact;
            continue;
        }
        let lower = part.to_lowercase();
        let found = std::fs::read_dir(&cur)
            .ok()?
            .filter_map(|e| e.ok())
            .find(|e| e.file_name().to_string_lossy().to_lowercase() == lower)?;
        cur = found.path();
    }
    cur.is_file().then_some(cur)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unkomprimiertes_dds() {
        // 1×1 Pixel, 32 Bit BGRA (Rotmaske 0x00ff0000)
        let mut b = vec![0u8; 128];
        b[0..4].copy_from_slice(b"DDS ");
        b[12..16].copy_from_slice(&1u32.to_le_bytes());
        b[16..20].copy_from_slice(&1u32.to_le_bytes());
        b[80..84].copy_from_slice(&0x41u32.to_le_bytes());
        b[88..92].copy_from_slice(&32u32.to_le_bytes());
        b[92..96].copy_from_slice(&0x00ff_0000u32.to_le_bytes());
        b.extend_from_slice(&[10, 20, 30, 255]); // B G R A
        let img = decode_dds(&b).unwrap();
        assert_eq!(img.pixels, [30, 20, 10, 255]);
        assert!(to_png(&img).starts_with(b"\x89PNG"));
    }

    #[test]
    fn kein_dds() {
        assert!(matches!(decode_dds(b"PNG...."), Err(IconError::NotDds)));
    }
}
