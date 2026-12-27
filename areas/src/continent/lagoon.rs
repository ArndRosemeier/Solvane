//! Lagoons with coral islands (`data/world/<continent>/lagoons.json`): a
//! sheltered bay filled to a shallow floor of bright sand, round heads of
//! coral standing on it with sandy ways between, meadows of sea grass, and
//! black sea stacks. This is the ground; the game grows the corals
//! (`solvane_game::land::seabed::lagoon`). The picture it follows is
//! `calibration/seabed/concept/views/coral-gardens-lagoon.webp`.

use super::{bedrock, seg, Continent};
use crate::noise::{fbm2, hash3, unit};
use crate::recipes;
use crate::world::P2;
use crate::AreaError;
use serde::Deserialize;
use solvane_base::ease::smoothstep;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct LagoonFile {
    #[serde(default, rename = "note")]
    _note: Option<String>,
    lagoons: Vec<LagoonSpec>,
}

/// One entry of `lagoons.json`; its note says what each field means.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct LagoonSpec {
    pub id: String,
    pub line: Vec<P2>,
    pub half_m: f32,
    pub deep_m: f32,
    pub isles: f32,
    #[serde(default)]
    pub stacks: Vec<StackSpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum StackForm {
    Arch,
    Needle,
    Broad,
}

/// A sea stack of black basalt.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct StackSpec {
    pub form: StackForm,
    pub at: P2,
    pub height_m: f32,
    pub yaw_deg: f32,
}

pub(crate) fn load(path: &Path) -> Result<Vec<LagoonSpec>, AreaError> {
    let file: LagoonFile = crate::read(path)?;
    for l in &file.lagoons {
        let stacks = l.stacks.iter().all(|s| (6.0..45.0).contains(&s.height_m));
        if l.line.len() < 2
            || !(25.0..160.0).contains(&l.half_m)
            || !(2.5..6.0).contains(&l.deep_m)
            || !(0.0..=1.0).contains(&l.isles)
            || !stacks
        {
            return crate::bad(format!("{}: lagoon {}: out of bounds", path.display(), l.id));
        }
    }
    Ok(file.lagoons)
}

/// The lattice the coral heads stand on, and how far they stray from it, m.
const ISLE_CELL_M: f32 = 17.0;
const STRAY_M: f32 = 3.0;
/// The half-widths of a head and how high it stands, m.
const WIDE_M: [f32; 2] = [3.0, 6.9];
const HIGH_M: [f32; 2] = [1.3, 2.7];
/// Water over the highest head, m: a swimmer glides over all of them, and
/// the swell passes without breaking on it.
const OVER_M: f32 = 1.5;
/// A bed of the heads' rock is this thick, m.
const BED_M: f32 = 0.6;
/// No head stands this near a stack, m.
const STACK_M: f32 = 13.0;
/// How far a stack's own foot reaches, m.
const STACK_FOOT_M: f32 = 9.0;

/// What a lagoon is at a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shoal {
    /// How much of it lies here, 0 at its edge to 1.
    pub share: f32,
    /// How much of a coral head it is: 0 on the sand, 1 on its crown.
    pub isle: f32,
    /// How thick sea grass stands on the sand, 0..1.
    pub grass: f32,
    /// Metres to the foot of the nearest head or stack, 0 on it.
    pub to_isle: f32,
}

/// One coral head.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Isle {
    pub at: P2,
    pub wide_m: f32,
    pub high_m: f32,
    pub seed: u64,
}

#[derive(engine_shelf::Keep)]
pub(super) struct Lagoon {
    spec: LagoonSpec,
    seed: u64,
    bbox: [f32; 4],
}

impl Lagoon {
    fn new(spec: LagoonSpec, seed: u64) -> Self {
        let r = 1.25 * spec.half_m;
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for [x, z] in &spec.line {
            b = [b[0].min(x - r), b[1].min(z - r), b[2].max(x + r), b[3].max(z + r)];
        }
        let [x, z] = spec.line[0];
        let seed = seed ^ 0x1A_60 ^ ((x as i64 as u64) << 20) ^ z as i64 as u64;
        Self { spec, seed, bbox: b }
    }

