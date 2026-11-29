//! Welche Blockseite ist dicht? Nachbildung von `MyCubeBlockDefinition.InitPressurization` und
//! `MyGridGasSystem.IsAirtightBlock` (Sandbox.Game.dll), Fundstellen in docs/analyse/luftdicht-quellen.md.
//!
//! - `IsAirTight` gesetzt → gilt für alle Seiten.
//! - Sonst je Zelle am Blockrand und je Richtung: Ein Montagepunkt mit dieser Normale, der die Zellfläche in
//!   Wand-Koordinaten abdeckt (Toleranz 0,05), macht sie dicht: `PressurizedWhenOpen` → immer (1),
//!   sonst `PressurizedWhenClosed` → nur bei geschlossener Tür (2). Erster passender Montagepunkt gilt.

use crate::defs::BlockDef;

/// Richtungen in Blockachsen: +X, −X, +Y, −Y, +Z, −Z
pub const DIRS: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

/// Wandmatrizen `m_mountPointTransforms` (Zeilen, `CreateFromDir(a, b) · CreateScale(s)`) und
/// Versätze `m_mountPointWallOffsets` aus `MyCubeBlockDefinition..cctor`; Wand = `BlockSideEnum`.
pub(crate) const WALL_T: [[[f32; 3]; 3]; 6] = [
    [[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]],
    [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0]],
    [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
    [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]],
];
pub(crate) const WALL_OFFSET: [[f32; 3]; 6] = [[1.0, 0.0, 1.0], [0.0, 1.0, 1.0], [1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]];

/// Normale einer Wand: `Vector3I.Forward` (0, 0, −1) durch die Wandmatrix
pub(crate) fn wall_normal(w: usize) -> [i32; 3] {
    let m = WALL_T[w];
    [0, 1, 2].map(|j| (-m[2][j]).round() as i32)
}

/// `UntransformMountPointPosition`: Block → Wand-Koordinaten (Matrix orthogonal, Inverse = Transponierte)
fn untransform(p: [f32; 3], w: usize, size: [i32; 3]) -> [f32; 3] {
    let o = WALL_OFFSET[w];
    let q = [p[0] - o[0] * size[0] as f32, p[1] - o[1] * size[1] as f32, p[2] - o[2] * size[2] as f32];
    let m = WALL_T[w];
    [0, 1, 2].map(|k| q[0] * m[k][0] + q[1] * m[k][1] + q[2] * m[k][2])
}

/// Zustand einer Blockseite
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seal {
    Open,
    Always,
    /// nur bei geschlossener Tür
    WhenClosed,
}

/// Dichtheit aller Zellseiten eines Blocks: Index `((x · sy + y) · sz + z) · 6 + Richtung`.
pub struct SealMap {
    pub size: [i32; 3],
    pub whole: Option<bool>,
    marks: Vec<Seal>,
    /// Normalen aller Montagepunkte (für `IsDoorAirtight`)
    pub mount_normals: Vec<[i32; 3]>,
}

impl SealMap {
    pub fn new(def: &BlockDef) -> Self {
        let size = def.size.unwrap_or([1, 1, 1]).map(|s| s.max(1));
        let n = (size[0] * size[1] * size[2]) as usize;
        let mut marks = vec![Seal::Open; n * 6];
        if def.is_airtight.is_none() {
            for x in 0..size[0] {
                for y in 0..size[1] {
                    for z in 0..size[2] {
                        let cell = [x, y, z];
                        for (di, d) in DIRS.iter().enumerate() {
                            // nur Seiten am Blockrand
                            let edge = (0..3).all(|k| d[k] == 0 || (d[k] < 0 && cell[k] == 0) || (d[k] > 0 && cell[k] == size[k] - 1));
                            if !edge {
                                continue;
                            }
                            let lo = [x as f32, y as f32, z as f32];
                            let hi = [lo[0] + 1.0, lo[1] + 1.0, lo[2] + 1.0];
                            for mp in &def.mount_points {
                                let w = mp.side as usize;
                                if wall_normal(w) != *d {
                                    continue;
                                }
                                let (a, b) = (untransform(lo, w, size), untransform(hi, w, size));
                                let (cmin, cmax) = ([a[0].min(b[0]), a[1].min(b[1])], [a[0].max(b[0]), a[1].max(b[1])]);
                                let mmin = [mp.start[0].min(mp.end[0]) + 0.001, mp.start[1].min(mp.end[1]) + 0.001];
                                let mmax = [mp.start[0].max(mp.end[0]) - 0.001, mp.start[1].max(mp.end[1]) - 0.001];
                                let covers = (0..2).all(|k| mmin[k] - 0.05 <= cmin[k] && mmax[k] + 0.05 > cmax[k]);
                                if covers {
                                    let i = (((x * size[1] + y) * size[2] + z) as usize) * 6 + di;
                                    marks[i] = if mp.pressurized_when_open {
                                        Seal::Always
                                    } else if mp.pressurized_when_closed {
                                        Seal::WhenClosed
                                    } else {
                                        Seal::Open
                                    };
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
        let mount_normals = def.mount_points.iter().map(|m| wall_normal(m.side as usize)).collect();
        Self { size, whole: def.is_airtight, marks, mount_normals }
    }

    /// Dichtheit der Seite `dir` (Index in `DIRS`, Blockachsen) der Blockzelle `cell`.
    pub fn get(&self, cell: [i32; 3], dir: usize) -> Seal {
        if let Some(w) = self.whole {
            return if w { Seal::Always } else { Seal::Open };
        }
        let s = self.size;
        if (0..3).any(|k| cell[k] < 0 || cell[k] >= s[k]) {
            return Seal::Open;
        }
        self.marks[(((cell[0] * s[1] + cell[1]) * s[2] + cell[2]) as usize) * 6 + dir]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wandnormalen_wie_blockseiten() {
        // BlockSideEnum: Right, Top, Front, Left, Bottom, Back
        assert_eq!([0, 1, 2, 3, 4, 5].map(wall_normal), [[1, 0, 0], [0, 1, 0], [0, 0, -1], [-1, 0, 0], [0, -1, 0], [0, 0, 1]]);
        // Vorderseite: Wandpunkt (x, y) liegt bei Block (Breite − x, y, 0)
        let p = untransform([3.0, 1.0, 0.0], 2, [4, 2, 1]);
        assert!((p[0] - 1.0).abs() < 1e-6 && (p[1] - 1.0).abs() < 1e-6 && p[2].abs() < 1e-6);
    }
}
