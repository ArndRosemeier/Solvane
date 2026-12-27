//! Valleys under the sea that one enters through a gate of rock
//! (`data/world/<continent>/arches.json`): a winding way of bare sand
//! between beds of broken rock. This is the ground; the game raises the gate
//! and the spires and plants them (`solvane_game::land::seabed::arch`). The
//! picture it follows is `calibration/seabed/concept/views/sea-arch.webp`.

use super::{bedrock, Continent};
use crate::flat::Frame;
use crate::noise::fbm2;
use crate::world::P2;
use crate::AreaError;
use serde::Deserialize;
use solvane_base::ease::smoothstep;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ArchFile {
    #[serde(default, rename = "note")]
    _note: Option<String>,
    arches: Vec<ArchSpec>,
}

/// One entry of `arches.json`; its note says what each field means.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct ArchSpec {
    pub id: String,
    pub at: P2,
    pub yaw_deg: f32,
    pub ahead_m: f32,
    pub back_m: f32,
    pub half_m: f32,
    pub deep_m: f32,
    pub path_m: f32,
    pub rise_m: f32,
    #[serde(default)]
    pub spires: Vec<Spire>,
}

/// A pillar of rock in the valley: metres to the side and ahead of the gate.
#[derive(Debug, Clone, Copy, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Spire {
    pub at: P2,
    pub height_m: f32,
}

impl ArchSpec {
    /// The gate's own frame: x across the way, z along it, inwards.
    pub fn frame(&self) -> Frame<f32> {
        Frame::new(self.at, self.yaw_deg)
    }
}

pub(crate) fn load(path: &Path) -> Result<Vec<ArchSpec>, AreaError> {
    let file: ArchFile = crate::read(path)?;
    for a in &file.arches {
        let reaches = |s: &Spire| s.at[0].abs() < a.half_m && s.at[1] > -a.back_m && s.at[1] < a.ahead_m;
        if !(24.0..80.0).contains(&a.half_m)
            || !(30.0..200.0).contains(&a.ahead_m)
            || !(20.0..100.0).contains(&a.back_m)
            || !(12.5..20.0).contains(&a.deep_m)
            || !(1.5..5.0).contains(&a.path_m)
            || !(0.0..5.0).contains(&a.rise_m)
            || !a.spires.iter().all(|s| reaches(s) && (3.0..=a.deep_m - 2.0).contains(&s.height_m))
        {
            return crate::bad(format!("{}: arch {}: out of bounds", path.display(), a.id));
        }
    }
    Ok(file.arches)
}

/// The way winds this far to either side of the valley's middle, m, but
/// leads straight through the gate, which is this deep before and behind.
const WANDER_M: f32 = 6.5;
const GATE_M: f32 = 11.0;
/// The bed climbs out of the way over this width, m.
const BANK_M: f32 = 4.5;
/// A bed of the rock is this thick.
const BED_M: f32 = 0.8;

/// What such a valley is at a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vale {
    /// How much of it lies here, 0 at its edge to 1.
    pub share: f32,
    /// How much of the sandy way it is, 1 in its middle.
    pub path: f32,
    /// Metres from the middle of the way.
    pub off: f32,
    /// Metres ahead of the gate, below zero before it.
    pub ahead: f32,
}

#[derive(engine_shelf::Keep)]
pub(super) struct Arch {
    spec: ArchSpec,
    seed: u64,
    bbox: [f32; 4],
}

impl Arch {
    fn new(spec: ArchSpec, seed: u64) -> Self {
        let r = spec.ahead_m.max(spec.back_m) + spec.half_m;
        let [x, z] = spec.at;
        let seed = seed ^ 0xA2_C4 ^ ((x as i64 as u64) << 20) ^ z as i64 as u64;
        Self { bbox: [x - r, z - r, x + r, z + r], spec, seed }
    }

    /// How far outside the valley's plain box a point lies, m; inside it is
    /// below zero.
    fn outside(&self, x: f32, z: f32) -> f32 {
        let [side, ahead] = self.spec.frame().to_own([x, z]);
        (side.abs() - self.spec.half_m).max(ahead - self.spec.ahead_m).max(-self.spec.back_m - ahead)
    }

    /// Where the middle of the way lies, m to the side of the valley's.
    fn wander(&self, ahead: f32) -> f32 {
        let free = smoothstep(GATE_M, GATE_M + 16.0, ahead.abs());
        free * WANDER_M * ((ahead * 0.085).sin() * 0.75 + (ahead * 0.21 + 1.0).sin() * 0.25)
    }

    fn at(&self, x: f32, z: f32) -> Option<Vale> {
        if !super::in_box(&self.bbox, x, z) {
            return None;
        }
        let [side, ahead] = self.spec.frame().to_own([x, z]);
        let ragged = 9.0 * fbm2(self.seed ^ 3, x / 15.0, z / 15.0, 2);
        let share = 1.0 - smoothstep(-9.0, 0.0, self.outside(x, z) + ragged);
        let off = (side - self.wander(ahead)).abs();
        let half = self.spec.path_m;
        (share > 0.0).then(|| Vale { share, path: 1.0 - smoothstep(half, half + BANK_M, off), off, ahead })
    }

