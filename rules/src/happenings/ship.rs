//! The travelling merchant ship: it comes in from the open sea to a strand
//! near one of the harbours, another each time, and lies there at anchor
//! while its captain sells from a stall on the sand. Which strand is the
//! host's draw and travels as the [`Happening`]; where the hull and its boat
//! are follows from the clock.
use super::{Happening, Way};
use crate::load::{err, LoadError};
use crate::trade::Market;
use serde::Deserialize;
use solvane_base::ease::smoothstep;
use solvane_base::flat;

/// From its middle to its bow, metres.
const BOW_M: f32 = 16.0;
/// The stall goes up and comes down in this time, seconds.
const PITCHES_S: f64 = 3.0;

/// A strand the captain sells on.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Landing {
    /// Which harbour it is near, for whoever reads the data.
    pub id: String,
    /// The stall on dry sand: x, z and the way it looks, inland.
    pub stall: [f32; 3],
    /// The ship at anchor: x, z and its heading, the open sea on its right.
    pub ship: [f32; 3],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipDef {
    /// Who sells (a person of `quests.json`).
    pub captain: String,
    /// It comes to a strand only when a player is this near.
    pub within_m: f32,
    /// How long it takes to come in, and to be gone.
    pub sails_s: f64,
    /// How long its boat takes to the strand, and back.
    pub rows_s: f64,
    /// How many levels under and over the land's its wares are for.
    pub levels: [u32; 2],
    pub landings: Vec<Landing>,
}

/// Where the ship is, and how much of its sail is set, 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Berth {
    pub at: [f32; 2],
    pub yaw_deg: f32,
    pub sail: f32,
}

impl ShipDef {
    /// The strand an event is on.
    pub fn landing(&self, now: &Happening) -> Option<&Landing> {
        self.landings
            .iter()
            .find(|l| l.stall[0] == now.at[0] && l.stall[1] == now.at[2])
    }

    /// How far its boat is, 0 at the ship and 1 on the strand.
    pub fn boat(&self, now: &Happening, clock_s: f64) -> f32 {
        let at_anchor =
            (clock_s - now.starts_s - self.sails_s).min(now.ends_s - self.sails_s - clock_s);
        smoothstep(0.0, 1.0, (at_anchor / self.rows_s) as f32)
    }

    /// How far the stall is up, 0..1: whole while the captain sells.
    pub fn stall(&self, now: &Happening, clock_s: f64) -> f32 {
        let ashore = self.sails_s + self.rows_s;
        let since = (clock_s - now.starts_s - ashore).min(now.ends_s - ashore - clock_s);
        (since / PITCHES_S).clamp(0.0, 1.0) as f32
    }

    /// Whether the captain stands at the stall and sells.
    pub fn sells(&self, now: &Happening, clock_s: f64) -> bool {
        self.stall(now, clock_s) == 1.0
    }

    /// What the wares are made for: the captain's stock is a capital's.
    pub fn market(&self, now: &Happening) -> Market {
        let [under, over] = self.levels;
        Market {
            levels: [now.level.saturating_sub(under).max(1), now.level + over],
            capital: true,
        }
    }

    /// Where the ship is at `clock_s`. Its way ([`Happening::way`]) is one
    /// line, in from the sea, over its anchor and out again.
    pub fn berth(&self, now: &Happening, clock_s: f64) -> Option<Berth> {
        let [x, z, _] = self.landing(now)?.ship;
        let anchor = now.way.iter().position(|&p| p == [x, z])?;
        let (way, lies) = (Way::new(&now.way), Way::new(&now.way[..=anchor]).long());
        let come = ((clock_s - now.starts_s) / self.sails_s).clamp(0.0, 1.0) as f32;
        let go = ((clock_s - now.ends_s + self.sails_s) / self.sails_s).clamp(0.0, 1.0) as f32;
        // It loses its way as it comes in, and gathers it again.
        let along = lies * (1.0 - (1.0 - come).powf(1.5)) + (way.long() - lies) * go.powf(1.5);
        // As long as it is, it feels a bend before it is there.
        let [aft, fore] = [-BOW_M, BOW_M].map(|m| way.at((along + m).clamp(0.0, way.long())));
        Some(Berth {
            at: way.at(along),
            yaw_deg: flat::yaw_to(aft, fore),
            sail: ((1.0 - come + go) * 5.0).min(1.0),
        })
    }

    pub(super) fn validate(&self, lasts_s: f64) -> Result<(), LoadError> {
        let ashore = self.sails_s + self.rows_s;
        if self.landings.len() < 2
            || self.sails_s < 60.0
            || self.rows_s < 10.0
            || lasts_s < ashore * 4.0
        {
            return err("events.json ship: needs two strands, and most of its time at anchor");
        }
        if self.captain.is_empty() || self.within_m <= 0.0 {
            return err("events.json ship: needs a captain and a distance");
        }
        for l in &self.landings {
            let far = flat::dist([l.stall[0], l.stall[1]], [l.ship[0], l.ship[1]]);
            if !(20.0..=120.0).contains(&far) {
                return err(format!(
                    "events.json ship `{}`: it lies {far} m off its stall, not 20 to 120",
                    l.id
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::happenings::Kind;
    use crate::test_rules;

    #[test]
    fn the_ship_comes_in_from_the_sea_lies_still_and_sails_without_a_jump() {
        let e = &test_rules().events;
        let def = &e.ship;
        for l in &def.landings {
            let own = flat::Frame::new([l.ship[0], l.ship[1]], l.ship[2]);
            let sea = [
                [-700.0, -800.0],
                [-200.0, -400.0],
                [0.0, -70.0],
                [0.0, 0.0],
                [0.0, 70.0],
                [-200.0, 400.0],
                [-700.0, 800.0],
            ];
            let now = Happening {
                kind: Kind::MerchantShip,
                at: [l.stall[0], 1.0, l.stall[1]],
                way: sea.map(|p| own.to_world(p)).to_vec(),
                leg: Default::default(),
                starts_s: 100.0,
                ends_s: 100.0 + e.kinds[&Kind::MerchantShip].lasts_s,
                level: 5,
            };
            let mut was = def.berth(&now, now.starts_s).unwrap();
            let (stall, anchor) = ([l.stall[0], l.stall[1]], [l.ship[0], l.ship[1]]);
            assert!(
                flat::dist(was.at, stall) > flat::dist(was.at, anchor),
                "{} is reached over land",
                l.id
            );
            let mut sold = 0;
            for s in 1..=(now.ends_s - now.starts_s) as i32 {
                let clock = now.starts_s + f64::from(s);
                let b = def.berth(&now, clock).unwrap();
                assert!(
                    flat::dist(b.at, was.at) < 12.0,
                    "{} jumps at {s}: {was:?} {b:?}",
                    l.id
                );
                assert!(
                    solvane_base::angle::turn_deg(was.yaw_deg, b.yaw_deg).abs() < 8.0,
                    "{} spins at {s}",
                    l.id
                );
                if def.sells(&now, clock) {
                    sold += 1;
                    assert_eq!((b.sail, def.boat(&now, clock)), (0.0, 1.0));
                    assert!(flat::dist(b.at, anchor) < 0.1);
                }
                was = b;
            }
            assert!(sold > 1200, "{} sells for {sold} s", l.id);
        }
    }
}
