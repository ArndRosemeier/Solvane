//! The crew of a den acts together (`encounters/crew.rs` says who they are, `ai.json`
//! `crew` how they are). Pairs walk their rounds and rest at home between them. One that is
//! overdue is looked for, and bodies are found. One nearly beaten runs home. Whoever
//! raises the alarm ([`Host::raise_alarm`]) bars the door and sends one pair after another to
//! hunt, until it calms down or is at a loss.
//!
//! Each group is an ordinary camp, and a pair's way an ordinary patrol. This file only decides
//! where the pairs go. While nobody is near, all of a crew's camps sleep and nothing here
//! runs: when they wake, the clock says where each pair is.

#[path = "host_crew/leaving.rs"]
mod leaving;
#[path = "host_crew/mind.rs"]
mod mind;
#[path = "host_crew/runner.rs"]
mod runner;
#[path = "host_crew/scent.rs"]
mod scent;
#[path = "host_crew/street.rs"]
mod street;
#[path = "host_crew/watch.rs"]
mod watch;
#[path = "host_crew/veil.rs"]
mod veil;
#[cfg(test)]
#[path = "host_crew/tests.rs"]
mod tests;

use super::patrol::PatrolWalk;
use super::{Host, Pos, UnitId, TICK_HZ};
use crate::encounters::crew::{Crew, Net};
use solvane_areas::overland_cells::Population;
use solvane_base::flat;
use solvane_rules::crew::{SavedAlarm, SavedCrew};
use std::collections::{BTreeMap, BTreeSet};

/// How often a crew thinks (ticks): twice a second.
const THINKS: u64 = TICK_HZ as u64 / 2;

/// Something about a crew that whoever is near sees or hears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrewWord {
    /// Nearly beaten, it runs home to warn the others.
    RunsHome,
    FindsBody,
    /// Looks for a pair that is overdue.
    Searches,
    Hunts,
    CalmsDown,
    /// Leaves the den for good, or with the goods.
    Leaves,
    CarriesOff,
    /// Not of a crew: this nest or grave opens (host_nests.rs).
    Hatches,
    /// Somebody who lay there gets up.
    GetsUp,
    /// Not of a crew: something is about to come out of it, for the first time and again
    /// and again until it does.
    Stirs,
    Strains,
    /// Not of a crew: it lets go of the roof (host_hangs.rs).
    Drops,
    /// Not of a crew: what stood there like a statue wakes (host_hangs.rs).
    Wakes,
    /// Not of a crew: whoever lay in wait beside the road springs up (host_hangs.rs).
    Springs,
    /// Not of a crew: it has bled enough here and goes on to its next roof (host_hangs.rs).
    FliesOn,
    /// A pair turns for home and calls out, heard from afar (a crew that `calls`).
    Calls,
    /// It has smelled blood and is on its way there, heard from afar (a crew that `scents`).
    Scents,
    /// It is there, and has its head down.
    Feeds,
    /// Not of a crew: a captain calls the next of the dead who lie with him (host_nests/captain.rs).
    Pipes,
    /// One of them falls, because the captain has.
    Slackens,
    /// Not of a crew: a prisoner whose guards are dead runs for the way out (host_captives.rs).
    BreaksLoose,
    /// A pair has heard them, and comes to look.
    HearsThem,
    /// It sits behind its door and has heard a fight (a crew of `neighbours`).
    Listens,
    /// It comes out to see.
    ComesOut,
    /// It would, but the door is barred from outside.
    Pounds,
    /// The bell strikes and calls the next watch, heard from afar (a crew with `bell_s`).
    Rings,
}

impl CrewWord {
    /// Its name in `ai.json` `crew.says`.
    pub fn key(self) -> &'static str {
        match self {
            Self::RunsHome => "runs_home",
            Self::FindsBody => "finds_body",
            Self::Searches => "searches",
            Self::Hunts => "hunts",
            Self::CalmsDown => "calms_down",
            Self::Leaves => "leaves",
            Self::CarriesOff => "carries_off",
            Self::Hatches => "hatches",
            Self::GetsUp => "gets_up",
            Self::Stirs => "stirs",
            Self::Strains => "strains",
            Self::Drops => "drops",
            Self::Wakes => "wakes",
            Self::Springs => "springs",
            Self::FliesOn => "flies_on",
            Self::Calls => "calls",
            Self::Scents => "scents",
            Self::Feeds => "feeds",
            Self::Pipes => "pipes",
            Self::Slackens => "slackens",
            Self::BreaksLoose => "breaks_loose",
            Self::HearsThem => "hears_them",
            Self::Listens => "listens",
            Self::ComesOut => "comes_out",
            Self::Pounds => "pounds",
            Self::Rings => "rings",
        }
    }
}

