//! Rock raised before the rooms are carved: a reef out at sea, a skerry to
//! rest on between two swims, a tower whose top is cut off at a slant. The
//! land itself is higher there, so walking, cover, far views and the rock
//! over a roof all follow from the one height.
use super::{WarrenError, WarrenFile};
use crate::noise::{hash3, unit};
use serde::Deserialize;
use solvane_base::flat::Frame;

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Raise {
    /// The middle of its crest, in map metres (x, height, z).
    pub at: [f32; 3],
    /// Half its width and half its depth at the crest.
    pub half_m: [f32; 2],
    #[serde(default)]
    pub yaw_deg: f32,
    /// How much the crest climbs per metre along its own x and z.
    #[serde(default)]
    pub lean: [f32; 2],
    /// How far its walls run out for each metre they drop.
    pub batter: f32,
    pub form: RaiseForm,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum RaiseForm {
    /// Broken rock: straight sides that meet in corners, beds that step,
    /// and blocks on two fixed strikes standing higher or lower.
    Crag,
    /// Built round, with an even wall and an even crest.
    Round,
    /// A round tower lying on its side along its own z: `at` is the middle of
    /// its upper edge, and its ends are cut off square.
    Fallen,
}

/// Sides of a crag's outline.
const SIDES: i64 = 9;
/// The thickness of a crag's beds, m.
const BED_M: f32 = 2.4;
/// The two joints that cut a crag's crest into blocks, m apart.
const JOINTS_M: [f32; 2] = [9.0, 6.5];
/// How far below its crest a wall is followed: past the deepest sea floor.
const DEEPEST_M: f32 = 160.0;

impl Raise {
    pub(super) fn check(&self, file: &WarrenFile) -> Result<(), WarrenError> {
        let finite = (self.at.iter().chain(&self.half_m).chain(&self.lean))
            .chain([&self.yaw_deg, &self.batter])
            .all(|v| v.is_finite());
        if !finite || self.half_m.iter().any(|h| *h < 3.) || !(0.02..=4.).contains(&self.batter) {
            return Err(WarrenError(format!(
                "{}: invalid raised rock {self:?}",
                file.id
            )));
        }
        Ok(())
    }

    /// The land at (x, z) with this rock on it.
    pub fn height(&self, seed: u64, x: f32, z: f32, ground: f32) -> f32 {
        let far = self.half_m[0].max(self.half_m[1]) + DEEPEST_M * self.batter;
        let [cx, top, cz] = self.at;
        if (x - cx).abs() > far || (z - cz).abs() > far {
            return ground;
        }
        let [u, v] = Frame::new([cx, cz], self.yaw_deg).to_own([x, z]);
        let crest = top + self.lean[0] * u + self.lean[1] * v;
        let raised = match self.form {
            RaiseForm::Round => crest - self.outside_round(u, v).max(0.) / self.batter,
            RaiseForm::Fallen => self.fallen(u, v, crest),
            RaiseForm::Crag => self.crag(seed ^ cx.to_bits() as u64, u, v, crest),
        };
        ground.max(raised)
    }

    /// How far (u, v) lies outside the round crest's edge, m.
    fn outside_round(&self, u: f32, v: f32) -> f32 {
        let [a, b] = self.half_m;
        ((u / a).hypot(v / b) - 1.) * a.min(b)
    }

    /// The upper side of a drum on its side; past its ends the wall drops.
    fn fallen(&self, u: f32, v: f32, crest: f32) -> f32 {
        let [a, b] = self.half_m;
        let across = (u.abs() / a).min(1.);
        let round = a * (1. - (1. - across * across).sqrt());
        let past = (u.abs() - a).max(v.abs() - b).max(0.);
        crest - round - past / self.batter
    }

    /// How far (u, v) lies outside a crag's straight sides, m.
    fn outside_crag(&self, seed: u64, u: f32, v: f32) -> f32 {
        let [a, b] = self.half_m;
        (0..SIDES)
            .map(|k| {
                let turn = (k as f32 + 0.6 * unit(hash3(seed, k, 1))) / SIDES as f32;
                let (s, c) = (turn * std::f32::consts::TAU).sin_cos();
                let reach = (a * s).hypot(b * c) * (0.8 + 0.2 * unit(hash3(seed, k, 2)));
                u * s + v * c - reach
            })
            .fold(f32::MIN, f32::max)
    }

    fn crag(&self, seed: u64, u: f32, v: f32, crest: f32) -> f32 {
        // Blocks between two sets of joints that never run square to each other.
        let i = ((u * 0.94 + v * 0.34) / JOINTS_M[0]).floor() as i64;
        let j = ((v * 0.87 - u * 0.5) / JOINTS_M[1]).floor() as i64;
        let block = unit(hash3(seed ^ 0x51, i, j));
        let out = self.outside_crag(seed, u, v) + (block - 0.5) * JOINTS_M[1] * 0.7;
        // The crest breaks down towards its edge, a bed at a time.
        let shoulder = (out + JOINTS_M[0]).max(0.) * 0.18;
        let drop = if out > 0. {
            shoulder + out / self.batter
        } else {
            shoulder
        };
        let beds = (drop / BED_M + block * 1.4).floor() * BED_M;
        crest - beds - (block - 0.5) * 0.8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raise(form: RaiseForm) -> Raise {
        Raise {
            at: [100., 40., -50.],
            half_m: [30., 20.],
            yaw_deg: 30.,
            lean: [0.5, 0.],
            batter: 0.5,
            form,
        }
    }

    #[test]
    fn raised_rock_stands_on_the_sea_floor_and_never_lowers_the_land() {
        for form in [RaiseForm::Crag, RaiseForm::Round, RaiseForm::Fallen] {
            let r = raise(form);
            assert!(r.height(7, 100., -50., -30.) > 30.);
            for k in 0..400 {
                let (x, z) = ((k % 20) as f32 * 20. - 90., (k / 20) as f32 * 20. - 250.);
                assert!(r.height(7, x, z, -30.) >= -30.);
                assert_eq!(r.height(7, x, z, 90.), 90.);
            }
            assert_eq!(r.height(7, 100. + 112., -50., -30.), -30.);
        }
    }

    #[test]
    fn a_fallen_tower_is_round_across_and_level_along() {
        let r = Raise {
            lean: [0.; 2],
            ..raise(RaiseForm::Fallen)
        };
        let at = |own: [f32; 2]| {
            let [x, z] = Frame::new([100., -50.], 30.).to_world(own);
            r.height(7, x, z, -90.)
        };
        assert!((at([0., 18.]) - 40.).abs() < 0.01 && (at([0., -18.]) - 40.).abs() < 0.01);
        assert!((at([18., 0.]) - 34.).abs() < 0.01 && (at([-29.99, 5.]) - 10.).abs() < 1.);
        assert!(at([0., 24.]) < 33.);
    }

    #[test]
    fn a_round_crest_leans_as_one_plane() {
        let r = raise(RaiseForm::Round);
        let [x, z] = Frame::new([100., -50.], 30.).to_world([20., 4.]);
        assert!((r.height(7, x, z, 0.) - 50.).abs() < 0.01);
        let [x, z] = Frame::new([100., -50.], 30.).to_world([-20., 4.]);
        assert!((r.height(7, x, z, 0.) - 30.).abs() < 0.01);
    }
}
