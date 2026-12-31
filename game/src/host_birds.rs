//! Birds that say something in the open land (numbers in `ai.json` `birds`, a region's own kind in
//! its file, `birds`). They circle over a carcass, over a pack's kill (host_prey.rs) and over
//! ground where several have just died, and one sees that from several hundred metres. They rise
//! out of a wood or a field where a player runs or a patrol goes by: those who live near a
//! player's birds look that way for a while, and birds that rise elsewhere tell the player that
//! somebody walks there. A sign is always true: birds never rise or circle over nothing.
//!
//! The host alone decides. Guests get the circles (`carrion_net`) and [`Event::BirdsRise`]; `ambient.rs`
//! and `carrion.rs` draw both. Nothing is saved.

use super::{named, Event, Host, Mob, PlayerId, TICK_HZ};
use solvane_areas::continent::Continent;
use solvane_areas::life::{LifeLand, SkyBird};
use solvane_base::flat;
use solvane_rules::prey::Remains;
use std::collections::BTreeMap;
use std::sync::Arc;

type Pos = [f32; 3];

/// The most circles there are at once, nearest to a player first.
const MOST: usize = 8;
/// Gulls circle this near the sea (m).
const SEA_M: f32 = 260.0;
/// Whoever is this far over or under the land is not in the open (m).
const ON_LAND_M: f32 = 4.0;
/// A runner covers no more in a second: farther is a leap through a gate (m).
const LEAP_M: f32 = 40.0;
/// Birds rise this far ahead of a runner and to one side (m).
const AHEAD_M: f32 = 11.0;
/// Where nothing grows they look again after so many metres.
const AGAIN_M: f32 = 25.0;
/// Whoever eats this near a carcass eats of it (m).
const EATS_M: f32 = 4.0;

/// What birds circle over.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Carrion {
    pub at: Pos,
    pub yaw_deg: f32,
    pub bird: SkyBird,
    pub count: u8,
    /// Somebody just died there: the birds come in one after the other.
    pub fresh: bool,
    /// What lies there, where it is no fallen creature of the world.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remains: Option<Remains>,
}

/// The land as birds know it.
pub(super) trait Roosts: Send + Sync {
    /// What circles there.
    fn kind(&self, at: Pos) -> SkyBird;
    /// The ground at `at`, where birds sit that somebody can scare: somebody who is at that height
    /// stands on the land, and something grows there.
    fn sit(&self, at: Pos) -> Option<f32>;
}

pub(super) struct BirdLand {
    pub life: Arc<dyn LifeLand + Send + Sync>,
    pub continent: Arc<Continent>,
    /// The regions that have a kind of their own, by region id.
    pub kinds: BTreeMap<String, SkyBird>,
}

#[derive(Default)]
pub(super) struct Birds {
    land: Option<Box<dyn Roosts>>,
    circles: Vec<Carrion>,
    /// Where several of one camp died, and until when birds are there.
    fields: BTreeMap<usize, (Pos, f32)>,
    runs: BTreeMap<PlayerId, Run>,
    round_at: f32,
    /// Where a player's birds rose, and until when others look there.
    looks: Vec<(Pos, f32)>,
}

struct Run {
    at: Pos,
    ran_m: f32,
    rises_at_m: f32,
}

impl Roosts for BirdLand {
    fn kind(&self, at: Pos) -> SkyBird {
        let [x, _, z] = at;
        let region = &self.continent.map.regions[self.continent.region_index(x, z)].id;
        self.kinds.get(region).copied().unwrap_or_else(|| {
            if self.continent.coast_distance(x, z).abs() < SEA_M { SkyBird::Gull } else { SkyBird::Crow }
        })
    }

    fn sit(&self, [x, y, z]: Pos) -> Option<f32> {
        let ground = self.continent.height(x, z);
        let grows = || matches!(self.life.habitat(x, z), Some("meadow" | "wood_edge" | "wood"));
        ((ground - y).abs() < ON_LAND_M && grows()).then_some(ground)
    }
}

fn between([lo, hi]: [f32; 2], share: f32) -> f32 {
    lo + (hi - lo) * share
}