/// Every crew of the world, by id.
#[derive(Default)]
pub(super) struct Crews {
    by_id: BTreeMap<String, Band>,
    /// The monster density this world is played at.
    density: Population,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    /// At home until `Walk::until`.
    Rest,
    Round,
    /// After another pair, which is overdue.
    Search(usize),
    Hunt,
    /// Sent somewhere by others ([`Host::send_crew_pair`]), or out to see what the noise is.
    Errand,
    /// Where blood was spilt.
    Blood,
    Home,
    Leave,
}

/// What a pair is doing.
#[derive(Clone, Copy, Debug)]
struct Walk {
    task: Task,
    until: f32,
    /// When the others expect it home.
    due: f32,
}

#[derive(Clone, Copy, Debug)]
struct Alarm {
    since: f32,
    until: f32,
    /// Where they last saw a visitor.
    seen: Pos,
}

struct Body {
    at: Pos,
    pair: Option<usize>,
    /// It lies there until then.
    until: f32,
    found: bool,
}

struct Band {
    crew: Crew,
    net: Net,
    walks: Vec<Walk>,
    uneasy_until: f32,
    alarm: Option<Alarm>,
    /// Pairs whose loss it knows of.
    known: BTreeSet<usize>,
    bodies: BTreeMap<UnitId, Body>,
    runner: Option<runner::Runner>,
    /// The pair that hunted last.
    hunted: usize,
    /// When one of them called last from afar.
    called: f32,
    /// Per pair, how many points of its way were before it when the crew last thought.
    ahead: Vec<Option<usize>>,
    leaving: Option<leaving::Leaving>,
    scent: scent::Scent,
    street: street::Street,
    watch: watch::Watch,
    veil: veil::Veil,
}

impl Band {
    fn new(crew: &Crew) -> Self {
        Self {
            net: Net::of(crew),
            walks: vec![Walk { task: Task::Rest, until: 0., due: f32::INFINITY }; crew.pairs.len()],
            crew: crew.clone(),
            uneasy_until: 0.,
            alarm: None,
            known: BTreeSet::new(),
            bodies: BTreeMap::new(),
            runner: None,
            hunted: 0,
            called: f32::NEG_INFINITY,
            ahead: vec![None; crew.pairs.len()],
            leaving: None,
            scent: scent::Scent::default(),
            street: street::Street::default(),
            watch: watch::Watch::default(),
            veil: veil::Veil::default(),
        }
    }

    fn part_id(&self, pair: Option<usize>) -> String {
        pair.map_or_else(|| self.crew.home_id(), |i| self.crew.pair_id(i))
    }

    /// Its groups: those at home, then the pairs.
    fn parts(&self) -> impl Iterator<Item = Option<usize>> {
        std::iter::once(None).chain((0..self.crew.pairs.len()).map(Some))
    }

    fn uneasy(&self, now: f32) -> bool {
        self.alarm.is_some() || now < self.uneasy_until
    }

    fn at_home_by_the_clock(&self, hour: f32) -> bool {
        self.crew.home_hours.iter().any(|[from, to]| {
            if from <= to { (*from..*to).contains(&hour) } else { hour >= *from || hour < *to }
        })
    }
}

/// How long (s) a way takes at `mps`, with its rests at corners.
fn takes_s(from: Pos, way: &[Pos], mps: f32, pause: f32) -> f32 {
    let mut last = from;
    let long: f32 = way.iter().map(|p| flat::dist(std::mem::replace(&mut last, *p), *p)).sum();
    long / mps.max(0.1) + pause * way.len() as f32
}

