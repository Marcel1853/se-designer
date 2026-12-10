//! Lose Teile (Phase 46): Stücke eines Grids, die über Montagepunkte nicht am Rest hängen. Das Spiel trennt sie ab,
//! sobald im Grid ein Block entfernt wird (`MyDisconnectHelper`, Fundstelle in docs/analyse/montagepunkte-quellen.md).
use super::mounts::blocks_connect;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use std::collections::HashSet;

const SIDES: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

impl Blueprint {
    /// Zahl der zusammenhängenden Stücke eines Grids (Verbindung über Montagepunkte wie im Spiel)
    pub fn parts_of(&self, cat: &Catalog, grid: usize) -> usize {
        let Some(g) = self.grids.get(grid) else { return 0 };
        let n = g.blocks.len();
        if n < 2 {
            return n;
        }
        let cells = self.occupancy(cat, grid, &HashSet::new());
        let mut parent: Vec<usize> = (0..n).collect();
        let mut no_link: HashSet<(usize, usize)> = HashSet::new();
        for (c, &i) in &cells {
            for d in SIDES {
                let Some(&j) = cells.get(&[c[0] + d[0], c[1] + d[1], c[2] + d[2]]) else { continue };
                if j == i {
                    continue;
                }
                let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                if ri == rj || no_link.contains(&(i.min(j), i.max(j))) {
                    continue;
                }
                if blocks_connect(cat, &g.blocks[i], &g.blocks[j]) {
                    parent[ri] = rj;
                } else {
                    no_link.insert((i.min(j), i.max(j)));
                }
            }
        }
        (0..n).filter(|&i| find(&mut parent, i) == i).count()
    }

    /// Lose Teile aller Grids: je Grid die Stücke neben dem ersten
    pub fn loose_parts(&self, cat: &Catalog) -> usize {
        (0..self.grids.len()).map(|g| self.parts_of(cat, g).saturating_sub(1)).sum()
    }
}