    fn from_line(&self, x: f32, z: f32) -> f32 {
        self.spec.line.windows(2).map(|w| seg([x, z], w[0], w[1]).0).fold(f32::MAX, f32::min)
    }

    /// The share of the lagoon at a point, without what stands in it.
    fn share(&self, x: f32, z: f32) -> f32 {
        if !super::in_box(&self.bbox, x, z) {
            return 0.0;
        }
        let ragged = 0.24 * fbm2(self.seed ^ 1, x / 37.0, z / 37.0, 2);
        1.0 - smoothstep(0.72, 1.0, self.from_line(x, z) / self.spec.half_m + ragged)
    }

    /// The coral head of a cell of the lattice, if it has one.
    fn isle(&self, i: i64, j: i64) -> Option<Isle> {
        let seed = hash3(self.seed ^ 2, i, j);
        let roll = |k: i64| unit(hash3(seed, k, 7));
        if roll(0) > self.spec.isles {
            return None;
        }
        let stray = |k| (2.0 * roll(k) - 1.0) * STRAY_M;
        let at = [(i as f32 + 0.5) * ISLE_CELL_M + stray(1), (j as f32 + 0.5) * ISLE_CELL_M + stray(2)];
        let clear = self.spec.stacks.iter().all(|s| crate::flat::dist(at, s.at) > STACK_M);
        // Many small heads and a few great ones.
        let size = roll(3).powf(1.6);
        let mix = |[a, b]: [f32; 2], t: f32| a + (b - a) * t;
        (clear && self.share(at[0], at[1]) > 0.75).then(|| Isle {
            at,
            wide_m: mix(WIDE_M, size),
            high_m: mix(HIGH_M, 0.55 * size + 0.45 * roll(4)),
            seed,
        })
    }

    /// The heads round a point.
    fn isles_near(&self, x: f32, z: f32) -> impl Iterator<Item = Isle> + '_ {
        let (i, j) = ((x / ISLE_CELL_M).floor() as i64, (z / ISLE_CELL_M).floor() as i64);
        (i - 1..=i + 1).flat_map(move |i| (j - 1..=j + 1).map(move |j| (i, j))).filter_map(|(i, j)| self.isle(i, j))
    }

    fn at(&self, x: f32, z: f32) -> Option<Shoal> {
        let share = self.share(x, z);
        if share <= 0.0 {
            return None;
        }
        let (mut isle, mut to_isle) = (0.0f32, ISLE_CELL_M);
        for head in self.isles_near(x, z) {
            let off = crate::flat::dist([x, z], head.at);
            // Broken edges, not a round plate.
            let edge = head.wide_m * (1.0 + 0.7 * bedrock::plane(head.seed, x / 2.3, z / 2.1));
            isle = isle.max(1.0 - smoothstep(0.55, 1.0, off / edge));
            to_isle = to_isle.min((off - head.wide_m).max(0.0));
        }
        // (The feet of the stacks count as heads: no grass, no turtle there.)
        for stack in &self.spec.stacks {
            to_isle = to_isle.min((crate::flat::dist([x, z], stack.at) - STACK_FOOT_M).max(0.0));
        }
        let patch = fbm2(self.seed ^ 3, x / 16.0, z / 16.0, 2);
        let grass = smoothstep(0.02, 0.3, patch) * smoothstep(0.5, 2.5, to_isle) * smoothstep(0.6, 1.0, share);
        Some(Shoal { share, isle, grass, to_isle })
    }

    /// Its sand and its heads on the bed `h` of a sea at `sea`.
    fn raise(&self, h: f32, x: f32, z: f32, sea: f32) -> f32 {
        let Some(s) = self.at(x, z) else { return h };
        // Long swells of sand, deeper ways among them.
        let swell = 0.75 * fbm2(self.seed ^ 4, x / 34.0, z / 34.0, 2) + 0.18 * fbm2(self.seed ^ 5, x / 7.0, z / 7.0, 2);
        let floor = sea - self.spec.deep_m + swell;
        let sand = h + (floor - h).max(0.0) * s.share;
        if s.isle <= 0.0 {
            return sand;
        }
        let high = self
            .isles_near(x, z)
            .min_by(|a, b| crate::flat::dist([x, z], a.at).total_cmp(&crate::flat::dist([x, z], b.at)))
            .map_or(0.0, |i| i.high_m);
        // Beds with broken edges, as the reefs' rock lies.
        let beds = high * s.isle / BED_M;
        let rock = BED_M * (beds.floor() + smoothstep(0.35, 1.0, beds.fract()));
        sand + rock.min((sea - OVER_M - sand).max(0.0))
    }
}

