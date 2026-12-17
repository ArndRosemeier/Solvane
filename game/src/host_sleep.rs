//! Camps that sleep while nobody is near (W4 "only mobs near players
//! awake"): the camps the world plan put over the land are many and far
//! apart, so a camp only has living mobs, bodies and a fight unit at work
//! while a player is within [`WAKE_M`]. Past [`SLEEP_M`] from every player,
//! and with none of its own fighting, it is put away again.
//!
//! A sleeping camp's living mobs are *dozing*: gone from the world like a
//! faded corpse (no body, `MobGone`), with no time to come back. Its dead
//! keep their own respawn time; one whose time comes while the camp sleeps
//! dozes too. Waking puts every dozing mob back at its home (its spot, or
//! its place in a patrol's file, which walks on while it sleeps).

use super::{flat, Event, Host};
use solvane_rules::fight::UnitId;

/// A player this near (m) wakes a sleeping camp.
pub const WAKE_M: f32 = 220.0;
/// A camp with no player this near (m) goes to sleep.
pub const SLEEP_M: f32 = 300.0;
/// Out of its hours (a night haunt at noon), an awake camp goes once no
/// player is this near (m): far enough not to see it vanish.
pub const OFF_HOURS_M: f32 = 150.0;

const WATCH_WAKE: f32 = 145.;
const WATCH_SLEEP: f32 = 195.;

impl Host {
    /// Camps `camps` (indexes into the host's camps) sleep while no player
    /// is near; they start asleep.
    pub fn let_camps_sleep(&mut self, camps: impl IntoIterator<Item = usize>) {
        for c in camps {
            self.sleepy.insert(c, false);
        }
        self.sleep_tick();
    }

    /// Camp `camp` stays awake wherever the players are (a shot that
    /// follows a patrol, and the patrols it is to meet).
    pub fn keep_awake(&mut self, camp: usize) {
        if self.sleepy.contains_key(&camp) {
            self.wake_camp(camp);
            self.sleepy.remove(&camp);
        }
    }

    /// Whether camp `camp` may sleep (not one kept awake).
    pub fn may_sleep(&self, camp: usize) -> bool {
        self.sleepy.contains_key(&camp)
    }

    /// Whether camp `camp` sleeps now.
    pub fn camp_asleep(&self, camp: usize) -> bool {
        self.sleepy.get(&camp).copied().unwrap_or(false)
    }

    /// How many of the camps that may sleep are awake now, of how many.
    pub fn camps_awake(&self) -> (usize, usize) {
        (
            self.sleepy.values().filter(|a| !**a).count(),
            self.sleepy.len(),
        )
    }

    /// Whether mob `unit` is put away with its sleeping camp.
    pub fn dozing(&self, unit: UnitId) -> bool {
        self.dozing.contains(&unit)
    }

    /// Wakes the camps a player came near and puts to sleep those nobody
    /// is near any more.
    pub(super) fn sleep_tick(&mut self) {
        if self.sleepy.is_empty() {
            return;
        }
        let players: Vec<[f32; 3]> = self
            .players
            .values()
            .filter(|p| p.dead_since.is_none())
            .map(|p| p.feet)
            .collect();
        let camps: Vec<(usize, bool)> = self.sleepy.iter().map(|(c, a)| (*c, *a)).collect();
        for (c, asleep) in camps {
            let Some(camp) = self.camps.get(c) else {
                continue;
            };
            let at = self
                .patrols
                .get(&c)
                .map_or([camp.at[0], 0.0, camp.at[1]], |p| p.at);
            let near = players
                .iter()
                .map(|p| {
                    // A watch can span a whole city. Its first gate can be far
                    // outside the sleep radius of a player at another post.
                    if camp.watch.is_some() {
                        camp.mobs
                            .iter()
                            .map(|m| flat(*p, [at[0] + m.at[0], 0.0, at[2] + m.at[1]]))
                            .fold(f32::INFINITY, f32::min)
                    } else {
                        flat(*p, at)
                    }
                })
                .fold(f32::INFINITY, f32::min);
            let out = camp.out(self.hour, self.time_s());
            if camp.watch.is_some() && out {
                // Keep one persistent camp and its save IDs. Each post can
                // sleep independently, even with a player at another gate.
                if !asleep || near < WATCH_WAKE {
                    self.watch_posts(c, &players, near);
                }
                continue;
            }
            if asleep && near < WAKE_M && out {
                self.wake_camp(c);
            } else if !asleep
                && (near > SLEEP_M || (!out && near > OFF_HOURS_M))
                && self.camp_at_rest(c)
            {
                self.put_camp_to_sleep(c);
            }
        }
    }

