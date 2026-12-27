//! Wide valleys on the sea's bed that whales pass over
//! (`data/world/<continent>/valleys.json`): sand down the middle, a broken
//! ridge of coral rock on one side, a slope of sea grass on the other and
//! small reefs in the sand that lead the eye on. This is the ground; the game
//! plants it (`solvane_game::land::seabed::valley`). The picture it follows is
//! `calibration/seabed/concept/views/whale-valley.webp`.
//!
//! A night reef is the same ground made narrow: a lane of sand between two
//! ridges, for corals that glow in the dark
//! (`solvane_game::land::seabed::night`, `night-reef.webp`). The bed of a
//! ship reef is short, with a low bank of coral on both sides of a wreck
//! (`solvane_game::land::seabed::ship`, `ship-reef.webp`).

use super::{bedrock, Continent};
use crate::flat::{dist, Frame};
use crate::noise::fbm2;
use crate::world::P2;
use crate::AreaError;
use serde::Deserialize;
use solvane_base::ease::smoothstep;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ValleyFile {
    #[serde(default, rename = "note")]
    _note: Option<String>,
    valleys: Vec<ValleySpec>,
}

/// What lives in a valley, and with it how it is shaped and planted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Life {
    /// Wide and open: a ridge, a meadow, and whales over it.
    #[default]
    Whales,
    /// A lane between two ridges whose corals glow by night.
    Night,
    /// A bed of sand between low banks, for a wreck that is overgrown.
    Ship,
}

/// One entry of `valleys.json`; its note says what each field means.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct ValleySpec {
    pub id: String,
    #[serde(default)]
    pub life: Life,
    pub at: P2,
    pub yaw_deg: f32,
    pub ahead_m: f32,
    pub back_m: f32,
    pub half_m: f32,
    pub deep_m: f32,
    pub sand_m: f32,
    pub ridge_m: f32,
    pub slope_m: f32,
    #[serde(default)]
    pub isles: Vec<Islet>,
    /// Low arches of broken rock, for a night reef.
    #[serde(default)]
    pub arches: Vec<Bow>,
    /// The wreck of a ship reef.
    #[serde(default)]
    pub ship: Option<Wreck>,
}

/// Where a ship lies: the middle of its keel, metres to the side and ahead,
/// and how its keel is turned against the valley. Its open side looks to the
/// valley's own right (growing x) at 0.
#[derive(Debug, Clone, Copy, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Wreck {
    pub at: P2,
    pub turn_deg: f32,
}

/// An arch one can swim through: its middle in metres to the side and ahead,
/// how it is turned against the valley (0 spans the lane), how wide it opens
/// and how high.
#[derive(Debug, Clone, Copy, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Bow {
    pub at: P2,
    pub turn_deg: f32,
    pub span_m: f32,
    pub high_m: f32,
}

/// A small reef in the sand: metres to the side and ahead.
#[derive(Debug, Clone, Copy, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Islet {
    pub at: P2,
    pub height_m: f32,
}

impl Islet {
    /// How far its foot reaches, m.
    pub fn reach_m(&self) -> f32 {
        1.0 + 1.7 * self.height_m
    }
}

impl ValleySpec {
    /// Its own frame: x across the valley, z along it.
    pub fn frame(&self) -> Frame<f32> {
        Frame::new(self.at, self.yaw_deg)
    }
}

/// Whales pass this far under the surface at the most, and nothing of a
/// valley may come nearer to it than this.
pub const CLEAR_M: f32 = 10.5;
/// The rock of a night reef stays this far under it.
pub const NIGHT_CLEAR_M: f32 = 4.5;
/// The banks beside a wreck are low.
const SHIP_CLEAR_M: f32 = 9.0;

impl Life {
    /// The water left over the highest rock, m.
    pub fn clear_m(self) -> f32 {
        match self {
            Life::Whales => CLEAR_M,
            Life::Night => NIGHT_CLEAR_M,
            Life::Ship => SHIP_CLEAR_M,
        }
    }

    /// The least and the most it may reach to either side, its sand and it
    /// may reach ahead, m.
    fn bounds(self) -> [std::ops::Range<f32>; 3] {
        match self {
            Life::Whales => [40.0..90.0, 6.0..20.0, 80.0..220.0],
            Life::Night => [24.0..50.0, 3.0..8.0, 80.0..220.0],
            Life::Ship => [30.0..50.0, 9.0..18.0, 40.0..90.0],
        }
    }
}

