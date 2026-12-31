//! Two sides that live in one place and fight each other there (a dungeon's
//! own file, `data/encounters/<place>.json` → `sides`). They are no public
//! faction, and nobody's standing hangs on them.
//!
//! A side is a team in the fight like a faction's ([`super::factions`]), and
//! `Host::feud_notice` has the two notice each other. Their fights are for
//! somebody to see: none begins before a player is near enough to hear it.
//! Bosses, whoever carries a key and the camps a side keeps `apart` never
//! join in.
//!
//! Both attack every player on sight, on a hair trigger (Arnd, 2026-12-31):
//! once players killed one of a side, the other side lets them be. Bad
//! outweighs good: whoever killed on both sides is hated by both. It counts
//! for everybody in the world, until they have been out of the place for a
//! while. The numbers: `ai.json` → `factions.sides`.
//!
//! They must not empty the place for the player: once one side lost as many to
//! the other as it may (`may_lose`), both keep the peace until the place
//! forgets.

#[path = "host_clash.rs"]
mod clash;
pub use clash::Clash;

use super::{Event, Host, Mob, PlayerId};
use solvane_base::flat;
use solvane_rules::save::SidesSave;
use solvane_rules::{Fight, Side, UnitId};
use std::collections::BTreeMap;

/// The teams from here on are sides: two for every place that has them.
/// Factions and watches count up from 1.
const TEAMS_FROM: u16 = 1 << 15;

/// Which side of its place a camp belongs to.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct SidePost {
    pub place: String,
    /// What both sides are called.
    pub names: [String; 2],
    /// How many each may lose to the other on one visit, where the file says so.
    pub may_lose: [Option<u32>; 2],
    /// Where they meet.
    pub clashes: Vec<Clash>,
    /// 0 or 1: the place in the file's `sides`.
    pub side: usize,
    /// It belongs to the side but never fights the other one.
    pub apart: bool,
}

/// A side of a place in this world: twice the place's number, plus the side.
/// Guests get it from the host, so both count the same.
pub type SideId = u16;

/// The two sides of one place. Mutate only via `host_sides.rs`.
#[derive(Clone, Debug, Default)]
pub(super) struct Quarrel {
    place: String,
    names: [String; 2],
    /// Which of them players killed one of on this visit.
    lost: [bool; 2],
    /// How many of each the other side killed on this visit, and how many it may.
    fallen: [u32; 2],
    may_lose: [u32; 2],
    /// Where they meet, who is at it now, and when they may meet again.
    clashes: Vec<Clash>,
    meeting: Option<clash::Meeting>,
    next_clash: f32,
    /// When a player was last in the place.
    visited: f32,
}

impl Quarrel {
    /// Whether `side` lets players be.
    fn calm(&self, side: usize) -> bool {
        self.lost[1 - side] && !self.lost[side]
    }

    /// Whether they are done with each other for this visit.
    fn peace(&self) -> bool {
        (0..2).any(|side| self.fallen[side] >= self.may_lose[side])
    }

    fn untouched(&self) -> bool {
        self.lost == [false; 2] && self.fallen == [0; 2]
    }
}

/// How word of a kill changed what the two sides think of the players.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SideNews {
    /// These let the player be from now on.
    Calm(String),
    /// Both of them hate the player.
    Hated([String; 2]),
}

/// A town's watch is no friend of any side.
pub(super) fn watched_by(fight: &mut Fight, watch: u16, places: usize) {
    for id in 0..places as u16 * 2 {
        fight.set_feud(watch, TEAMS_FROM + id, true);
    }
}

impl Host {
    /// The team a mob fights in: its side's in a place with two sides, its
    /// town's watch, its faction's, or none (0).
    pub(super) fn team_for(&mut self, faction: Option<&str>, watch: bool, side: Option<SideId>) -> u16 {
        match (side, faction) {
            (Some(id), _) => {
                self.know_places(id as usize / 2 + 1);
                TEAMS_FROM + id
            }
            (None, Some(faction)) if watch => self.watch_team(faction),
            _ => self.team_of(faction),
        }
    }

