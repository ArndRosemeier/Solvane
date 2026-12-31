//! Pits, snares and webs in the open land (`areas/src/life/traps.rs` plans them, docs/overland/traps.md).
//!
//! Each is a [`Secret`](solvane_areas::dungeon::Secret) that one can notice, and a fixture that
//! opens: as with a door that can be shut again its [`DoorStand`] is saved and sent to guests. Here
//! is who goes in. Whoever steps on a covered pit falls, is hurt a little and thrown out of the
//! saddle, and the two of the owners who are nearest come. An enemy who runs across it in a fight
//! falls just the same; its owners walk round it. Once nobody is near it is as it was before.
//!
//! Some steps before a web moths sit on a stump, a fixture of its own ([`moths_of`]) that everybody
//! sees. When somebody comes near they fly up, and as long as they are up their dust lies on the web:
//! then it hides from nobody ([`Host::dusted`]).
use super::*;
use solvane_areas::dungeon::{Hides, WEB_HALF_M, WEB_UP_M};
use solvane_areas::pits::{DEEP_M, RADIUS_M};
use solvane_base::flat;
use solvane_rules::data::StatusDef;
use solvane_rules::fight::Cause;
use solvane_rules::save::DoorStand;
use solvane_rules::world_rules::TrapRules;

/// Whoever is so near the middle of a snare has a foot in the loop (m).
const LOOP_M: f32 = 0.45;
/// Feet so near to the plane of a web: the body is in it (m).
const STICKS_M: f32 = 0.4;
/// Feet so high over the ground have jumped over it (m).
const OVER_IT_M: f32 = 0.35;
/// Only where a player is so near can anybody walk into one (m).
const WATCHED_M: f32 = 80.;
/// Whoever is wider than this does not fit into the hole, and steps over it (m).
const FITS_M: f32 = 1.1;
/// How far from the rim somebody walks round a pit (m).
const ROUND_M: f32 = 0.7;
/// The causes that the harm carries (they read "Pit" and "Snare").
const PIT: &str = "pit";

/// One of them, as the host knows it.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct Trap {
    pub id: String,
    /// [`Hides::Pit`], [`Hides::Snare`] or [`Hides::Web`].
    pub is: Hides,
    /// Its middle, on the ground.
    pub at: [f32; 3],
    /// The way one walks into it: a web hangs across.
    pub yaw_deg: f32,
    /// Where the moths sit that show a web.
    pub moths: Option<[f32; 3]>,
    /// The camp of its owners.
    pub camp: String,
}

#[derive(Default)]
pub(super) struct Traps {
    all: Vec<Trap>,
    /// The mobs that are down in a pit, or have a foot in a loop. (Players climb out by themselves.)
    down: BTreeMap<UnitId, Down>,
    /// By trap: until when its moths are up.
    up: BTreeMap<usize, f32>,
}

/// The fixture that the moths before the web `id` are: open while they are in the air.
pub(crate) fn moths_of(id: &str) -> String {
    format!("{id}/moths")
}

struct Down {
    trap: usize,
    /// When it climbs out.
    until: f32,
    /// Its body was put on the floor of the hole.
    landed: bool,
}

impl Host {
    pub fn install_trap(&mut self, trap: Trap) {
        self.traps.all.push(trap);
    }

    /// Whether the dust of its moths lies on the web `id`, so that everybody sees it.
    pub fn dusted(&self, id: &str) -> bool {
        self.mechanism_open(&moths_of(id))
    }

    /// The hand of a player, or a foot, opens the trap `id` or scares its moths up. `false`: it is
    /// neither.
    pub(in crate::host) fn spring(&mut self, id: &str) -> bool {
        let is_one = self.traps.all.iter().any(|t| t.id == id || t.moths.is_some() && moths_of(&t.id) == id);
        if is_one && !self.mechanism_open(id) {
            self.set_stand(id, DoorStand::Open);
        }
        is_one
    }

    pub(super) fn traps_tick(&mut self, now: f32) {
        if self.traps.all.is_empty() {
            return;
        }
        let feet: Vec<Pos> = self.players.values().map(|p| p.feet).collect();
        let near = |at: Pos, far: f32| feet.iter().any(|f| flat::dist(*f, at) < far);
        let watched: Vec<usize> = (0..self.traps.all.len()).filter(|&i| near(self.traps.all[i].at, WATCHED_M)).collect();
        for &i in &watched {
            self.moths_fly(i, &feet);
            self.players_step_in(i);
            self.mobs_step_in(i, now);
        }
        self.climb_out(now);
        self.moths_return(now, &feet);
        if self.tick.is_multiple_of(TICK_HZ as u64) {
            let far = self.rules.ai.traps.resets_m;
            let over: Vec<String> = (self.traps.all.iter().enumerate())
                .filter(|(i, t)| self.mechanism_open(&t.id) && !near(t.at, far) && self.traps.down.values().all(|d| d.trap != *i))
                .map(|(_, t)| t.id.clone())
                .collect();
            over.iter().for_each(|id| self.set_stand(id, DoorStand::Shut));
        }
    }