impl Host {
    /// Makes the crews known whose camps may come. Once, before the first camp of theirs.
    pub fn add_crews<'c>(&mut self, crews: impl IntoIterator<Item = &'c Crew>) {
        self.crews.by_id.extend(crews.into_iter().map(|c| (c.id.clone(), Band::new(c))));
    }

    /// The monster density decides how many pairs a crew has (never how many fight at once).
    pub fn set_crew_density(&mut self, density: Population) {
        self.crews.density = density;
    }

    pub(super) fn crew_density(&self) -> Population {
        self.crews.density
    }

    fn band_of(&self, camp: usize) -> Option<&Band> {
        self.crews.by_id.get(&self.camps.get(camp)?.crew.as_ref()?.crew)
    }

    /// Whether this slot of a camp is there at the world's monster density.
    pub(super) fn crew_slot_out(&self, camp: usize, slot: usize) -> bool {
        let part = self.camps.get(camp).and_then(|c| c.crew.as_ref());
        part.is_none_or(|p| p.out(slot, self.crews.density))
    }

    /// Whether the crew this camp belongs to is under alarm.
    pub(super) fn crew_alarm_up(&self, camp: usize) -> bool {
        self.band_of(camp).is_some_and(|b| b.alarm.is_some())
    }

    /// How much farther a member notices while its crew is uneasy.
    pub(super) fn crew_notice_mult(&self, m: &super::Mob) -> f32 {
        let Some(band) = self.band_of(m.camp) else { return 1.0 };
        let pair = self.camps[m.camp].crew.as_ref().and_then(|p| p.pair);
        if pair.is_some_and(|i| band.walks[i].feeds()) {
            return self.rules.ai.crew.feeds_notice;
        }
        if band.uneasy(self.time_s()) { self.rules.ai.crew.uneasy_notice } else { 1.0 }
    }

    /// Whether so many of this camp's crew fight already that a call brings no more.
    pub(super) fn crew_has_enough(&self, camp: usize) -> bool {
        self.band_of(camp).is_some_and(|b| {
            let fight = |u: &UnitId| self.fight.unit(*u).engaged() && self.fight.unit(*u).alive();
            b.parts().flat_map(|p| self.crew_units(b, p)).filter(fight).count() >= self.rules.ai.crew.fight_at_once
        })
    }

    /// The cells by which a camp of a crew is found: all of the crew's.
    pub(super) fn crew_cells(&self, camp: usize) -> Option<Vec<(i32, i32)>> {
        let part = self.camps[camp].crew.as_ref()?;
        Some(part.posts.iter().map(|p| super::spawner::camp_cell(p[0], p[2])).collect())
    }

    /// Its camps are on the floor now, and so are the crew's ways.
    pub(super) fn crew_installed(&mut self, camp: usize) {
        let Some(part) = self.camps[camp].crew.clone() else { return };
        let band = self.crews.by_id.get_mut(&part.crew).expect("a crew is made known before its camps");
        band.net.points = part.posts;
    }

    /// Bodies that lie longer because nobody of their crew has found them.
    pub(super) fn unfound_bodies(&self, now: f32) -> BTreeSet<UnitId> {
        let all = self.crews.by_id.values().flat_map(|b| &b.bodies);
        all.filter(|(_, b)| now < b.until).map(|(u, _)| *u).collect()
    }

    fn crew_camp(&self, band: &Band, pair: Option<usize>) -> Option<usize> {
        self.camp_ids.get(&band.part_id(pair)).copied()
    }

    /// Who of a group lives and is up.
    fn crew_units(&self, band: &Band, pair: Option<usize>) -> Vec<UnitId> {
        let units = self.crew_camp(band, pair).and_then(|c| self.camp_mobs.get(&c));
        let up = |u: &&UnitId| self.fight.unit(**u).alive() && !self.mobs[*u].gone();
        units.into_iter().flatten().filter(up).copied().collect()
    }

    /// Whether anybody of this group exists at the world's density.
    fn crew_part_out(&self, band: &Band, pair: Option<usize>) -> bool {
        pair.is_none_or(|i| band.crew.pairs[i].from <= self.crews.density)
    }

    /// Before the pair of camp `camp` wakes: the clock says where on its round it is. An
    /// uneasy evening or an alarm finds it at home.
    pub(super) fn crew_wakes(&mut self, camp: usize) {
        let Some(part) = self.camps[camp].crew.clone() else { return };
        let Some(i) = part.pair else { return };
        let now = self.time_s();
        let hour = self.hour;
        let shut_in = self.crews.by_id.get(&part.crew).is_some_and(|b| self.shut_in(b, i));
        let watch = self.crews.by_id.get(&part.crew).filter(|b| b.crew.bell_s.is_some()).map(|b| self.watch_since(b, i, now));
        let Some(band) = self.crews.by_id.get_mut(&part.crew) else { return };
        let Some(walk) = self.patrols.get_mut(&camp) else { return };
        let pair = &band.crew.pairs[i];
        let rest_at = band.net.points[band.net.rounds[i][0]];
        let round = band.net.round(i, pair.closed);
        let pause = (pair.pause_s[0] + pair.pause_s[1]) * 0.5;
        let long = takes_s(rest_at, &round, walk.walk_mps, pause);
        // One after the other, so that some are always at home and some outside.
        let turn = long + pair.rest_s.max(1.0);
        let mut into = (now + turn * i as f32 / band.crew.pairs.len() as f32).rem_euclid(turn) - pair.rest_s;
        if let Some(since) = watch {
            // Whoever has no watch, or is back from it, waits for the bell.
            into = since.filter(|s| *s < long).unwrap_or(0.0);
        }
        if shut_in || band.alarm.is_some() || band.at_home_by_the_clock(hour) {
            into = -pair.rest_s;
        }
        if into <= 0.0 {
            walk.stand(rest_at);
            band.walks[i] = Walk { task: Task::Rest, until: now - into, due: now - into + long };
            return;
        }
        let mut last = rest_at;
        let mut at = 0;
        for (k, p) in round.iter().enumerate() {
            at = k;
            let leg = flat::dist(last, *p) / walk.walk_mps.max(0.1) + pause;
            if into < leg {
                break;
            }
            into -= leg;
            last = *p;
        }
        let share = (into * walk.walk_mps / flat::dist(last, round[at]).max(0.1)).clamp(0.0, 1.0);
        walk.at = [0, 1, 2].map(|k| last[k] + (round[at][k] - last[k]) * share);
        walk.yaw_deg = flat::yaw_to(last, round[at]);
        walk.set_out(round[at..].to_vec(), 1.0, pair.pause_s);
        band.walks[i] = Walk { task: Task::Round, until: now, due: now + long * self.rules.ai.crew.overdue };
    }

    /// Those at home become a file of their own that can walk.
    fn gather(&mut self, camp: usize, at: Pos, units: &[UnitId]) {
        let slot = |k: usize| [if k % 2 == 1 { 1.3 } else { 0.0 }, k as f32 * 0.9];
        let place = |(k, u): (usize, &UnitId)| (self.mobs[u].variant, slot(k));
        let slots: Vec<_> = units.iter().enumerate().map(place).collect();
        let pace = |u: &UnitId| self.walk_paces.get(u).copied();
        let walk_mps = units.iter().filter_map(pace).fold(f32::INFINITY, f32::min);
        let file = units.iter().zip(&slots).map(|(u, (_, s))| (*u, *s)).collect();
        self.patrols.insert(camp, PatrolWalk::file(at, walk_mps, slots, file));
    }

    pub(super) fn saved_crews(&self) -> BTreeMap<String, SavedCrew> {
        let now = self.time_s();
        let keep = |b: &Band| SavedCrew {
            uneasy_s: (b.uneasy_until - now).max(0.),
            alarm: b.alarm.map(|a| SavedAlarm { since_s: now - a.since, left_s: a.until - now, seen: a.seen }),
            known: b.known.iter().map(|i| b.crew.pairs[*i].id.clone()).collect(),
        };
        let all = self.crews.by_id.iter().map(|(id, b)| (id.clone(), keep(b)));
        all.filter(|(_, s)| *s != SavedCrew::default()).collect()
    }

    /// A crew that is no longer in the data, or a pair that is not, is left out.
    pub(super) fn restore_crews(&mut self, saved: &BTreeMap<String, SavedCrew>) {
        let now = self.time_s();
        for (id, s) in saved {
            let Some(b) = self.crews.by_id.get_mut(id) else { continue };
            b.uneasy_until = now + s.uneasy_s;
            b.alarm = s.alarm.as_ref().map(|a| Alarm { since: now - a.since_s, until: now + a.left_s, seen: a.seen });
            b.known = s.known.iter().filter_map(|k| b.crew.pairs.iter().position(|p| p.id == *k)).collect();
        }
    }
}

