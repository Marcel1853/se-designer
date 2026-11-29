//! Blockausrichtung: die 24 Kombinationen aus Forward und Up.
//!
//! Spielcode (VRage.Math): `Base6Directions.Direction` Forward=0, Backward=1, Left=2, Right=3, Up=4,
//! Down=5; Vektoren wie in XNA (Forward = −Z, Up = +Y, Right = +X). `MyBlockOrientation.GetMatrix`
//! → `Matrix.CreateWorld(0, forward, up)`: lokales +X → rechts = vorne × oben, +Y → oben, +Z → hinten.
//! Ohne `<BlockOrientation>` gilt Forward/Up (`SerializableBlockOrientation.Identity`).

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, serde::Deserialize)]
pub enum Dir6 {
    Forward,
    Backward,
    Left,
    Right,
    Up,
    Down,
}

impl Dir6 {
    pub const ALL: [Dir6; 6] = [Dir6::Forward, Dir6::Backward, Dir6::Left, Dir6::Right, Dir6::Up, Dir6::Down];

    pub fn name(self) -> &'static str {
        match self {
            Self::Forward => "Forward",
            Self::Backward => "Backward",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Up => "Up",
            Self::Down => "Down",
        }
    }

    pub fn from_vector(v: [i32; 3]) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.vector() == v)
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s.trim() {
            "Forward" => Self::Forward,
            "Backward" => Self::Backward,
            "Left" => Self::Left,
            "Right" => Self::Right,
            "Up" => Self::Up,
            "Down" => Self::Down,
            _ => return None,
        })
    }

    pub fn vector(self) -> [i32; 3] {
        match self {
            Self::Forward => [0, 0, -1],
            Self::Backward => [0, 0, 1],
            Self::Left => [-1, 0, 0],
            Self::Right => [1, 0, 0],
            Self::Up => [0, 1, 0],
            Self::Down => [0, -1, 0],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, serde::Deserialize)]
pub struct Orientation {
    pub forward: Dir6,
    pub up: Dir6,
}

impl Default for Orientation {
    fn default() -> Self {
        Self { forward: Dir6::Forward, up: Dir6::Up }
    }
}

/// Ganzzahlige Drehmatrix (nur 90°-Schritte), gespeichert als Spalten: Bild von +X, +Y, +Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, serde::Deserialize)]
pub struct Mat3(pub [[i32; 3]; 3]);

