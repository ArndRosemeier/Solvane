//! Craters: where a star came down. The land they change is asked for from
//! many threads at once, and a height is asked for millions of times, so the
//! list ([`Craters`]) only ever grows and is read without a lock.
use engine_procgen::ease::smoothstep;
use engine_procgen::rng::hash2i;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// One crater: a bowl with a broken, thrown-up rim.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, engine_shelf::Keep)]
pub struct Crater {
    /// Its middle, metres on the map (x, z).
    pub at: [f32; 2],
    /// From the middle to the top of the rim.
    pub radius_m: f32,
    /// How far the floor lies under the land that was there.
    pub depth_m: f32,
    pub seed: u32,
}

/// Rays of a crater: the rim and the burnt ground differ from one to the next.
const RAYS: i32 = 13;
/// Where the thrown-up earth and where the burnt ground end, in radii.
const EARTH_REACH: f32 = 1.9;
const SCORCH_REACH: f32 = 3.2;

impl Crater {
    /// Beyond this from its middle nothing of the land differs, metres.
    pub fn reach_m(&self) -> f32 {
        self.radius_m * SCORCH_REACH
    }

    /// The box it lies in: lowest and highest corner (x, z).
    pub fn bounds(&self) -> [[f32; 2]; 2] {
        let r = self.reach_m();
        [
            [self.at[0] - r, self.at[1] - r],
            [self.at[0] + r, self.at[1] + r],
        ]
    }

    /// How far out a point lies in radii, and which way (a number of rays
    /// round). `None` beyond everything the crater changes.
    fn polar(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let (dx, dz) = (x - self.at[0], z - self.at[1]);
        let r = self.reach_m();
        if dx.abs() >= r || dz.abs() >= r {
            return None;
        }
        let out = (dx * dx + dz * dz).sqrt() / self.radius_m;
        let round = (dz.atan2(dx) / std::f32::consts::TAU + 0.5) * RAYS as f32;
        (out < SCORCH_REACH).then_some((out, round))
    }

    /// A number of its own for each ray, 0..1, running straight from one ray
    /// to the next: an edge of planes, not a wave.
    fn ray(&self, round: f32, what: u32) -> f32 {
        let k = round.floor();
        let of = |k: i32| {
            let n = hash2i(self.seed ^ what, k.rem_euclid(RAYS), 7);
            (n >> 8) as f32 / (1u32 << 24) as f32
        };
        let (a, b) = (of(k as i32), of(k as i32 + 1));
        a + (b - a) * (round - k)
    }

    /// How much higher (or lower) the land lies here than it did, metres.
    pub fn relief(&self, x: f32, z: f32) -> f32 {
        let Some((out, round)) = self.polar(x, z) else {
            return 0.0;
        };
        // The rim stands nearer or farther by the ray.
        let out = out / (0.88 + 0.24 * self.ray(round, 0x51));
        if out >= EARTH_REACH {
            return 0.0;
        }
        let rim = self.depth_m * (0.16 + 0.34 * self.ray(round, 0x9E));
        if out < 1.0 {
            // A flat floor where the star lies, then ever steeper to the rim.
            let up = ((out - 0.22) / 0.78).max(0.0);
            -self.depth_m + (self.depth_m + rim) * up * up.sqrt()
        } else {
            let away = 1.0 - (out - 1.0) / (EARTH_REACH - 1.0);
            rim * away * away
        }
    }

    /// How burnt and torn up the ground is, 0..1: all of the bowl and the
    /// rim, then rays that reach out unevenly.
    pub fn scorch(&self, x: f32, z: f32) -> f32 {
        let Some((out, round)) = self.polar(x, z) else {
            return 0.0;
        };
        let reach = 1.45 + (SCORCH_REACH - 1.45) * self.ray(round * 2.0, 0x3D).powi(2);
        1.0 - smoothstep(1.25, reach, out)
    }
}

