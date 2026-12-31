//! What a crew that is awake decides, twice a second.
use super::{Alarm, Band, Body, CrewWord, Task, THINKS};
use crate::host::{Event, Host, Pos, UnitId};
use solvane_base::flat;
use solvane_rules::Side;
use std::collections::BTreeSet;

/// A body that was found lies this much longer (s).
const FOUND_BODY_S: f32 = 20.0;

impl Host {
    pub(in crate::host) fn crew_tick(&mut self, now: f32) {
        if self.crews.by_id.is_empty() {
            return;
        }
        self.runners_tick();
        if self.tick % THINKS != 0 {
            return;
        }
        let crew = |c: &usize| self.camps.get(*c).and_then(|c| c.crew.as_ref()).map(|p| p.crew.clone());
        let awake: BTreeSet<String> = self.awake_camps.iter().filter_map(crew).collect();
        for id in awake {
            // Out of the map while it thinks: nothing below asks for it by its id.
            let Some(mut band) = self.crews.by_id.remove(&id) else { continue };
            self.crew_counts_bodies(&mut band, now);
            if band.crew.scents {
                self.crew_scents(&mut band, now);
            } else if band.crew.neighbours.is_some() {
                self.crew_street(&mut band, now);
            } else {
                self.crew_finds_bodies(&mut band, now);
            }
            self.crew_watch(&mut band, now);
            self.crew_alarm_goes_on(&mut band, now);
            let warned = self.crew_runs(&mut band);
            self.crew_at_a_loss(&mut band, now);
            for i in 0..band.walks.len() {
                self.pair_decides(&mut band, i, now);
                self.pair_calls(&mut band, i, now);
            }
            self.crew_leaves(&mut band, now);
            self.crew_veils(&mut band, now);
            self.crews.by_id.insert(id, band);
            if let Some((at, by)) = warned {
                self.raise_alarm(at, by);
            }
        }
    }

    pub(in crate::host) fn crew_says(&mut self, by: UnitId, word: CrewWord) {
        self.emit(Event::CrewSays { by, word });
    }

    fn crew_counts_bodies(&self, band: &mut Band, now: f32) {
        let ai = &self.rules.ai.crew;
        let lies = |u: &UnitId| self.mobs.get(u).is_some_and(|m| m.dead_since.is_some() && !m.gone());
        band.bodies.retain(|u, _| lies(u));
        for part in band.parts() {
            let camp = self.crew_camp(band, part);
            for u in camp.and_then(|c| self.camp_mobs.get(&c)).into_iter().flatten().filter(|u| lies(u)) {
                let body = || Body { at: self.mobs[u].feet, pair: part, until: now + ai.body_s, found: false };
                band.bodies.entry(*u).or_insert_with(body);
            }
        }
    }

    fn crew_finds_bodies(&mut self, band: &mut Band, now: f32) {
        let ai = &self.rules.ai.crew;
        // Whoever is back is missed no more.
        let gone: BTreeSet<usize> =
            (0..band.walks.len()).filter(|i| self.crew_units(band, Some(*i)).is_empty()).collect();
        band.known.retain(|i| gone.contains(i));
        let eyes: Vec<(UnitId, Pos)> = (band.parts().flat_map(|p| self.crew_units(band, p)))
            .filter(|u| !self.fight.unit(*u).engaged())
            .map(|u| (u, self.mobs[&u].feet))
            .collect();
        let near = |a: Pos, b: Pos| flat::dist(a, b) <= ai.find_m && self.fight.open_between(a, b);
        let find = |b: &Body| eyes.iter().find(|(_, at)| !b.found && near(*at, b.at)).map(|(u, _)| (*u, b.at));
        let Some((finder, at)) = band.bodies.values().find_map(find) else { return };
        // Whoever fell beside this one is found with it.
        for b in band.bodies.values_mut().filter(|b| !b.found && near(at, b.at)) {
            (b.found, b.until) = (true, now + FOUND_BODY_S);
            band.known.extend(b.pair.filter(|i| gone.contains(i)));
        }
        band.uneasy_until = now + ai.uneasy_s;
        self.crew_says(finder, CrewWord::FindsBody);
    }

    /// The alarm lasts while they see a visitor, and a while longer. Meanwhile their doors are barred.
    fn crew_alarm_goes_on(&mut self, band: &mut Band, now: f32) {
        self.crew_bars_doors(&band.crew.id, band.alarm.is_some());
        let Some(mut alarm) = band.alarm else { return };
        let all: Vec<UnitId> = band.parts().flat_map(|p| self.crew_units(band, p)).collect();
        let foes = all.iter().filter_map(|u| self.fight.unit(*u).target().filter(|_| self.fight.unit(*u).engaged()));
        if let Some(foe) = foes.into_iter().find(|t| self.fight.unit(*t).side() == Side::Players) {
            alarm = Alarm { until: now + self.rules.ai.crew.calm_s, seen: self.fight.unit(foe).pos(), ..alarm };
        }
        band.alarm = (now < alarm.until).then_some(alarm);
        if band.alarm.is_none() {
            band.uneasy_until = now + self.rules.ai.crew.uneasy_s;
            for u in &all {
                self.fight.set_alarmed(*u, false);
            }
            if let Some(u) = all.first() {
                self.crew_says(*u, CrewWord::CalmsDown);
            }
        }
    }

