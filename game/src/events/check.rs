//! `SOLVANE_DEMO=event`: bring a world event now, stand where it can be seen
//! and check that it does what it should (`SOLVANE_EVENT=<kind>`, default
//! `fallen_star`; `SOLVANE_CLOCK=3` hurries it). Several kinds with commas
//! between them come one after the other, [`EACH_S`] each; one that finds no
//! place gives way to the next, and a moon night has its night. For looks and
//! for a run in the real, streamed world.
use super::falling::Falling;
use crate::host::overland::OverlandStreamer;
use crate::host::Host;
use crate::intent::{Cheat, Intent, PlayerId};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_base::flat;
use solvane_rules::happenings::{Kind, Move, Pod};

/// How far from the middle of the crater the player stands, m.
const STAND_M: f32 = 21.0;
/// Before the cave on the sea's bed: while the sea is there, and once it is gone, m.
const BEACH_M: [f32; 2] = [42.0, 15.0];
/// The event is called when the way in has opened onto the land, s.
const ENTRY_S: f32 = 1.8;
/// How long each of several events is shown before the next is called, s.
const EACH_S: f32 = 4.0;
/// The sky's hours a moon night is shown in.
const NIGHT_H: [f64; 2] = [21.0, 23.9];
/// Before the great flower of a moon night, m.
const GLADE_M: f32 = 11.0;
/// Before the counter of a merchant's stall, m.
const COUNTER_M: f32 = 5.0;
/// Beside a herd's way, and this far ahead of the column's middle, m.
const HERD_M: [f32; 2] = [38.0, 20.0];

/// The whales are looked for this long before one is at the height of its leap, s.
const BEFORE_LEAP_S: f64 = 5.0;
/// They are looked at from ground this high over the sea, m, and this far
/// past the one that leaps, degrees.
const DRY_M: f32 = 0.8;
const PAST_DEG: f32 = 9.0;

pub struct EventCheck {
    kinds: Vec<Kind>,
    since_s: f32,
    /// How many of them have been called.
    called: usize,
    /// How long the last one has been there.
    shown_s: f32,
    /// How many of its places the player has stood at.
    stood: usize,
}

impl EventCheck {
    /// What `SOLVANE_DEMO` and `SOLVANE_EVENT` ask for, if it is an event.
    pub fn from_settings(demo: Option<&str>, kind: Option<&str>) -> Result<Option<Self>, String> {
        if demo != Some("event") {
            return Ok(None);
        }
        let named = |id: &str| {
            let kind = Kind::ALL.into_iter().find(|k| k.id() == id);
            kind.ok_or_else(|| format!("SOLVANE_EVENT: no event `{id}`"))
        };
        let kinds = kind
            .unwrap_or(Kind::FallenStar.id())
            .split(',')
            .map(named)
            .collect::<Result<_, _>>()?;
        Ok(Some(Self {
            kinds,
            since_s: 0.0,
            called: 0,
            shown_s: 0.0,
            stood: 0,
        }))
    }

    /// One event, for a film of it (`film.rs`).
    pub fn of(kind: &str) -> Result<Self, String> {
        Self::from_settings(Some("event"), Some(kind))?.ok_or_else(|| format!("no event `{kind}`"))
    }

    /// Where what happens is now, and the way it faces: the herd's middle,
    /// the stag, the first whale, or the place itself.
    pub fn subject(host: &Host, land: &Continent) -> Option<(Vec3, f32)> {
        let now = host.events().now.as_ref()?;
        let clock_s = host.clock_s();
        let ground = |[x, z]: [f32; 2]| Vec3::new(x, land.drawn_height(x, z), z);
        if let Some(herd) = host.herd() {
            let along = herd.middle_m(clock_s);
            let at = herd.way.at(along);
            return Some((ground(at), flat::yaw_to(at, herd.way.at(along + 5.0))));
        }
        if let Some((at, yaw, _)) = host.stag() {
            return Some((ground(at), yaw));
        }
        if let Some((pod, whale)) = host
            .pod()
            .and_then(|p| p.whales.first().cloned().map(|w| (p, w)))
        {
            let pose = pod.pose(&whale, clock_s);
            let [x, z] = pod.way.beside(pose.along_m, pose.side_m);
            let ahead = pod.way.beside(pose.along_m + 5.0, pose.side_m);
            return Some((Vec3::new(x, now.at[1], z), flat::yaw_to([x, z], ahead)));
        }
        Some((now.at.into(), 0.0))
    }