/// How many craters one run of the game can hold. A star falls every few
/// hours of play, so this is weeks of it.
const HELD: usize = 64;

/// The craters of a land. Only ever added to.
#[derive(Debug, Default, engine_shelf::Keep)]
pub struct Craters {
    held: Slots,
}

#[derive(Debug, engine_shelf::Keep)]
struct Slots([OnceLock<Crater>; HELD]);

impl Default for Slots {
    fn default() -> Self {
        Slots(std::array::from_fn(|_| OnceLock::new()))
    }
}

impl Craters {
    /// What sets the land apart from one without craters, for a piece on
    /// disk ([`engine_shelf`]) that was made from its heights.
    pub fn print(&self) -> engine_shelf::Print {
        engine_shelf::Print::of(format!("{:?}", self.iter().collect::<Vec<_>>()).as_bytes())
    }

    /// Add a crater. False when it is there already; an error when no more fit.
    pub fn add(&self, crater: Crater) -> Result<bool, String> {
        for slot in &self.held.0 {
            let mut mine = false;
            let held = slot.get_or_init(|| {
                mine = true;
                crater
            });
            if mine {
                return Ok(true);
            }
            if *held == crater {
                return Ok(false);
            }
        }
        Err(format!("this land already has {HELD} craters"))
    }

    pub fn iter(&self) -> impl Iterator<Item = &Crater> {
        self.held.0.iter().map_while(OnceLock::get)
    }

    /// See [`Crater::relief`].
    pub fn relief(&self, x: f32, z: f32) -> f32 {
        self.iter().map(|c| c.relief(x, z)).sum()
    }

    /// See [`Crater::scorch`].
    pub fn scorch(&self, x: f32, z: f32) -> f32 {
        self.iter().map(|c| c.scorch(x, z)).fold(0.0, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: Crater = Crater {
        at: [100.0, -50.0],
        radius_m: 8.0,
        depth_m: 3.0,
        seed: 5,
    };

    #[test]
    fn a_crater_is_a_bowl_with_a_rim_and_ends() {
        let [x, z] = ONE.at;
        assert_eq!(ONE.relief(x, z), -3.0);
        let mut rims = vec![];
        for k in 0..72 {
            let (s, c) = (k as f32 * 5.0).to_radians().sin_cos();
            let along = |r: f32| ONE.relief(x + s * r, z + c * r);
            let top = (0..200).map(|i| along(i as f32 * 0.1)).fold(f32::MIN, f32::max);
            rims.push(top);
            assert!(top > 0.3 && top < 1.6, "rim {top}");
            // Climbable: no wall between two voxels.
            for i in 0..200 {
                let step = (along(i as f32 * 0.1 + 1.0) - along(i as f32 * 0.1)).abs();
                assert!(step < 1.3, "{step} m in one metre");
            }
            assert_eq!(along(ONE.reach_m()), 0.0);
            assert_eq!(ONE.scorch(x + s * 4.0, z + c * 4.0), 1.0);
            assert_eq!(ONE.scorch(x + s * 26.0, z + c * 26.0), 0.0);
        }
        let (low, high) = (rims.iter().copied().fold(9.0, f32::min), rims.iter().copied().fold(0.0, f32::max));
        assert!(high - low > 0.4, "an even rim: {low} to {high}");
    }

    #[test]
    fn craters_are_added_once_and_only_so_many() {
        let land = Craters::default();
        assert_eq!(land.relief(100.0, -50.0), 0.0);
        assert_eq!(land.add(ONE), Ok(true));
        assert_eq!(land.add(ONE), Ok(false));
        assert_eq!(land.relief(100.0, -50.0), -3.0);
        for seed in 100..163 {
            assert_eq!(land.add(Crater { at: [0.0, 0.0], seed, ..ONE }), Ok(true));
        }
        assert!(land.add(Crater { seed: 9, ..ONE }).is_err());
        assert_eq!(land.iter().count(), HELD);
    }
}