pub(crate) fn load(path: &Path) -> Result<Vec<ValleySpec>, AreaError> {
    let file: ValleyFile = crate::read(path)?;
    for v in &file.valleys {
        let reaches = |s: &Islet| s.at[0].abs() < v.half_m && s.at[1] > -v.back_m && s.at[1] < v.ahead_m;
        let top = v.isles.iter().map(|s| s.height_m).fold(v.ridge_m.max(v.slope_m), f32::max);
        let [half, sand, ahead] = v.life.bounds();
        if !half.contains(&v.half_m)
            || !ahead.contains(&v.ahead_m)
            || !(20.0..100.0).contains(&v.back_m)
            || !sand.contains(&v.sand_m)
            || !v.isles.iter().all(reaches)
            || v.deep_m > 26.0
            || v.deep_m - top < v.life.clear_m()
            || v.ship.is_some() != (v.life == Life::Ship)
            || v.arches.iter().any(|a| !(3.0..9.0).contains(&a.span_m) || !(2.6..7.0).contains(&a.high_m))
        {
            return crate::bad(format!("{}: valley {}: out of bounds", path.display(), v.id));
        }
    }
    Ok(file.valleys)
}

/// The sand winds this far to either side of the valley's middle, m.
const WANDER_M: f32 = 4.0;
/// The ridge climbs over this width, the slope of grass over that, m.
const RIDGE_M: f32 = 15.0;
const SLOPE_M: f32 = 24.0;
/// The walls of a night reef's lane climb over this width.
const WALL_M: f32 = 8.5;
/// It runs out into the sea's own bed over this width, m.
const EDGE_M: f32 = 22.0;
/// A bed of the rock is this thick.
const BED_M: f32 = 1.1;

/// What such a valley is at a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trough {
    pub life: Life,
    /// How much of it lies here, 0 at its edge to 1.
    pub share: f32,
    /// How much of the sand down its middle, clear of the small reefs.
    pub sand: f32,
    /// How much of the ridge of rock, and of the slope of grass.
    pub ridge: f32,
    pub slope: f32,
    /// How far up a small reef: 0 beside it, 1 on its top.
    pub isle: f32,
    /// Metres from the middle of the sand; the ridge's side is above zero.
    pub off: f32,
    /// Metres ahead of its near end's middle.
    pub ahead: f32,
    /// The way the valley runs.
    pub yaw_deg: f32,
}

#[derive(engine_shelf::Keep)]
pub(super) struct Valley {
    spec: ValleySpec,
    seed: u64,
    bbox: [f32; 4],
}

impl Valley {
    fn new(spec: ValleySpec, seed: u64) -> Self {
        let r = spec.ahead_m.max(spec.back_m) + spec.half_m;
        let [x, z] = spec.at;
        let seed = seed ^ 0x7A_11 ^ ((x as i64 as u64) << 20) ^ z as i64 as u64;
        Self { bbox: [x - r, z - r, x + r, z + r], spec, seed }
    }

    /// How far outside the valley's plain box a point lies, m; inside it is
    /// below zero.
    fn outside(&self, x: f32, z: f32) -> f32 {
        let [side, ahead] = self.spec.frame().to_own([x, z]);
        (side.abs() - self.spec.half_m).max(ahead - self.spec.ahead_m).max(-self.spec.back_m - ahead)
    }

    /// Where the middle of the sand lies, m to the side of the valley's.
    fn wander(&self, ahead: f32) -> f32 {
        WANDER_M * (ahead * 0.045).sin()
    }

    fn at(&self, x: f32, z: f32) -> Option<Trough> {
        if !super::in_box(&self.bbox, x, z) {
            return None;
        }
        let ragged = 7.0 * fbm2(self.seed ^ 3, x / 19.0, z / 19.0, 2);
        let share = 1.0 - smoothstep(-EDGE_M, 0.0, self.outside(x, z) + ragged);
        if share <= 0.0 {
            return None;
        }
        let [side, ahead] = self.spec.frame().to_own([x, z]);
        let off = side - self.wander(ahead);
        // Tongues of sand reach into both sides.
        let life = self.spec.life;
        let tongues = if life == Life::Whales { 5.0 } else { 2.6 };
        let bank = off.abs() - self.spec.sand_m + tongues * fbm2(self.seed ^ 4, x / 13.0, z / 13.0, 2);
        let (ridge, slope) = if life != Life::Whales {
            (smoothstep(0.0, WALL_M, bank), 0.0)
        } else if off > 0.0 {
            (smoothstep(0.0, RIDGE_M, bank), 0.0)
        } else {
            (0.0, smoothstep(0.0, SLOPE_M, bank))
        };
        let isle = self
            .spec
            .isles
            .iter()
            .map(|s| 1.0 - dist([side, ahead], s.at) / s.reach_m())
            .fold(0.0, f32::max);
        let sand = (1.0 - smoothstep(-1.5, 2.0, bank)) * (1.0 - smoothstep(0.0, 0.2, isle));
        Some(Trough { life, share, sand, ridge, slope, isle, off, ahead, yaw_deg: self.spec.yaw_deg })
    }

