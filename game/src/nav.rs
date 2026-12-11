//! Where feet can go on an area: a grid of the ground blocked by the solid
//! pieces (field walls, ruins, the aqueduct's piers), with paths around
//! them. Mobs chase and walk home along it; the demo bot plans its walk
//! with it.
//!
//! Engine-free, built from the same pieces `land::spawn_pieces` makes solid
//! (boxes, cylinders and low arches), so it agrees with what the player
//! bumps into there. Trees and rocks are not on it (the scattered ones
//! stream in with their tiles): they are Engine solids, and a body slides
//! round them step by step (`land::walk_body`).

use solvane_areas::data::PartShape;
use solvane_areas::{Area, Piece};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Grid cell, metres.
pub const CELL_M: f32 = 0.5;

pub struct WalkMap {
    min: [f32; 2],
    nx: usize,
    nz: usize,
    blocked: Vec<bool>,
}

impl WalkMap {
    /// The walk map of `area` within `[x0, z0, x1, z1]`, pieces grown by
    /// `radius_m` (the walker's half width).
    pub fn from_area(area: &Area, rect: [f32; 4], radius_m: f32) -> Self {
        let nx = ((rect[2] - rect[0]) / CELL_M).ceil().max(1.0) as usize;
        let nz = ((rect[3] - rect[1]) / CELL_M).ceil().max(1.0) as usize;
        let mut m = WalkMap {
            min: [rect[0], rect[1]],
            nx,
            nz,
            blocked: vec![false; nx * nz],
        };
        for p in area.all_pieces() {
            let Some(def) = area.parts.parts.get(&p.part) else {
                continue;
            };
            if matches!(def.shape, PartShape::Tree | PartShape::Rock) {
                continue;
            }
            // Arches high on piers leave the ground under them free.
            if def.shape == PartShape::Arch && p.pos[1] > area.height(p.pos[0], p.pos[2]) + 1.8 {
                continue;
            }
            m.block_piece(p, def.size, radius_m);
        }
        m
    }

    /// An open map (tests).
    pub fn open(rect: [f32; 4]) -> Self {
        let nx = ((rect[2] - rect[0]) / CELL_M).ceil().max(1.0) as usize;
        let nz = ((rect[3] - rect[1]) / CELL_M).ceil().max(1.0) as usize;
        WalkMap {
            min: [rect[0], rect[1]],
            nx,
            nz,
            blocked: vec![false; nx * nz],
        }
    }

    /// Blocks a box of `half` (x, z) extents at `at`, turned by Engine `yaw_deg`.
    pub fn block_box(&mut self, at: [f32; 2], half: [f32; 2], yaw_deg: f32) {
        let (s, c) = yaw_deg.to_radians().sin_cos();
        let r = half[0].hypot(half[1]);
        let (i0, j0) = self.cell(at[0] - r, at[1] - r);
        let (i1, j1) = self.cell(at[0] + r, at[1] + r);
        for j in j0..=j1 {
            for i in i0..=i1 {
                let (x, z) = self.centre(i, j);
                let (dx, dz) = (x - at[0], z - at[1]);
                // Into the box's own frame (the inverse of Engine's yaw).
                let lx = dx * c - dz * s;
                let lz = dx * s + dz * c;
                if lx.abs() <= half[0] && lz.abs() <= half[1] {
                    self.blocked[j * self.nx + i] = true;
                }
            }
        }
    }

    fn block_piece(&mut self, p: &Piece, size: [f32; 3], grow: f32) {
        let s = [
            size[0] * p.scale[0],
            size[1] * p.scale[1],
            size[2] * p.scale[2],
        ];
        // A piece lying on its side shows its height along x.
        let (w, d) = if p.roll_deg.abs() > 45.0 {
            (s[1], s[2])
        } else {
            (s[0], s[2])
        };
        self.block_box(
            [p.pos[0], p.pos[2]],
            [w * 0.5 + grow, d * 0.5 + grow],
            p.yaw_deg,
        );
    }