    /// The alarm of a whole crew: `seen` is where the visitor is.
    pub(in crate::host) fn crew_alarmed(&mut self, camp: usize, seen: Pos) {
        let (now, calm_s) = (self.time_s(), self.rules.ai.crew.calm_s);
        let Some(id) = self.camps[camp].crew.as_ref().map(|p| p.crew.clone()) else { return };
        let Some(band) = self.crews.by_id.get_mut(&id).filter(|b| b.crew.neighbours.is_none()) else { return };
        let since = band.alarm.map_or(now, |a| a.since);
        band.alarm = Some(Alarm { since, until: now + calm_s, seen });
        band.runner = None;
        let band = &self.crews.by_id[&id];
        let all: Vec<UnitId> = band.parts().flat_map(|p| self.crew_units(band, p)).collect();
        for u in all {
            self.fight.set_alarmed(u, true);
        }
    }

    /// Sends pair `i` off to point `to` of the net, and on along `then`.
    pub(super) fn send_pair(&mut self, band: &mut Band, i: usize, task: Task, to: usize, then: Vec<Pos>) {
        let (now, ai) = (self.time_s(), &self.rules.ai.crew);
        let Some(walk) = self.crew_camp(band, Some(i)).and_then(|c| self.patrols.get_mut(&c)) else { return };
        let mut way = band.net.way(walk.at, to);
        way.extend(then);
        let pair = &band.crew.pairs[i];
        let calm = matches!(task, Task::Round | Task::Search(_)) || (task == Task::Home && band.alarm.is_none());
        let (hurry, pause_s) = if calm { (1.0, pair.pause_s) } else { (ai.hurry, [0.0; 2]) };
        let takes = super::takes_s(walk.at, &way, walk.walk_mps, (pair.pause_s[0] + pair.pause_s[1]) * 0.5);
        walk.close = if band.uneasy(now) { ai.uneasy_close } else { 1.0 };
        walk.set_out(way, hurry, pause_s);
        band.walks[i] = super::Walk { task, until: now, due: now + takes * ai.overdue };
    }

    /// Sends pair `i` to `at`, as near as the net leads and on from there if nothing is in between.
    pub(super) fn send_to(&mut self, band: &mut Band, i: usize, task: Task, at: Pos) {
        let to = band.net.nearest(at);
        let from = band.net.points[to];
        let then = if flat::dist(from, at) > 1.5 && self.fight.open_between(from, at) { vec![at] } else { vec![] };
        self.send_pair(band, i, task, to, then);
    }

    /// Sends the pair whose camp is `camp` to where `to` is, as near as its crew's ways lead, for
    /// a look round, and then home. `false` if it is no pair of a crew, or has other things on
    /// its mind: a fight, an alarm, another pair that is missing.
    pub fn send_crew_pair(&mut self, camp: usize, to: Pos) -> bool {
        let part = self.camps.get(camp).and_then(|c| c.crew.as_ref());
        let Some((id, i)) = part.and_then(|p| p.pair.map(|i| (p.crew.clone(), i))) else { return false };
        let Some(mut band) = self.crews.by_id.remove(&id) else { return false };
        let units = self.crew_units(&band, Some(i));
        let calm = band.alarm.is_none() && band.leaving.is_none() && matches!(band.walks[i].task, Task::Rest | Task::Round);
        let free = calm && !units.is_empty() && !units.iter().any(|u| self.fight.unit(*u).engaged());
        if free {
            let to = band.net.nearest(to);
            self.send_pair(&mut band, i, Task::Errand, to, vec![]);
        }
        self.crews.by_id.insert(id, band);
        free
    }