    /// Its floor on the bed `h` of a sea at `sea`.
    fn raise(&self, h: f32, x: f32, z: f32, sea: f32) -> f32 {
        let Some(v) = self.at(x, z) else { return h };
        let beds = |up: f32| {
            let n = up / BED_M;
            BED_M * (n.floor() + smoothstep(0.6, 1.0, n.fract()))
        };
        let n = bedrock::plane(self.seed ^ 5, x / 8.3, z / 7.1) + 0.5 * bedrock::plane(self.seed ^ 6, x / 3.7, z / 3.3);
        // Flat beds with broken edges; the highest never pass `ridge_m`.
        // A night reef's walls have fewer gaps: they hold its lane together.
        let full = if v.life == Life::Night { 0.98 } else { 0.86 };
        let ridge = beds(self.spec.ridge_m * (v.ridge * (full + 0.28 * n)).clamp(0.0, 1.0));
        let hummocks = 0.9 * fbm2(self.seed ^ 7, x / 11.0, z / 11.0, 3);
        let slope = (self.spec.slope_m * v.slope + hummocks * v.slope).min(self.spec.slope_m);
        let [side, ahead] = self.spec.frame().to_own([x, z]);
        let isle = self.spec.isles.iter().fold(0.0f32, |up, s| {
            let near = 1.0 - dist([side, ahead], s.at) / s.reach_m();
            let steep = smoothstep(0.0, 0.75, near + 0.16 * n);
            up.max(if near > 0.0 { (s.height_m * steep * (0.9 + 0.2 * n)).min(s.height_m) } else { 0.0 })
        });
        let swell = 0.22 * fbm2(self.seed ^ 8, x / 9.0, z / 9.0, 2) * v.sand;
        let floor = sea - self.spec.deep_m + swell + ridge.max(slope).max(isle);
        h + v.share * (floor - h)
    }
}

/// The light file's name for the clear water of such a valley, and how far
/// past its edge it fades into the region's own.
pub const VALLEY_WATER: &str = "whale_valleys";
const CLEAR_WATER_M: f32 = 50.0;
/// The same for the water of a night reef, and of a ship reef.
pub const NIGHT_WATER: &str = "night_reefs";
pub const SHIP_WATER: &str = "ship_reefs";

impl Continent {
    /// The clear water of a valley, by its share.
    pub(super) fn valley_water(&self, x: f32, z: f32) -> Option<(&'static str, f32)> {
        let near = self.valleys.iter().map(|a| (a.outside(x, z), a.spec.life));
        let (off, life) = near.min_by(|a, b| a.0.total_cmp(&b.0))?;
        let share = 1.0 - smoothstep(0.0, CLEAR_WATER_M, off);
        let water = match life {
            Life::Whales => VALLEY_WATER,
            Life::Night => NIGHT_WATER,
            Life::Ship => SHIP_WATER,
        };
        (share > 0.01).then_some((water, share))
    }

    pub(super) fn raise_valleys(&mut self) {
        self.valleys = self.map.valleys().iter().map(|v| Valley::new(v.clone(), self.map.seed)).collect();
    }

    pub(super) fn valleys_raise(&self, h: f32, x: f32, z: f32) -> f32 {
        self.valleys.iter().fold(h, |h, v| v.raise(h, x, z, self.map.frame.sea_level_m))
    }