    fn cell(&self, x: f32, z: f32) -> (usize, usize) {
        let i = ((x - self.min[0]) / CELL_M)
            .floor()
            .clamp(0.0, (self.nx - 1) as f32) as usize;
        let j = ((z - self.min[1]) / CELL_M)
            .floor()
            .clamp(0.0, (self.nz - 1) as f32) as usize;
        (i, j)
    }

    fn centre(&self, i: usize, j: usize) -> (f32, f32) {
        (
            self.min[0] + (i as f32 + 0.5) * CELL_M,
            self.min[1] + (j as f32 + 0.5) * CELL_M,
        )
    }

    fn inside(&self, x: f32, z: f32) -> bool {
        x >= self.min[0]
            && z >= self.min[1]
            && x < self.min[0] + self.nx as f32 * CELL_M
            && z < self.min[1] + self.nz as f32 * CELL_M
    }

    /// Opens the cell at (x, z): a place made to be stood on (a camp's
    /// spot beside a post) stays reachable whatever was blocked round it.
    pub fn open_at(&mut self, x: f32, z: f32) {
        if self.inside(x, z) {
            let (i, j) = self.cell(x, z);
            self.blocked[j * self.nx + i] = false;
        }
    }

    /// Is the ground at (x, z) blocked? Outside the map is open.
    pub fn blocked(&self, x: f32, z: f32) -> bool {
        if !self.inside(x, z) {
            return false;
        }
        let (i, j) = self.cell(x, z);
        self.blocked[j * self.nx + i]
    }

