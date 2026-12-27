//! A realm beyond the Veil: a dungeon on ground of its own, so far out over
//! the sea that nobody can see or swim there. It is a basin of lava in a ring
//! of mountains that hides the sea, with crags standing in the lava. The
//! dungeon's [`OpenAir`](super::OpenAir) then lays its ways over them.
//!
//! The world has one set of places, so fights, camps, sight and co-op need
//! nothing of their own there. What the realm has instead of Solvane's sky is
//! the game's part.
use super::{chamber_to_map, fbm2, smoothstep, PieceKind, Warren, WarrenError};
use crate::noise::Rng;
use crate::world::P2;
use serde::Deserialize;
use solvane_base::flat;

/// How deep the bed lies under the lava.
const BED_UNDER_M: f32 = 5.0;
/// How many faces a crag has.
const FACES: usize = 7;
/// How deep a pan is, and how high its rim stands over what lies in it.
const PAN_DEEP_M: f32 = 3.0;
const PAN_RIM_M: f32 = 0.8;
/// How wide the rim is, and the sides of a pan, as a rise per metre.
const RIM_WIDE_M: f32 = 3.0;
const PAN_STEEP: f32 = 5.0;
/// How far the lava lies under the lip it runs over.
const LIP_M: f32 = 0.5;
/// The sea's bed round the ring.
const SEA_BED_M: f32 = -35.0;

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Realm {
    /// Its middle, clear of the map's bounds by more than one can see.
    pub at: P2,
    /// The biome whose ground, rock and stones it has.
    pub ground: String,
    /// The height of the lava, and how far it reaches from the middle.
    pub lava_m: f32,
    pub basin_m: f32,
    /// The ring's crest: how high, and how far from the middle.
    pub crest_m: f32,
    pub ring_m: f32,
    /// Where the ring has come down to the bed of the sea.
    pub foot_m: f32,
    /// What stands in the lava.
    pub crags: Vec<Crag>,
    /// Lava that stands higher than the lake, and what joins one to the next.
    #[serde(default)]
    pub pans: Vec<Pan>,
    #[serde(default)]
    pub falls: Vec<Fall>,
    /// The two ends of the ring one comes by: in Solvane, and in here.
    pub gate: RingEnd,
    pub back: RingEnd,
    /// Where the one who holds its door stands (a person with the post
    /// `realm:<id>`), and which way they face.
    pub keeper: RingEnd,
}

/// Where one side of a realm's ring stands: the middle of its sill, and
/// which way its opening faces (0 is +z).
#[derive(Clone, Copy, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct RingEnd {
    pub at: [f32; 3],
    pub yaw_deg: f32,
}

/// A stump of rock: level ground on top and steep sides in beds.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Crag {
    pub at: P2,
    pub top_m: f32,
    pub radius_m: f32,
    /// Its sides, as a rise per metre.
    pub steep: f32,
}

/// Lava in a pan of rock over the lake: so far to either side of a line, or
/// round a single point.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Pan {
    pub line: Vec<P2>,
    pub half_m: f32,
    pub level_m: f32,
}

/// Lava between two levels, over a lip cut into the higher one's rim.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Fall {
    /// Where it lies in the lower lava, and where in the higher.
    pub low: P2,
    pub high: P2,
    pub half_m: f32,
    pub low_m: f32,
    pub high_m: f32,
}

/// How far (x, z) lies from the way from `a` to `b`.
fn off_way([x, z]: P2, a: P2, b: P2) -> f32 {
    let (run, to) = ([b[0] - a[0], b[1] - a[1]], [x - a[0], z - a[1]]);
    let long = run[0] * run[0] + run[1] * run[1];
    let t = ((to[0] * run[0] + to[1] * run[1]) / long.max(1e-6)).clamp(0., 1.);
    flat::dist([x, z], [a[0] + run[0] * t, a[1] + run[1] * t])
}

impl Pan {
    /// Metres outside its shore, which wanders; negative over the lava.
    pub fn out(&self, seed: u64, x: f32, z: f32) -> f32 {
        let first = self.line.first().map_or(f32::MAX, |a| flat::dist([x, z], *a));
        let near = self.line.windows(2).fold(first, |d, w| d.min(off_way([x, z], w[0], w[1])));
        if near > self.half_m + 60. {
            return near - self.half_m;
        }
        near - self.half_m + fbm2(seed ^ 0x54, x * 0.07, z * 0.07, 3) * 6.
    }