impl PatrolWalk {
    fn file(at: Pos, walk_mps: f32, slots: Vec<(usize, [f32; 2])>, file: Vec<(UnitId, [f32; 2])>) -> Self {
        Self {
            route: vec![at],
            pause_s: [0.0; 2],
            at,
            yaw_deg: 0.0,
            to: 0,
            back: false,
            pause_until: 0.0,
            walk_mps,
            slots,
            watcher_slots: vec![],
            file,
            watchers: vec![],
            once: true,
            walks_unseen: false,
            hurry: 1.0,
            close: 1.0,
            rolls: 0,
            place_vel: BTreeMap::new(),
        }
    }

    /// Off along `way`, once, and then it stays where that ends.
    pub(super) fn set_out(&mut self, mut way: Vec<Pos>, hurry: f32, pause_s: [f32; 2]) {
        let begins = way.iter().take_while(|p| flat::dist(self.at, **p) < 0.3).count();
        way.drain(..begins.min(way.len() - 1));
        (self.route, self.to, self.back, self.once) = (way, 0, false, true);
        (self.hurry, self.pause_s, self.pause_until) = (hurry, pause_s, 0.0);
    }

    pub(super) fn stand(&mut self, at: Pos) {
        self.at = at;
        self.set_out(vec![at], 1.0, [0.0; 2]);
        self.pause_until = f32::INFINITY;
    }

    /// How many points of its way are still before it.
    fn ahead(&self) -> usize {
        self.route.len() - self.to
    }

    /// At the end of the way it was sent.
    pub(super) fn arrived(&self) -> bool {
        self.once && self.pause_until == f32::INFINITY
    }
}
