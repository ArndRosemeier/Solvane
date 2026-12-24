//! `SOLVANE_DEMO=event`: bring a world event now, stand where it can be seen
//! and check that it does what it should (`SOLVANE_EVENT=<kind>`, default
//! `fallen_star`; `SOLVANE_CLOCK=3` hurries it). For looks and for a run in
//! the real, streamed world.
use super::falling::Falling;
use crate::host::overland::OverlandStreamer;
use crate::host::Host;
use crate::intent::{Cheat, Intent, PlayerId};
use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::happenings::Kind;

/// How far from the middle of the crater the player stands, m.
const STAND_M: f32 = 21.0;
/// The event is called when the way in has opened onto the land, s.
const ENTRY_S: f32 = 1.8;

pub struct EventCheck {
    kind: Kind,
    since_s: f32,
    called: bool,
    stood: bool,
}

impl EventCheck {
    /// What `SOLVANE_DEMO` and `SOLVANE_EVENT` ask for, if it is an event.
    pub fn from_settings(demo: Option<&str>, kind: Option<&str>) -> Result<Option<Self>, String> {
        if demo != Some("event") {
            return Ok(None);
        }
        let id = kind.unwrap_or(Kind::FallenStar.id());
        let kind = Kind::ALL.into_iter().find(|k| k.id() == id);
        let kind = kind.ok_or_else(|| format!("SOLVANE_EVENT: no event `{id}`"))?;
        Ok(Some(Self { kind, since_s: 0.0, called: false, stood: false }))
    }

    /// Once a frame.
    pub fn step(&mut self, world: &mut World, host: &mut Host, who: PlayerId, overland: &mut OverlandStreamer, dt: f32) {
        self.since_s += dt;
        if !self.called && self.since_s > ENTRY_S {
            self.called = true;
            host.apply_intent(who, Intent::Cheat(Cheat::AggroOff(true)));
            overland.call_event(self.kind);
        }
        let Some(now) = host.events().now.clone() else {
            return;
        };
        if !self.stood {
            // On the far side from where it comes, so that it is in view.
            self.stood = true;
            let from = Falling::new(&now, &host.rules().events.star).comes_from();
            let away = flat::yaw_to(from, now.at);
            let feet = flat::ahead(now.at, away, STAND_M);
            let ground = overland.ground_at(feet[0], feet[2]);
            host.put_player(who, [feet[0], ground, feet[2]], flat::yaw_to(feet, from));
        }
        let landed = host.event_arrived().is_some();
        world.report("event", now.id());
        world.report("event_landed", landed);
        if landed {
            world.check("the event has something to find", host.cache_pile(&now.id()).is_some());
        }
    }
}