    fn watch_posts(&mut self, c: usize, players: &[[f32; 3]], nearest: f32) {
        let now = self.time_s();
        let mut awake = nearest < WATCH_WAKE;
        let mut changes = Vec::new();
        for m in self.mobs.values().filter(|m| m.camp == c) {
            let d = players
                .iter()
                .map(|p| flat(*p, m.home))
                .fold(f32::INFINITY, f32::min);
            if self.dozing.contains(&m.unit) {
                if d < WATCH_WAKE {
                    changes.push((m.unit, true));
                    awake = true;
                }
            } else if m.dead_since.is_none() {
                if d > WATCH_SLEEP && !m.returning && !self.fight.unit(m.unit).engaged() {
                    changes.push((m.unit, false));
                } else {
                    awake = true;
                }
            }
        }
        for (unit, wake) in changes {
            if wake {
                self.wake_unit(unit);
            } else {
                self.doze(unit, now);
            }
        }
        self.sleepy.insert(c, !awake);
    }

    /// None of camp `c`'s living mobs is fighting or walking back.
    fn camp_at_rest(&self, c: usize) -> bool {
        self.mobs
            .values()
            .filter(|m| m.camp == c && m.dead_since.is_none())
            .all(|m| !m.returning && !self.fight.unit(m.unit).engaged())
    }

    fn put_camp_to_sleep(&mut self, c: usize) {
        let now = self.time_s();
        let units: Vec<UnitId> = self
            .mobs
            .values()
            .filter(|m| m.camp == c && m.dead_since.is_none())
            .map(|m| m.unit)
            .collect();
        for unit in units {
            self.doze(unit, now);
        }
        self.sleepy.insert(c, true);
    }

    /// Puts mob `unit` away until its camp wakes.
    pub(super) fn doze(&mut self, unit: UnitId, now: f32) {
        let Some(m) = self.mobs.get_mut(&unit) else {
            return;
        };
        m.gone = true;
        m.dead_since = Some(now);
        m.respawn_at = f32::INFINITY;
        m.returning = false;
        self.routes.clear(unit);
        self.corpses.remove(&unit);
        self.fight.lay_dead(unit);
        self.dozing.insert(unit);
        self.emit(Event::MobGone { unit });
    }

    fn wake_camp(&mut self, c: usize) {
        self.named_wake(c);
        let units: Vec<UnitId> = self
            .dozing
            .iter()
            .copied()
            .filter(|u| self.mobs.get(u).is_some_and(|m| m.camp == c))
            .collect();
        for unit in units {
            self.wake_unit(unit);
        }
        self.sleepy.insert(c, false);
    }

    fn wake_unit(&mut self, unit: UnitId) {
        self.dozing.remove(&unit);
        let home = self.mobs[&unit].home;
        self.fight.revive(unit, 1.0);
        self.fight.set_pos(unit, home);
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.dead_since = None;
            m.gone = false;
            m.respawn_at = 0.0;
            m.feet = home;
            m.yaw_deg = m.home_yaw;
        }
        self.respawned.push(unit);
        self.emit(Event::MobSpawned { unit });
    }
}