    /// Once a frame. `clock_s` is the world clock, which it may set.
    pub fn step(
        &mut self,
        world: &mut World,
        host: &mut Host,
        who: PlayerId,
        overland: &mut OverlandStreamer,
        clock_s: &mut f64,
        dt: f32,
    ) {
        self.since_s += dt;
        if let Some(kind) = overland.take_event_nowhere() {
            // The next has its turn, and the run says which found no place.
            world.check(&format!("{} finds a place", kind.id()), false);
            self.shown_s = EACH_S * 2.0;
        }
        let ready = if self.called == 0 {
            self.since_s > ENTRY_S
        } else {
            self.shown_s > EACH_S
        };
        if let Some(&next) = self.kinds.get(self.called).filter(|_| ready) {
            let sky = &host.rules().world;
            let hour = sky.hour_of(host.clock_s());
            if next == Kind::MoonNight && !(NIGHT_H[0]..NIGHT_H[1]).contains(&hour) {
                // It is called when the host has the new time.
                *clock_s = sky.world_s_at((*clock_s / sky.clock.day_s) as u64, NIGHT_H[0] + 0.1);
                return;
            }
            self.called += 1;
            (self.shown_s, self.stood) = (0.0, 0);
            host.apply_intent(who, Intent::Cheat(Cheat::AggroOff(true)));
            overland.call_event(next);
        }
        let last = self.called.checked_sub(1).map(|i| self.kinds[i]);
        let Some(now) = host
            .events()
            .now
            .clone()
            .filter(|now| last == Some(now.kind))
        else {
            return;
        };
        // Each has its time from when it begins, not from when it was called.
        if host.clock_s() >= now.starts_s {
            self.shown_s += dt;
        }
        let events = &host.rules().events;
        let (to, look) = if let Some(shore) = events.shore(&now) {
            let gone = host.ebb().by_m > events.tide.drops_m * 0.95;
            world.report("event_ebb_m", host.ebb().by_m);
            let stage = usize::from(gone);
            // Whoever begins on this beach keeps their own view until the sea is gone.
            let here = host
                .players()
                .any(|(_, p)| flat::dist(p.feet, now.at) < BEACH_M[0] * 1.5);
            if self.stood > stage || (!gone && here) {
                (None, Vec3::from(now.at))
            } else {
                self.stood = stage + 1;
                (
                    Some(flat::ahead(now.at, shore.cave[2], BEACH_M[stage])),
                    Vec3::from(now.at),
                )
            }
        } else if let Some(herd) = host.herd() {
            let first = self.stood == 0;
            self.stood = 1;
            let along = herd.middle_m(host.clock_s());
            let [x, z] = herd.way.beside(along + HERD_M[1], HERD_M[0]);
            let [mx, mz] = herd.way.at(along);
            (first.then_some([x, 0.0, z]), Vec3::new(mx, 0.0, mz))
        } else if let Some((at, yaw, _)) = host.stag() {
            // Just out of its shyness, then beside it at every stand.
            let near = if self.stood == 0 { 32.0 } else { 20.0 };
            let first = self.stood == 0 || (self.since_s % 14.0) < dt;
            self.stood = 1;
            (
                first.then(|| flat::ahead([at[0], 0.0, at[1]], yaw + 180.0, near)),
                Vec3::new(at[0], 0.0, at[1]),
            )
        } else if let Some(pod) = host.pod() {
            // On the shore before the place where a whale leaps nearest, and
            // a little past it, so that the player's back does not hide it.
            let first = self.stood == 0;
            self.stood = 1;
            let feet = host.players().next().map(|(_, p)| p.feet).filter(|_| first);
            let leap = feet.and_then(|feet| nearest_leap(&pod, now.starts_s, now.ends_s, feet));
            match (feet, leap) {
                (Some(feet), Some((peak_s, at))) => {
                    *clock_s = clock_s.max(peak_s - BEFORE_LEAP_S);
                    let landward = flat::yaw_to(at, feet);
                    let dry = |p: &[f32; 3]| overland.ground_at(p[0], p[2]) > now.at[1] + DRY_M;
                    let steps = (0..(flat::dist(at, feet) / 4.0) as u32).map(|i| i as f32 * 4.0);
                    let stand = steps
                        .map(|far| flat::ahead([at[0], 0.0, at[1]], landward, far))
                        .find(dry)
                        .unwrap_or(feet);
                    world.report("whale_leaps_at_m", flat::dist(stand, at));
                    let look = flat::ahead(stand, flat::yaw_to(stand, at) + PAST_DEG, 100.0);
                    (Some(stand), Vec3::from(look))
                }
                _ => (feet, Vec3::from(now.at)),
            }
        } else if let Some(landing) = events
            .ship
            .landing(&now)
            .filter(|_| now.kind == Kind::MerchantShip)
        {
            // Before the counter, the ship behind the stall.
            let first = self.stood == 0;
            self.stood = 1;
            world.report("captain_sells", host.captain().is_some());
            (
                first.then(|| flat::ahead(now.at, landing.stall[2], COUNTER_M)),
                Vec3::from(now.at),
            )
        } else if now.kind == Kind::MoonNight {
            let first = self.stood == 0;
            self.stood = 1;
            if first {
                // The flowers take their time to open: look when they have.
                *clock_s = clock_s.max(now.starts_s + events.moons.opens_s * 1.2);
            }
            (
                first.then_some([now.at[0], 0.0, now.at[2] + GLADE_M]),
                Vec3::from(now.at),
            )
        } else {
            // On the far side from where it comes, so that it is in view.
            let from = Falling::new(&now, &events.star).comes_from();
            let feet = flat::ahead(now.at, flat::yaw_to(from, now.at), STAND_M);
            let first = self.stood == 0;
            self.stood = 1;
            (first.then_some(feet), from)
        };
        if let Some(feet) = to {
            let ground = overland.ground_at(feet[0], feet[2]);
            host.put_player(who, [feet[0], ground, feet[2]], flat::yaw_to(feet, look));
        }
        let landed = host.event_arrived().is_some();
        world.report("event", now.id());
        world.report("event_landed", landed);
        if landed {
            let found = host.herd().is_some()
                || host.pod().is_some()
                || now.kind == Kind::MerchantShip
                || host.cache_pile(&now.id()).is_some();
            world.check("the event has something to find", found);
        }
    }
}

/// When and where the leap nearest to `feet` is at its height.
fn nearest_leap(pod: &Pod, starts_s: f64, ends_s: f64, feet: [f32; 3]) -> Option<(f64, [f32; 2])> {
    let times = (0..((ends_s - starts_s) * 2.0) as u32).map(|i| starts_s + f64::from(i) * 0.5);
    let leaps = times
        .flat_map(|t| pod.whales.iter().map(move |w| (t, w)))
        .filter_map(|(t, whale)| {
            let pose = pod.pose(whale, t);
            let (_, since, _) = pose.act.filter(|(does, ..)| *does == Move::Leap)?;
            let at_height = (since - Move::Leap.peak_s()).abs() < 0.3;
            at_height.then(|| (t, pod.way.beside(pose.along_m, pose.side_m)))
        });
    leaps.min_by(|a, b| flat::dist(feet, a.1).total_cmp(&flat::dist(feet, b.1)))
}