impl Host {
    /// Gives the world its birds. Without a land there are none (tests, a bare field).
    pub(super) fn install_birds(&mut self, land: impl Roosts + 'static) {
        self.birds.land = Some(Box::new(land));
    }

    /// What birds circle over now.
    pub fn carrion(&self) -> &[Carrion] {
        &self.birds.circles
    }

    /// What `unit` has its head down in: the dead animal it eats of.
    pub fn eats_at(&self, unit: super::UnitId) -> Option<Pos> {
        let circles = &self.birds.circles;
        let m = self.mobs.get(&unit).filter(|m| !circles.is_empty() && m.act == super::LifeAct::Eat)?;
        circles.iter().map(|c| c.at).find(|at| flat::dist(*at, m.feet) < EATS_M)
    }

    /// A guest's copy takes the host's word.
    pub(super) fn sync_carrion(&mut self, net: &[Carrion]) {
        self.birds.circles = net.to_vec();
    }

    /// Once a second is enough for birds.
    pub(super) fn bird_tick(&mut self, now: f32) {
        if self.birds.land.is_none() || !self.tick.is_multiple_of(TICK_HZ as u64) {
            return;
        }
        self.birds.looks.retain(|(_, until)| now < *until);
        self.fields_of_the_dead(now);
        self.birds.circles = self.circles_now();
        self.runners_scare_birds(now);
        self.rounds_scare_birds(now);
    }

    /// How much farther `m` notices, while it looks to where a player's birds rose.
    pub(super) fn bird_notice(&self, m: &Mob) -> f32 {
        if self.bird_yaw(m).is_some() { self.rules.ai.birds.camp_notice } else { 1.0 }
    }

    pub(super) fn bird_yaw(&self, m: &Mob) -> Option<f32> {
        if self.birds.looks.is_empty() || m.underground || m.lifeless() {
            return None;
        }
        let near = |(at, _): &&(Pos, f32)| flat::dist(*at, m.feet) < self.rules.ai.birds.camp_m;
        self.birds.looks.iter().rev().find(near).map(|(at, _)| flat::yaw_to(m.feet, *at))
    }

    /// Ground where several of one camp lie dead draws birds, and they stay for a while.
    fn fields_of_the_dead(&mut self, now: f32) {
        let ai = &self.rules.ai.birds;
        let mut dead: BTreeMap<usize, Vec<Pos>> = BTreeMap::new();
        for m in self.mobs.values().filter(|m| m.dead_since.is_some() && !m.gone() && !m.underground && !m.seabed && m.wild.is_none()) {
            dead.entry(m.camp).or_default().push(m.feet);
        }
        for (camp, lie) in dead {
            let known = self.birds.fields.contains_key(&camp);
            if known || lie.len() >= ai.dead {
                let mid = [0, 1, 2].map(|i| lie.iter().map(|p| p[i]).sum::<f32>() / lie.len() as f32);
                self.birds.fields.entry(camp).or_insert((mid, 0.0)).1 = now + ai.dead_s;
            }
        }
        self.birds.fields.retain(|_, (_, until)| now < *until);
    }

    fn circles_now(&self) -> Vec<Carrion> {
        let Some(land) = &self.birds.land else { return vec![] };
        let away = |at: Pos| self.players.values().map(|p| flat::dist(p.feet, at)).fold(f32::INFINITY, f32::min);
        let fresh = |at: Pos| (at, 0.0, true, None);
        let bodies = self.carcasses().filter_map(|u| self.mobs.get(&u)).filter(|m| !m.underground).map(|m| fresh(m.feet));
        let fields = self.birds.fields.values().map(|(at, _)| fresh(*at));
        let finds = self.finds().map(|f| (f.at, f.yaw_deg, false, Some(f.remains.clone())));
        let mut all: Vec<_> = bodies.chain(fields).chain(finds).map(|c| (away(c.0), c)).collect();
        all.retain(|(m, _)| *m < self.rules.ai.birds.seen_m);
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.truncate(MOST);
        let mut out: Vec<Carrion> = all
            .into_iter()
            .map(|(_, (at, yaw_deg, fresh, remains))| {
                let spot = (at[0].to_bits() as u64) << 32 | at[2].to_bits() as u64;
                let count = between([4.0, 8.0], named::roll(self.seed, spot)) as u8;
                Carrion { at, yaw_deg, bird: land.kind(at), count, fresh, remains }
            })
            .collect();
        // Not by distance: the list goes to every guest when it changes, not when somebody walks.
        out.sort_by(|a, b| a.at[0].total_cmp(&b.at[0]).then(a.at[2].total_cmp(&b.at[2])));
        out
    }