    /// Somebody comes too near to the moths of trap `i`.
    fn moths_fly(&mut self, i: usize, feet: &[Pos]) {
        let trap = &self.traps.all[i];
        let Some(moths) = trap.moths else { return };
        if feet.iter().any(|f| flat::dist(*f, moths) < self.rules.ai.traps.moths_m) {
            let id = moths_of(&trap.id);
            self.spring(&id);
        }
    }

    /// Moths that have been up for long enough come back, unless somebody still stands there.
    fn moths_return(&mut self, now: f32, feet: &[Pos]) {
        if !self.tick.is_multiple_of(TICK_HZ as u64) {
            return;
        }
        let rules = &self.rules.ai.traps;
        let mut back = vec![];
        for (i, t) in self.traps.all.iter().enumerate() {
            let Some(moths) = t.moths else { continue };
            if !self.dusted(&t.id) {
                self.traps.up.remove(&i);
                continue;
            }
            // Whoever loads a save begins to count anew.
            let until = *self.traps.up.entry(i).or_insert(now + rules.dust_s);
            if now >= until && feet.iter().all(|f| flat::dist(*f, moths) >= rules.moths_m) {
                back.push(moths_of(&t.id));
            }
        }
        back.iter().for_each(|id| self.set_stand(id, DoorStand::Shut));
    }

    fn players_step_in(&mut self, i: usize) {
        let trap = self.traps.all[i].clone();
        // Whoever climbs into an open one does so knowingly.
        if self.mechanism_open(&trap.id) {
            return;
        }
        // Companions step where the player stepped, and never lead the way.
        let who = self.players.iter().filter(|(who, p)| p.dead_since.is_none() && !self.companions.contains(who));
        let caught: Vec<(PlayerId, UnitId)> = who
            .filter(|(_, p)| trap.catches(p.feet) && !self.fight.has_tag(p.unit, "levitate"))
            .map(|(who, p)| (*who, p.unit))
            .collect();
        for (who, unit) in caught {
            self.spring(&trap.id);
            self.players.get_mut(&who).expect("listed above").ride.interrupt();
            self.hurt_by(&trap, unit);
            self.emit(Event::TrapSprung { unit, is: trap.is, at: trap.at });
            let rules = &self.rules.ai.traps;
            if self.some_come(&trap.camp, trap.at, unit, rules.come, rules.heard_m) {
                self.emit(Event::AlarmRaised { by: unit, at: trap.at });
            }
        }
    }

    /// Mobs that run across it in a fight.
    fn mobs_step_in(&mut self, i: usize, now: f32) {
        let trap = &self.traps.all[i];
        if self.mechanism_open(&trap.id) {
            return;
        }
        let caught = self.mobs.awake().iter().map(|u| &self.mobs[u]).find(|m| {
            let u = self.fight.unit(m.unit);
            trap.catches(m.feet) && u.alive() && u.engaged() && !m.source && !m.aloft && m.girth_m <= FITS_M
                && !self.traps.down.contains_key(&m.unit) && !self.owns(m, trap)
        });
        let Some(unit) = caught.map(|m| m.unit) else { return };
        let trap = trap.clone();
        let rules = &self.rules.ai.traps;
        let until = now + holds(rules, trap.is).duration;
        self.spring(&trap.id);
        self.traps.down.insert(unit, Down { trap: i, until, landed: false });
        self.hurt_by(&trap, unit);
        self.emit(Event::TrapSprung { unit, is: trap.is, at: trap.at });
    }

    fn hurt_by(&mut self, trap: &Trap, unit: UnitId) {
        let rules = &self.rules.ai.traps;
        if trap.is != Hides::Pit {
            return self.fight.give_status(unit, holds(rules, trap.is));
        }
        // It never kills: whoever is nearly dead keeps their last point.
        let harm = (self.fight.max_hp(unit) * rules.harm).min(self.fight.unit(unit).hp() - 1.);
        if self.mobs.contains_key(&unit) {
            self.fight.give_status(unit, &rules.pit);
        }
        if harm > 0. {
            self.fight.harm(unit, harm, Cause::Status(PIT.into()));
        }
    }

