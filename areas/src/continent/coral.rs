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
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct ReefSpec {
    pub id: String,
    pub line: Vec<P2>,
    pub half_m: f32,
    pub crest_y_m: f32,
    pub fall_m: f32,
    pub lane_m: f32,
    pub lane_deep_m: f32,
    /// The side where it ends in a drop-off over the deep, if one does.
    #[serde(default)]
    pub drop: Option<DropSpec>,
}

/// A reef's drop-off: which way one looks out over it, from the reef's line
/// taken from its first point to its last, and how low the bed is under it.
#[derive(Debug, Clone, Copy, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct DropSpec {
    pub side: Side,
    pub floor_y_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Left,
    Right,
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
            || r.drop.is_some_and(|d| !(-35.0..r.crest_y_m - 8.0).contains(&d.floor_y_m))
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

/// The wall of a drop-off falls in faces this high, with a ledge at the foot
/// of each: how far a face leans back, and how wide a ledge is.
const FACE_M: f32 = 7.0;
const LEAN_M: f32 = 1.3;
const LEDGE_M: f32 = 1.9;
/// How far buttresses stand out of it, and the bays between them reach in.
const BUTTRESS_M: f32 = 5.0;
/// A drop-off begins and ends over this length of the reef's line.
const DROP_ENDS_M: f32 = 70.0;
/// How far out from the wall the dug bed meets the sea's own, m.
const DEEP_M: f32 = 270.0;
/// The rim keeps this share of the reef's fall to its edge.
const RIM_FALL: f32 = 0.35;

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
    /// How far past the rim of the drop-off it lies, m: nothing on the reef
    /// itself or where it has no drop-off.
    pub drop_m: f32,
}

/// The drop-off at a point: how much of one this stretch of the reef has,
/// and the metres past its rim (less than nothing on the reef).
#[derive(Clone, Copy)]
struct Drop {
    share: f32,
    past: f32,
    floor: f32,
}

#[derive(engine_shelf::Keep)]
pub(super) struct Reef {
    spec: ReefSpec,
    seed: u64,
    bbox: [f32; 4],
}

impl Reef {
    fn new(spec: ReefSpec, seed: u64) -> Self {
        let r = spec.half_m * (1.0 + WANDER) + if spec.drop.is_some() { DEEP_M } else { 0.0 };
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
        let out = self.out(x, z);
        self.coral(x, z, out, self.drop(x, z, out))
    }

    fn coral(&self, x: f32, z: f32, out: f32, drop: Option<Drop>) -> Option<Coral> {
        let mut share = 1.0 - smoothstep(1.0 - WALL, 1.0, out);
        let mut drop_m = 0.0;
        if let Some(d) = drop {
            // The rock goes on down the wall, to a little past its foot.
            let foot = self.wall_m(d.floor);
            let wall = 1.0 - smoothstep(foot, foot + 2.5, d.past);
            share += (wall - share) * d.share;
            drop_m = d.past.max(0.0) * d.share;
        }
        (share > 0.0).then(|| {
            let [lane, sand] = self.lane(x, z);
            // The lanes end before the rim: no sand lies on a wall.
            let ends = 1.0 - drop.map_or(0.0, |d| d.share * smoothstep(-6.0, -2.0, d.past));
            Coral { share, lane: lane * ends, sand: sand * ends, out, drop_m }
        })
    }

    fn out(&self, x: f32, z: f32) -> f32 {
        let wander = fbm2(self.seed, x / 38.0, z / 38.0, 3) * 2.0 * WANDER;
        (self.from_line(x, z) / self.spec.half_m + wander).max(0.0)
    }