/// The light file's name for the turquoise water of a lagoon, and how far
/// past its edge it fades into the region's own.
pub const LAGOON_WATER: &str = "coral_lagoon";
const TURQUOISE_M: f32 = 50.0;
/// How far from its line the green shore of a lagoon reaches, in its
/// half-widths, and how high it climbs, m.
const SHORE: [f32; 2] = [2.2, 2.7];
const SHORE_UP_M: [f32; 2] = [20.0, 38.0];

impl Continent {
    pub(super) fn lagoon_water(&self, x: f32, z: f32) -> Option<(&'static str, f32)> {
        let off = |l: &Lagoon| l.from_line(x, z) - l.spec.half_m;
        let share = 1.0 - smoothstep(0.0, TURQUOISE_M, self.lagoons.iter().map(off).fold(f32::MAX, f32::min));
        (share > 0.01).then_some((LAGOON_WATER, share))
    }

    pub(super) fn fill_lagoons(&mut self) {
        self.lagoons = self.map.lagoons().iter().map(|l| Lagoon::new(l.clone(), self.map.seed)).collect();
    }

    pub(super) fn lagoons_raise(&self, h: f32, x: f32, z: f32) -> f32 {
        self.lagoons.iter().fold(h, |h, l| l.raise(h, x, z, self.map.frame.sea_level_m))
    }

    /// How much of the green, wooded shore round a lagoon lies here, 0..1:
    /// from the back of its beach up the slope behind it.
    pub fn lagoon_shore(&self, x: f32, z: f32) -> f32 {
        let near = self.lagoon_shore_near(x, z);
        if near <= 0.0 {
            return 0.0;
        }
        let up = self.height(x, z) - self.map.frame.sea_level_m;
        near * smoothstep(1.4, 2.6, up) * (1.0 - smoothstep(SHORE_UP_M[0], SHORE_UP_M[1], up))
    }

    /// [`Self::lagoon_shore`] without asking for the land's height.
    pub fn lagoon_shore_near(&self, x: f32, z: f32) -> f32 {
        let near = |l: &Lagoon| {
            let r = (SHORE[1] - 1.25) * l.spec.half_m;
            let [x0, z0, x1, z1] = l.bbox;
            let inside = super::in_box(&[x0 - r, z0 - r, x1 + r, z1 + r], x, z);
            if inside { 1.0 - smoothstep(SHORE[0], SHORE[1], l.from_line(x, z) / l.spec.half_m) } else { 0.0 }
        };
        self.lagoons.iter().map(near).fold(0.0, f32::max)
    }

    /// Bright sand, and living crust on the heads. On the shore turf holds
    /// the slope, with the bare rock showing in patches.
    pub(super) fn lagoon_paint(
        &self,
        out: &mut [f32; recipes::MAX_SETS],
        x: f32,
        z: f32,
        roles: &[Option<[usize; recipes::ROLES]>],
    ) {
        let shore = self.lagoon_shore(x, z);
        let shoal = self.shoal(x, z);
        if shoal.is_none() && shore <= 0.0 {
            return;
        }
        let Some(own) = roles.get(self.region_index(x, z)).copied().flatten() else { return };
        let bare = smoothstep(0.1, 0.4, fbm2(self.map.seed ^ 0x5402E, x / 9.0, z / 9.0, 2));
        let turf = shore * (1.0 - 0.75 * bare);
        for role in [recipes::CLIFF, recipes::TALUS, recipes::TOP].map(|r| own[r]) {
            let held = out[role] * turf;
            out[role] -= held;
            out[own[recipes::FLOOR]] += held;
        }
        let Some(s) = shoal else { return };
        // The land's own shore keeps its paint.
        let under = smoothstep(0.3, 1.2, self.map.frame.sea_level_m - self.height(x, z));
        let bed = under * smoothstep(0.1, 0.6, s.share);
        let crust = bed * smoothstep(0.02, 0.14, s.isle);
        let sum: f32 = out.iter().sum();
        out.iter_mut().for_each(|v| *v *= 1.0 - bed);
        out[recipes::CORAL] += crust * sum;
        out[own[recipes::BEACH]] += (bed - crust) * sum;
    }

