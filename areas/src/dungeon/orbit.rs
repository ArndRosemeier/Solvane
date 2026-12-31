//! Stones that circle a middle in a steady beat (`Fitting::Orbit`): where each of them is at any
//! moment, whom it strikes and where it shoves them. Host and picture ask the same functions.
use super::{HazardKind, HazardZone};
use solvane_base::flat;
use std::f32::consts::TAU;

/// Half a stone, and half of whoever stands in its way (m).
pub const STONE_M: f32 = 0.8;
const BODY_M: f32 = 0.35;
/// How high the middle of a stone flies over the floor (m).
pub const FLIES_M: f32 = 0.95;
/// How fast a stone pushes aside whom it does not take along (m/s).
const ASIDE_MPS: f32 = 2.5;

impl HazardZone {
    /// `stones` in a ring round `at`, once round in `period_s`; `harm` to whom they strike, and to an enemy.
    pub fn orbit(id: &str, site: &str, at: [f32; 3], radius_m: f32, period_s: f32, stones: u8, [harm, foes]: [Option<f32>; 2]) -> Self {
        Self {
            id: id.into(),
            site: site.into(),
            kind: HazardKind::Orbit { stones },
            room: 0,
            center: at,
            radius_m,
            height_m: 1.9,
            period_s,
            warn_frac: 0.,
            active_frac: 1.,
            damage_per_tick: harm.unwrap_or_default(),
            foes_per_tick: foes,
            push: None,
            flies: None,
            escape_at: [at[0], at[1], at[2] + radius_m + STONE_M + 1.],
            swims: vec![],
            keeper: None,
        }
    }

    /// How many stones circle here.
    pub fn stones(&self) -> usize {
        match self.kind {
            HazardKind::Orbit { stones } => stones as usize,
            _ => 0,
        }
    }

    /// The angle of stone `k`, on a course that runs from +z to +x.
    pub fn stone_angle(&self, k: usize, host_time_s: f32) -> f32 {
        TAU * (host_time_s.rem_euclid(self.period_s) / self.period_s + k as f32 / self.stones().max(1) as f32)
    }

    /// Its middle.
    pub fn stone_at(&self, k: usize, host_time_s: f32) -> [f32; 3] {
        let (sin, cos) = self.stone_angle(k, host_time_s).sin_cos();
        let [x, y, z] = self.center;
        [x + sin * self.radius_m, y + FLIES_M, z + cos * self.radius_m]
    }

    /// Which way the stone that strikes whoever stands at `feet` shoves them (x, z in m/s):
    /// along with it, and off its course to the side on which they stand.
    pub fn struck_by_stone(&self, feet: [f32; 3], host_time_s: f32) -> Option<[f32; 2]> {
        if !(-0.8..self.height_m).contains(&(feet[1] - self.center[1])) {
            return None;
        }
        let k = (0..self.stones()).find(|k| flat::dist(feet, self.stone_at(*k, host_time_s)) < STONE_M + BODY_M)?;
        let (sin, cos) = self.stone_angle(k, host_time_s).sin_cos();
        let along = TAU * self.radius_m / self.period_s;
        let aside = if flat::dist(feet, self.center) < self.radius_m { -ASIDE_MPS } else { ASIDE_MPS };
        Some([cos * along + sin * aside, -sin * along + cos * aside])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stone_comes_by_on_its_beat_and_shoves_along_and_aside() {
        let ring = HazardZone::orbit("ring", "spire", [10., 48., 0.], 9., 12., 2, [Some(20.), None]);
        // Two stones in 12 s: one every 6 s at any place on the course.
        let feet = [10., 48., 9.3];
        let hits: Vec<bool> = (0..240).map(|i| ring.struck_by_stone(feet, i as f32 * 0.05).is_some()).collect();
        let came = hits.windows(2).filter(|w| !w[0] && w[1]).count();
        assert_eq!(came, 2);
        let [x, z] = ring.struck_by_stone(feet, 0.).unwrap();
        assert!((x - TAU * 9. / 12.).abs() < 0.01 && z > 2., "{x} {z}");
        assert!(ring.struck_by_stone([10., 48., 8.6], 0.).unwrap()[1] < -2.);
        assert!(ring.struck_by_stone([10., 48., 11.2], 0.).is_none(), "close to the wall it passes");
        assert!(ring.struck_by_stone([10., 44., 9.], 0.).is_none(), "and over the floor below");
    }
}
