//! Whoever waits under the roof (`hangs` in an encounters file, docs/dungeons/hangs.md;
//! `ai.json` `hangs` has the numbers). It is a mob like any other whose place is the floor under
//! it: only its body is up there (`bodies/hangs.rs` draws it, and the threads that give it away).
//! It lies in wait like a lurker (`perception.json` `bodies.hanging`), comes down for whoever
//! gets near or hurts it, and needs a moment before it strikes.
//!
//! A guard that stands like a statue among real ones (`statue`, docs/dungeons/statues.md) waits by
//! the same rules, on the floor: it wakes in place of the fall and is stone again in place of the
//! climb (`bodies/awakening.rs` draws it).
//!
//! Whoever lies in wait beside a road (`lies`, docs/overland/traps.md) crouches behind its cover by the
//! same rules, springs up in place of the fall, and goes back behind it.
//!
//! One that has further places (`hangs.then`) breaks off each time it has lost its share of blood,
//! goes on to the next, and waits there with the wounds it has. At the last it fights to the end.
//!
//! Nothing of this is saved: when its camp wakes, whoever lives hangs there again.

use super::crew::CrewWord;
use super::{Host, Mob, MobOrder, UnitId};
use crate::encounters::{CampMob, Hanging, Roost};
use serde::{Deserialize, Serialize};
use solvane_base::flat;
use solvane_rules::fight::Posture;
use solvane_rules::world_rules::LifeAct;
use std::collections::BTreeMap;

/// How near its place a body has to be to climb up from there (m).
const HOME_M: f32 = 1.0;

/// A mob that waits under the roof or as a statue, as its host tells everybody.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hangs {
    /// A visitor this near (m) makes it let go, or wakes it.
    pub lets_go_m: f32,
    /// It waits now.
    pub up: bool,
    /// It stands on the floor like a statue.
    pub statue: bool,
    /// It crouches behind cover in the open.
    #[serde(default)]
    pub lies: bool,
    /// So high over the ground (m) on a thread of silk, in the open land.
    #[serde(default)]
    pub silk: Option<f32>,
}

impl Hangs {
    /// Its feet are on the ground while it waits.
    pub fn on_the_floor(&self) -> bool {
        self.statue || self.lies
    }
}

impl Hangs {
    pub(super) fn of(m: &CampMob) -> Option<Self> {
        let lets_go_m = m.hangs.as_ref().map(Hanging::near).or(m.statue).or(m.lies)?;
        Some(Self { lets_go_m, up: true, statue: m.statue.is_some(), lies: m.lies.is_some(), silk: m.hangs.as_ref().and_then(Hanging::silk) })
    }
}

/// Of each one that is down: until when it is no use in a fight, and when it last had something to do.
pub(super) type Drops = BTreeMap<UnitId, Down>;

pub(super) struct Down {
    ready: f32,
    busy: f32,
}

impl Mob {
    /// It waits now: under the roof, or as a statue.
    pub fn hangs_up(&self) -> bool {
        self.hangs.is_some_and(|h| h.up)
    }
}

impl Host {
    pub(super) fn hang_tick(&mut self, now: f32) {
        let hung: Vec<UnitId> = self.mobs.awake().iter().copied().filter(|u| self.mobs[u].hangs.is_some()).collect();
        self.drops.retain(|u, _| hung.contains(u));
        for unit in hung {
            self.flies_on(unit);
            let (m, u) = (&self.mobs[&unit], self.fight.unit(unit));
            let astray = flat::dist(m.feet, m.home) > HOME_M;
            // Nobody left to fight: back to its place, where it can climb.
            let strays = astray && u.alive() && !u.engaged() && !u.charmed() && !m.returning;
            let busy = !u.alive() || u.engaged() || u.charmed() || m.returning || astray;
            if m.hangs_up() {
                if busy {
                    self.let_go(unit, now);
                }
                continue;
            }
            if strays {
                self.routes.clear(unit);
                self.mobs.get_mut(&unit).expect("read above").returning = true;
            }
            let at = self.mobs[&unit].home;
            let ai = &self.rules.ai.hangs;
            let drop = self.drops.entry(unit).or_insert(Down { ready: now, busy: now });
            if busy {
                drop.busy = now;
            }
            if now >= drop.ready && drop.ready > 0. {
                drop.ready = 0.;
                self.fight.hold_posture(unit, None);
            }
            let rested = now - drop.busy >= ai.rests_s;
            if rested && !self.players.values().any(|p| p.dead_since.is_none() && flat::dist(p.feet, at) <= ai.clear_m) {
                self.drops.remove(&unit);
                self.set_hangs_up(unit, true);
            }
        }
    }

    /// Somebody crouches in wait so near `feet` that no bird sings there.
    pub fn somebody_lurks(&self, feet: [f32; 3]) -> bool {
        let far = self.rules.ai.hangs.hushes_m;
        self.mobs.values().any(|m| m.hangs.is_some_and(|h| h.up && h.lies) && flat::dist(m.feet, feet) < far)
    }

