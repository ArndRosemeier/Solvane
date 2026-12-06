//! The host: the one place where intents change the game.
//!
//! Solo play is a host with no guests. The host owns the truth about each
//! player (facing, what they hold, where they are), applies their
//! [`Intent`]s, and writes what happened to one event stream. It never moves
//! anything itself: it hands Engine a [`MoveOrder`] per player and Engine's
//! character controller carries it out, then reports back through
//! [`Host::report_motion`] (the one seam for movement, which charges, leaps
//! and knockback will use from M1).
//!
//! Engine-free, so it is tested without a GPU and a guest can run the same
//! code on replayed intents.

use crate::intent::{Intent, Logged, PlayerId};
use solvane_areas::{Site, SiteKind};
use solvane_rules::Rules;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The rules tick: the host steps 20 times a second (combat.json `tick`).
pub const TICK_HZ: f32 = 20.0;

/// How fast players move, from the rules (`combat.json` run_speed and
/// `world.json` movement).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speeds {
    pub run_mps: f32,
    pub walk_mps: f32,
    /// Take-off speed for a jump of `world.json` jump_m.
    pub jump_mps: f32,
}

impl Speeds {
    pub fn from_rules(rules: &Rules) -> Self {
        let m = &rules.world.movement;
        let run = rules.combat.run_speed;
        Speeds { run_mps: run, walk_mps: run * m.walk_mult, jump_mps: (2.0 * 9.81 * m.jump_m).sqrt() }
    }
}

/// Why the host turned an intent down. Each has one short line for the
/// player ([`Refused::message`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refused {
    InTheAir,
    UnknownPlayer,
}

impl Refused {
    pub fn message(self) -> &'static str {
        match self {
            Refused::InTheAir => "You are in the air",
            Refused::UnknownPlayer => "No such player",
        }
    }
}

/// Something that happened, for animation, sound, the log and the HUD.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    Joined { who: PlayerId, name: String },
    EnteredRegion { who: PlayerId, region: String },
    Arrived { who: PlayerId, site: String, kind: SiteKind },
    Left { who: PlayerId, site: String },
    Jumped { who: PlayerId },
    Landed { who: PlayerId, fall_m: f32 },
    Refused { who: PlayerId, why: Refused },
}

/// An event with the rules tick it happened on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stamped {
    pub tick: u64,
    pub event: Event,
}

/// One player as the host knows them.
#[derive(Clone, Debug, PartialEq)]
pub struct Avatar {
    pub name: String,
    pub yaw_deg: f32,
    /// The held move, -1..1 forward and right of the facing.
    pub forward: f32,
    pub right: f32,
    pub walk: bool,
    pub auto_run: bool,
    jump: bool,
    /// Where Engine last reported the feet, whether they stand on
    /// something, and how fast they really move (m/s, over the ground).
    pub feet: [f32; 3],
    pub grounded: bool,
    pub speed_mps: f32,
    /// The named place they are at, if any.
    pub site: Option<String>,
    /// The highest point since leaving the ground (for falls).
    peak_y: f32,
}

/// What Engine must do with a player this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoveOrder {
    /// Wanted velocity over the ground, m/s (y is 0).
    pub velocity: [f32; 3],
    pub yaw_deg: f32,
    /// Take off with this upward speed (once).
    pub jump_mps: Option<f32>,
}

/// What Engine reports back after moving a player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub feet: [f32; 3],
    pub grounded: bool,
    pub velocity: [f32; 3],
}

pub struct Host {
    speeds: Speeds,
    region: String,
    continent: Option<String>,
    sites: Vec<Site>,
    players: BTreeMap<PlayerId, Avatar>,
    tick: u64,
    events: Vec<Stamped>,
    /// Every event since the start, for the HUD's recent lines.
    recent: Vec<Stamped>,
    log: Vec<Logged>,
}

impl Host {
    pub fn new(speeds: Speeds, region: impl Into<String>, sites: Vec<Site>) -> Self {
        Host {
            speeds,
            region: region.into(),
            continent: None,
            sites,
            players: BTreeMap::new(),
            tick: 0,
            events: vec![],
            recent: vec![],
            log: vec![],
        }
    }

    pub fn speeds(&self) -> Speeds {
        self.speeds
    }

    pub fn region(&self) -> &str {
        &self.region
    }

    /// The continent the region lies on, if the map says.
    pub fn with_continent(mut self, continent: Option<String>) -> Self {
        self.continent = continent;
        self
    }

    pub fn continent(&self) -> Option<&str> {
        self.continent.as_deref()
    }

    pub fn sites(&self) -> &[Site] {
        &self.sites
    }

    /// The rules tick (20 per second).
    pub fn tick_count(&self) -> u64 {
        self.tick
    }