    /// The side the people of a camp with this `post` fight for.
    pub(super) fn side_at(&mut self, post: Option<&SidePost>) -> Option<SideId> {
        let post = post?;
        let n = self.place_no(&post.place);
        let usual = self.rules.ai.factions.sides.may_lose;
        let q = &mut self.quarrels[n];
        q.names.clone_from(&post.names);
        q.clashes.clone_from(&post.clashes);
        q.may_lose = post.may_lose.map(|most| most.unwrap_or(usual));
        self.settle(n);
        Some((n * 2 + post.side) as SideId)
    }

    /// The number of `place` among those with two sides.
    fn place_no(&mut self, place: &str) -> usize {
        self.quarrels.iter().position(|q| q.place == place).unwrap_or_else(|| {
            let n = self.quarrels.len();
            self.know_places(n + 1);
            self.quarrels[n].place = place.into();
            n
        })
    }

    /// Makes room for `count` places, with the feud of each.
    fn know_places(&mut self, count: usize) {
        while self.quarrels.len() < count {
            let first = TEAMS_FROM + self.quarrels.len() as u16 * 2;
            for watch in self.watch_teams.values() {
                self.fight.set_feud(*watch, first, true);
                self.fight.set_feud(*watch, first + 1, true);
            }
            self.quarrels.push(Quarrel { may_lose: [self.rules.ai.factions.sides.may_lose; 2], ..Quarrel::default() });
            self.settle(self.quarrels.len() - 1);
        }
    }

    /// The two sides of place number `n` are at war or keep the peace. Whoever
    /// is in the middle of a fight lets go of it and walks home.
    fn settle(&mut self, n: usize) {
        let first = TEAMS_FROM + n as u16 * 2;
        self.fight.set_feud(first, first + 1, !self.quarrels[n].peace());
    }

    /// The side `unit` fights for, in a place with two.
    pub fn side_of(&self, unit: UnitId) -> Option<SideId> {
        self.fight.unit(unit).team().checked_sub(TEAMS_FROM)
    }

    /// Whether `unit` belongs to a side that lets players be. `None`: it
    /// belongs to none.
    pub(super) fn side_calm(&self, unit: UnitId) -> Option<bool> {
        let id = self.side_of(unit)? as usize;
        Some(self.quarrels.get(id / 2).is_some_and(|q| q.calm(id % 2)))
    }

    /// Whether `m` never joins in the fights of its side with the other: a
    /// boss, somebody with a key a player may need, a camp kept `apart`.
    pub(super) fn keeps_apart(&self, m: &Mob) -> bool {
        self.side_of(m.unit).is_some()
            && !self.on_its_way(m.camp)
            && (m.boss
                || self.carries_key(m)
                || self.camps.get(m.camp).and_then(|c| c.side.as_ref()).is_some_and(|s| s.apart))
    }

    /// Whether `m` lets its neighbour's fight with `foe` be: the foe is of the
    /// other side, and `m` keeps apart or others were sent to fight.
    pub(super) fn not_its_fight(&self, m: &Mob, foe: UnitId) -> bool {
        self.fight.unit(foe).side() == Side::Mobs && (self.keeps_apart(m) || self.stays_out(m.unit))
    }

    /// Whether a player could hear a fight at `at`. A fight of two sides
    /// begins only then.
    pub(super) fn heard(&self, at: [f32; 3]) -> bool {
        let far = self.rules.ai.factions.sides.hear_m;
        (self.players.values())
            .any(|p| p.dead_since.is_none() && flat::dist(p.feet, at) <= far && super::factions::same_floor(p.feet, at))
    }

    /// Whether players did at least `least` of what `unit` was angry about.
    pub(super) fn players_share(&self, unit: UnitId, least: f32) -> bool {
        let (mut all, mut ours) = (0.0, 0.0);
        for (by, threat) in self.fight.unit(unit).threats() {
            all += threat;
            if self.fight.unit(by).side() == Side::Players {
                ours += threat;
            }
        }
        ours > 0.0 && ours >= all * least
    }

    /// `unit` fell to `killer`. What that pays as a share of the usual, where
    /// two sides fight: nothing when the other side did nearly all of it. If
    /// it was the players' kill, both sides hear of it.
    pub(super) fn side_fall(&mut self, unit: UnitId, killer: UnitId) -> f32 {
        let Some(id) = self.side_of(unit) else {
            return 1.0;
        };
        let earned = self.players_share(unit, self.rules.ai.factions.sides.least_share);
        if earned || self.fight.unit(killer).side() == Side::Players {
            self.side_lost(id as usize / 2, id as usize % 2);
        } else {
            self.side_bled(id as usize / 2, id as usize % 2);
        }
        if earned { 1.0 } else { 0.0 }
    }