    /// Where unit's further places are, if it has any: its camp's file says it.
    fn roosts(&self, m: &Mob) -> &[Roost] {
        let cm = self.camps.get(m.camp).and_then(|c| c.mobs.get(m.variant));
        cm.and_then(|cm| cm.hangs.as_ref()).map_or(&[], Hanging::then)
    }

    /// Of `n` places every one costs it the same share of its blood. When this one's is gone it
    /// breaks off and goes on to the next. A dead one begins at the first again.
    fn flies_on(&mut self, unit: UnitId) {
        let m = &self.mobs[&unit];
        let roosts = self.roosts(m);
        if roosts.is_empty() {
            return;
        }
        let roosts = roosts.to_vec();
        let is_at = |r: &Roost| flat::dist(r.at, m.home) < 0.01;
        let here = roosts.iter().position(is_at).map_or(0, |i| i + 1);
        let share = |place: usize| 1. - place as f32 / (roosts.len() + 1) as f32;
        let u = self.fight.unit(unit);
        if !u.alive() {
            let first = self.camp_specs.get(&m.camp).map(|s| (s.homes[m.variant], s.yaws[m.variant]));
            let hangs = self.camps[m.camp].mobs.get(m.variant).and_then(Hangs::of);
            let m = self.mobs.get_mut(&unit).expect("read above");
            if let Some((home, yaw)) = first {
                (m.home, m.home_yaw, m.hangs) = (home, yaw, hangs);
            }
            return;
        }
        let next = roosts.get(here).filter(|_| u.hp() <= share(here + 1) * self.fight.max_hp(unit) && u.engaged()).cloned();
        self.fight.keep_wounds(unit, share(here));
        let Some(next) = next else { return };
        self.fight.reset(unit);
        self.routes.clear(unit);
        let m = self.mobs.get_mut(&unit).expect("read above");
        (m.home, m.home_yaw, m.returning) = ([next.at[0], next.y, next.at[1]], next.yaw_deg, true);
        if let Some(h) = &mut m.hangs {
            h.lets_go_m = next.near;
        }
        self.crew_says(unit, CrewWord::FliesOn);
    }

    fn let_go(&mut self, unit: UnitId, now: f32) {
        self.set_hangs_up(unit, false);
        let ai = &self.rules.ai.hangs;
        let (word, takes_s) = match self.mobs[&unit].hangs {
            Some(h) if h.statue => (CrewWord::Wakes, ai.wakes_s),
            Some(h) if h.lies => (CrewWord::Springs, ai.springs_s),
            _ => (CrewWord::Drops, ai.drops_s + ai.gathers_s),
        };
        let ready = now + takes_s;
        self.drops.insert(unit, Down { ready, busy: now });
        if self.fight.unit(unit).alive() {
            self.fight.hold_posture(unit, Some(Posture::Dropping));
            self.crew_says(unit, word);
        }
    }

    fn set_hangs_up(&mut self, unit: UnitId, up: bool) {
        if let Some(h) = self.mobs.get_mut(&unit).and_then(|m| m.hangs.as_mut()) {
            h.up = up;
        }
    }

    /// Up there and on the way down it stays over its place.
    pub(super) fn hang_order(&mut self, unit: UnitId) -> Option<MobOrder> {
        let still = |m: &Mob| m.hangs_up() || self.drops.get(&unit).is_some_and(|d| d.ready > 0.);
        let m = self.mobs.get(&unit).filter(|m| m.hangs.is_some() && self.fight.unit(unit).alive() && still(m))?;
        let foe = self.fight.unit(unit).target().filter(|_| !m.hangs_up());
        let rests = if m.hangs_up() { m.home_yaw } else { m.yaw_deg };
        let yaw_deg = foe.map_or(rests, |t| flat::yaw_to(m.feet, self.fight.unit(t).pos()));
        let m = self.mobs.get_mut(&unit)?;
        (m.speed_mps, m.yaw_deg) = (0., yaw_deg);
        let act = if m.hangs.is_some_and(|h| h.up && h.lies) { LifeAct::Lurk } else { LifeAct::Idle };
        Some(MobOrder { velocity: [0.; 3], yaw_deg, teleport: None, act, slip: None })
    }

    /// From how near somebody makes it let go. `far` is how far it would notice them on the
    /// floor, `plain` the same if they neither sneaked nor hid: they get nearer here as well.
    pub(super) fn hang_notice(m: &Mob, far: f32, plain: f32) -> f32 {
        match m.hangs.filter(|h| h.up) {
            Some(h) if far > 0. => h.lets_go_m * far / plain,
            _ => far,
        }
    }

    /// One under the roof leaves a visitor alone whom enough others fight already; `turning` are
    /// about to.
    pub(super) fn leaves_to_others(&self, m: &Mob, foe: UnitId, turning: usize) -> bool {
        let fights = |u: &&UnitId| self.fight.unit(**u).engaged() && self.fight.unit(**u).target() == Some(foe);
        m.hangs_up() && self.mobs.awake().iter().filter(fights).count() + turning >= self.rules.ai.hangs.at_once
    }
}

#[cfg(test)]
#[path = "host_hangs/tests.rs"]
mod tests;