    /// The wide valley under the sea at a point, if one lies there.
    pub fn trough(&self, x: f32, z: f32) -> Option<Trough> {
        self.valleys.iter().find_map(|v| v.at(x, z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sand lies level down the middle from end to end with small reefs in
    /// it, a ridge stands on one side and a slope on the other, and all of it
    /// stays under the whales.
    #[test]
    fn a_valley_has_sand_between_its_ridge_and_its_slope() {
        let map = crate::world::WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        let whales = |v: &&ValleySpec| v.life == Life::Whales;
        assert!(map.valleys().iter().any(|v| whales(&v)));
        for spec in map.valleys().iter().filter(whales) {
            let v = Valley::new(spec.clone(), map.seed);
            let (mut sandy, mut sides, mut cuts) = (0, [0, 0], 0);
            for ahead in (-spec.back_m as i32 + 24..spec.ahead_m as i32 - 24).step_by(2) {
                let ahead = ahead as f32;
                let up = |off: f32| {
                    let [x, z] = spec.frame().to_world([v.wander(ahead) + off, ahead]);
                    let up = v.raise(-spec.deep_m, x, z, 0.0) + spec.deep_m;
                    assert!(spec.deep_m - up >= CLEAR_M - 0.2, "{up} m high, {off} m off, {ahead} m ahead");
                    up
                };
                cuts += 1;
                sandy += usize::from([-5.0, -2.5, 0.0, 2.5, 5.0].iter().filter(|m| up(**m).abs() < 0.3).count() >= 3);
                sides[0] += usize::from((22..28).any(|m| up(m as f32) > 0.6 * spec.ridge_m));
                sides[1] += usize::from((26..32).any(|m| up(-(m as f32)) > 0.6 * spec.slope_m));
            }
            assert!(sandy * 10 > cuts * 7, "sand in {sandy} of {cuts} cuts");
            assert!(sides.iter().all(|s| s * 10 > cuts * 8), "sides in {sides:?} of {cuts} cuts");
            for s in &spec.isles {
                let [x, z] = spec.frame().to_world(s.at);
                let up = v.raise(-spec.deep_m, x, z, 0.0) + spec.deep_m;
                assert!(up > 0.7 * s.height_m, "the reef at {:?} is {up} m high", s.at);
            }
            assert_eq!(v.raise(-30.0, v.bbox[0] - 1.0, v.bbox[1], 0.0), -30.0);
        }
    }

    /// A night reef is a lane of sand between two walls of rock, wide enough
    /// to swim along, with water left over their tops.
    #[test]
    fn a_night_reef_is_a_lane_between_two_walls() {
        let map = crate::world::WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        let night = |v: &&ValleySpec| v.life == Life::Night;
        assert!(map.valleys().iter().any(|v| night(&v)));
        for spec in map.valleys().iter().filter(night) {
            let v = Valley::new(spec.clone(), map.seed);
            let (mut open, mut walls, mut cuts) = (0, [0, 0], 0);
            for ahead in (-spec.back_m as i32 + 24..spec.ahead_m as i32 - 24).step_by(2) {
                let ahead = ahead as f32;
                let up = |off: f32| {
                    let [x, z] = spec.frame().to_world([v.wander(ahead) + off, ahead]);
                    let up = v.raise(-spec.deep_m, x, z, 0.0) + spec.deep_m;
                    assert!(spec.deep_m - up >= NIGHT_CLEAR_M - 0.2, "{up} m high, {off} m off, {ahead} m ahead");
                    up
                };
                cuts += 1;
                open += usize::from([-2.0, 0.0, 2.0].iter().filter(|m| up(**m) < 1.2).count() >= 2);
                for (wall, side) in walls.iter_mut().zip([1.0, -1.0]) {
                    *wall += usize::from((9..17).any(|m| up(side * m as f32) > 0.6 * spec.ridge_m));
                }
            }
            assert!(open * 10 > cuts * 8, "open in {open} of {cuts} cuts");
            assert!(walls.iter().all(|s| s * 10 > cuts * 8), "walls in {walls:?} of {cuts} cuts");
        }
    }

    /// A wreck lies on level sand between two banks of coral, with room
    /// for its masts under the surface.
    #[test]
    fn a_wreck_lies_on_level_sand_between_its_banks() {
        let map = crate::world::WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        let wrecks: Vec<_> = map.valleys().iter().filter(|v| v.life == Life::Ship).collect();
        assert!(!wrecks.is_empty());
        for spec in wrecks {
            let v = Valley::new(spec.clone(), map.seed);
            let up = |x: f32, z: f32| v.raise(-spec.deep_m, x, z, 0.0) + spec.deep_m;
            let ship = spec.ship.unwrap();
            let (mut banks, mut spots) = (0, 0);
            for i in -12..=12 {
                for across in [-5.0, -2.0, 1.0, 4.0] {
                    let [x, z] = spec.frame().to_world([ship.at[0] + across, ship.at[1] + i as f32]);
                    assert!(up(x, z).abs() < 0.7, "{}: the bed is {} m off under the hull", spec.id, up(x, z));
                }
                for side in [-1.0, 1.0] {
                    let bank = (12..26).any(|m| {
                        let [x, z] = spec.frame().to_world([side * m as f32, ship.at[1] + i as f32]);
                        up(x, z) > 0.35 * spec.ridge_m
                    });
                    (banks, spots) = (banks + usize::from(bank), spots + 1);
                }
            }
            assert!(banks * 10 > spots * 7, "{}: banks in {banks} of {spots} cuts", spec.id);
        }
    }
}