    fn drop(&self, x: f32, z: f32, out: f32) -> Option<Drop> {
        let spec = self.spec.drop?;
        let (mut near, mut along, mut whole) = (None::<(f32, f32, bool)>, 0.0, 0.0);
        for w in self.spec.line.windows(2) {
            let ([ax, az], [bx, bz]) = (w[0], w[1]);
            let long = crate::flat::dist(w[0], w[1]);
            let (off, t) = seg([x, z], w[0], w[1]);
            if near.is_none_or(|n| off < n.0) {
                let left = (bx - ax) * (z - az) - (bz - az) * (x - ax) < 0.0;
                near = Some((off, whole + t * long, left));
            }
            whole += long;
        }
        if let Some((_, at, left)) = near {
            along = if left == (spec.side == Side::Left) { at.min(whole - at) } else { 0.0 };
        }
        let share = smoothstep(0.0, DROP_ENDS_M, along);
        // Buttresses with flat sides, and narrow clefts between them.
        let jut = bedrock::plane(self.seed ^ 0xB7, x / 11.0, z / 11.0) + 0.45 * bedrock::plane(self.seed ^ 0xB8, x / 4.1, z / 4.7);
        let past = (out - 1.0 + WALL) * self.spec.half_m + 2.0 * BUTTRESS_M * jut;
        (share > 0.0).then_some(Drop { share, past, floor: spec.floor_y_m })
    }

    /// How wide the wall is from its rim to its foot, m.
    fn wall_m(&self, floor: f32) -> f32 {
        (self.spec.crest_y_m - floor) / FACE_M * (LEAN_M + LEDGE_M)
    }

    /// How far the wall has fallen `past` metres past its rim: sheer faces
    /// and ledges by turns, no two stretches at one height.
    fn fallen(&self, past: f32, x: f32, z: f32) -> f32 {
        let uneven = 0.35 + 0.6 * fbm2(self.seed ^ 0xFA, x / 23.0, z / 23.0, 2);
        let steps = past.max(0.0) / (LEAN_M + LEDGE_M);
        let part = steps + uneven.clamp(0.0, 0.8);
        let face = |v: f32| v.floor() + smoothstep(0.0, LEAN_M / (LEAN_M + LEDGE_M), v.fract());
        FACE_M * (face(part) - face(uneven.clamp(0.0, 0.8))).max(0.0)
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
    fn top(&self, c: Coral, drop: Option<Drop>, x: f32, z: f32) -> f32 {
        let swell = fbm2(self.seed ^ 0x77, x / 26.0, z / 26.0, 2);
        let joints = 0.7 * bedrock::plane(self.seed ^ 0x3, x / 5.5, z / 4.3);
        let down = self.edge_fall(c, drop) + 2.6 * (0.42 - swell).max(0.0) + joints;
        let beds = down.max(0.0) / STEP_M;
        self.spec.crest_y_m - STEP_M * (beds.floor() + smoothstep(0.62, 1.0, beds.fract()))
    }

    /// How much lower the reef lies towards its edge, less where it ends in
    /// a drop-off: its rim stands high in the light.
    fn edge_fall(&self, c: Coral, drop: Option<Drop>) -> f32 {
        let rim = drop.map_or(0.0, |d| d.share);
        self.spec.fall_m * c.out.min(1.0).powi(2) * (1.0 + (RIM_FALL - 1.0) * rim)
    }

    /// The bed under a drop-off, dug down from the sea's own, `h`.
    fn deep(&self, h: f32, d: Drop, x: f32, z: f32) -> f32 {
        let floor = d.floor + 1.6 * fbm2(self.seed ^ 0xDE, x / 31.0, z / 31.0, 2);
        // Broken rock that has come down lies against the wall's foot.
        let talus = 3.5 * (1.0 - smoothstep(0.0, 14.0, d.past - self.wall_m(d.floor)));
        let dug = smoothstep(0.0, 4.0, d.past) * (1.0 - smoothstep(0.6 * DEEP_M, 0.9 * DEEP_M, d.past));
        h + (h.min(floor + talus) - h) * d.share * dug
    }

    /// Raise it on the bed `h`.
    fn raise(&self, h: f32, x: f32, z: f32) -> f32 {
        if !super::in_box(&self.bbox, x, z) {
            return h;
        }
        let out = self.out(x, z);
        let drop = self.drop(x, z, out);
        let h = match drop {
            Some(d) if d.past > 0.0 => self.deep(h, d, x, z),
            _ => h,
        };
        let Some(c) = self.coral(x, z, out, drop) else { return h };
        let top = self.top(c, drop, x, z);
        // The sand in the lanes lies in long low swells of its own, not in
        // the terraces' steps.
        let sand = self.spec.crest_y_m - self.spec.lane_deep_m
            - self.edge_fall(c, drop)
            + 0.5 * fbm2(self.seed ^ 0x5A, x / 19.0, z / 19.0, 2);
        let own = top + (sand.min(top) - top) * c.lane;
        match drop {
            Some(d) if d.past > 0.0 => {
                let wall = (own - self.fallen(d.past, x, z)).max(h);
                let edge = 1.0 - smoothstep(1.0 - WALL, 1.0, c.out);
                let plain = h + (own - h).max(0.0) * edge;
                plain + (wall - plain) * d.share
            }
            _ => h + (own - h).max(0.0) * c.share,
        }
    }
}

/// The light file's name for the clear water over a reef, and how far past
/// the reef it fades into the region's own.
pub const REEF_WATER: &str = "coral_gardens";
const CLEAR_M: f32 = 90.0;

impl Continent {
    /// The clear water over a great reef and the deep beside it, by its share.
    pub(super) fn reef_water(&self, x: f32, z: f32) -> Option<(&'static str, f32)> {
        let off = |r: &Reef| {
            let deep = r.drop(x, z, 1.0).map_or(0.0, |d| d.share);
            r.from_line(x, z) - r.spec.half_m - 0.7 * DEEP_M * deep
        };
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
        for (x, z, _) in all.iter().step_by(2) {
            let h = r.raise(-14.0, *x, *z);
            assert!((-36.0..=r.spec.crest_y_m + 0.4).contains(&h), "{h} at {x}, {z}");
        }
        assert_eq!(r.raise(-3.0, r.bbox[0] - 1.0, r.bbox[1]), -3.0);
    }

