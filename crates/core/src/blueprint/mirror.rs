//! Spiegeln von Blöcken nach den Regeln des Spiels.
//!
//! Quelle: `MyCubeBuilderGizmo.MirrorGizmoSpace` (Sandbox.Game.dll), siehe docs/analyse/spieldaten.md.
//! 1. Welche Blockachse steht senkrecht zur Spiegelebene? rechts → `MirroringX`, oben → `MirroringY`,
//!    vorne → `MirroringZ` (Definition; fehlt der Eintrag, gilt `None`).
//! 2. Die Regel ist eine feste Folge von Drehungen um lokale Achsen (π, ±π/2). Neue Lage im Spiel:
//!    `R2 · (R1 · M)` mit Zeilenvektoren, also in Spaltenschreibweise `B' = B · R1 · R2`.
//! 3. Hat die Definition `MirroringBlock`, wird der Block durch diese Variante ersetzt.
//! 4. Die belegten Zellen werden an der Ebene gespiegelt. Bei den „Offset“-Regeln verschiebt das Spiel
//!    zusätzlich um eine Zelle; das bilden wir nicht nach (siehe `is_offset_rule`).

use super::orient::{Mat3, Orientation};

/// `MySymmetryAxisEnum` des Spiels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Symmetry {
    None,
    X,
    Y,
    Z,
    XHalfY,
    YHalfY,
    ZHalfY,
    XHalfX,
    YHalfX,
    ZHalfX,
    XHalfZ,
    YHalfZ,
    ZHalfZ,
    MinusHalfX,
    MinusHalfY,
    MinusHalfZ,
    HalfX,
    HalfY,
    HalfZ,
    XMinusHalfZ,
    YMinusHalfZ,
    ZMinusHalfZ,
    XMinusHalfX,
    YMinusHalfX,
    ZMinusHalfX,
    ZThenOffsetX,
    YThenOffsetX,
    OffsetX,
    ZThenOffsetXOdd,
    YThenOffsetXOdd,
    OffsetXOddTest,
}

impl Symmetry {
    pub fn parse(s: &str) -> Option<Self> {
        use Symmetry::*;
        Some(match s.trim() {
            "None" => None,
            "X" => X,
            "Y" => Y,
            "Z" => Z,
            "XHalfY" => XHalfY,
            "YHalfY" => YHalfY,
            "ZHalfY" => ZHalfY,
            "XHalfX" => XHalfX,
            "YHalfX" => YHalfX,
            "ZHalfX" => ZHalfX,
            "XHalfZ" => XHalfZ,
            "YHalfZ" => YHalfZ,
            "ZHalfZ" => ZHalfZ,
            "MinusHalfX" => MinusHalfX,
            "MinusHalfY" => MinusHalfY,
            "MinusHalfZ" => MinusHalfZ,
            "HalfX" => HalfX,
            "HalfY" => HalfY,
            "HalfZ" => HalfZ,
            "XMinusHalfZ" => XMinusHalfZ,
            "YMinusHalfZ" => YMinusHalfZ,
            "ZMinusHalfZ" => ZMinusHalfZ,
            "XMinusHalfX" => XMinusHalfX,
            "YMinusHalfX" => YMinusHalfX,
            "ZMinusHalfX" => ZMinusHalfX,
            "ZThenOffsetX" => ZThenOffsetX,
            "YThenOffsetX" => YThenOffsetX,
            "OffsetX" => OffsetX,
            "ZThenOffsetXOdd" => ZThenOffsetXOdd,
            "YThenOffsetXOdd" => YThenOffsetXOdd,
            "OffsetXOddTest" => OffsetXOddTest,
            _ => return Option::None,
        })
    }

