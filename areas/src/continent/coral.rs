//! Coral reefs that sprawl over the bed of the sea
//! (`data/world/<continent>/reefs.json`): rock in terraces, cut through by
//! winding lanes of sand a swimmer can follow, with a wall where it ends
//! over deep water. This is the ground; the game grows the coral on it
//! (`solvane_game::land::seabed::coral`). The pictures it follows are in
//! `calibration/seabed/concept/views`.

use super::{bedrock, seg, Continent};
use crate::noise::fbm2;
use crate::recipes;
use crate::world::P2;
use crate::AreaError;
use serde::Deserialize;
use solvane_base::ease::smoothstep;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReefsFile {
    #[serde(default, rename = "note")]
    _note: Option<String>,
    reefs: Vec<ReefSpec>,
}

/// One entry of `reefs.json`; its note says what each field means.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReefSpec {
    pub id: String,
    pub line: Vec<P2>,
    pub half_m: f32,
    pub crest_y_m: f32,
    pub fall_m: f32,
    pub lane_m: f32,
    pub lane_deep_m: f32,
}

pub(crate) fn load(path: &Path) -> Result<Vec<ReefSpec>, AreaError> {
    let file: ReefsFile = crate::read(path)?;
    for r in &file.reefs {
        if r.line.len() < 2
            || r.crest_y_m > -1.5
            || r.half_m < 12.0
            || !(0.8..6.0).contains(&r.lane_m)
            || !(0.5..6.0).contains(&r.lane_deep_m)
            || !(0.0..12.0).contains(&r.fall_m)
        {
            return crate::bad(format!("{}: reef {}: out of bounds", path.display(), r.id));
        }
    }
    Ok(file.reefs)
}

/// A terrace is this high.
const STEP_M: f32 = 1.05;
/// Its outline wanders by this share of its half width.
const WANDER: f32 = 0.2;
/// The wall at its end takes this share of the half width.
const WALL: f32 = 0.1;

/// What a reef is at a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coral {
    /// How much of it stands here, 0 at the foot of its wall to 1.
    pub share: f32,
    /// How much of a sand lane it is, 1 on the lane's floor.
    pub lane: f32,
    /// How bare its sand lies: 1 in the middle of a lane, nothing where the
    /// rock begins to climb (the ground is painted too coarsely for a wall).
    pub sand: f32,
    /// How far out it lies: 0 on the reef's own line, 1 at its edge.
    pub out: f32,
}

pub(super) struct Reef {
    spec: ReefSpec,
    seed: u64,
    bbox: [f32; 4],
}

impl Reef {
    fn new(spec: ReefSpec, seed: u64) -> Self {
        let r = spec.half_m * (1.0 + WANDER);
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for [x, z] in &spec.line {
            b = [b[0].min(x - r), b[1].min(z - r), b[2].max(x + r), b[3].max(z + r)];
        }
        let [x, z] = spec.line[0];
        let seed = seed ^ 0xC0_7A1 ^ ((x as i64 as u64) << 20) ^ z as i64 as u64;
        Self { spec, seed, bbox: b }
    }

    /// Metres from the reef's own line.
    fn from_line(&self, x: f32, z: f32) -> f32 {
        self.spec.line.windows(2).map(|w| seg([x, z], w[0], w[1]).0).fold(f32::MAX, f32::min)
    }

    fn at(&self, x: f32, z: f32) -> Option<Coral> {
        if !super::in_box(&self.bbox, x, z) {
            return None;
        }
        let wander = fbm2(self.seed, x / 38.0, z / 38.0, 3) * 2.0 * WANDER;
        let out = (self.from_line(x, z) / self.spec.half_m + wander).max(0.0);
        let share = 1.0 - smoothstep(1.0 - WALL, 1.0, out);
        (share > 0.0).then(|| {
            let [lane, sand] = self.lane(x, z);
            Coral { share, lane, sand, out }
        })
    }

    /// The lanes run where slow noise crosses zero: such lines wind, part
    /// and meet, and never stop short in the coral.
    /// (The lane, and the sand in it.)
    fn lane(&self, x: f32, z: f32) -> [f32; 2] {
        let along = |salt: u64, scale: f32, half: f32| {
            let n = |x: f32, z: f32| fbm2(self.seed ^ salt, x / scale, z / scale, 2);
            let here = n(x, z);
            // Over its steepness the noise is metres from the line.
            let (dx, dz) = (n(x + 1.0, z) - here, n(x, z + 1.0) - here);
            let off = here.abs() / (dx * dx + dz * dz).sqrt().max(0.7 / scale);
            [1.0 - smoothstep(half, half + 0.9, off), 1.0 - smoothstep(half - 0.9, half, off)]
        };
        let half = self.spec.lane_m;
        let ([a, b], [c, d]) = (along(0x1A9E, 58.0, half * 1.2), along(0x2B, 41.0, half * 0.7));
        [a.max(c), b.max(d)]
    }

