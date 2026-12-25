//! A realm beyond the Veil: a dungeon on ground of its own, so far out over
//! the sea that nobody can see or swim there. It is a basin of lava in a ring
//! of mountains that hides the sea, with crags standing in the lava. The
//! dungeon's [`OpenAir`](super::OpenAir) then lays its ways over them.
//!
//! The world has one set of places, so fights, camps, sight and co-op need
//! nothing of their own there. What the realm has instead of Solvane's sky is
//! the game's part.
use super::{fbm2, smoothstep, Warren, WarrenError};
use crate::noise::Rng;
use crate::world::P2;
use serde::Deserialize;
use solvane_base::flat;

/// How deep the bed lies under the lava.
const BED_UNDER_M: f32 = 5.0;
/// How many faces a crag has.
const FACES: usize = 7;
/// The sea's bed round the ring.
const SEA_BED_M: f32 = -35.0;

#[derive(Clone, Debug, Deserialize)]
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
    /// The two ends of the ring one comes by: in Solvane, and in here.
    pub gate: RingEnd,
    pub back: RingEnd,
    /// Where the one who holds its door stands (a person with the post
    /// `realm:<id>`), and which way they face.
    pub keeper: RingEnd,
}

/// Where one side of a realm's ring stands: the middle of its sill, and
/// which way its opening faces (0 is +z).
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RingEnd {
    pub at: [f32; 3],
    pub yaw_deg: f32,
}

/// A stump of rock: level ground on top and steep sides in beds.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crag {
    pub at: P2,
    pub top_m: f32,
    pub radius_m: f32,
    /// Its sides, as a rise per metre.
    pub steep: f32,
}

impl Realm {
    pub(super) fn check(&self, id: &str) -> Result<(), WarrenError> {
        let rings = [0., self.basin_m, self.ring_m, self.foot_m];
        let fine = rings.windows(2).all(|r| r[1] > r[0] + 20.)
            && self.crest_m > self.lava_m + 20.
            && self.holds(self.back.at[0], self.back.at[2])
            && !self.holds(self.gate.at[0], self.gate.at[2])
            && self.lava_m > BED_UNDER_M
            && self.crags.iter().all(|c| c.radius_m > 0. && c.steep >= 0.5);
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
        (self.crags.iter()).map(|c| c.height(seed, x, z, rough, bed)).fold(ring, f32::max)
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

    /// The realm's lava, for feet at `p` that no bridge carries.
    pub(super) fn realm_lava(&self, p: [f32; 3]) -> Option<f32> {
        let r = self.realm()?;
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
}
