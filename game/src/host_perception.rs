//! Who notices whom: the eyes of the players (`rules/src/perception.rs`).
//!
//! Everything a player may notice asks here, on the host and on a guest's
//! copy alike: nothing of it is sent, for it follows from what both know.

use super::Host;
use crate::intent::PlayerId;
use solvane_rules::data::{Attr, Stat};
use solvane_rules::perception::{Apparent, Eyes};

/// The tag of the Rogue's Sense Traps.
const SENSES_TRAPS: &str = "sense_traps";

impl Host {
    /// The eyes of one player: class, people, level, gear, buffs.
    pub fn eyes(&self, who: PlayerId) -> Option<Eyes> {
        let p = self.players.get(&who)?;
        let cunning = self.fight.unit(p.unit).sheet().attrs.get(&Attr::Dex).copied().unwrap_or(0.0)
            + self.fight.status_stat(p.unit, Stat::Attr(Attr::Dex));
        let traps = self.fight.has_tag(p.unit, SENSES_TRAPS);
        let eyes = self.rules.eyes(&p.kit.class, &p.kit.race, p.kit.level, cunning, traps);
        Some(eyes.expect("a player's class and people are in the rules"))
    }

    /// From how far `who` alone notices `what`, which becomes apparent to
    /// ordinary cunning at `base_m` (a secret is found by each for themselves).
    pub fn notices_m(&self, who: PlayerId, base_m: f32, what: Apparent) -> Option<f32> {
        Some(self.rules.apparent_m(base_m, what, &self.eyes(who)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Kit, OpenGround};

    #[test]
    fn a_thief_notices_a_secret_from_farther_than_a_paladin() {
        let far = |class: &str| {
            let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Downs", vec![]);
            let who = h.join_as("Ada", Kit::new(class, "human", 10), [0.0; 3], 0.0).unwrap();
            h.notices_m(who, 4.0, Apparent::Secret).unwrap()
        };
        let [thief, brute] = ["rogue", "paladin"].map(far);
        assert!(thief > 2.0 * brute && brute >= 1.5, "{thief} {brute}");
    }
}