    /// Whose time is up climbs out; the dead stay where they are.
    fn climb_out(&mut self, now: f32) {
        let fight = &self.fight;
        let mobs = &self.mobs;
        self.traps.down.retain(|unit, d| {
            mobs.get(unit).is_some_and(|m| !m.gone() && (!fight.unit(*unit).alive() || now < d.until + 1.))
        });
    }

    fn owns(&self, m: &Mob, trap: &Trap) -> bool {
        self.camp_ids.get(&trap.camp) == Some(&m.camp)
    }

    /// What the body of a mob does that is down in a pit.
    pub(super) fn pit_order(&mut self, unit: UnitId) -> Option<MobOrder> {
        let now = self.time_s();
        let d = self.traps.down.get(&unit)?;
        let trap = &self.traps.all[d.trap];
        if trap.is != Hides::Pit {
            return None;
        }
        let m = self.mobs.get(&unit)?;
        let teleport = if now >= d.until && self.fight.unit(unit).alive() {
            // Out on the side it wants to go to.
            let to = self.fight.unit(unit).target().map_or(m.home, |t| self.fight.unit(t).pos());
            let [x, _, z] = flat::ahead(trap.at, flat::yaw_to(trap.at, to), RADIUS_M + ROUND_M);
            self.traps.down.remove(&unit);
            let at = [x, trap.at[1], z];
            self.fight.set_pos(unit, at);
            Some(at)
        } else if d.landed {
            None
        } else {
            self.traps.down.get_mut(&unit)?.landed = true;
            let at = [trap.at[0], trap.at[1] - DEEP_M, trap.at[2]];
            self.fight.set_pos(unit, at);
            Some(at)
        };
        let yaw_deg = self.fight.unit(unit).target().map_or(m.yaw_deg, |t| flat::yaw_to(m.feet, self.fight.unit(t).pos()));
        let m = self.mobs.get_mut(&unit)?;
        (m.speed_mps, m.yaw_deg) = (0., yaw_deg);
        Some(MobOrder { velocity: [0.; 3], yaw_deg, teleport, act: LifeAct::Idle, slip: None })
    }

    /// `want`, or a spot beside a pit that lies in the way: of its owners, who know where it is,
    /// and of everybody once it is open.
    pub(super) fn round_pits(&self, m: &Mob, want: Pos) -> Pos {
        let known = |t: &&Trap| t.is == Hides::Pit && flat::dist(t.at, m.feet) < 12. && (self.mechanism_open(&t.id) || self.owns(m, t));
        match self.traps.all.iter().find(known) {
            Some(pit) if m.girth_m <= FITS_M && !m.aloft => pit.round(m.feet, want),
            _ => want,
        }
    }
}

/// What a trap does to whoever it holds.
fn holds(rules: &TrapRules, is: Hides) -> &StatusDef {
    match is {
        Hides::Web => &rules.web,
        Hides::Snare => &rules.snare,
        _ => &rules.pit,
    }
}

impl Trap {
    /// Whether a foot at `feet` sets it off.
    fn catches(&self, feet: Pos) -> bool {
        let up = feet[1] - self.at[1];
        if self.is == Hides::Web {
            let [across, through] = flat::Frame::new(self.at, self.yaw_deg).to_own(feet);
            return across.abs() < WEB_HALF_M && through.abs() < STICKS_M && (-0.6..WEB_UP_M).contains(&up);
        }
        let far = if self.is == Hides::Pit { RADIUS_M - 0.2 } else { LOOP_M };
        flat::dist(feet, self.at) < far && (-0.6..OVER_IT_M).contains(&up)
    }

    /// The next spot on the way from `feet` to `want` round its rim.
    fn round(&self, feet: Pos, want: Pos) -> Pos {
        let clear = RADIUS_M + ROUND_M;
        let out = |p: Pos, y: f32| {
            let [x, _, z] = flat::ahead(self.at, flat::yaw_to(self.at, p), clear + 0.05);
            [x, y, z]
        };
        let want = if flat::dist(want, self.at) < clear { out(want, want[1]) } else { want };
        if flat::to_line(self.at, feet, want).0 >= clear - 0.05 {
            return want;
        }
        // Along the rim, the shorter way round.
        let from = flat::yaw_to(self.at, feet);
        let turn = crate::bot::angle_diff(flat::yaw_to(self.at, want), from);
        let [x, _, z] = flat::ahead(self.at, from + turn.clamp(-40., 40.), clear + 0.35);
        [x, want[1], z]
    }
}

#[cfg(test)]
#[path = "host_traps/tests.rs"]
mod tests;