    /// The other side killed one of `side` of place number `n`.
    fn side_bled(&mut self, n: usize, side: usize) {
        let now = self.time_s();
        let q = &mut self.quarrels[n];
        q.visited = now;
        q.fallen[side] += 1;
        self.settle(n);
    }

    /// Players killed one of `side` of place number `n`.
    fn side_lost(&mut self, n: usize, side: usize) {
        let now = self.time_s();
        let q = &mut self.quarrels[n];
        q.visited = now;
        if std::mem::replace(&mut q.lost[side], true) {
            return;
        }
        let news = if q.calm(1 - side) {
            SideNews::Calm(q.names[1 - side].clone())
        } else {
            SideNews::Hated(q.names.clone())
        };
        self.side_truces(n);
        for who in self.inside(n) {
            self.emit(Event::Sides { who, news: news.clone() });
        }
    }

    /// The players in place number `n`: in the dungeon its camps belong to,
    /// or near one of them where it is none.
    fn inside(&self, n: usize) -> Vec<PlayerId> {
        let near = self.rules.ai.factions.sides.place_m;
        let place = &self.quarrels[n].place;
        let camps: Vec<_> = (self.camps.iter())
            .filter(|c| c.side.as_ref().is_some_and(|s| s.place == *place))
            .map(|c| (c.id.as_str(), c.at))
            .collect();
        let is_in = |feet: [f32; 3]| {
            (camps.first().and_then(|(id, _)| self.dungeons.holds(id, feet)))
                .unwrap_or_else(|| camps.iter().any(|(_, at)| flat::dist(feet, *at) <= near))
        };
        self.players.iter().filter(|(_, p)| is_in(p.feet)).map(|(who, _)| *who).collect()
    }

    /// The players' blasts pass over a side that lets them be.
    fn side_truces(&mut self, n: usize) {
        let units: Vec<UnitId> = self.players.values().map(|p| p.unit).collect();
        for side in [0, 1] {
            let calm = self.quarrels[n].calm(side);
            for unit in &units {
                self.fight.set_truce(*unit, TEAMS_FROM + (n * 2 + side) as u16, calm);
            }
        }
    }

    /// Once a second: who meets at a clash. And a place that everybody has left forgets what they did
    /// there when its dead may come back.
    pub(super) fn side_tick(&mut self, now: f32) {
        if !self.tick.is_multiple_of(super::TICK_HZ as u64) {
            return;
        }
        for n in 0..self.quarrels.len() {
            self.clash_tick(n, now);
            if self.quarrels[n].untouched() {
                continue;
            }
            if !self.inside(n).is_empty() {
                self.quarrels[n].visited = now;
            } else if now - self.quarrels[n].visited >= self.rules.ai.respawn.dungeon_absent {
                (self.quarrels[n].lost, self.quarrels[n].fallen) = ([false; 2], [0; 2]);
                self.settle(n);
            }
            // For who joined since, too.
            self.side_truces(n);
        }
    }

    /// Which sides lost somebody to the players, for guests: by place number.
    pub(super) fn sides_net(&self) -> Vec<[bool; 2]> {
        self.quarrels.iter().map(|q| q.lost).collect()
    }

    /// A guest's copy takes the host's word.
    pub(super) fn sync_sides(&mut self, net: &[[bool; 2]]) {
        self.know_places(net.len());
        for (q, lost) in self.quarrels.iter_mut().zip(net) {
            q.lost = *lost;
        }
    }

    pub(super) fn sides_to_keep(&self) -> BTreeMap<String, SidesSave> {
        let stirred = self.quarrels.iter().filter(|q| !q.untouched());
        stirred.map(|q| (q.place.clone(), SidesSave { killed: q.lost, fallen: q.fallen })).collect()
    }

    pub(super) fn restore_sides(&mut self, saved: &BTreeMap<String, SidesSave>) {
        let now = self.time_s();
        for (place, was) in saved {
            let n = self.place_no(place);
            let q = &mut self.quarrels[n];
            (q.lost, q.fallen, q.visited) = (was.killed, was.fallen, now);
            self.settle(n);
        }
    }
}

#[cfg(test)]
#[path = "host_sides_tests.rs"]
pub(super) mod tests;
