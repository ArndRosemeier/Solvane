//! Forests of giant kelp off the coasts (`data/world/<continent>/kelp.json`):
//! broken rock on the bed of the sea for the kelp to hold on to, and a
//! winding aisle of bare sand through the middle. This is the ground; the
//! game plants the kelp (`solvane_game::land::seabed::forest`). The picture it
//! follows is `calibration/seabed/concept/views/kelp-cathedral.webp`.

use super::{bedrock, seg, Continent};
use crate::noise::fbm2;
use crate::world::P2;
use crate::AreaError;
use serde::Deserialize;
use solvane_base::ease::smoothstep;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct KelpFile {
    #[serde(default, rename = "note")]
    _note: Option<String>,
    forests: Vec<ForestSpec>,
}

/// One entry of `kelp.json`; its note says what each field means.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct ForestSpec {
    pub id: String,
    pub line: Vec<P2>,
    pub half_m: f32,
    pub aisle_m: f32,
    pub rise_m: f32,
}

pub(crate) fn load(path: &Path) -> Result<Vec<ForestSpec>, AreaError> {
    let file: KelpFile = crate::read(path)?;
    for f in &file.forests {
        if f.line.len() < 2
            || !(15.0..120.0).contains(&f.half_m)
            || !(1.5..8.0).contains(&f.aisle_m)
            || !(0.0..5.0).contains(&f.rise_m)
        {
            return crate::bad(format!("{}: forest {}: out of bounds", path.display(), f.id));
        }
    }
    Ok(file.forests)
}

/// How far the aisle and the forest's edge wander off the line, m.
const WANDER_M: f32 = 9.0;
/// The bed climbs out of the aisle over this width, m.
const BANK_M: f32 = 3.2;
/// The rock beside the aisle stands highest, for this far.
const NAVE_M: f32 = 12.0;
/// A bed of the rock is this thick.
const BED_M: f32 = 0.85;

/// What a kelp forest is at a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kelp {
    /// How much of it stands here, 0 at its edge to 1.
    pub share: f32,
    /// How much of the aisle it is, 1 on the bare sand.
    pub aisle: f32,
    /// Metres from the middle of the aisle.
    pub off: f32,
}

#[derive(engine_shelf::Keep)]
pub(super) struct Forest {
    spec: ForestSpec,
    seed: u64,
    bbox: [f32; 4],
}

impl Forest {
    fn new(spec: ForestSpec, seed: u64) -> Self {
        let r = spec.half_m + 2.0 * WANDER_M;
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for [x, z] in &spec.line {
            b = [b[0].min(x - r), b[1].min(z - r), b[2].max(x + r), b[3].max(z + r)];
        }
        let [x, z] = spec.line[0];
        let seed = seed ^ 0x6E_1B ^ ((x as i64 as u64) << 20) ^ z as i64 as u64;
        Self { spec, seed, bbox: b }
    }

    /// Metres from the forest's line as the spec has it.
    fn from_line(&self, x: f32, z: f32) -> f32 {
        self.spec.line.windows(2).map(|w| seg([x, z], w[0], w[1]).0).fold(f32::MAX, f32::min)
    }

    fn at(&self, x: f32, z: f32) -> Option<Kelp> {
        if !super::in_box(&self.bbox, x, z) {
            return None;
        }
        // The whole forest is bent by slow noise, so its aisle winds.
        let bend = |salt: u64| 2.0 * WANDER_M * fbm2(self.seed ^ salt, x / 41.0, z / 41.0, 2);
        let off = self.from_line(x + bend(1), z + bend(2));
        let ragged = 0.3 * fbm2(self.seed ^ 3, x / 17.0, z / 17.0, 2);
        let share = 1.0 - smoothstep(0.78, 1.0, off / self.spec.half_m + ragged);
        let half = self.spec.aisle_m;
        (share > 0.0).then(|| Kelp { share, aisle: 1.0 - smoothstep(half, half + BANK_M, off), off })
    }