    /// The bed, the rim and the sides, which fall away to the lake.
    fn height(&self, seed: u64, x: f32, z: f32, rough: f32, bed: f32) -> f32 {
        let out = self.out(seed, x, z);
        let rim = self.level_m + PAN_RIM_M;
        if out < RIM_WIDE_M {
            return self.level_m - PAN_DEEP_M + (rim - self.level_m + PAN_DEEP_M) * smoothstep(-2.5, 1., out);
        }
        let tall = rim - bed;
        let down = ((out - RIM_WIDE_M + rough * 5.).max(0.) * PAN_STEEP / tall).min(1.);
        rim - tall * in_beds(down, (tall / 9.).round().max(1.))
    }
}

impl Fall {
    /// Metres outside the strip it runs in.
    pub fn out(&self, x: f32, z: f32) -> f32 {
        off_way([x, z], self.low, self.high) - self.half_m
    }

    /// The land under it: no rim stands in its way at either end.
    fn cut(&self, h: f32) -> f32 {
        let low = self.low_m + PAN_RIM_M + 0.3;
        if h < low { h.min(self.low_m - LIP_M) } else { h.min(self.high_m - LIP_M) }
    }
}

impl Realm {
    /// Metres from (x, z) to the nearest lava over the lake; negative in it.
    pub fn off_high_lava(&self, seed: u64, x: f32, z: f32) -> f32 {
        let pans = self.pans.iter().map(|p| p.out(seed, x, z));
        pans.chain(self.falls.iter().map(|f| f.out(x, z))).fold(f32::MAX, f32::min)
    }

    pub(super) fn check(&self, id: &str) -> Result<(), WarrenError> {
        let rings = [0., self.basin_m, self.ring_m, self.foot_m];
        let fine = rings.windows(2).all(|r| r[1] > r[0] + 20.)
            && self.crest_m > self.lava_m + 20.
            && self.holds(self.back.at[0], self.back.at[2])
            && !self.holds(self.gate.at[0], self.gate.at[2])
            && self.lava_m > BED_UNDER_M
            && self.crags.iter().all(|c| c.radius_m > 0. && c.steep >= 0.5)
            && self.pans.iter().all(|p| !p.line.is_empty() && p.half_m > 3. && p.level_m > self.lava_m + 8.)
            && self.falls.iter().all(|f| f.half_m > 0. && f.high_m > f.low_m + 4. && f.low_m >= self.lava_m);
        if fine {
            Ok(())
        } else {
            Err(WarrenError(format!("{id}: the realm's ground is out of measure")))
        }
    }

    pub fn holds(&self, x: f32, z: f32) -> bool {
        flat::dist([x, z], self.at) < self.foot_m
    }

    /// Metres of land left before the sea.
    pub fn inland(&self, x: f32, z: f32) -> f32 {
        self.foot_m - flat::dist([x, z], self.at)
    }

    /// The ground before the dungeon's ways are laid over it.
    pub fn height(&self, seed: u64, x: f32, z: f32) -> f32 {
        let away = flat::dist([x, z], self.at);
        // The shore of the basin wanders, and the crest has teeth.
        let far = away + fbm2(seed ^ 0x51, x * 0.012, z * 0.012, 3) * 34.;
        let teeth = fbm2(seed ^ 0x52, x * 0.02, z * 0.02, 4);
        let bed = self.lava_m - BED_UNDER_M;
        if far > self.ring_m {
            let down = smoothstep(self.ring_m, self.foot_m, far.max(away));
            return self.crest_m + teeth * 40. * (1. - down) + (SEA_BED_M - self.crest_m) * down;
        }
        let up = ((far - self.basin_m) / (self.ring_m - self.basin_m)).clamp(0., 1.);
        let ring = bed + (self.crest_m + teeth * 40. - bed) * in_beds(up, 7.);
        let rough = fbm2(seed ^ 0x53, x * 0.05, z * 0.05, 3);
        let rock = (self.crags.iter()).map(|c| c.height(seed, x, z, rough, bed)).fold(ring, f32::max);
        // A pan is cut into whatever stands in its way, and no blade of rock
        // is left standing on its rim.
        let rock = (self.pans.iter()).fold(rock, |h, p| {
            let (out, own) = (p.out(seed, x, z), p.height(seed, x, z, rough, bed));
            if out < 0. || (out < RIM_WIDE_M && h > p.level_m + PAN_RIM_M + 2.) { own } else { h.max(own) }
        });
        (self.falls.iter()).filter(|f| f.out(x, z) < 0.).fold(rock, |h, f| f.cut(h))
    }
}