    /// Drehfolge (Achse 0/1/2, Viertel) in der Reihenfolge des Spielcodes.
    pub fn rotations(self) -> &'static [(usize, i32)] {
        use Symmetry::*;
        const X_: usize = 0;
        const Y_: usize = 1;
        const Z_: usize = 2;
        match self {
            None | OffsetX | OffsetXOddTest => &[],
            X => &[(X_, 2)],
            Y | YThenOffsetX | YThenOffsetXOdd => &[(Y_, 2)],
            Z | ZThenOffsetX | ZThenOffsetXOdd => &[(Z_, 2)],
            XHalfY => &[(X_, 2), (Y_, 1)],
            YHalfY => &[(Y_, 2), (Y_, 1)],
            ZHalfY => &[(Z_, 2), (Y_, 1)],
            XHalfX => &[(X_, 2), (X_, -1)],
            YHalfX => &[(Y_, 2), (X_, -1)],
            ZHalfX => &[(Z_, 2), (X_, -1)],
            XHalfZ => &[(X_, 2), (Z_, -1)],
            YHalfZ => &[(Y_, 2), (Z_, -1)],
            ZHalfZ => &[(Z_, 2), (Z_, -1)],
            MinusHalfX => &[(X_, 1)],
            MinusHalfY => &[(Y_, 1)],
            MinusHalfZ => &[(Z_, 1)],
            HalfX => &[(X_, -1)],
            HalfY => &[(Y_, -1)],
            HalfZ => &[(Z_, -1)],
            XMinusHalfZ => &[(X_, 2), (Z_, 1)],
            YMinusHalfZ => &[(Y_, 2), (Z_, 1)],
            ZMinusHalfZ => &[(Z_, 2), (Z_, 1)],
            XMinusHalfX => &[(X_, 2), (X_, 1)],
            YMinusHalfX => &[(Y_, 2), (X_, 1)],
            ZMinusHalfX => &[(Z_, 2), (X_, 1)],
        }
    }

    /// Regeln, bei denen das Spiel die Lage zusätzlich versetzt (hier nur genähert).
    pub fn is_offset_rule(self) -> bool {
        use Symmetry::*;
        matches!(self, ZThenOffsetX | YThenOffsetX | OffsetX | ZThenOffsetXOdd | YThenOffsetXOdd | OffsetXOddTest)
    }
}

/// Spiegelregeln einer Blockdefinition (aus `MirroringX/Y/Z`, `MirroringBlock`).
#[derive(Debug, Clone, Default)]
pub struct MirrorRules {
    pub x: Option<Symmetry>,
    pub y: Option<Symmetry>,
    pub z: Option<Symmetry>,
    pub mirroring_block: Option<String>,
}

/// Neue Ausrichtung beim Spiegeln an der Ebene senkrecht zur Grid-Achse `axis` (0/1/2).
/// Gibt auch die angewandte Regel zurück.
pub fn mirror_orientation(o: Orientation, axis: usize, rules: &MirrorRules) -> (Orientation, Symmetry) {
    let b = o.matrix();
    let parallel = |v: [i32; 3]| v[axis] != 0;
    let forward = [-b.0[2][0], -b.0[2][1], -b.0[2][2]];
    let rule = if parallel(b.0[0]) {
        rules.x
    } else if parallel(b.0[1]) {
        rules.y
    } else if parallel(forward) {
        rules.z
    } else {
        Some(Symmetry::None)
    }
    .unwrap_or(Symmetry::None);
    let mut m = b;
    for &(ax, q) in rule.rotations() {
        m = m.mul(&Mat3::rotation(ax, q));
    }
    (Orientation::from_matrix(&m).unwrap_or(o), rule)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blueprint::orient::Dir6;

    #[test]
    fn alle_namen_aus_den_spieldaten() {
        for n in [
            "Y", "Z", "X", "MinusHalfY", "YHalfY", "XHalfY", "ZHalfY", "HalfX", "YHalfX", "HalfY", "XHalfX", "HalfZ",
            "MinusHalfX", "YThenOffsetX", "ZThenOffsetX", "MinusHalfZ", "XMinusHalfZ", "YHalfZ", "ZHalfZ",
            "YMinusHalfX", "ZHalfX", "None", "ZMinusHalfX", "YMinusHalfZ", "OffsetX", "YThenOffsetXOdd",
            "ZThenOffsetXOdd", "OffsetXOddTest",
        ] {
            assert!(Symmetry::parse(n).is_some(), "{n}");
        }
    }

    #[test]
    fn regel_x_dreht_um_lokales_x() {
        // Block in Grundlage, Spiegelebene senkrecht zu X → Regel X (π um lokales X): oben wird unten
        let rules = MirrorRules { x: Some(Symmetry::X), ..Default::default() };
        let (o, rule) = mirror_orientation(Orientation::default(), 0, &rules);
        assert_eq!(rule, Symmetry::X);
        assert_eq!(o, Orientation { forward: Dir6::Backward, up: Dir6::Down });
        // Ebene senkrecht zu Y trifft die Y-Regel; ohne Eintrag bleibt die Lage
        let (o2, rule2) = mirror_orientation(Orientation::default(), 1, &rules);
        assert_eq!(rule2, Symmetry::None);
        assert_eq!(o2, Orientation::default());
    }

    #[test]
    fn jede_regel_ergibt_gueltige_lage() {
        for n in ["XHalfY", "ZMinusHalfX", "YHalfZ", "MinusHalfZ", "HalfY"] {
            let s = Symmetry::parse(n).unwrap();
            let rules = MirrorRules { x: Some(s), y: Some(s), z: Some(s), mirroring_block: None };
            for f in Dir6::ALL {
                for u in Dir6::ALL {
                    let o = Orientation { forward: f, up: u };
                    if !o.is_valid() {
                        continue;
                    }
                    for axis in 0..3 {
                        assert!(mirror_orientation(o, axis, &rules).0.is_valid());
                    }
                }
            }
        }
    }
}
