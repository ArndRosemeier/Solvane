//! Something large that swims round a pool and snatches at its edge (`Fitting::Lurker`): under
//! which spot of its round it is at any moment, how far the water has swollen there, whom it
//! strikes as it comes up and how it drags them in. Host and picture ask the same functions, so
//! everybody sees the same wake.
use super::{HazardKind, HazardPhase, HazardZone};
use solvane_base::flat;

/// Of the time it has for a spot, it swims for the first part, and the water swells for this
/// share of it. What is left is the snatch.
const SWELLS: f32 = 0.27;
const SNATCHES: f32 = 0.13;
/// The share of the snatch within which it strikes. After that it only drags.
const STRIKES: f32 = 0.35;
/// How fast it drags whom it has caught (m/s).
const DRAGS_MPS: f32 = 6.;
/// Over the water, and under it, that it reaches (m).
const UP_M: f32 = 2.4;
const DOWN_M: f32 = 2.;

impl HazardZone {
    /// It goes round `spots` (on the water), `every_s` for each, as long as `keeper` (a creature)
    /// lives and has nothing better to do.
    pub fn lurker(id: &str, site: &str, spots: &[[f32; 3]], radius_m: f32, every_s: f32, keeper: &str, [harm, foes]: [f32; 2]) -> Self {
        let n = spots.len().max(1) as f32;
        let mid = |i: usize| spots.iter().map(|s| s[i]).sum::<f32>() / n;
        Self {
            id: id.into(),
            site: site.into(),
            kind: HazardKind::Lurker,
            room: 0,
            center: [mid(0), mid(1), mid(2)],
            radius_m,
            height_m: UP_M,
            period_s: every_s,
            warn_frac: SWELLS,
            active_frac: SNATCHES,
            damage_per_tick: harm,
            foes_per_tick: Some(foes),
            push: None,
            flies: None,
            escape_at: spots.first().copied().unwrap_or_default(),
            swims: spots.to_vec(),
            keeper: Some(keeper.into()),
        }
    }

    /// The spot that it makes for now, and the one it comes from.
    fn lurks(&self, host_time_s: f32) -> [[f32; 3]; 2] {
        let n = self.swims.len();
        let k = (host_time_s.max(0.) / self.period_s) as usize % n;
        [self.swims[(k + n - 1) % n], self.swims[k]]
    }

    /// Where the water swells next, or swells now.
    pub fn lurker_spot(&self, host_time_s: f32) -> [f32; 3] {
        self.lurks(host_time_s)[1]
    }

    /// Where it is, on the water over it: on its way in a bow, or under its spot.
    pub fn lurker_at(&self, host_time_s: f32) -> [f32; 3] {
        let [from, to] = self.lurks(host_time_s);
        let swims = 1. - SWELLS - SNATCHES;
        let t = (host_time_s.rem_euclid(self.period_s) / self.period_s / swims).min(1.);
        let t = solvane_base::ease::s_curve(t);
        // A bow towards the middle of its water, where there is room.
        let bow = 4. * t * (1. - t) * 0.3;
        std::array::from_fn(|i| {
            let on = from[i] + (to[i] - from[i]) * t;
            on + (self.center[i] - on) * bow
        })
    }

    /// Whether whoever stands at `feet` is within its reach there now.
    fn in_reach(&self, feet: [f32; 3], host_time_s: f32) -> Option<[f32; 3]> {
        let spot = self.lurker_spot(host_time_s);
        (flat::dist(feet, spot) <= self.radius_m && (-DOWN_M..=UP_M).contains(&(feet[1] - spot[1]))).then_some(spot)
    }

    /// Whether it strikes whoever stands at `feet` this moment.
    pub fn snatches(&self, feet: [f32; 3], host_time_s: f32) -> bool {
        matches!(self.phase_at(host_time_s), HazardPhase::Active(p) if p < STRIKES) && self.in_reach(feet, host_time_s).is_some()
    }

    /// How it drags whoever stands at `feet`: to its spot, x and z in m/s.
    pub(super) fn drags(&self, feet: [f32; 3], host_time_s: f32) -> [f32; 2] {
        let HazardPhase::Active(p) = self.phase_at(host_time_s) else { return [0.; 2] };
        let Some(spot) = self.in_reach(feet, host_time_s) else { return [0.; 2] };
        let far = flat::dist(feet, spot);
        let hard = DRAGS_MPS * (1. - p) * (far / 0.8).min(1.);
        [(spot[0] - feet[0]) / far.max(0.01) * hard, (spot[2] - feet[2]) / far.max(0.01) * hard]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_swims_swells_and_drags_whoever_stayed_into_the_water() {
        let spots = [[0., -98.5, 0.], [20., -98.5, 0.], [10., -98.5, 16.]];
        let z = HazardZone::lurker("lake", "place", &spots, 3.6, 10., "old_one", [30., 60.]);
        // Second leg: from the first spot to the second.
        assert_eq!(z.lurker_at(10.), spots[0]);
        assert_eq!(z.lurker_at(17.), spots[1]);
        let feet = [20., -97.9, 2.8];
        assert!(matches!(z.phase_at(16.5), HazardPhase::Warning(_)) && !z.snatches(feet, 16.5));
        assert!(z.snatches(feet, 18.9) && !z.snatches(feet, 19.9), "one blow as it comes up");
        assert!(!z.snatches(feet, 8.9), "that is another spot's turn");
        assert!(!z.snatches([20., -97.9, 4.], 18.9), "three steps back are enough");
        assert!(!z.snatches([20., -93., 2.8], 18.9), "and so is a ledge");
        let [x, z_mps] = z.carries(feet, 18.9);
        assert!(x.abs() < 0.01 && z_mps < -4., "{x} {z_mps}");
        assert_eq!(z.carries(feet, 14.), [0.; 2]);
    }
}
