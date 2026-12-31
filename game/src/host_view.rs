//! A player's copy of a host's world, kept from what the game server sends
//! them (`solvane_server::View`): the guest side of [`super::server`].
//!
//! The copy is the same mirror `Host` today's co-op keeps (it never ticks;
//! it is drawn, and the player's own character moves in it), and it is fed
//! the same way: a [`WorldSnap`] once, built from the units in sight, then a
//! [`NetTick`] a frame, built from what changed. So everything the mirror
//! already knows how to do (camp slots recycled, players' gear refitted,
//! doors, corpses) keeps working, and only what is in a player's circle is
//! in their copy: units out of it are parked slots.

use super::net::{Born, NetTick, Seen, WorldSnap};
use super::server::{Solvane, WorldNet};
use super::{Host, Stamped};
use crate::intent::PlayerId;
use solvane_rules::fight::mirror::UnitMirror;
use solvane_rules::UnitId;
use solvane_server::transport::Link;
use solvane_server::{Change, View};
use std::collections::BTreeMap;

use solvane_server::UnitId as Wired;

fn unit(u: Wired) -> UnitId {
    u.0 as UnitId
}

/// The host's tick and the fight's clock now, from the server's tick.
fn clocks(shared: &WorldNet, server_tick: u64) -> (u64, f32) {
    let tick = (server_tick as i64 + shared.tick_offset).max(0) as u64;
    let fight_s = shared.fight_at_zero_s + server_tick as f32 * shared.fight_dt;
    (tick, fight_s)
}

/// Where a unit in sight is drawn now: place, facing, speed.
fn seen_of<L: Link>(view: &View<Solvane, L>, u: Wired) -> Option<Seen> {
    let (pos, yaw) = view.shown(u)?;
    let speed = view.last_motion(u).map_or(0.0, |m| m.speed);
    Some(Seen::new(pos, yaw, speed))
}

/// What a new copy is built from: the units in sight (the rest of the ids
/// parked), the shared state, the clocks. None until the server has said
/// what is shared and the player's own unit is in sight.
pub fn world_snap<L: Link>(view: &View<Solvane, L>) -> Option<WorldSnap> {
    let shared = view.shared()?;
    view.unit(view.you?)?;
    let (tick, fight_s) = clocks(shared, view.tick());
    let last = view.units().map(|(u, _)| unit(u)).max()?;
    let mut snap = WorldSnap {
        lane: shared.lane,
        difficulty: shared.difficulty,
        xp_rate: shared.xp_rate,
        tick,
        fight_s,
        born: Vec::with_capacity(last + 1),
        units: Vec::with_capacity(last + 1),
        seen: vec![],
        corpses: vec![],
        doorways: shared.doorways.clone(),
        opened_fixtures: shared.opened_fixtures.clone(),
        door_stands: shared.door_stands.clone(),
        fronts: shared.fronts.clone(),
        sides: shared.sides.clone(),
        holders: shared.holders.clone(),
        carrion: shared.carrion.clone(),
        hoist_runs: shared.hoist_runs.clone(),
        sluice: shared.sluice,
        pyre_deadlines: shared.pyre_deadlines.clone(),
        door_signals: shared.door_signals.clone(),
        clock_s: shared.clock_s as f64,
        forced_weather: shared.forced_weather,
        sold_off: shared.sold_off.clone(),
        events_state: shared.events.clone(),
    };
    for id in 0..=last {
        let w = Wired(id as u32);
        match view.unit(w) {
            Some(u) => {
                let s = seen_of(view, w)?;
                let mut fight = u.state.fight.clone();
                fight.pos = s.feet();
                snap.born.push(u.info.clone());
                snap.units.push(fight);
                snap.seen.push((id, s));
                if let Some(c) = &u.state.corpses {
                    snap.corpses.push((id, c.clone()));
                }
            }
            None => {
                snap.born.push(Born::Parked);
                snap.units.push(UnitMirror::default());
            }
        }
    }
    Some(snap)
}

