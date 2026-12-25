//! The white stag: it stands in the open and looks back, goes on when
//! somebody comes near, and waits for them again a little farther. The last
//! place it leads to is an old hoard. Which leg of its way it is on is the
//! host's word ([`Happening::leg`]); where it is on that leg follows from the
//! clock, so nothing is sent while it stands or walks.
use super::herd::Way;
use super::{Happening, Riches};
use crate::load::{err, LoadError};
use serde::{Deserialize, Serialize};
use solvane_base::ease::smoothstep;

/// How far it runs on once it has shown the hoard.
pub const LEAVES_M: f32 = 150.0;
/// It gathers its pace, and loses it again, over this long.
const STARTS_S: f32 = 1.6;

/// Where on its way a stag is: the stand it goes to, and since when.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Leg {
    pub to: u32,
    pub left_s: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StagDef {
    /// How far from a player it is first seen, metres.
    pub from_m: [f32; 2],
    /// From one stand to the next, and how many of these there are.
    pub leg_m: f32,
    pub legs: u32,
    /// It goes on when somebody is this near.
    pub shy_m: f32,
    pub mps: f32,
    /// What lies in the hoard beside its one piece of gear.
    pub hoard: Riches,
}

impl StagDef {
    /// How long its whole way is.
    pub fn way_m(&self) -> f32 {
        self.leg_m * self.legs as f32 + LEAVES_M
    }

    /// Where along its way it is at `clock_s`, and how fast it goes.
    pub fn stride(&self, leg: Leg, clock_s: f64) -> (f32, f32) {
        let to = self.stand(leg.to);
        let from = self.stand(leg.to.saturating_sub(1));
        let t = (clock_s - leg.left_s).max(0.0) as f32;
        let whole = (to - from) / self.mps + STARTS_S;
        if leg.to == 0 || t >= whole {
            return (to, 0.0);
        }
        // Half a start and half a stop more than at full pace all the way.
        let ramp = |t: f32| {
            (t.min(STARTS_S).powi(2) * 0.5 / STARTS_S + (t - STARTS_S).max(0.0)) * self.mps
        };
        let half = whole * 0.5;
        let gone = if t <= half {
            ramp(t)
        } else {
            to - from - ramp(whole - t)
        };
        (
            from + gone,
            self.mps * smoothstep(0.0, STARTS_S, t.min(whole - t)),
        )
    }

    /// The stand `n`, metres along; after the last one it is gone.
    fn stand(&self, n: u32) -> f32 {
        if n > self.legs {
            self.way_m()
        } else {
            self.leg_m * n as f32
        }
    }

    pub fn way(&self, now: &Happening) -> Way {
        Way::new(&now.way)
    }

    pub(super) fn validate(&self) -> Result<(), LoadError> {
        let rising = self.shy_m < self.from_m[0] && self.from_m[0] <= self.from_m[1];
        if !(rising && self.shy_m > 5.0 && self.leg_m > self.shy_m * 1.5) {
            return err("events.json stag: it is seen from farther than it is shy of, and a leg is longer still");
        }
        if !((2..=30).contains(&self.legs)
            && (1.5..=12.0).contains(&self.mps)
            && self.leg_m > self.mps * STARTS_S * 2.0)
        {
            return err("events.json stag: needs 2 to 30 legs and a deer's pace");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stag_runs_to_its_next_stand_and_waits_there() {
        let d = &crate::test_rules().events.stag;
        for to in [1, d.legs, d.legs + 1] {
            let leg = Leg { to, left_s: 100.0 };
            let mut last = d.stride(leg, 100.0).0;
            assert_eq!(last, d.stand(to - 1));
            for i in 1..=1200 {
                let (along, mps) = d.stride(leg, 100.0 + f64::from(i) * 0.05);
                assert!(
                    (-1e-3..d.mps * 0.055).contains(&(along - last)),
                    "from {last} to {along}"
                );
                assert!((0.0..=d.mps).contains(&mps));
                last = along;
            }
            assert_eq!(d.stride(leg, 200.0), (d.stand(to), 0.0));
        }
        assert_eq!(d.stride(Leg::default(), 5.0), (0.0, 0.0));
    }
}