    #[test]
    fn its_terraces_are_flat_beds_with_steps_between() {
        let r = gardens();
        let (mut flat, mut steep, mut n) = (0, 0, 0);
        for (x, z, c) in spots(&r).into_iter().filter(|(.., c)| c.lane == 0.0 && c.share == 1.0) {
            let rise = (r.top(c, None, x + 0.5, z) - r.top(c, None, x - 0.5, z)).abs();
            n += 1;
            flat += usize::from(rise < 0.12);
            steep += usize::from(rise > 0.45);
        }
        assert!(flat * 10 > n * 4 && steep * 50 > n, "{flat} flat and {steep} steep of {n}");
    }

    /// From the rim to the bed in a few strides, by faces and ledges, and
    /// back to the sea's own floor far out; nothing of it on the shore's side.
    #[test]
    fn it_ends_in_a_wall_over_the_deep_on_one_side() {
        let r = gardens();
        let bed = |x: f32| -14.0 - 0.08 * (-2480.0 - x).max(0.0);
        for z in [3660.0, 3700.0, 3740.0, 3780.0, 3820.0] {
            let along: Vec<f32> = (0..460).map(|i| -2400.0 - 0.75 * i as f32).map(|x| r.raise(bed(x), x, z)).collect();
            let at = |y: f32| along.iter().position(|h| *h < y).unwrap() as f32 * 0.75;
            let (rim, foot) = (at(-9.0), at(-27.0));
            assert!(foot - rim < 26.0, "from {rim} to {foot} m out at z {z}");
            let last = *along.last().unwrap();
            assert!((last - bed(-2744.25)).abs() < 0.5, "{last} where the sea's own bed begins, z {z}");
            let east = r.raise(-6.0, r.bbox[2] - DEEP_M + 5.0, z);
            assert_eq!(east, -6.0, "dug on the shore's side at z {z}");
        }
    }
}