impl Crag {
    /// Metres outside its top, which is broken off along seven faces.
    fn out(&self, seed: u64, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.at[0], z - self.at[1]);
        let mut own = Rng::new(seed ^ (self.at[0] * 7. + self.at[1] * 131.).to_bits() as u64);
        (0..FACES).fold(f32::MIN, |out, k| {
            let [sin, cos] = flat::toward((k as f32 + own.range([-0.28, 0.28])) * 360. / FACES as f32);
            out.max(dx * sin + dz * cos - self.radius_m * own.range([0.86, 1.1]))
        })
    }

    fn height(&self, seed: u64, x: f32, z: f32, rough: f32, bed: f32) -> f32 {
        let tall = self.top_m - bed;
        // Too far off for any of its rock to reach.
        if flat::dist([x, z], self.at) > self.radius_m * 1.6 + tall / self.steep + 12. {
            return bed;
        }
        let out = self.out(seed, x, z) + rough * 5.;
        if out <= 0. {
            return self.top_m + rough * 2.;
        }
        let down = (out * self.steep / tall).min(1.);
        self.top_m + rough * 2. * (1. - down) - tall * in_beds(down, (tall / 9.).round().max(1.))
    }
}

/// 0..1 climbed in `beds` steps of rock with sloping ledges between them.
fn in_beds(t: f32, beds: f32) -> f32 {
    let k = t * beds;
    let step = k.fract();
    ((k.floor() + step * 0.25 + 0.75 * smoothstep(0.55, 0.95, step)) / beds).min(1.)
}

impl Warren {
    pub fn realm(&self) -> Option<&Realm> {
        self.file.realm.as_ref()
    }

    /// The ground of its realm at (x, z), its ways laid over it.
    pub fn realm_height(&self, x: f32, z: f32) -> Option<f32> {
        let r = self.realm().filter(|r| r.holds(x, z))?;
        Some(self.shape_height(x, z, r.height(self.file.seed, x, z)))
    }

    /// Whether whoever keeps to the ways of the dungeon can come within
    /// `reach_m` of `p`. Outside a realm that is everywhere; in one the city
    /// and the mountains stand beyond lava that nobody crosses.
    pub fn walks_near(&self, p: [f32; 3], reach_m: f32) -> bool {
        let far = |points: &[[f32; 3]], high_m: f32| {
            let floors = points.iter().map(|q| q[1]);
            p[1] < floors.clone().fold(f32::MAX, f32::min) - reach_m || p[1] > floors.fold(f32::MIN, f32::max) + high_m + reach_m
        };
        let along = |points: &[[f32; 3]], wide_m: f32| {
            points.windows(2).any(|w| off_way([p[0], p[2]], [w[0][0], w[0][2]], [w[1][0], w[1][2]]) < wide_m * 0.5 + reach_m)
        };
        if !self.realm().is_some_and(|r| r.holds(p[0], p[2])) {
            return true;
        }
        self.file.pieces.iter().any(|d| match &d.kind {
            PieceKind::Tunnel { points, width_m, height_m, .. } => !far(points, *height_m) && along(points, *width_m),
            PieceKind::Cut { points, width_m } => !far(points, 0.) && along(points, *width_m),
            PieceKind::Chamber { at, size, yaw_deg, .. } => {
                let (x, z) = chamber_to_map(-yaw_deg, [p[0] - at[0], p[2] - at[2]]);
                let off = [x.abs() - size[0], z.abs() - size[2]].map(|v| v.max(0.));
                !far(&[*at], size[1]) && off[0].hypot(off[1]) < reach_m
            }
            PieceKind::Shaft { at, radius_m, ramp_from_y, .. } => {
                !far(&[*at], ramp_from_y - at[1]) && flat::dist(*at, p) < radius_m + reach_m
            }
        })
    }