    /// The lagoon that lies here, if one does.
    pub fn shoal(&self, x: f32, z: f32) -> Option<Shoal> {
        self.lagoons.iter().find_map(|l| l.at(x, z))
    }

    /// The coral heads whose middle lies between `min` and `max`.
    pub fn coral_heads(&self, min: P2, max: P2) -> Vec<Isle> {
        let cells = |a: f32, b: f32| {
            ((a - STRAY_M) / ISLE_CELL_M).floor() as i64 - 1..=((b + STRAY_M) / ISLE_CELL_M).floor() as i64 + 1
        };
        let inside = |i: &Isle| i.at[0] >= min[0] && i.at[0] < max[0] && i.at[1] >= min[1] && i.at[1] < max[1];
        let near = |l: &&Lagoon| {
            let [x0, z0, x1, z1] = l.bbox;
            min[0] < x1 && max[0] > x0 && min[1] < z1 && max[1] > z0
        };
        let all = |l| {
            cells(min[0], max[0])
                .flat_map(move |i| cells(min[1], max[1]).map(move |j| (i, j)))
                .filter_map(move |(i, j)| Lagoon::isle(l, i, j))
        };
        self.lagoons.iter().filter(near).flat_map(all).filter(inside).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lagoon() -> Lagoon {
        let map = crate::world::WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        Lagoon::new(map.lagoons()[0].clone(), map.seed)
    }

    /// Round heads stand on the sand all over it, none breaks the surface,
    /// and one can swim between any two of them.
    #[test]
    fn coral_heads_stand_on_shallow_sand_with_ways_between() {
        let l = lagoon();
        let [x0, z0, x1, z1] = l.bbox;
        let steps = |a: f32, b: f32| (0..((b - a) / 4.5) as usize).map(move |i| a + 4.5 * i as f32);
        let (mut all, mut heads, mut grass) = (0, 0, 0);
        for (x, z) in steps(x0, x1).flat_map(|x| steps(z0, z1).map(move |z| (x, z))) {
            let Some(s) = l.at(x, z).filter(|s| s.share > 0.99) else { continue };
            let h = l.raise(-11.0, x, z, 0.0);
            assert!((-l.spec.deep_m - 1.2..=-OVER_M + 0.01).contains(&h), "{h} at {x}, {z}");
            all += 1;
            heads += usize::from(s.isle > 0.3);
            grass += usize::from(s.grass > 0.5);
            // A bed that lay higher is never dug away.
            assert!(l.raise(-1.0, x, z, 0.0) >= -1.0);
        }
        let share = |n: usize| n as f32 / all as f32;
        assert!((0.08..0.35).contains(&share(heads)), "{} of it is coral", share(heads));
        assert!((0.08..0.45).contains(&share(grass)), "{} of it is grass", share(grass));
        let cells: Vec<Isle> = (0..400).filter_map(|n| l.isle(125 + n % 25, 364 + n / 25)).collect();
        assert!(cells.len() > 60, "{} heads", cells.len());
        for (n, a) in cells.iter().enumerate() {
            for b in &cells[n + 1..] {
                let gap = crate::flat::dist(a.at, b.at) - 0.75 * (a.wide_m + b.wide_m);
                assert!(gap > 0.0, "{a:?} and {b:?} grow into one");
            }
        }
    }
}
