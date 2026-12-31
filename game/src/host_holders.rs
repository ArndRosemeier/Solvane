//! Who is at home in the places of the open land that change hands
//! (`holders` in a region's file, planned by `solvane_areas::life`).
//!
//! All who may hold such a place are ordinary camps, installed and put to
//! sleep like any other. This file only says which of them is there
//! ([`Host::holds`], read by `Host::camp_out`): the plan's own choice for this day or night, or the
//! place's own people while a player's quest hunts them. It changes only while
//! nobody is near and everyone there sleeps, so no player sees it happen. The
//! dead stay dead for their own time, whoever comes next.
//!
//! Nothing is saved: a world put back finds the same holders from its clock.
//! Guests get the host's word (`holders_net`).

use super::Host;
use solvane_areas::life::HeldPlace;
use solvane_areas::times::{asks_the_sky, Sky};
use solvane_base::flat;
use solvane_rules::quests::Prey;
use std::collections::HashMap;
use std::sync::Arc;

/// Who is home in a place, as guests are told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Home {
    /// An index into the place's `who`; `None`: nobody.
    pub who: Option<u8>,
    /// At least one of them lives.
    pub lives: bool,
}

/// The places that change hands. Mutate only via host_holders.rs.
#[derive(Default)]
pub(super) struct Held {
    places: Arc<Vec<HeldPlace>>,
    /// By camp id: its place and which of the holders it belongs to.
    camps: HashMap<String, (usize, u8)>,
    /// Who is home in each place.
    now: Vec<Home>,
    /// The world was just made or put back, so nobody has seen anything yet.
    fresh: bool,
}

impl Host {
    /// The world's places that change hands.
    pub fn set_held_places(&mut self, places: Arc<Vec<HeldPlace>>) {
        let camps = (places.iter().enumerate())
            .flat_map(|(n, p)| p.who.iter().enumerate().map(move |(i, h)| (n, i, h)))
            .flat_map(|(n, i, h)| h.camps.iter().map(move |id| (id.clone(), (n, i as u8))))
            .collect();
        // A guest's copy may have had the host's word already.
        let now = if self.is_mirror() { std::mem::take(&mut self.held_places.now) } else { vec![] };
        self.held_places = Held { camps, now, fresh: true, places };
    }

    /// The world was put back as it was at another time.
    pub(super) fn holders_anew(&mut self) {
        self.held_places.fresh = true;
    }

    /// The places that change hands, each with who is home now (an index into
    /// its `who`; `None`: nobody) and whether any of them lives.
    pub fn held_places(&self) -> impl Iterator<Item = (&HeldPlace, Option<usize>, bool)> {
        let held = &self.held_places;
        held.places.iter().enumerate().map(|(n, p)| {
            let home = held.now.get(n).copied().unwrap_or_default();
            (p, home.who.map(usize::from), home.lives)
        })
    }

    /// Who was there before a place stood empty.
    pub fn last_holder(&self, place: &HeldPlace) -> Option<usize> {
        place.last(crate::life_camps::SEED, self.trade_day(), self.hour)
    }

    /// Whether anybody of a holder's camps lives. A camp that is not in the
    /// world just now has lost nobody a player would see.
    fn holder_lives(&self, place: &HeldPlace, who: u8) -> bool {
        place.who[usize::from(who)].camps.iter().any(|id| {
            let camp = self.camp_ids.get(id).copied();
            camp.is_none_or(|c| (0..self.camps[c].mobs.len()).any(|slot| !self.camp_slot_dead(c, slot)))
        })
    }

    /// Whether `camp` is at home where several hold a place in turn; any other always is.
    pub(super) fn holds(&self, camp: &str) -> bool {
        let held = &self.held_places;
        held.camps.get(camp).is_none_or(|&(n, who)| held.now.get(n).is_some_and(|h| h.who == Some(who)))
    }

    /// Once a second: others move in where nobody is near.
    pub(super) fn holders_tick(&mut self) {
        let fresh = self.held_places.fresh;
        if self.held_places.places.is_empty() || !(fresh || self.tick.is_multiple_of(super::TICK_HZ as u64)) {
            return;
        }
        let places = self.held_places.places.clone();
        let day = self.trade_day();
        let far = self.rules.ai.holders.change_m;
        let mut now = std::mem::take(&mut self.held_places.now);
        let prey = self.hunted_now();
        now.resize(places.len(), Home::default());
        for (n, place) in places.iter().enumerate() {
            let next = self.hunted_holder(place, &prey).or_else(|| place.holder(crate::life_camps::SEED, day, self.hour, self.sky_over(place)));
            let next = next.map(|i| i as u8);
            if next != now[n].who && (fresh || self.unseen(n, place, far)) {
                now[n].who = next;
            }
            // Nothing shows it where a group only moves, so nobody is told.
            now[n].lives = now[n].who.is_some_and(|who| place.stays_days.is_none() && self.holder_lives(place, who));
        }
        self.held_places.now = now;
        self.held_places.fresh = false;
    }

    /// The sky there, when one of its holders comes with the fog or the rain.
    fn sky_over(&self, place: &HeldPlace) -> Sky {
        let asks = place.who.iter().any(|h| asks_the_sky(&h.active));
        if asks { self.sky_at([place.at[0], 0.0, place.at[1]]) } else { Sky::default() }
    }

    /// Whether nobody is within `far` of place number `n`, or of another home
    /// of its people, and all of them sleep.
    fn unseen(&self, n: usize, place: &HeldPlace, far: f32) -> bool {
        let awake = |c: &usize| {
            let id = self.camps.get(*c).map(|c| c.id.as_str()).unwrap_or_default();
            self.held_places.camps.get(id).is_some_and(|(of, _)| *of == n)
        };
        let homes = place.who.iter().filter_map(|h| h.stands.first()).chain([&place.at]);
        homes.into_iter().all(|at| self.players().all(|(_, p)| flat::dist(p.feet, *at) > far)) && !self.awake_camps.iter().any(awake)
    }

    /// What the players' quests hunt, for who has its own people to keep at home.
    fn hunted_now(&self) -> Vec<Prey<'_>> {
        let book = self.quest_book.as_ref();
        book.map_or(vec![], |book| self.players().flat_map(|(_, p)| book.hunts(&p.kit.quests)).collect())
    }

    /// The place's own people, while somebody has a quest to hunt them.
    fn hunted_holder(&self, place: &HeldPlace, prey: &[Prey<'_>]) -> Option<usize> {
        let own = place.who.iter().position(|h| h.own)?;
        let is_prey = |prey: &Prey<'_>, id: &String| {
            prey.targets.contains(id)
                || prey.trophy.is_some_and(|t| self.rules.creature(id).is_ok_and(|c| c.family == t))
        };
        // A group of a start town's ring lives by that town.
        let by = |at: &str| at == place.id || place.id.strip_prefix(at).is_some_and(|rest| rest.starts_with("_start_"));
        (prey.iter())
            .filter(|prey| prey.near.is_none_or(by))
            .any(|prey| place.who[own].creatures.iter().any(|id| is_prey(prey, id)))
            .then_some(own)
    }

    /// Who is home in each place, for guests.
    pub(super) fn holders_net(&self) -> Vec<Home> {
        self.held_places.now.clone()
    }

    /// A guest's copy takes the host's word.
    pub(super) fn sync_holders(&mut self, net: &[Home]) {
        self.held_places.now = net.to_vec();
    }
}

#[cfg(test)]
#[path = "host_holders_tests.rs"]
mod tests;
