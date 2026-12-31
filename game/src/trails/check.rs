//! `SOLVANE_DEMO=trail`: go along a trail of the open land and look at it, and dig out what is
//! buried at its end (`SOLVANE_TRAIL=<region>/<id>`, by default the first of all). The clock is
//! put to a dry hour in which it lies there, and the player sees it whatever their cunning.
use super::TrailShow;
use crate::host::Host;
use crate::intent::{Cheat, Intent, PlayerId};
use engine::prelude::*;
use solvane_areas::life::trails::Lead;
use solvane_base::flat;

/// The world stands by then (s), and each of the places is looked at so long.
const ENTRY_S: f32 = 1.8;
const EACH_S: f32 = 4.;
/// Where one stands: which share of the way lies behind.
const STANDS: [f32; 3] = [0.3, 0.7, 0.95];

pub struct TrailCheck {
    trail: Option<String>,
    pub(super) of: Option<usize>,
    since_s: f32,
    stage: usize,
    left_s: f32,
}

impl TrailCheck {
    pub fn from_settings() -> Option<Self> {
        (engine::env::text("SOLVANE_DEMO").as_deref() == Some("trail"))
            .then(|| Self { trail: engine::env::text("SOLVANE_TRAIL"), of: None, since_s: 0., stage: 0, left_s: 0. })
    }

    /// Once a frame. `clock_s` is the world clock, which it may set.
    pub(super) fn step(&mut self, show: &TrailShow, world: &mut World, host: &mut Host, who: PlayerId, clock_s: &mut f64, dt: f32) {
        self.since_s += dt;
        if self.since_s < ENTRY_S {
            return;
        }
        let book = host.trails().clone();
        let Some(i) = self.of else {
            let named = |k: &crate::host::trails::KnownTrail| self.trail.as_ref().is_none_or(|t| *t == format!("{}/{}", k.region, k.trail.id));
            self.of = book.trails.iter().position(named);
            world.check("the trail is one of the land's", self.of.is_some());
            let Some(known) = self.of.map(|i| &book.trails[i]) else { return };
            host.apply_intent(who, Intent::Cheat(Cheat::AggroOff(true)));
            let day_s = host.rules().world.clock.day_s;
            let step = day_s / 96.;
            let lies = |t: f64| known.trail.round(&book.rules, book.seed, t, day_s).is_some_and(|r| (0.05..0.2).contains(&r.age));
            *clock_s = (0..400).map(|k| *clock_s + step * f64::from(k)).find(|&t| lies(t)).unwrap_or(*clock_s);
            let [x, y, z] = known.ends[0];
            host.put_player(who, [x, y, z], 0.);
            return;
        };
        let known = &book.trails[i];
        let way = show.shown.get(&i).map_or(&[][..], |s| &s.way);
        world.report("trail_way_points", way.len());
        world.report("trail_asks", known.asks);
        world.report("trail_pieces_laid", show.shown.get(&i).map_or(0, |s| s.pieces.iter().filter(|p| p.laid).count()));
        if way.len() < 2 {
            world.check("the trail has a way", self.since_s < 30.);
            return;
        }
        self.left_s -= dt;
        if self.left_s > 0. {
            return;
        }
        self.left_s = EACH_S;
        let at_end = way[way.len() - 1];
        let stand = |world: &World, host: &mut Host, at: Vec2, look: Vec2| {
            let y = world.stream().map_or(0., |s| s.height_at(at.x, at.y));
            host.put_player(who, [at.x, y, at.y], flat::yaw_to(at, look));
        };
        if let Some(share) = STANDS.get(self.stage) {
            let k = ((way.len() - 2) as f32 * share) as usize;
            stand(world, host, way[k], way[k + 1]);
            world.report("trail_reads", show.reads(host).unwrap_or_default());
        } else if self.stage == STANDS.len() {
            let before = way[way.len() - 2];
            stand(world, host, at_end + (before - at_end).normalize() * 1.6, at_end);
        } else if self.stage == STANDS.len() + 1 && matches!(known.trail.leads, Lead::Buried(_)) {
            let end = show.shown[&i].round.end;
            host.apply_intent(who, Intent::Interact(known.buried_id(end)));
            world.check("what is buried can be dug up", host.dug_up(known, end));
        }
        self.stage += 1;
    }
}
