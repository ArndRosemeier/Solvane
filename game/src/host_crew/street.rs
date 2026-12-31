//! A crew of `neighbours`: households, each behind a door of its own, who greet one another on
//! their rounds and otherwise mind their own business. Nobody runs for help there and nobody is
//! missed. But a fight is heard through a door. Once it is over, the nearest household that heard it
//! comes out to see, and then the next, one after the other. A fight that does not end brings one
//! more in, as long as only one enemy is in it. Whoever finds the own door barred from outside
//! pounds on it and stays in.
use super::{Band, CrewWord, Task};
use crate::host::{Host, Pos, UnitId};
use solvane_base::flat;
use solvane_rules::Side;
use std::collections::{BTreeMap, BTreeSet};

/// A fight a storey above or below a house (m) is nobody's business there.
const STOREY_M: f32 = 6.0;
/// A fight that pauses for so long (s) is over, and the next blow begins another.
const LULL_S: f32 = 2.0;

#[derive(Default)]
pub(super) struct Street {
    noise: Option<Noise>,
    /// The households that heard it and have not come yet, and since when.
    heard: BTreeMap<usize, f32>,
    /// Those who have made up their minds about it.
    knows: BTreeSet<usize>,
    /// Somebody called one of them by name, here.
    called: Option<Pos>,
}

#[derive(Clone, Copy)]
struct Noise {
    at: Pos,
    since: f32,
    last: f32,
    /// How many enemies are in it.
    foes: usize,
}

impl Host {
    pub(super) fn crew_street(&mut self, band: &mut Band, now: f32) {
        self.street_noise(band, now);
        self.street_listens(band, now);
        let ai = &self.rules.ai.crew;
        band.street.heard.retain(|_, since| now - *since <= ai.heard_s);
        let pairs: Vec<Vec<UnitId>> = (0..band.walks.len()).map(|i| self.crew_units(band, Some(i))).collect();
        // One household at a time looks into it.
        let out = |(i, units): (usize, &Vec<UnitId>)| !units.is_empty() && band.walks[i].task == Task::Errand;
        if pairs.iter().enumerate().any(out) {
            return;
        }
        let calm = |i: &usize| {
            let busy = |u: &UnitId| self.fight.unit(*u).engaged() || self.fight.unit(*u).charmed() || self.mobs[u].returning;
            !pairs[*i].is_empty() && !pairs[*i].iter().any(busy) && matches!(band.walks[*i].task, Task::Rest | Task::Round | Task::Home)
        };
        let far = |i: &usize, at: Pos| flat::dist(self.mobs[&pairs[*i][0]].feet, at);
        let (at, mut who): (Pos, Vec<usize>) = if let Some(at) = band.street.called.take() {
            (at, (0..pairs.len()).filter(calm).collect())
        } else {
            let Some(noise) = band.street.noise else { return };
            let over = now - noise.last >= ai.comes_s;
            let long = now - noise.last < LULL_S && now - noise.since >= ai.joins_s && noise.foes <= 1;
            if !over && !long {
                return;
            }
            (noise.at, band.street.heard.keys().copied().filter(calm).collect())
        };
        who.sort_by(|a, b| far(a, at).total_cmp(&far(b, at)));
        for i in who {
            band.street.heard.remove(&i);
            band.street.knows.insert(i);
            if self.shut_in(band, i) {
                self.crew_says(pairs[i][0], CrewWord::Pounds);
                continue;
            }
            self.crew_says(pairs[i][0], CrewWord::ComesOut);
            self.send_to(band, i, Task::Errand, at);
            return;
        }
    }

    /// The camp `camp` calls the roll: a household of the streets that answer to it is to come to
    /// where `foe` is.
    pub(in crate::host) fn street_answers(&mut self, camp: usize, foe: UnitId) -> bool {
        let Some(caller) = self.camps.get(camp).map(|c| c.id.clone()) else { return false };
        let at = self.fight.unit(foe).pos();
        let mut any = false;
        for band in self.crews.by_id.values_mut() {
            if band.crew.neighbours.as_ref().is_some_and(|n| n.called_by.as_ref() == Some(&caller)) {
                band.street.called = Some(at);
                any = true;
            }
        }
        any
    }

    /// Whether pair `i` rests behind a door that it cannot open.
    pub(super) fn shut_in(&self, band: &Band, i: usize) -> bool {
        let line = &band.net.rounds[i];
        let (rest, next) = (band.net.points[line[0]], band.net.points[line[1]]);
        let unit = self.crew_units(band, Some(i)).into_iter().next();
        let inside = |u: &UnitId| flat::dist(self.mobs[u].feet, rest) < flat::dist(rest, next);
        band.crew.neighbours.is_some() && unit.filter(inside).is_some_and(|u| !self.may_pass(u, rest, next))
    }

    /// The loudest thing in the street: whoever fights a visitor.
    fn street_noise(&self, band: &mut Band, now: f32) {
        let all = self.awake_camps.iter().filter_map(|c| self.camp_mobs.get(c)).flatten();
        let fights = |u: &&UnitId| {
            let unit = self.fight.unit(**u);
            unit.alive() && unit.engaged() && unit.target().is_some_and(|t| self.fight.unit(t).side() == Side::Players)
        };
        let near = |at: Pos| self.street_earshot(band, at).next().is_some();
        let loud: Vec<Pos> = all.filter(fights).map(|u| self.mobs[u].feet).filter(|at| near(*at)).collect();
        let Some(&at) = loud.first() else { return };
        let goes_on = band.street.noise.filter(|n| now - n.last < LULL_S);
        if goes_on.is_none() {
            band.street.knows.clear();
        }
        let since = goes_on.map_or(now, |n| n.since);
        band.street.noise = Some(Noise { at, since, last: now, foes: loud.len() });
    }

    /// The households from whose fireside a fight at `at` is heard.
    fn street_earshot<'a>(&'a self, band: &'a Band, at: Pos) -> impl Iterator<Item = usize> + 'a {
        let hears_m = self.rules.ai.crew.hears_m;
        band.net.rounds.iter().enumerate().filter_map(move |(i, line)| {
            let rest = band.net.points[line[0]];
            (flat::dist(rest, at) <= hears_m && (rest[1] - at[1]).abs() <= STOREY_M).then_some(i)
        })
    }

    /// Who sits at home and hears a fight that lasts says so: it gives itself away by it.
    fn street_listens(&mut self, band: &mut Band, now: f32) {
        let Some(noise) = band.street.noise.filter(|n| n.last == now && now - n.since >= self.rules.ai.crew.noise_s) else { return };
        let hear: Vec<usize> = self.street_earshot(band, noise.at).collect();
        for i in hear {
            let units = self.crew_units(band, Some(i));
            let sits = band.walks[i].task == Task::Rest && units.iter().all(|u| !self.fight.unit(*u).engaged());
            if units.is_empty() || !sits || band.street.knows.contains(&i) {
                continue;
            }
            if band.street.heard.insert(i, now).is_none() {
                self.crew_says(units[0], CrewWord::Listens);
            }
        }
    }
}