    /// Seconds of game time.
    pub fn time_s(&self) -> f32 {
        self.tick as f32 / TICK_HZ
    }

    /// One rules step.
    pub fn tick(&mut self) {
        self.tick += 1;
    }

    /// A new player at `feet`, facing `yaw_deg`.
    pub fn join(&mut self, name: impl Into<String>, feet: [f32; 3], yaw_deg: f32) -> PlayerId {
        let who = PlayerId((0..=u8::MAX).find(|i| !self.players.contains_key(&PlayerId(*i))).unwrap_or(u8::MAX));
        let name = name.into();
        self.players.insert(
            who,
            Avatar {
                name: name.clone(),
                yaw_deg,
                forward: 0.0,
                right: 0.0,
                walk: false,
                auto_run: false,
                jump: false,
                feet,
                grounded: true,
                speed_mps: 0.0,
                site: None,
                peak_y: feet[1],
            },
        );
        self.emit(Event::Joined { who, name });
        let region = self.region.clone();
        self.emit(Event::EnteredRegion { who, region });
        self.update_site(who);
        who
    }

    pub fn player(&self, who: PlayerId) -> Option<&Avatar> {
        self.players.get(&who)
    }

    pub fn players(&self) -> impl Iterator<Item = (PlayerId, &Avatar)> {
        self.players.iter().map(|(k, v)| (*k, v))
    }

    /// Apply one intent. Every player action goes through here.
    pub fn apply_intent(&mut self, who: PlayerId, intent: Intent) {
        self.log.push(Logged { tick: self.tick, who, intent: intent.clone() });
        let Some(p) = self.players.get_mut(&who) else {
            self.emit(Event::Refused { who, why: Refused::UnknownPlayer });
            return;
        };
        match intent {
            Intent::Move { forward, right } => {
                p.forward = clean(forward);
                p.right = clean(right);
                if p.forward != 0.0 {
                    p.auto_run = false;
                }
            }
            Intent::Face { yaw_deg } => {
                if yaw_deg.is_finite() {
                    p.yaw_deg = yaw_deg.rem_euclid(360.0);
                }
            }
            Intent::Walk(on) => p.walk = on,
            Intent::AutoRun(on) => p.auto_run = on,
            Intent::Jump => {
                if p.grounded {
                    p.jump = true;
                } else {
                    self.emit(Event::Refused { who, why: Refused::InTheAir });
                }
            }
        }
    }

    /// The move Engine should carry out for `who` now. Takes a pending jump.
    pub fn move_order(&mut self, who: PlayerId) -> Option<MoveOrder> {
        let speeds = self.speeds;
        let p = self.players.get_mut(&who)?;
        let forward = if p.auto_run && p.forward == 0.0 { 1.0 } else { p.forward };
        let (fx, fz) = (p.yaw_deg.to_radians().sin(), p.yaw_deg.to_radians().cos());
        // Right of the facing, as Engine's follow camera sees it (facing +Z,
        // right is -X: Y up, right-handed).
        let (rx, rz) = (-fz, fx);
        let mut v = [fx * forward + rx * p.right, 0.0, fz * forward + rz * p.right];
        let len = (v[0] * v[0] + v[2] * v[2]).sqrt();
        if len > 1.0 {
            v = [v[0] / len, 0.0, v[2] / len];
        }
        // Backing up is slower than running forward.
        let pace = if p.walk {
            speeds.walk_mps
        } else if forward < 0.0 {
            speeds.run_mps * 0.6
        } else {
            speeds.run_mps
        };
        let jump = std::mem::take(&mut p.jump);
        let order = MoveOrder { velocity: [v[0] * pace, 0.0, v[2] * pace], yaw_deg: p.yaw_deg, jump_mps: None };
        if jump {
            self.emit(Event::Jumped { who });
            return Some(MoveOrder { jump_mps: Some(speeds.jump_mps), ..order });
        }
        Some(order)
    }

    /// Engine's report of where a player went. Landings, falls and arrivals
    /// at named places come out of here.
    pub fn report_motion(&mut self, who: PlayerId, m: Motion) {
        let Some(p) = self.players.get_mut(&who) else { return };
        let was_grounded = p.grounded;
        p.feet = m.feet;
        p.grounded = m.grounded;
        p.speed_mps = (m.velocity[0] * m.velocity[0] + m.velocity[2] * m.velocity[2]).sqrt();
        if !m.grounded {
            p.peak_y = if was_grounded { m.feet[1] } else { p.peak_y.max(m.feet[1]) };
        }
        if m.grounded && !was_grounded {
            let fall_m = (p.peak_y - m.feet[1]).max(0.0);
            self.emit(Event::Landed { who, fall_m });
        }
        self.update_site(who);
    }

