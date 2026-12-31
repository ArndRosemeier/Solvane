//! What a character has charted of a world: the land seen (cells of a grid
//! over the map's bounds) and the named places found. It fills the world map
//! and the minimap in (`systems/MAP.md`); a new character starts with none of
//! it and sees only what every citizen knows (`knowledge.json`).
//!
//! Saved in the character's file as run lengths (a walked land is a few
//! long runs), so a whole continent charted stays a few kilobytes.

use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, BTreeSet}, sync::Arc};

mod dungeon;
pub use dungeon::DungeonChart;

/// One world's chart: a grid of cells, each seen or not, and places found.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chart {
    /// The world map it belongs to ("veridia"); empty for none yet.
    #[serde(default)]
    pub map: String,
    /// Size of a cell, metres.
    #[serde(default)]
    pub cell_m: f32,
    /// West and north edge of the grid (map frame x, z).
    #[serde(default)]
    pub origin: [f32; 2],
    #[serde(default)]
    pub cols: u32,
    #[serde(default)]
    pub rows: u32,
    /// Seen cells, row by row, as alternating run lengths starting with
    /// unseen ("12 4 300 ..."): written and read by [`Chart::to_save`] /
    /// [`Chart::from_save`]; the live bits are in `bits`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub runs: String,
    /// Map place ids found (`map.json` places).
    #[serde(default)]
    pub places: BTreeSet<String>,
    // Mutate only via Chart::remember_dungeon. Personal even when the party shares land.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    dungeons: BTreeMap<String, Arc<DungeonChart>>,
    #[serde(skip)]
    bits: Vec<u64>,
}

impl Chart {
    pub fn dungeon(&self, id: &str) -> Arc<DungeonChart> {
        self.dungeons.get(id).cloned().unwrap_or_default()
    }

    /// The map worker has one survey in flight, based on the last completed one.
    pub fn remember_dungeon(&mut self, id: &str, chart: Arc<DungeonChart>) {
        self.dungeons.insert(id.to_owned(), chart);
    }

    /// An empty chart of `map` over `bounds` (min x, min z, max x, max z).
    pub fn new(map: &str, bounds: [f32; 4], cell_m: f32) -> Chart {
        let cell_m = cell_m.max(1.0);
        let cols = ((bounds[2] - bounds[0]) / cell_m).ceil().max(1.0) as u32;
        let rows = ((bounds[3] - bounds[1]) / cell_m).ceil().max(1.0) as u32;
        Chart {
            map: map.into(),
            cell_m,
            origin: [bounds[0], bounds[1]],
            cols,
            rows,
            runs: String::new(),
            places: BTreeSet::new(),
            dungeons: BTreeMap::new(),
            bits: vec![0; (cols as usize * rows as usize).div_ceil(64)],
        }
    }

    /// The chart as saved, read back into this one's grid (`self` is a new
    /// chart of the same map). A saved chart of another map or grid is
    /// redrawn onto this grid cell by cell, so a change of cell size or
    /// bounds keeps what was seen.
    pub fn merge_saved(&mut self, saved: &Chart) {
        if saved.map != self.map || saved.cols == 0 {
            return;
        }
        self.places.extend(saved.places.iter().cloned());
        self.dungeons.clone_from(&saved.dungeons);
        let same = saved.cols == self.cols
            && saved.rows == self.rows
            && saved.cell_m == self.cell_m
            && saved.origin == self.origin;
        let mut k = 0usize;
        let mut seen = false;
        let n = saved.cols as usize * saved.rows as usize;
        for run in saved.runs.split_ascii_whitespace() {
            let Ok(len) = run.parse::<usize>() else {
                return;
            };
            if seen {
                for i in k..(k + len).min(n) {
                    if same {
                        self.set_index(i);
                    } else {
                        let (c, r) = (i % saved.cols as usize, i / saved.cols as usize);
                        let x = saved.origin[0] + (c as f32 + 0.5) * saved.cell_m;
                        let z = saved.origin[1] + (r as f32 + 0.5) * saved.cell_m;
                        self.reveal_disc(x, z, saved.cell_m * 0.5);
                    }
                }
            }
            k += len;
            seen = !seen;
        }
    }

    /// This chart ready to be saved (runs written).
    pub fn to_save(&self) -> Chart {
        let mut out = self.clone();
        out.bits = vec![];
        let mut runs = Vec::new();
        let (mut seen, mut len) = (false, 0usize);
        for i in 0..self.cells() {
            if self.get_index(i) == seen {
                len += 1;
            } else {
                runs.push(len.to_string());
                seen = !seen;
                len = 1;
            }
        }
        if len > 0 {
            runs.push(len.to_string());
        }
        out.runs = runs.join(" ");
        out
    }

    pub fn cells(&self) -> usize {
        self.cols as usize * self.rows as usize
    }

    fn get_index(&self, i: usize) -> bool {
        self.bits
            .get(i / 64)
            .is_some_and(|w| w >> (i % 64) & 1 == 1)
    }

    fn set_index(&mut self, i: usize) -> bool {
        let Some(w) = self.bits.get_mut(i / 64) else {
            return false;
        };
        let was = *w >> (i % 64) & 1 == 1;
        *w |= 1 << (i % 64);
        !was
    }