    fn pair_decides(&mut self, band: &mut Band, i: usize, now: f32) {
        let units = self.crew_units(band, Some(i));
        let busy = |u: &UnitId| self.fight.unit(*u).engaged() || self.fight.unit(*u).charmed() || self.mobs[u].returning || self.clash_walk(&self.mobs[u]).is_some();
        if units.is_empty() || units.iter().any(busy) || band.leaving.is_some() {
            return;
        }
        let Some(arrived) = self.crew_camp(band, Some(i)).and_then(|c| self.patrols.get(&c)).map(|p| p.arrived()) else {
            return;
        };
        let home = band.net.rounds[i][0];
        let walk = band.walks[i];
        let rests = arrived && matches!(walk.task, Task::Rest | Task::Home);
        if let Some(alarm) = band.alarm {
            let to = band.net.nearest(alarm.seen);
            match walk.task {
                // On after a visitor who was seen elsewhere meanwhile, then a look round.
                Task::Hunt if !arrived => {
                    let ends = self.crew_camp(band, Some(i)).and_then(|c| self.patrols[&c].route.last().copied());
                    if ends != Some(band.net.points[to]) {
                        self.send_pair(band, i, Task::Hunt, to, vec![]);
                    }
                }
                Task::Hunt if walk.until <= walk.due => {
                    // It got there: `due` before `until` marks the look round.
                    band.walks[i] = super::Walk { until: now + self.rules.ai.crew.hunt_look_s, due: 0.0, ..walk };
                }
                Task::Hunt if now < walk.until => {}
                _ if rests && band.crew.bell_s.is_some() && !self.takes_the_watch(band, i) => {}
                _ if rests && (band.crew.bell_s.is_some() || self.hunts_next(band, i)) && !self.at_a_loss(band, now) => {
                    band.hunted = i;
                    self.send_pair(band, i, Task::Hunt, to, vec![]);
                    self.crew_says(units[0], CrewWord::Hunts);
                }
                _ if rests => {}
                Task::Home => {}
                _ => self.send_pair(band, i, Task::Home, home, vec![]),
            }
            return;
        }
        if !arrived && walk.task != Task::Hunt {
            if walk.task == Task::Round && band.at_home_by_the_clock(self.hour) {
                self.send_pair(band, i, Task::Home, home, vec![]);
            }
            return;
        }
        match walk.task {
            Task::Rest if now < walk.until || band.at_home_by_the_clock(self.hour) || self.shut_in(band, i) => {}
            Task::Rest if band.crew.bell_s.is_some() && !self.takes_the_watch(band, i) => {}
            Task::Rest => {
                if let Some(lost) = self.overdue(band, now) {
                    let first = band.net.rounds[lost][0];
                    let round = band.net.round(lost, band.crew.pairs[lost].closed);
                    self.send_pair(band, i, Task::Search(lost), first, round);
                    self.crew_says(units[0], CrewWord::Searches);
                } else {
                    let round = band.net.round(i, band.crew.pairs[i].closed);
                    self.send_pair(band, i, Task::Round, home, round);
                }
            }
            Task::Errand | Task::Blood if walk.until <= walk.due => {
                let stays = if walk.task == Task::Blood { self.crew_feeds(band, units[0], now) } else { self.rules.ai.crew.hunt_look_s };
                band.walks[i] = super::Walk { until: now + stays, due: 0.0, ..walk };
            }
            Task::Errand | Task::Blood if now < walk.until => {}
            Task::Errand | Task::Blood | Task::Hunt | Task::Leave => self.send_pair(band, i, Task::Home, home, vec![]),
            Task::Search(lost) => {
                // Nobody came back with them: whoever is missing is lost.
                if self.crew_units(band, Some(lost)).is_empty() && band.known.insert(lost) {
                    band.uneasy_until = now + self.rules.ai.crew.uneasy_s;
                }
                self.send_pair(band, i, Task::Home, home, vec![]);
            }
            Task::Round | Task::Home => {
                let rest = band.crew.pairs[i].rest_s * if band.uneasy(now) { 0.5 } else { 1.0 };
                band.walks[i] = super::Walk { task: Task::Rest, until: now + rest, due: f32::INFINITY };
            }
        }
    }

    /// A pair on its round that has just turned for home says so, where it is.
    fn pair_calls(&mut self, band: &mut Band, i: usize, now: f32) {
        let turns = band.net.legs_home(i, band.crew.pairs[i].closed);
        let walk = self.crew_camp(band, Some(i)).and_then(|c| self.patrols.get(&c));
        let ahead = walk.map(|w| if w.arrived() { 0 } else { w.ahead() });
        let last = std::mem::replace(&mut band.ahead[i], ahead);
        let turned = band.walks[i].task == Task::Round && last.zip(ahead).is_some_and(|(l, a)| l > turns && a <= turns);
        if !band.crew.calls || !turned || now - band.called < self.rules.ai.crew.call_every_s {
            return;
        }
        let first = self.crew_units(band, Some(i)).into_iter().find(|u| !self.fight.unit(*u).engaged());
        if let Some(u) = first {
            band.called = now;
            self.crew_says(u, CrewWord::Calls);
        }
    }

    /// The next pair after the one that hunted last, as long as nobody hunts.
    fn hunts_next(&self, band: &Band, i: usize) -> bool {
        let n = band.walks.len();
        let up = |k: &usize| !self.crew_units(band, Some(*k)).is_empty();
        let hunting = (0..n).filter(up).any(|k| band.walks[k].task == Task::Hunt);
        let next = (1..=n).map(|k| (band.hunted + k) % n).find(up);
        !hunting && next == Some(i)
    }

    /// A pair that should be back, whose loss nobody knows of and nobody looks into.
    /// Beasts that go each by itself miss nobody, and neither do neighbours.
    fn overdue(&self, band: &Band, now: f32) -> Option<usize> {
        if band.crew.each_for_itself() {
            return None;
        }
        (0..band.walks.len()).find(|&i| {
            self.crew_part_out(band, Some(i))
                && self.crew_units(band, Some(i)).is_empty()
                && !band.known.contains(&i)
                && now >= band.walks[i].due
                && !band.walks.iter().any(|w| w.task == Task::Search(i))
        })
    }
}
