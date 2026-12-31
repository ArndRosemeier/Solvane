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
    pub found: Found,
    pub note: String,
}

/// A pack that is found at its kill.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Found {
    /// The share of the packs that have one, drawn anew every `hours` hours of the world's clock.
    pub chance: f32,
    pub hours: f32,
    /// What lies there, by what the pack hunts; `other` for whoever hunts none of these.
    pub of: Vec<Kill>,
    #[serde(rename = "else")]
    pub other: Remains,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Kill {
    pub prey: String,
    pub model: String,
    pub clip: String,
}

/// A dead animal: its model, and the clip whose last picture it is.
#[derive(Deserialize, serde::Serialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct Remains {
    pub model: String,
    pub clip: String,
}

impl Found {
    /// What a pack that hunts `prey` has brought down.
    pub fn kill_of(&self, prey: &[String]) -> Remains {
        let big = self.of.iter().find(|k| prey.contains(&k.prey));
        big.map_or_else(|| self.other.clone(), |k| Remains { model: k.model.clone(), clip: k.clip.clone() })
    }
}

/// Birds that say something (`ai.json` `birds`). The game's host_birds.rs plays it.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BirdsAi {
    /// A circle is seen from this far (m).
    pub seen_m: f32,
    /// So many dead of one place draw birds, and for this long (s) after the bodies are gone.
    pub dead: usize,
    pub dead_s: f32,
    /// Birds rise after a player ran so far through a wood or a field (m, from and to).
    pub run_m: [f32; 2],
    /// And so often (s) from under a patrol that is this far from a player (m).
    pub round_s: [f32; 2],
    pub round_m: [f32; 2],
    /// Whoever is this near a player's birds (m) looks there for so long (s) and notices so many
    /// times as far.
    pub camp_m: f32,
    pub camp_s: f32,
    pub camp_notice: f32,
    pub note: String,
}

impl BirdsAi {
    pub(crate) fn validate(&self) -> Result<(), LoadError> {
        let ranges = [self.run_m, self.round_s, self.round_m];
        let sizes = [self.seen_m, self.dead_s, self.camp_m, self.camp_s, self.camp_notice];
        let fine = sizes.into_iter().chain(ranges.map(|r| r[0])).all(|n| n.is_finite() && n > 0.);
        if fine && self.dead > 0 && ranges.iter().all(|r| r[0] <= r[1]) {
            Ok(())
        } else {
            Err(LoadError("ai.birds needs positive values and ranges from low to high".into()))
        }
    }
}

impl PreyAi {
    pub(crate) fn validate(&self) -> Result<(), LoadError> {
        let sizes = [
            self.every_s[0], self.seen_m[0], self.reach_m, self.lasts_s, self.might, self.lies_s, self.scent_s,
            self.scent_m, self.kill_draws, self.trot, self.feeds_s, self.feeds_notice,
        ];
        let found = (0. ..=1.).contains(&self.found.chance) && self.found.hours > 0.;
        let ordered = found && self.every_s[0] <= self.every_s[1] && self.seen_m[0] < self.seen_m[1];
        if sizes.into_iter().all(|n| n.is_finite() && n > 0.) && ordered && self.kill_draws <= 1. && !self.flesh.is_empty() {
            Ok(())
        } else {
            Err(LoadError("ai.prey needs positive values, ranges from low to high, a kill_draws up to 1 and some flesh".into()))
        }
    }
}