impl Host {
    /// One frame of what the server sent, on a copy made from [`world_snap`]:
    /// units that came into sight are made (in a parked slot or a new one),
    /// those that left are parked, changed state and this frame's places are
    /// applied, and the events played as the host's own are. `shared`: the
    /// shared state when it changed since the last frame. `me`: the player at
    /// this screen, who moves themselves.
    pub fn apply_view<L: Link>(
        &mut self,
        view: &View<Solvane, L>,
        changes: &[Change],
        events: Vec<Stamped>,
        shared_changed: bool,
        me: PlayerId,
    ) -> Result<(), String> {
        if !self.mirror {
            return Err("only a guest's copy takes the server's view".into());
        }
        let shared = view.shared().ok_or("the server has sent no world state")?;
        let (tick, fight_s) = clocks(shared, view.tick());
        let mut t = NetTick {
            lane: shared.lane,
            difficulty: shared.difficulty,
            tick,
            fight_s,
            events,
            clock_s: Some(shared.clock_s as f64),
            forced_weather: shared.forced_weather,
            ..Default::default()
        };
        if shared_changed {
            t.opened_fixtures = shared.opened_fixtures.clone();
            t.door_stands = Some(shared.door_stands.clone());
            t.sluice = Some(shared.sluice);
            t.fronts = Some(shared.fronts.clone());
            t.sides = Some(shared.sides.clone());
            t.holders = Some(shared.holders.clone());
            t.carrion = Some(shared.carrion.clone());
            t.events_state = Some(shared.events.clone());
            t.hoist_runs = Some(shared.hoist_runs.clone());
            t.pyre_deadlines = shared.pyre_deadlines.clone();
            t.door_signals = shared.door_signals.clone();
        }
        let my_unit = self.players.get(&me).map(|p| p.unit);
        for c in changes {
            match *c {
                Change::Leave(u) => self.out_of_sight(unit(u)),
                Change::Enter(u) => {
                    self.into_sight(view, u)?;
                    state_into(&mut t, view, u);
                }
                Change::State(u) => state_into(&mut t, view, u),
            }
        }
        for (u, _) in view.units() {
            if Some(unit(u)) != my_unit {
                if let Some(s) = seen_of(view, u) {
                    t.seen.push((unit(u), s));
                }
            }
        }
        self.apply_tick(&t, me)?;
        // The list is whole each time: it says the same whether a purchase's
        // own event came before it, after it or never (another player's).
        self.mirror_sold_off(&shared.sold_off);
        // Every unit in sight stands where it is drawn, also in the fight
        // (ranges, facing): its state comes only when it changes.
        for (u, s) in &t.seen {
            self.fight.set_pos(*u, s.feet());
        }
        Ok(())
    }

    /// A unit went out of sight (or out of the world): its slot is parked.
    fn out_of_sight(&mut self, u: UnitId) {
        if u >= self.fight.units().len() || self.parked_slots.contains_key(&u) {
            return;
        }
        if self.mobs.contains_key(&u) {
            self.park_mirror_mob(u);
        } else if let Some(w) = self
            .players
            .iter()
            .find(|(_, p)| p.unit == u)
            .map(|(w, _)| *w)
        {
            if let Some(p) = self.players.remove(&w) {
                self.departed.insert(p.unit, super::net::avatar_net(&p));
            }
        } else {
            self.corpses.remove(&u);
            self.park_unit(u);
        }
    }

    /// A unit came into sight: made in its slot, the slots before a new one parked.
    fn into_sight<L: Link>(&mut self, view: &View<Solvane, L>, w: Wired) -> Result<(), String> {
        let u = unit(w);
        // Gone again in the same frame: its Leave follows.
        let Some(info) = view.unit(w).map(|v| &v.info) else {
            return Ok(());
        };
        let seen: BTreeMap<UnitId, Seen> = seen_of(view, w).map(|s| (u, s)).into_iter().collect();
        while self.fight.units().len() < u {
            self.add_born(&Born::Parked, &seen)?;
        }
        if self.fight.units().len() == u {
            return self.add_born(info, &seen);
        }
        match info {
            Born::Mob { mob } => self.apply_mob_makeover(mob),
            Born::Parked => {
                self.out_of_sight(u);
                Ok(())
            }
            other => Err(format!(
                "unit {u} came back as {}, which never happens",
                born_kind(other)
            )),
        }
    }
}

/// A unit's sent state into this frame's tick, at the place it is drawn.
fn state_into<L: Link>(t: &mut NetTick, view: &View<Solvane, L>, w: Wired) {
    let Some(u) = view.unit(w) else { return };
    let id = unit(w);
    let mut fight = u.state.fight.clone();
    if let Some(s) = seen_of(view, w) {
        fight.pos = s.feet();
    }
    t.units.push((id, fight));
    if let Some(m) = &u.state.mob {
        t.mobs.push(m.clone());
    }
    if let (Some(a), Born::Player { who, .. }) = (&u.state.avatar, &u.info) {
        t.players.push((*who, (**a).clone()));
    }
    t.corpses.push((id, u.state.corpses.clone()));
}

fn born_kind(b: &Born) -> &'static str {
    match b {
        Born::Mob { .. } => "a mob",
        Born::Player { .. } => "a player",
        Born::Departed { .. } => "a departed player",
        Born::Pet { .. } => "a pet",
        Born::Parked => "nothing",
    }
}
