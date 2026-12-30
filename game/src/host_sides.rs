//! Two sides that live in one place and fight each other there (a dungeon's
//! own file, `data/encounters/<place>.json` → `sides`). They are no public
//! faction: nobody can join them, there is no standing with them, and both
//! attack every player.
//!
//! A side is a team in the fight like a faction's ([`super::factions`]), and
//! `Host::feud_notice` has the two notice each other. Every place has at most
//! two sides, so all places share the same two teams: a guest reads the side
//! of a mob off its team.
//!
//! Their fights are for somebody to see: none begins before a player is near
//! enough to hear it (`ai.json` → `factions.sides`). Bosses, whoever carries
//! a key and the camps a side keeps `apart` never join in.

use super::{Host, Mob};
use solvane_base::flat;
use solvane_rules::{Fight, Side, UnitId};

/// The teams of a place's first and second side.
const TEAMS: [u16; 2] = [u16::MAX - 1, u16::MAX];

/// Which side of its place a camp belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, engine_shelf::Keep)]
pub struct SidePost {
    /// 0 or 1: the place in the file's `sides`.
    pub side: usize,
    /// It belongs to the side but never fights the other one.
    pub apart: bool,
}

/// Sets the feud between the two sides, once for every place.
pub(super) fn feud(fight: &mut Fight) {
    fight.set_feud(TEAMS[0], TEAMS[1], true);
}

/// A town's watch is no friend of either side.
pub(super) fn watched_by(fight: &mut Fight, watch: u16) {
    for team in TEAMS {
        fight.set_feud(watch, team, true);
    }
}

impl Host {
    /// The team a mob fights in: its side's in a place with two sides, its
    /// town's watch, its faction's, or none (0).
    pub(super) fn team_for(&mut self, faction: Option<&str>, watch: bool, side: Option<usize>) -> u16 {
        match (side, faction) {
            (Some(side), _) => TEAMS[side],
            (None, Some(faction)) if watch => self.watch_team(faction),
            _ => self.team_of(faction),
        }
    }

    /// The side of its place `unit` fights for (0 or 1).
    pub fn side_of(&self, unit: UnitId) -> Option<usize> {
        TEAMS.iter().position(|t| *t == self.fight.unit(unit).team())
    }

    /// Whether `m` never joins in the fights of its side with the other: a
    /// boss, somebody with a key a player may need, a camp kept `apart`.
    pub(super) fn keeps_apart(&self, m: &Mob) -> bool {
        self.side_of(m.unit).is_some()
            && (m.boss
                || self.carries_key(m)
                || self.camps.get(m.camp).and_then(|c| c.side).is_some_and(|s| s.apart))
    }

    /// Whether `m` lets its neighbour's fight with `foe` be: it keeps apart,
    /// and the foe is of the other side.
    pub(super) fn not_its_fight(&self, m: &Mob, foe: UnitId) -> bool {
        self.fight.unit(foe).side() == Side::Mobs && self.keeps_apart(m)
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

    /// What killing `unit` pays as a share of the usual, where two sides
    /// fight: nothing when the other side did nearly all of it.
    pub(super) fn side_fall(&self, unit: UnitId) -> f32 {
        let least = self.rules.ai.factions.sides.least_share;
        if self.side_of(unit).is_none() || self.players_share(unit, least) { 1.0 } else { 0.0 }
    }
}

#[cfg(test)]
#[path = "host_sides_tests.rs"]
mod tests;