    /// Can one walk straight from `a` to `b`?
    pub fn clear(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        let d = (b[0] - a[0]).hypot(b[1] - a[1]);
        let n = (d / (CELL_M * 0.5)).ceil() as usize;
        (1..=n).all(|k| {
            let t = k as f32 / n as f32;
            !self.blocked(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
        })
    }

    /// The nearest open cell centre to (x, z), within 4 m.
    fn open_near(&self, x: f32, z: f32) -> Option<(usize, usize)> {
        let (ci, cj) = self.cell(x, z);
        let r = (4.0 / CELL_M) as i64;
        let mut best = None;
        for dj in -r..=r {
            for di in -r..=r {
                let (i, j) = (ci as i64 + di, cj as i64 + dj);
                if i < 0 || j < 0 || i >= self.nx as i64 || j >= self.nz as i64 {
                    continue;
                }
                let (i, j) = (i as usize, j as usize);
                if self.blocked[j * self.nx + i] {
                    continue;
                }
                let d = di * di + dj * dj;
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, (i, j)));
                }
            }
        }
        best.map(|(_, c)| c)
    }

    /// A walk from `from` to `to` around blocked ground: corner points
    /// after `from`, ending at `to`. Straight when nothing is in the way;
    /// `None` when there is no way within `max_cells` searched.
    pub fn path(&self, from: [f32; 2], to: [f32; 2], max_cells: usize) -> Option<Vec<[f32; 2]>> {
        if self.clear(from, to) {
            return Some(vec![to]);
        }
        let start = self.open_near(from[0], from[1])?;
        let goal = self.open_near(to[0], to[1])?;
        let idx = |(i, j): (usize, usize)| j * self.nx + i;
        let h = |(i, j): (usize, usize)| {
            let (dx, dz) = (
                (i as f32 - goal.0 as f32).abs(),
                (j as f32 - goal.1 as f32).abs(),
            );
            (dx.max(dz) + (std::f32::consts::SQRT_2 - 1.0) * dx.min(dz)) * 10.0
        };
        let mut cost = std::collections::HashMap::new();
        let mut came: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
        let mut open = BinaryHeap::new();
        cost.insert(idx(start), 0u32);
        open.push(Reverse((h(start) as u32, idx(start))));
        let mut seen = 0;
        let mut found = false;
        while let Some(Reverse((_, c))) = open.pop() {
            if c == idx(goal) {
                found = true;
                break;
            }
            seen += 1;
            if seen > max_cells {
                return None;
            }
            let (i, j) = (c % self.nx, c / self.nx);
            let g = cost[&c];
            for (di, dj, step) in [
                (1, 0, 10),
                (-1, 0, 10),
                (0, 1, 10),
                (0, -1, 10),
                (1, 1, 14),
                (1, -1, 14),
                (-1, 1, 14),
                (-1, -1, 14),
            ] {
                let (ni, nj) = (i as i64 + di, j as i64 + dj);
                if ni < 0 || nj < 0 || ni >= self.nx as i64 || nj >= self.nz as i64 {
                    continue;
                }
                let n = (ni as usize, nj as usize);
                let k = idx(n);
                if self.blocked[k] {
                    continue;
                }
                // No cutting corners between two blocked cells.
                if di != 0
                    && dj != 0
                    && (self.blocked[j * self.nx + ni as usize]
                        || self.blocked[nj as usize * self.nx + i])
                {
                    continue;
                }
                let ng = g + step;
                if cost.get(&k).is_none_or(|&old| ng < old) {
                    cost.insert(k, ng);
                    came.insert(k, c);
                    open.push(Reverse((ng + h(n) as u32, k)));
                }
            }
        }
        if !found {
            return None;
        }
        let mut cells = vec![idx(goal)];
        while let Some(&p) = came.get(cells.last().unwrap()) {
            cells.push(p);
        }
        cells.reverse();
        let mut pts: Vec<[f32; 2]> = cells
            .iter()
            .map(|&c| {
                let (x, z) = self.centre(c % self.nx, c / self.nx);
                [x, z]
            })
            .collect();
        if let Some(last) = pts.last_mut() {
            *last = to;
        }
        // Pull the string: keep only the corners.
        let mut out = vec![];
        let mut at = from;
        let mut k = 0;
        while k < pts.len() {
            let mut far = k;
            while far + 1 < pts.len() && self.clear(at, pts[far + 1]) {
                far += 1;
            }
            out.push(pts[far]);
            at = pts[far];
            k = far + 1;
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_goes_around_a_wall() {
        let mut m = WalkMap::open([-20.0, -20.0, 20.0, 20.0]);
        // A wall 20 m long across x = 0, from z = -10 to 10.
        m.block_box([0.0, 0.0], [0.5, 10.0], 0.0);
        assert!(!m.clear([-5.0, 0.0], [5.0, 0.0]));
        let p = m
            .path([-5.0, 0.0], [5.0, 0.0], 50_000)
            .expect("a way round");
        assert_eq!(*p.last().unwrap(), [5.0, 0.0]);
        let mut at = [-5.0, 0.0];
        for q in &p {
            assert!(m.clear(at, *q), "each leg is clear: {at:?} -> {q:?}");
            at = *q;
        }
        assert!(
            p.iter().any(|q| q[1].abs() > 9.9),
            "it goes past an end of the wall: {p:?}"
        );
        // A turned wall blocks along its own length.
        let mut t = WalkMap::open([-20.0, -20.0, 20.0, 20.0]);
        t.block_box([0.0, 0.0], [10.0, 0.5], 90.0);
        assert!(t.blocked(0.0, 8.0) && !t.blocked(8.0, 0.0));
    }

    #[test]
    #[ignore = "slow: 107 ms here, over the 100 ms fast-test limit"]
    fn the_suncoast_walls_block_and_leave_the_road_open() {
        let area = Area::load(&crate::land::areas_dir(), "suncoast_patch").unwrap();
        let m = WalkMap::from_area(&area, [-260.0, -80.0, -60.0, 120.0], 0.4);
        let n = m.blocked.iter().filter(|b| **b).count();
        assert!(n > 100, "walls block some ground: {n} cells");
        let start = area.map.start.as_ref().unwrap().at;
        assert!(!m.blocked(start[0], start[1]), "the start is open");
        let p = m.path(start, [-158.0, 6.0], 200_000);
        assert!(p.is_some(), "the lookout can be reached from the start");
    }
}