    /// The realm's lava, for feet at `p` that no bridge carries.
    pub(super) fn realm_lava(&self, p: [f32; 3]) -> Option<f32> {
        let r = self.realm()?;
        let level = |pan: &Pan| (pan.level_m - PAN_DEEP_M - 1. ..pan.level_m + 1.).contains(&p[1]);
        if let Some(pan) = r.pans.iter().find(|pan| level(pan) && pan.out(self.file.seed, p[0], p[2]) < 0.) {
            return Some(pan.level_m);
        }
        let over = p[1] < r.lava_m + 1. && flat::dist([p[0], p[2]], r.at) < r.ring_m;
        over.then_some(r.lava_m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn realm() -> Realm {
        serde_json::from_value(serde_json::json!({
            "at": [0, 0], "ground": "g", "lava_m": 40, "basin_m": 300, "crest_m": 180, "ring_m": 420, "foot_m": 700,
            "crags": [{"at": [50, 0], "top_m": 90, "radius_m": 30, "steep": 4}],
            "gate": {"at": [2000, 0, 0], "yaw_deg": 0}, "back": {"at": [50, 90, 9], "yaw_deg": 180}, "keeper": {"at": [50, 90, 0], "yaw_deg": 0}
        }))
        .unwrap()
    }

    /// Lava in the middle, a crag out of it, a ring that hides the sea all
    /// the way round, and the bed of the sea at its foot.
    #[test]
    fn a_ring_of_mountains_hides_the_sea_from_the_lava() {
        let r = realm();
        r.check("r").unwrap();
        assert!(r.height(5, -100., 0.) < r.lava_m);
        assert!(r.height(5, 50., 0.) > r.lava_m + 40.);
        for k in 0..24 {
            let [x, z] = flat::toward(k as f32 * 15.);
            let crest = (300..560).step_by(10).map(|d| r.height(5, x * d as f32, z * d as f32)).fold(0., f32::max);
            assert!(crest > r.crest_m - 30., "{k}: {crest}");
            assert!((r.height(5, x * 699., z * 699.) - SEA_BED_M).abs() < 4., "{k}");
        }
    }

    /// A pan holds its lava behind a rim all round, but for where it runs over.
    #[test]
    fn a_pan_holds_its_lava_and_a_fall_opens_its_rim() {
        let mut r = realm();
        r.crags.clear();
        r.pans = vec![Pan { line: vec![[-100., 0.], [-60., 0.]], half_m: 14., level_m: 80. }];
        r.falls = vec![Fall { low: [-80., 60.], high: [-80., 6.], half_m: 5., low_m: 40., high_m: 80. }];
        r.check("r").unwrap();
        assert!((r.height(5, -80., 0.) - 77.).abs() < 0.1);
        let crest = |x: f32, s: f32| (0..60).map(|k| r.height(5, x, s * k as f32)).fold(0., f32::max);
        for x in [-100., -90., -70., -60.] {
            assert!(crest(x, 1.) > 80.5 && crest(x, -1.) > 80.5, "{x}");
        }
        assert!(crest(-80., -1.) > 80.5 && crest(-80., 1.) < 79.6);
        assert!(r.off_high_lava(5, -80., 30.) < 0. && r.off_high_lava(5, 100., 0.) > 20.);
    }

    /// Whoever comes through a ring stands on a floor on either side, with
    /// room before the one who holds the door.
    #[test]
    fn both_ends_of_the_ring_of_flame_open_onto_a_floor() {
        let dir = solvane_base::repo::data().join("dungeons");
        let [veil, roost] = ["veil_of_flame", "sky_roost_of_vaelryx"].map(|id| Warren::load(&dir, id).unwrap());
        let r = veil.realm().unwrap();
        let ahead = |e: &RingEnd, d: f32| flat::ahead(e.at, e.yaw_deg, d);
        for d in [0.5, 2.5, 4.] {
            let [x, _, z] = ahead(&r.back, d);
            let floor = veil.realm_height(x, z).unwrap();
            assert!((floor - r.back.at[1]).abs() < 0.2, "within, {d} m: {floor}");
            let [x, _, z] = ahead(&r.gate, d);
            let floor = roost.dry_floor_below([x, r.gate.at[1] + 1., z], 3.);
            assert!(floor.is_some_and(|f| (f - r.gate.at[1]).abs() < 0.6), "in the gallery, {d} m: {floor:?}");
        }
        let [x, _, z] = r.keeper.at;
        assert!((veil.realm_height(x, z).unwrap() - r.keeper.at[1]).abs() < 0.2);
        assert!(flat::dist(r.keeper.at, r.back.at) > 8.);
    }

    /// The ring's keeper, every room and every bridge lie by the ways; the
    /// city in the lava and the mountains round it do not.
    #[test]
    fn the_ways_of_a_realm_are_near_and_its_far_land_is_not() {
        let dir = solvane_base::repo::data().join("dungeons");
        let veil = Warren::load(&dir, "veil_of_flame").unwrap();
        let r = veil.realm().unwrap();
        assert!(veil.walks_near(r.keeper.at, 1.) && veil.walks_near(r.back.at, 1.));
        for c in &veil.file().crossings {
            let mid = [0, 1, 2].map(|k| (c.from[k] + c.to[k]) * 0.5);
            assert!(veil.walks_near(mid, 1.), "{mid:?}");
            assert!(!veil.walks_near([mid[0], r.lava_m - 30., mid[2]], 12.));
        }
        for d in (0..12).map(|k| flat::toward(k as f32 * 30.)) {
            let far = [r.at[0] + d[0] * r.ring_m, r.crest_m, r.at[1] + d[1] * r.ring_m];
            assert!(!veil.walks_near(far, 12.), "{far:?}");
        }
        // (The gate stands in the world everyone walks in.)
        assert!(veil.walks_near(r.gate.at, 0.));
    }
}