impl Mat3 {
    pub const IDENTITY: Mat3 = Mat3([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);

    /// Drehung um eine Achse (0 = X, 1 = Y, 2 = Z) um `quarter` × 90° gegen den Uhrzeigersinn
    /// (rechtshändig; wie `Matrix.CreateRotationX/Y/Z` im Spiel).
    pub fn rotation(axis: usize, quarter: i32) -> Mat3 {
        let q = quarter.rem_euclid(4);
        let (c, s) = [(1, 0), (0, 1), (-1, 0), (0, -1)][q as usize];
        let cols = match axis {
            0 => [[1, 0, 0], [0, c, s], [0, -s, c]],
            1 => [[c, 0, -s], [0, 1, 0], [s, 0, c]],
            _ => [[c, s, 0], [-s, c, 0], [0, 0, 1]],
        };
        Mat3(cols)
    }

    pub fn apply(&self, v: [i32; 3]) -> [i32; 3] {
        let [x, y, z] = self.0;
        [
            v[0] * x[0] + v[1] * y[0] + v[2] * z[0],
            v[0] * x[1] + v[1] * y[1] + v[2] * z[1],
            v[0] * x[2] + v[1] * y[2] + v[2] * z[2],
        ]
    }

    /// `self · other` (erst `other`, dann `self`).
    pub fn mul(&self, other: &Mat3) -> Mat3 {
        Mat3(other.0.map(|col| self.apply(col)))
    }

    pub fn is_rotation(&self) -> bool {
        let [x, y, z] = self.0;
        let unit = |v: [i32; 3]| v.iter().map(|c| c.abs()).sum::<i32>() == 1;
        unit(x) && unit(y) && unit(z) && cross(x, y) == z
    }
}

fn cross(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

impl Orientation {
    /// Gültig, wenn Forward und Up senkrecht aufeinander stehen.
    pub fn is_valid(&self) -> bool {
        let f = self.forward.vector();
        let u = self.up.vector();
        f[0] * u[0] + f[1] * u[1] + f[2] * u[2] == 0
    }

    /// Spalten der Drehmatrix: Bild von lokal +X, +Y, +Z.
    pub fn basis(&self) -> [[i32; 3]; 3] {
        let f = self.forward.vector();
        let u = self.up.vector();
        let right = cross(f, u);
        let back = [-f[0], -f[1], -f[2]];
        [right, u, back]
    }

    pub fn matrix(&self) -> Mat3 {
        Mat3(self.basis())
    }

    /// Ausrichtung aus einer Drehmatrix (Spalten: Bild von lokal +X, +Y, +Z).
    pub fn from_matrix(m: &Mat3) -> Option<Self> {
        let up = Dir6::from_vector(m.0[1])?;
        let back = m.0[2];
        let forward = Dir6::from_vector([-back[0], -back[1], -back[2]])?;
        let o = Self { forward, up };
        (o.is_valid() && o.matrix() == *m).then_some(o)
    }

    /// Lokalen Vektor in Grid-Achsen drehen.
    pub fn rotate(&self, v: [i32; 3]) -> [i32; 3] {
        let [x, y, z] = self.basis();
        [
            v[0] * x[0] + v[1] * y[0] + v[2] * z[0],
            v[0] * x[1] + v[1] * y[1] + v[2] * z[1],
            v[0] * x[2] + v[1] * y[2] + v[2] * z[2],
        ]
    }

    /// Zelle, die das Spiel als „Position“ des Blocks führt (z. B. in Gruppen). Spielcode
    /// `MySlimBlock.ComputePositionInGrid`: Min + R·Center, auf Achsen mit negativem R·(Größe−1) plus |…|.
    /// `center` fehlt in der Definition → (Größe − 1) / 2 (`MyCubeBlockDefinition.Init`).
    pub fn position_in_grid(&self, min: [i32; 3], size: [i32; 3], center: Option<[i32; 3]>) -> [i32; 3] {
        let c = center.unwrap_or([(size[0] - 1) / 2, (size[1] - 1) / 2, (size[2] - 1) / 2]);
        let rs = self.rotate([size[0] - 1, size[1] - 1, size[2] - 1]);
        let rc = self.rotate(c);
        std::array::from_fn(|k| min[k] + rc[k] + if rs[k] < 0 { -rs[k] } else { 0 })
    }

    /// Blockgröße (Zellen) in Grid-Achsen.
    pub fn rotated_size(&self, size: [i32; 3]) -> [i32; 3] {
        self.rotate(size).map(i32::abs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alle_24_ausrichtungen() {
        let dirs = [Dir6::Forward, Dir6::Backward, Dir6::Left, Dir6::Right, Dir6::Up, Dir6::Down];
        let valid: Vec<_> = dirs
            .iter()
            .flat_map(|&f| dirs.iter().map(move |&u| Orientation { forward: f, up: u }))
            .filter(|o| o.is_valid())
            .collect();
        assert_eq!(valid.len(), 24);
        for o in valid {
            // Die Drehung muss die Länge erhalten und rechtshändig sein
            let [x, y, z] = o.basis();
            assert_eq!(cross(x, y), z, "{o:?}");
        }
    }

    #[test]
    fn drehmatrizen() {
        // +X um Y um 90° gedreht → −Z (rechtshändig)
        assert_eq!(Mat3::rotation(1, 1).apply([1, 0, 0]), [0, 0, -1]);
        assert_eq!(Mat3::rotation(2, 1).apply([1, 0, 0]), [0, 1, 0]);
        assert_eq!(Mat3::rotation(0, 1).apply([0, 1, 0]), [0, 0, 1]);
        for axis in 0..3 {
            for q in 0..4 {
                let r = Mat3::rotation(axis, q);
                assert!(r.is_rotation());
                assert_eq!(r.mul(&Mat3::rotation(axis, -q)), Mat3::IDENTITY);
            }
        }
        for f in Dir6::ALL {
            for u in Dir6::ALL {
                let o = Orientation { forward: f, up: u };
                if o.is_valid() {
                    assert_eq!(Orientation::from_matrix(&o.matrix()), Some(o));
                }
            }
        }
    }

    #[test]
    fn standard_und_drehung() {
        let id = Orientation::default();
        assert_eq!(id.rotated_size([1, 2, 3]), [1, 2, 3]);
        // Vorne zeigt nach oben: lokale Z-Achse (hinten) liegt dann auf der Y-Achse
        let o = Orientation { forward: Dir6::Up, up: Dir6::Backward };
        assert_eq!(o.rotated_size([1, 2, 3]), [1, 3, 2]);
    }
}