    /// Its rock and its aisle on the bed `h`.
    fn raise(&self, h: f32, x: f32, z: f32) -> f32 {
        let Some(k) = self.at(x, z) else { return h };
        // Outcrops of flat beds with broken edges, a few strides wide, and
        // hollows of sand between them.
        let n = 1.2 * bedrock::plane(self.seed ^ 5, x / 8.3, z / 7.1) + 0.6 * bedrock::plane(self.seed ^ 6, x / 3.7, z / 3.3);
        let nave = 1.0 - smoothstep(NAVE_M, 2.0 * NAVE_M, k.off);
        let up = self.spec.rise_m * (0.55 + 0.45 * nave) * smoothstep(-0.28, 0.5, n + 0.16 * nave);
        let beds = up / BED_M;
        let rock = BED_M * (beds.floor() + smoothstep(0.55, 1.0, beds.fract()));
        h + k.share * (rock * (1.0 - k.aisle) - 0.5 * k.aisle)
    }
}

/// The light file's name for the green water of a kelp forest, and how far
/// past its edge it fades into the region's own.
pub const KELP_WATER: &str = "kelp_forests";
const GREEN_M: f32 = 60.0;

impl Continent {
    /// The green water of a kelp forest, by its share.
    fn kelp_water(&self, x: f32, z: f32) -> Option<(&'static str, f32)> {
        let off = |f: &Forest| f.from_line(x, z) - f.spec.half_m;
        let share = 1.0 - smoothstep(0.0, GREEN_M, self.forests.iter().map(off).fold(f32::MAX, f32::min));
        (share > 0.01).then_some((KELP_WATER, share))
    }

    /// What of the sea has a water of its own here: a great reef, a forest
    /// of kelp, a lagoon, the valley behind an arch or one of whales.
    pub fn sea_water(&self, x: f32, z: f32) -> Option<(&'static str, f32)> {
        self.reef_water(x, z)
            .or_else(|| self.kelp_water(x, z))
            .or_else(|| self.lagoon_water(x, z))
            .or_else(|| self.arch_water(x, z))
            .or_else(|| self.valley_water(x, z))
    }

    pub(super) fn plant_forests(&mut self) {
        self.forests = self.map.kelp().iter().map(|f| Forest::new(f.clone(), self.map.seed)).collect();
    }

    pub(super) fn forests_raise(&self, h: f32, x: f32, z: f32) -> f32 {
        self.forests.iter().fold(h, |h, f| f.raise(h, x, z))
    }

    /// The kelp forest that stands here, if one does.
    pub fn kelp(&self, x: f32, z: f32) -> Option<Kelp> {
        self.forests.iter().find_map(|f| f.at(x, z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn forest() -> Forest {
        let map = crate::world::WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        Forest::new(map.kelp()[0].clone(), map.seed)
    }

    /// One can swim from end to end over bare sand: the aisle never closes,
    /// it winds, and rock stands beside it.
    #[test]
    fn an_aisle_winds_through_the_whole_forest_between_rocks() {
        let f = forest();
        let (mut sides, mut high) = (vec![], 0);
        let cuts: Vec<_> = f.spec.line.windows(2).flat_map(|w| (0..12).map(move |i| (w[0], w[1], i as f32 / 12.0))).collect();
        // (The bends push its two ends a few metres to and fro.)
        for &([ax, az], [bx, bz], t) in &cuts[3..cuts.len() - 3] {
            let (x, z) = (ax + (bx - ax) * t, az + (bz - az) * t);
            let long = crate::flat::dist([ax, az], [bx, bz]);
            let across = [-(bz - az) / long, (bx - ax) / long];
            let at = |m: f32| (x + across[0] * m, z + across[1] * m);
            let (mut best, mut rise) = ((0.0, 0.0f32), 0.0f32);
            for i in -80..=80 {
                let m = i as f32 * 0.25;
                let (px, pz) = at(m);
                let Some(k) = f.at(px, pz) else { continue };
                if k.aisle > best.1 {
                    best = (m, k.aisle);
                }
                let h = f.raise(-12.0, px, pz);
                assert!((-12.6..=-12.0 + f.spec.rise_m + 0.1).contains(&h), "{h} at {px}, {pz}");
                rise = rise.max(h + 12.0);
            }
            assert!(best.1 > 0.95, "the aisle closes near {x}, {z}: {best:?}");
            sides.push(best.0);
            high += usize::from(rise > 1.2);
        }
        let (lo, hi) = sides.iter().fold((f32::MAX, f32::MIN), |(a, b), m| (a.min(*m), b.max(*m)));
        assert!(hi - lo > 4.0, "the aisle runs straight: {lo} to {hi} m off its line");
        assert!(high * 10 > sides.len() * 7, "rock at {high} of {} cuts", sides.len());
        assert_eq!(f.raise(-3.0, f.bbox[0] - 1.0, f.bbox[1]), -3.0);
    }
}
