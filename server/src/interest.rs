//! Who sees what: each player gets only the units within their own circle,
//! near ones often and far ones seldom. The circle moves with the player;
//! the world is never cut into regions, so nothing is handed over at a
//! border and no unit belongs to a piece of the map.

use std::collections::HashMap;

/// How far a player sees and how often each band is sent (`data/session.json`
/// `net` will hold these; see SOLVANE_CHANGES.md).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rates {
    /// Within this, metres: sent `near_hz` times a second.
    pub near_m: f32,
    /// Within this (beyond `near_m`), metres: sent `far_hz` times a second.
    /// Farther units are not sent at all.
    pub far_m: f32,
    pub near_hz: f32,
    pub far_hz: f32,
    /// Leaving the circle only this much beyond `far_m` drops a unit, metres,
    /// so one walking along the edge does not come and go every tick.
    pub keep_m: f32,
}

impl Default for Rates {
    fn default() -> Self {
        Rates {
            near_m: 120.0,
            far_m: 400.0,
            near_hz: 5.0,
            far_hz: 2.0,
            keep_m: 20.0,
        }
    }
}

/// How often a unit is sent to one player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Band {
    Near,
    Far,
}

impl Rates {
    /// The band of a unit `d` metres from the player; `seen`: it is already
    /// in the player's view (it stays to `far_m + keep_m`).
    pub fn band(&self, d: f32, seen: bool) -> Option<Band> {
        if d <= self.near_m {
            Some(Band::Near)
        } else if d <= self.far_m || (seen && d <= self.far_m + self.keep_m) {
            Some(Band::Far)
        } else {
            None
        }
    }

    /// Seconds between two sends of a band.
    pub fn period(&self, band: Band) -> f64 {
        let hz = match band {
            Band::Near => self.near_hz,
            Band::Far => self.far_hz,
        };
        1.0 / f64::from(hz.max(0.01))
    }
}

/// Distance across the ground (height ignored: a unit on a bridge above is still near).
pub fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// Points sorted into square cells, to find those within a circle without
/// looking at every one. Built anew each tick (cheap: one pass).
#[derive(Debug, Default)]
pub struct Grid {
    cell_m: f32,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

impl Grid {
    /// `points[i]` is found as `i`.
    pub fn new(cell_m: f32, points: impl Iterator<Item = [f32; 3]>) -> Self {
        let mut g = Grid {
            cell_m,
            cells: HashMap::new(),
        };
        for (i, p) in points.enumerate() {
            g.cells.entry(g.key(p[0], p[2])).or_default().push(i as u32);
        }
        g
    }

    fn key(&self, x: f32, z: f32) -> (i32, i32) {
        (
            (x / self.cell_m).floor() as i32,
            (z / self.cell_m).floor() as i32,
        )
    }

    /// Every point whose cell touches the circle (the caller measures the exact distance).
    pub fn around(&self, at: [f32; 3], radius: f32, mut f: impl FnMut(u32)) {
        let (x0, z0) = self.key(at[0] - radius, at[2] - radius);
        let (x1, z1) = self.key(at[0] + radius, at[2] + radius);
        for cx in x0..=x1 {
            for cz in z0..=z1 {
                if let Some(v) = self.cells.get(&(cx, cz)) {
                    v.iter().for_each(|&i| f(i));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_follow_distance_and_a_seen_unit_keeps_a_margin() {
        let r = Rates::default();
        assert_eq!(r.band(50.0, false), Some(Band::Near));
        assert_eq!(r.band(300.0, false), Some(Band::Far));
        assert_eq!(r.band(410.0, false), None);
        assert_eq!(r.band(410.0, true), Some(Band::Far));
        assert_eq!(r.band(430.0, true), None);
        assert!((r.period(Band::Near) - 0.2).abs() < 1e-9);
    }

    #[test]
    fn the_grid_finds_every_point_in_the_circle() {
        let pts: Vec<[f32; 3]> = (0..400)
            .map(|i| {
                [
                    (i % 20) as f32 * 37.0 - 300.0,
                    0.0,
                    (i / 20) as f32 * 41.0 - 300.0,
                ]
            })
            .collect();
        let g = Grid::new(64.0, pts.iter().copied());
        let at = [12.0, 0.0, -30.0];
        let mut found = vec![];
        g.around(at, 150.0, |i| {
            if flat(pts[i as usize], at) <= 150.0 {
                found.push(i)
            }
        });
        found.sort();
        let all: Vec<u32> = (0..400u32)
            .filter(|&i| flat(pts[i as usize], at) <= 150.0)
            .collect();
        assert_eq!(found, all);
    }
}