    fn update_site(&mut self, who: PlayerId) {
        let Some(p) = self.players.get(&who) else { return };
        let (x, z) = (p.feet[0], p.feet[2]);
        // The nearest site the player stands in, by share of its radius.
        let here = self
            .sites
            .iter()
            .map(|s| (s, s.distance(x, z) / s.radius_m.max(1.0)))
            .filter(|(_, r)| *r <= 1.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(s, _)| (s.name.clone(), s.kind));
        let before = p.site.clone();
        if before.as_deref() == here.as_ref().map(|h| h.0.as_str()) {
            return;
        }
        if let Some(site) = before {
            self.emit(Event::Left { who, site });
        }
        if let Some((site, kind)) = here.clone() {
            self.emit(Event::Arrived { who, site, kind });
        }
        if let Some(p) = self.players.get_mut(&who) {
            p.site = here.map(|h| h.0);
        }
    }

    fn emit(&mut self, event: Event) {
        let s = Stamped { tick: self.tick, event };
        self.recent.push(s.clone());
        if self.recent.len() > 64 {
            self.recent.remove(0);
        }
        self.events.push(s);
    }

    /// Events since the last call: the one stream that drives animation,
    /// sound, the log and the HUD.
    pub fn take_events(&mut self) -> Vec<Stamped> {
        std::mem::take(&mut self.events)
    }

    /// The last few events (kept after `take_events`), newest last.
    pub fn recent_events(&self) -> &[Stamped] {
        &self.recent
    }

    /// Every intent applied so far, for replays.
    pub fn log(&self) -> &[Logged] {
        &self.log
    }
}

fn clean(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host() -> Host {
        let speeds = Speeds { run_mps: 5.0, walk_mps: 2.0, jump_mps: 4.85 };
        let sites =
            vec![Site { name: "Barrow".into(), kind: SiteKind::Poi, at: [10.0, 0.0], radius_m: 5.0, points: vec![[10.0, 0.0]] }];
        Host::new(speeds, "Downs", sites)
    }

    #[test]
    fn running_forward_goes_where_the_player_faces() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 90.0);
        h.apply_intent(me, Intent::Move { forward: 1.0, right: 0.0 });
        let o = h.move_order(me).unwrap();
        assert!((o.velocity[0] - 5.0).abs() < 1e-4 && o.velocity[2].abs() < 1e-4, "{o:?}");
        h.apply_intent(me, Intent::Walk(true));
        let o = h.move_order(me).unwrap();
        assert!((o.velocity[0] - 2.0).abs() < 1e-4, "{o:?}");
    }

    #[test]
    fn a_jump_is_taken_once_and_refused_in_the_air() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.apply_intent(me, Intent::Jump);
        assert!(h.move_order(me).unwrap().jump_mps.is_some());
        assert!(h.move_order(me).unwrap().jump_mps.is_none());
        h.report_motion(me, Motion { feet: [0.0, 1.0, 0.0], grounded: false, velocity: [0.0; 3] });
        h.apply_intent(me, Intent::Jump);
        let refused = h.take_events().iter().any(|e| e.event == Event::Refused { who: me, why: Refused::InTheAir });
        assert!(refused);
    }

    #[test]
    fn walking_into_a_site_arrives_and_out_leaves() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.take_events();
        h.report_motion(me, Motion { feet: [9.0, 0.0, 1.0], grounded: true, velocity: [0.0; 3] });
        h.report_motion(me, Motion { feet: [30.0, 0.0, 1.0], grounded: true, velocity: [0.0; 3] });
        let ev: Vec<_> = h.take_events().into_iter().map(|e| e.event).collect();
        assert!(matches!(&ev[0], Event::Arrived { site, .. } if site == "Barrow"), "{ev:?}");
        assert!(matches!(&ev[1], Event::Left { site, .. } if site == "Barrow"), "{ev:?}");
    }

    #[test]
    fn replaying_the_log_gives_the_same_orders() {
        let mut a = host();
        let me = a.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let intents = [
            Intent::Move { forward: 1.0, right: 0.0 },
            Intent::Face { yaw_deg: 45.0 },
            Intent::AutoRun(true),
            Intent::Move { forward: 0.0, right: -1.0 },
        ];
        let mut orders_a = vec![];
        for i in intents {
            a.apply_intent(me, i);
            a.tick();
            orders_a.push(a.move_order(me));
        }
        let mut b = host();
        b.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let mut orders_b = vec![];
        for l in a.log().to_vec() {
            while b.tick_count() < l.tick {
                b.tick();
            }
            b.apply_intent(l.who, l.intent);
            b.tick();
            orders_b.push(b.move_order(me));
        }
        assert_eq!(orders_a, orders_b);
    }
}