    /// How high its rock stands: terraces of flat beds, broken by joints.
    fn top(&self, c: Coral, x: f32, z: f32) -> f32 {
        let swell = fbm2(self.seed ^ 0x77, x / 26.0, z / 26.0, 2);
        let joints = 0.7 * bedrock::plane(self.seed ^ 0x3, x / 5.5, z / 4.3);
        let down = self.spec.fall_m * c.out * c.out + 2.6 * (0.42 - swell).max(0.0) + joints;
        let beds = down.max(0.0) / STEP_M;
        self.spec.crest_y_m - STEP_M * (beds.floor() + smoothstep(0.62, 1.0, beds.fract()))
    }

    /// Raise it on the bed `h`.
    fn raise(&self, h: f32, x: f32, z: f32) -> f32 {
        let Some(c) = self.at(x, z) else { return h };
        let top = self.top(c, x, z);
        // The sand in the lanes lies in long low swells of its own, not in
        // the terraces' steps.
        let sand = self.spec.crest_y_m - self.spec.lane_deep_m
            - self.spec.fall_m * c.out * c.out
            + 0.5 * fbm2(self.seed ^ 0x5A, x / 19.0, z / 19.0, 2);
        let own = top + (sand.min(top) - top) * c.lane;
        h + (own - h).max(0.0) * c.share
    }
}

/// The light file's name for the clear water over a reef, and how far past
/// the reef it fades into the region's own.
pub const REEF_WATER: &str = "coral_gardens";
const CLEAR_M: f32 = 90.0;

impl Continent {
    /// The clear water over a great reef, by its share.
    pub fn reef_water(&self, x: f32, z: f32) -> Option<(&'static str, f32)> {
        let off = |r: &Reef| r.from_line(x, z) - r.spec.half_m;
        let share = 1.0 - smoothstep(0.0, CLEAR_M, self.reefs.iter().map(off).fold(f32::MAX, f32::min));
        (share > 0.01).then_some((REEF_WATER, share))
    }

    /// The land's last word on the bed of the sea: its great reefs.
    pub(super) fn raise_reefs(&mut self) {
        self.reefs = self.map.reefs().iter().map(|r| Reef::new(r.clone(), self.map.seed)).collect();
    }

    pub(super) fn reefs_raise(&self, h: f32, x: f32, z: f32) -> f32 {
        self.reefs.iter().fold(h, |h, r| r.raise(h, x, z))
    }

    /// A great reef is alive all over, but for the sand in its lanes, and
    /// nothing of the region's own rock shows, however steep it stands.
    pub(super) fn coral_paint(
        &self,
        out: &mut [f32; recipes::MAX_SETS],
        x: f32,
        z: f32,
        roles: &[Option<[usize; recipes::ROLES]>],
    ) {
        let Some(c) = self.coral(x, z) else { return };
        let Some(own) = roles.get(self.region_index(x, z)).copied().flatten() else { return };
        let reef = smoothstep(0.02, 0.2, c.share);
        let crust = reef * (1.0 - c.sand);
        let sum: f32 = out.iter().sum();
        out.iter_mut().for_each(|v| *v *= 1.0 - reef);
        out[recipes::CORAL] += crust * sum;
        out[own[recipes::BEACH]] += (reef - crust) * sum;
    }

    /// The great reef that stands here, if one does.
    pub fn coral(&self, x: f32, z: f32) -> Option<Coral> {
        self.reefs.iter().find_map(|r| r.at(x, z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gardens() -> Reef {
        let map = crate::world::WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        Reef::new(map.reefs()[0].clone(), map.seed)
    }

    /// Spots over the whole reef, 3 m apart.
    fn spots(r: &Reef) -> Vec<(f32, f32, Coral)> {
        let [x0, z0, x1, z1] = r.bbox;
        let steps = |a: f32, b: f32| (0..((b - a) / 3.0) as usize).map(move |i| a + 3.0 * i as f32);
        steps(x0, x1).flat_map(|x| steps(z0, z1).map(move |z| (x, z))).filter_map(|(x, z)| Some((x, z, r.at(x, z)?))).collect()
    }

    #[test]
    fn lanes_wind_through_a_reef_that_never_breaks_the_surface() {
        let r = gardens();
        let all = spots(&r);
        let lanes = all.iter().filter(|(.., c)| c.lane > 0.5).count() as f32 / all.len() as f32;
        assert!((0.12..0.38).contains(&lanes), "{lanes} of it is sand");
        for (x, z, _) in &all {
            let h = r.raise(-14.0, *x, *z);
            assert!((-14.0..=r.spec.crest_y_m + 0.4).contains(&h), "{h} at {x}, {z}");
        }
        assert_eq!(r.raise(-3.0, r.bbox[0] - 1.0, r.bbox[1]), -3.0);
    }

    #[test]
    fn its_terraces_are_flat_beds_with_steps_between() {
        let r = gardens();
        let (mut flat, mut steep, mut n) = (0, 0, 0);
        for (x, z, c) in spots(&r).into_iter().filter(|(.., c)| c.lane == 0.0 && c.share == 1.0) {
            let rise = (r.top(c, x + 0.5, z) - r.top(c, x - 0.5, z)).abs();
            n += 1;
            flat += usize::from(rise < 0.12);
            steep += usize::from(rise > 0.45);
        }
        assert!(flat * 10 > n * 4 && steep * 50 > n, "{flat} flat and {steep} steep of {n}");
    }
}