    /// Whoever runs through a wood or a field scares birds now and then. Whoever walks never does.
    fn runners_scare_birds(&mut self, now: f32) {
        let ai = &self.rules.ai.birds;
        let runners: Vec<(PlayerId, Pos, f32, bool)> = (self.players.iter())
            .filter(|(_, p)| p.dead_since.is_none())
            .map(|(who, p)| (*who, p.feet, p.yaw_deg, !p.walk && p.grounded && !p.sheltered && !self.hidden_from_birds(p.unit)))
            .collect();
        self.birds.runs.retain(|who, _| runners.iter().any(|r| r.0 == *who));
        for (who, feet, yaw, runs) in runners {
            let roll = named::roll(self.seed ^ who.0 as u64 ^ 0xB12D, self.tick);
            let first = Run { at: feet, ran_m: 0.0, rises_at_m: between(ai.run_m, roll) };
            let run = self.birds.runs.entry(who).or_insert(first);
            let went = flat::dist(run.at, feet);
            run.at = feet;
            if !runs || went > LEAP_M {
                continue;
            }
            run.ran_m += went;
            if run.ran_m < run.rises_at_m {
                continue;
            }
            let side = if roll < 0.5 { -35.0 } else { 35.0 };
            if !self.birds_rise(flat::ahead(feet, yaw + side, AHEAD_M), feet) {
                self.birds.runs.get_mut(&who).expect("made above").ran_m -= AGAIN_M;
                continue;
            }
            self.birds.looks.push((feet, now + ai.camp_s));
            self.birds.runs.insert(who, Run { at: feet, ran_m: 0.0, rises_at_m: between(ai.run_m, roll) });
        }
    }

    /// Birds see through no spell, but somebody who is hidden goes softly.
    fn hidden_from_birds(&self, unit: super::UnitId) -> bool {
        self.hidden(unit)
    }

    /// Birds rise from under a patrol that nobody may have seen yet.
    fn rounds_scare_birds(&mut self, now: f32) {
        let ai = &self.rules.ai.birds;
        if now < self.birds.round_at {
            return;
        }
        let near = |at: Pos| {
            let m = self.players.values().map(|p| flat::dist(p.feet, at)).fold(f32::INFINITY, f32::min);
            m >= ai.round_m[0] && m <= ai.round_m[1]
        };
        let walks = (self.patrols.iter())
            .filter(|(c, p)| self.awake_camps.contains(c) && !p.standing(now) && p.walk_mps > 0.0 && near(p.at))
            .find(|(c, _)| self.camp_mobs.get(c).is_some_and(|us| us.iter().any(|u| self.fight.unit(*u).alive())));
        let Some(at) = walks.map(|(_, p)| p.at) else { return };
        if self.birds_rise(at, at) {
            self.birds.round_at = now + between(ai.round_s, named::roll(self.seed ^ 0x0B12D, self.tick));
        }
    }

    fn birds_rise(&mut self, at: Pos, threat: Pos) -> bool {
        let Some(land) = &self.birds.land else { return false };
        let Some(ground) = land.sit([at[0], threat[1], at[2]]) else { return false };
        let at = [at[0], ground, at[2]];
        // Vultures sit on no branch here.
        let bird = Some(land.kind(at)).filter(|b| *b != SkyBird::Vulture).unwrap_or(SkyBird::Crow);
        let count = between([6.0, 15.0], named::roll(self.seed, self.tick)) as u8;
        self.emit(Event::BirdsRise { at, threat, bird, count });
        true
    }
}

#[cfg(test)]
#[path = "host_birds_tests.rs"]
mod tests;
