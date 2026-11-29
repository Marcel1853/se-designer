//! Blockfarbe: `<ColorMaskHSV>` speichert Farbton und Abweichungen von Sättigung/Helligkeit.
//!
//! Spielcode (`MyColorPickerConstants.HSVOffsetToHSV`):
//! H = x, S = clamp(y + 0,8), V = clamp(z + 0,55 − 0,1). Ohne Angabe gilt (0, −1, 0)
//! (Standard in `MyObjectBuilder_CubeBlock`). Danach normales HSV → RGB.
//! Im Spiel färbt die Maske die Textur ein; für die Platzhalterwürfel reicht die Grundfarbe.

pub const SATURATION_DELTA: f32 = 0.8;
pub const VALUE_DELTA: f32 = 0.55;
pub const VALUE_COLORIZE_DELTA: f32 = 0.1;
pub const DEFAULT_COLOR_MASK: [f32; 3] = [0.0, -1.0, 0.0];

pub fn hsv_offset_to_hsv(m: [f32; 3]) -> [f32; 3] {
    [
        m[0],
        (m[1] + SATURATION_DELTA).clamp(0.0, 1.0),
        (m[2] + VALUE_DELTA - VALUE_COLORIZE_DELTA).clamp(0.0, 1.0),
    ]
}

pub fn hsv_to_rgb([h, s, v]: [f32; 3]) -> [f32; 3] {
    let h = (h.rem_euclid(1.0)) * 6.0;
    let i = h.floor();
    let f = h - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i as i32 % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

pub fn mask_to_rgb(mask: [f32; 3]) -> [f32; 3] {
    hsv_to_rgb(hsv_offset_to_hsv(mask))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standardfarbe_ist_grau() {
        let [r, g, b] = mask_to_rgb(DEFAULT_COLOR_MASK);
        assert!((r - g).abs() < 1e-6 && (g - b).abs() < 1e-6);
        assert!((r - 0.45).abs() < 1e-6);
    }

    #[test]
    fn rot_bei_hue_null() {
        let [r, g, b] = mask_to_rgb([0.0, 0.2, 0.55]);
        assert_eq!(r, 1.0);
        assert!(g < 0.01 && b < 0.01);
    }
}