    /// Whether cell (col, row) has been seen.
    pub fn seen(&self, col: i32, row: i32) -> bool {
        col >= 0
            && row >= 0
            && (col as u32) < self.cols
            && (row as u32) < self.rows
            && self.get_index(row as usize * self.cols as usize + col as usize)
    }

    /// Whether the point (x, z) lies in a seen cell.
    pub fn seen_at(&self, x: f32, z: f32) -> bool {
        let (c, r) = self.cell_of(x, z);
        self.seen(c, r)
    }

    /// The cell holding (x, z) (may be outside the grid).
    pub fn cell_of(&self, x: f32, z: f32) -> (i32, i32) {
        (
            ((x - self.origin[0]) / self.cell_m).floor() as i32,
            ((z - self.origin[1]) / self.cell_m).floor() as i32,
        )
    }

    /// Marks every cell whose middle lies within `radius_m` of (x, z), and
    /// the cell under it. Returns the cells newly seen as (col, row).
    pub fn reveal_disc(&mut self, x: f32, z: f32, radius_m: f32) -> Vec<(i32, i32)> {
        let mut out = vec![];
        if self.cols == 0 {
            return out;
        }
        let r = (radius_m / self.cell_m).ceil() as i32 + 1;
        let (c0, r0) = self.cell_of(x, z);
        let rr = radius_m * radius_m;
        for dr in -r..=r {
            for dc in -r..=r {
                let (c, row) = (c0 + dc, r0 + dr);
                if c < 0 || row < 0 || c as u32 >= self.cols || row as u32 >= self.rows {
                    continue;
                }
                let mx = self.origin[0] + (c as f32 + 0.5) * self.cell_m - x;
                let mz = self.origin[1] + (row as f32 + 0.5) * self.cell_m - z;
                if (mx * mx + mz * mz > rr) && !(dc == 0 && dr == 0) {
                    continue;
                }
                if self.set_index(row as usize * self.cols as usize + c as usize) {
                    out.push((c, row));
                }
            }
        }
        out
    }

    /// Marks every cell seen (the cheat menu's "Reveal the map").
    pub fn reveal_all(&mut self) {
        let n = self.cols as usize * self.rows as usize;
        for i in 0..n {
            self.set_index(i);
        }
    }

    /// How many cells are seen.
    pub fn seen_count(&self) -> usize {
        self.bits.iter().map(|w| w.count_ones() as usize).sum()
    }

    /// Everything `other` has seen and found, added to this chart (a party
    /// shares what it charts). Returns whether anything was new.
    pub fn absorb(&mut self, other: &Chart) -> bool {
        if other.map != self.map || other.bits.len() != self.bits.len() {
            return false;
        }
        let mut new = false;
        for (a, b) in self.bits.iter_mut().zip(&other.bits) {
            new |= *b & !*a != 0;
            *a |= *b;
        }
        for p in &other.places {
            new |= self.places.insert(p.clone());
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chart_saves_and_loads_what_was_seen() {
        let mut c = Chart::new("veridia", [-100.0, -100.0, 100.0, 60.0], 16.0);
        assert_eq!((c.cols, c.rows), (13, 10));
        let new = c.reveal_disc(0.0, 0.0, 40.0);
        assert!(new.len() > 10);
        assert!(c.reveal_disc(0.0, 0.0, 40.0).is_empty(), "seen once");
        c.places.insert("oakhaven".into());
        let saved = c.to_save();
        let text = serde_json::to_string(&saved).unwrap();
        let back: Chart = serde_json::from_str(&text).unwrap();
        let mut fresh = Chart::new("veridia", [-100.0, -100.0, 100.0, 60.0], 16.0);
        fresh.merge_saved(&back);
        assert_eq!(fresh.seen_count(), c.seen_count());
        assert!(fresh.seen_at(0.0, 0.0) && !fresh.seen_at(90.0, 50.0));
        assert!(fresh.places.contains("oakhaven"));
        // A new grid keeps what was seen.
        let mut finer = Chart::new("veridia", [-100.0, -100.0, 100.0, 60.0], 8.0);
        finer.merge_saved(&back);
        assert!(finer.seen_at(0.0, 0.0) && !finer.seen_at(90.0, 50.0));
        // Another world's chart is not mixed in.
        let mut other = Chart::new("aurum", [-100.0, -100.0, 100.0, 60.0], 16.0);
        other.merge_saved(&back);
        assert_eq!(other.seen_count(), 0);
    }

    #[test]
    fn a_party_shares_its_chart() {
        let b = [0.0, 0.0, 320.0, 320.0];
        let (mut a, mut c) = (Chart::new("v", b, 16.0), Chart::new("v", b, 16.0));
        a.reveal_disc(50.0, 50.0, 30.0);
        c.reveal_disc(250.0, 250.0, 30.0);
        c.places.insert("x".into());
        assert!(a.absorb(&c));
        assert!(a.seen_at(250.0, 250.0) && a.places.contains("x"));
        assert!(!a.absorb(&c), "nothing new the second time");
    }

    #[test]
    fn an_old_save_without_a_chart_loads() {
        let c: Chart = serde_json::from_str("{}").unwrap();
        assert_eq!(c.cols, 0);
        let mut fresh = Chart::new("veridia", [0.0, 0.0, 100.0, 100.0], 16.0);
        fresh.merge_saved(&c);
        assert_eq!(fresh.seen_count(), 0);
    }
}
