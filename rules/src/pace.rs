//! How fast each kind of enemy comes after somebody, and how soon it lets them
//! go (`mobs.json` `paces`). A family names its pace, a creature or a named
//! enemy may have one of its own (`pace` in the bestiary). Out in the open one
//! gives up by how far it has run from where the fight began; in a dungeon its
//! place alone counts, as ever ([`Leash::lets_go`]).

use crate::load::{LoadError, Rules};
use crate::sheet::Sheet;
use crate::world_rules::Leash;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Paces {
    pub note: String,
    pub kinds: BTreeMap<String, Pace>,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Pace {
    /// How fast it runs in a fight and home from one (m/s); a player runs `combat.run_speed`.
    pub mps: f32,
    /// So far (m) from where the fight began it gives up, once nobody has hurt it for a while.
    pub gives_up_m: f32,
    #[serde(default)]
    pub sprint: Option<Sprint>,
}

/// A short rush at a foe out of reach, and then it is out of breath.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sprint {
    pub mps: f32,
    pub for_s: f32,
    pub rests_s: f32,
}

/// How far a chase has come.
#[derive(Clone, Copy, Debug)]
pub struct Chase {
    /// How far it is from its own place (m).
    pub from_home: f32,
    /// How far it is from where the fight began (m); `None` in a dungeon.
    pub from_fight: Option<f32>,
    /// How long nobody has hurt it (s).
    pub unhurt_s: f32,
}

impl Leash {
    /// Whether one of this pace lets go now. The host and the simulator both ask here.
    pub fn lets_go(&self, pace: Option<&Pace>, chase: Chase) -> bool {
        let ran_out = match (pace, chase.from_fight) {
            (Some(p), Some(m)) => m > p.gives_up_m,
            _ => false,
        };
        chase.unhurt_s > self.no_damage_for && (ran_out || chase.from_home > self.outdoor)
    }
}

/// A sprinter's breath: what is left of the rush, or how long it rests.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Breath {
    spent_s: f32,
    rests_until: f32,
}

impl Breath {
    pub(crate) fn fresh(self, now: f32) -> bool {
        now >= self.rests_until
    }
    /// It rushed for `dt` seconds more.
    pub(crate) fn spend(&mut self, sprint: &Sprint, now: f32, dt: f32) {
        self.spent_s += dt;
        if self.spent_s >= sprint.for_s - dt / 2.0 {
            *self = Breath { spent_s: 0.0, rests_until: now + sprint.rests_s };
        }
    }
}

impl Rules {
    pub fn pace(&self, id: &str) -> Result<&Pace, LoadError> {
        (self.mobs.paces.kinds.get(id)).ok_or_else(|| LoadError(format!("mobs.json has no pace `{id}`")))
    }

    /// A creature or a named enemy that runs unlike its family.
    pub(crate) fn own_pace(&self, s: &mut Sheet, pace: Option<&str>) -> Result<(), LoadError> {
        if let Some(id) = pace {
            let p = *self.pace(id)?;
            (s.move_speed, s.pace) = (p.mps, Some(p));
        }
        Ok(())
    }

    pub(crate) fn validate_paces(&self) -> Result<(), LoadError> {
        for (id, p) in &self.mobs.paces.kinds {
            let bad = |why: &str| Err(LoadError(format!("mobs.json pace `{id}`: {why}")));
            if !(2.0..=8.0).contains(&p.mps) {
                return bad("mps must be 2 to 8");
            }
            if !(20.0..=self.ai.leash.outdoor).contains(&p.gives_up_m) {
                return bad("gives_up_m must be 20 m to the leash of ai.json");
            }
            // Whoever runs far enough is free, so nobody outruns a player for long.
            let mean = p.sprint.map_or(p.mps, |s| (s.mps * s.for_s + p.mps * s.rests_s) / (s.for_s + s.rests_s));
            if p.sprint.is_some_and(|s| s.mps <= p.mps || s.for_s <= 0.0 || s.rests_s <= 0.0) {
                return bad("a sprint is faster than the pace, lasts a while and needs rest after it");
            }
            if p.sprint.is_some() && mean >= self.combat.run_speed {
                return bad("one that sprints must be slower than a player over the whole chase");
            }
        }
        for f in &self.mobs.families {
            self.pace(&f.pace)?;
        }
        let own = self.bestiary.creatures.iter().filter_map(|c| c.pace.as_ref());
        for pace in own.chain(self.bestiary.bosses.iter().filter_map(|b| b.pace.as_ref())) {
            self.pace(pace)?;
        }
        Ok(())
    }
}