    /// Its floor on the bed `h` of a sea at `sea`.
    fn raise(&self, h: f32, x: f32, z: f32, sea: f32) -> f32 {
        let Some(v) = self.at(x, z) else { return h };
        // Flat beds with broken edges, and pockets of sand between them. In
        // the gate itself the rock's own feet do that.
        let n = 1.2 * bedrock::plane(self.seed ^ 5, x / 7.9, z / 6.7) + 0.6 * bedrock::plane(self.seed ^ 6, x / 3.5, z / 3.1);
        let open = smoothstep(4.0, GATE_M, v.ahead.abs());
        let up = self.spec.rise_m * (0.25 + 0.75 * open) * smoothstep(-0.25, 0.5, n + 0.012 * v.off);
        let beds = up / BED_M;
        let rock = BED_M * (beds.floor() + smoothstep(0.55, 1.0, beds.fract()));
        let floor = sea - self.spec.deep_m;
        // Level where the way runs; the sides keep some of the sea's slope.
        let level = floor + (h - floor) * 0.3 * (1.0 - v.path);
        h + v.share * (level + rock * (1.0 - v.path) - h)
    }
}

/// The light file's name for the blue water of such a valley, and how far
/// past its edge it fades into the region's own.
pub const ARCH_WATER: &str = "sea_arches";
const BLUE_M: f32 = 50.0;

impl Continent {
    /// The blue water of a valley behind a gate, by its share.
    pub(super) fn arch_water(&self, x: f32, z: f32) -> Option<(&'static str, f32)> {
        let off = self.arches.iter().map(|a| a.outside(x, z)).fold(f32::MAX, f32::min);
        let share = 1.0 - smoothstep(0.0, BLUE_M, off);
        (share > 0.01).then_some((ARCH_WATER, share))
    }

    pub(super) fn raise_arches(&mut self) {
        self.arches = self.map.arches().iter().map(|a| Arch::new(a.clone(), self.map.seed)).collect();
    }

    pub(super) fn arches_raise(&self, h: f32, x: f32, z: f32) -> f32 {
        self.arches.iter().fold(h, |h, a| a.raise(h, x, z, self.map.frame.sea_level_m))
    }

    /// The valley behind a gate of rock that lies here, if one does.
    pub fn vale(&self, x: f32, z: f32) -> Option<Vale> {
        self.arches.iter().find_map(|a| a.at(x, z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The way leads level and bare through the gate and on to the valley's
    /// end, it winds, and rock stands beside it.
    #[test]
    fn a_sandy_way_leads_through_the_gate_and_on_between_rocks() {
        let map = crate::world::WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        for spec in map.arches() {
            let a = Arch::new(spec.clone(), map.seed);
            let (mut sides, mut high) = (vec![], 0);
            let (from, to) = (-spec.back_m as i32 + 16, spec.ahead_m as i32 - 16);
            for ahead in from..to {
                let ahead = ahead as f32;
                let side = a.wander(ahead);
                sides.push(side);
                let at = |m: f32| spec.frame().to_world([side + m, ahead]);
                for m in [-1.5, 0.0, 1.5] {
                    let [x, z] = at(m);
                    let v = a.at(x, z).unwrap();
                    assert!(v.path > 0.95, "the way closes {ahead} m ahead: {v:?}");
                    let h = a.raise(-spec.deep_m - 1.0, x, z, 0.0);
                    assert!((h + spec.deep_m).abs() < 0.2, "{h} on the way, {ahead} m ahead");
                }
                let rise = (4..14).flat_map(|m| [m as f32, -m as f32]).map(|m| {
                    let [x, z] = at(m);
                    a.raise(-spec.deep_m, x, z, 0.0) + spec.deep_m
                });
                high += usize::from(rise.fold(0.0, f32::max) > 1.0);
                if ahead.abs() < 8.0 {
                    assert!(side.abs() < 0.1, "the way misses the gate by {side} m");
                }
            }
            let (lo, hi) = sides.iter().fold((f32::MAX, f32::MIN), |(a, b), m| (a.min(*m), b.max(*m)));
            assert!(hi - lo > 5.0, "the way runs straight: {lo} to {hi}");
            assert!(high * 10 > sides.len() * 6, "rock at {high} of {} cuts", sides.len());
            for s in &spec.spires {
                let off = (s.at[0] - a.wander(s.at[1])).abs();
                assert!(off > spec.path_m + 3.0, "the spire at {:?} stands {off} m from the way", s.at);
            }
            assert_eq!(a.raise(-3.0, a.bbox[0] - 1.0, a.bbox[1], 0.0), -3.0);
        }
    }
}
