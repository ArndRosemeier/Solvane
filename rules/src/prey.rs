//! Beasts that live off each other in the open land (`ai.json` `prey`; who eats whom stands in
//! the habitat files). The game's host_prey.rs plays it.
use crate::load::LoadError;
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PreyAi {
    /// From one hunt to the next (s), rolled anew each time.
    pub every_s: [f32; 2],
    /// A hunt begins where a player stands no nearer to the hunter than the first and no farther
    /// than the second (m), while nobody fights there.
    pub seen_m: [f32; 2],
    /// It goes for prey this near (m).
    pub reach_m: f32,
    /// After this long (s) the prey has got away.
    pub lasts_s: f32,
    /// What it bites its prey for, times its usual.
    pub might: f32,
    /// A carcass lies this long (s).
    pub lies_s: f32,
    /// It draws the next eater after this long (s), alone, from within `scent_m`.
    pub scent_s: f32,
    pub scent_m: f32,
    /// How often what a player killed draws one, and whose blood it is (family tags).
    pub kill_draws: f32,
    pub flesh: Vec<String>,
    /// An eater trots to a carcass at this share of its speed, feeds this long (s) and notices
    /// this share as far meanwhile.
    pub trot: f32,
    pub feeds_s: f32,
    pub feeds_notice: f32,
    pub note: String,
}

impl PreyAi {
    pub(crate) fn validate(&self) -> Result<(), LoadError> {
        let sizes = [
            self.every_s[0], self.seen_m[0], self.reach_m, self.lasts_s, self.might, self.lies_s, self.scent_s,
            self.scent_m, self.kill_draws, self.trot, self.feeds_s, self.feeds_notice,
        ];
        let ordered = self.every_s[0] <= self.every_s[1] && self.seen_m[0] < self.seen_m[1];
        if sizes.into_iter().all(|n| n.is_finite() && n > 0.) && ordered && self.kill_draws <= 1. && !self.flesh.is_empty() {
            Ok(())
        } else {
            Err(LoadError("ai.prey needs positive values, ranges from low to high, a kill_draws up to 1 and some flesh".into()))
        }
    }
}
