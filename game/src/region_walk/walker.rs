//! Somebody walks a [`Route`] through the game's own world and writes down
//! what they meet. The walker sees what the game lets a player notice, goes
//! round what they see, and runs when something comes for them. Only when it
//! does not let go do they stop and stand a fight.

use super::routes::{open, Route, STEEPEST};
use super::tracks::Line;
use super::{Numbers, Turn};
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::Hides;
use solvane_base::{angle, flat};
use solvane_game::host::{Event, Host, Motion, Stance};
use solvane_game::intent::{Cheat, Intent, PlayerId};
use solvane_rules::fight::FightEvent;
use solvane_rules::UnitId;
use std::collections::{BTreeMap, BTreeSet};

pub const ME: PlayerId = PlayerId(0);
/// How often the walker looks round, in rules ticks.
const LOOK_EVERY: u64 = 5;
/// How far ahead on the way the walker steers for, m.
const AHEAD_M: f32 = 14.0;
/// Everybody nearer than this counts as passed, seen or not, m.
const PASSED_M: f32 = 60.0;
/// The walker keeps this much more than an enemy's eyes away from it, m.
const ROOM_M: f32 = 8.0;
/// A pit, a snare or a vent this near the way counts, m.
const DANGER_M: f32 = 25.0;
/// The walker goes round one they know of by this much, m.
const ROUND_IT_M: f32 = 3.0;
/// Farther from their way than this the walker is lost, and the walk ends, m.
const LOST_M: f32 = 300.0;
/// A doorway that does not say how wide it is, m.
const DOOR_WIDE_M: f32 = 3.0;
/// Without getting on for this long the walker goes straight through, s.
const STUCK_S: f32 = 12.0;

/// One group of enemies on the way.
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub who: BTreeMap<String, usize>,
    pub levels: [u32; 2],
    pub nearest_m: f32,
    /// How far off the walker first noticed somebody of it.
    pub seen_m: Option<f32>,
    pub seen_s: Option<f32>,
    /// It hides (a lurker): the walker is not meant to see it early.
    pub hides: bool,
    pub hostile: bool,
    /// Of a start town's ring.
    pub starter: bool,
}

/// What lies on the way and hurts or holds: hidden (a pit, a snare) or in plain sight (a vent).
#[derive(Clone, Debug, Default)]
pub struct Danger {
    pub what: &'static str,
    pub hides: bool,
    pub nearest_m: f32,
    /// How far off the walker first noticed it.
    pub seen_m: Option<f32>,
}

/// Something came for the walker.
#[derive(Clone, Debug, Default)]
pub struct Trouble {
    pub at: [f32; 2],
    pub at_s: f32,
    /// The groups in it, as [`Walk::groups`] names them.
    pub groups: BTreeSet<String>,
    pub foes: BTreeSet<UnitId>,
    /// The most enemies on the walker at one time.
    pub most: usize,
    /// The first one was not noticed before it came, in clear air.
    pub unseen: bool,
    pub blows: u32,
    /// How far the walker ran.
    pub ran_m: f32,
    /// It did not let go: the walker had to fight.
    pub fought: bool,
}

/// What one walk brought.
#[derive(Clone, Debug)]
pub struct Walk {
    pub route: String,
    pub road: bool,
    /// Where it begins (a long road is several walks of one name).
    pub line_from: [f32; 2],
    pub turn: Turn,
    pub minutes: f32,
    pub groups: BTreeMap<String, Group>,
    pub troubles: Vec<Trouble>,
    /// By their names in the land.
    pub dangers: BTreeMap<String, Danger>,
    /// How often the walker stepped into a pit or a snare.
    pub caught: usize,
    /// The trails the way crossed, and whether the walker had the cunning for them.
    pub tracks: BTreeMap<String, bool>,
    /// The longest time without an enemy in sight, s.
    pub alone_s: f32,
    /// Where the walker still was on the way, and where they were when they had lost it.
    pub lost: Option<[[f32; 2]; 2]>,
    /// It led through thick fog.
    pub fog: bool,
}

/// The walker on one route.
pub struct Walker<'a> {
    pub host: &'a mut Host,
    pub land: &'a Continent,
    pub floor: &'a dyn Fn(f32, f32, Option<f32>) -> Result<f32, String>,
    pub tall: &'a dyn Fn(&str) -> Result<f32, String>,
    pub numbers: &'a Numbers,
    route: &'a Route,
    walk: Walk,
    unit: UnitId,
    /// Enemies the walker knows of: where, and how near they let one come.
    known: BTreeMap<UnitId, ([f32; 2], f32)>,
    /// What lies there and the walker goes round: where, and how wide.
    avoids: Vec<([f32; 2], f32)>,
    /// The trails that lie near the way.
    pub lines: Vec<Line>,
    on_way: [f32; 2],
    next: usize,
    began_s: f32,
    /// When they last got on, and until when they go straight through.
    moved_s: f32,
    straight_until_s: f32,
    /// Nobody minds them yet: they have not left the place where the walk begins.
    leaving: bool,
    seen_any_s: f32,
    trouble: Option<Trouble>,
    calm_since_s: f32,
}

impl<'a> Walker<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        host: &'a mut Host,
        land: &'a Continent,
        floor: &'a dyn Fn(f32, f32, Option<f32>) -> Result<f32, String>,
        tall: &'a dyn Fn(&str) -> Result<f32, String>,
        numbers: &'a Numbers,
        route: &'a Route,
        walk: Walk,
    ) -> Result<Self, String> {
        let [x, z] = route.line[0];
        let feet = [x, floor(x, z, None)?, z];
        host.apply_intent(ME, Intent::Cheat(Cheat::SetLevel(walk.turn.level)));
        host.apply_intent(ME, Intent::Cheat(Cheat::God(true)));
        // They come from somewhere: whoever stands right where the walk begins lets them go.
        host.apply_intent(ME, Intent::Cheat(Cheat::AggroOff(true)));
        host.put_player(ME, feet, 0.0);
        let unit = host.player(ME).ok_or("the walker is not in the world")?.unit;
        let now = host.time_s();
        Ok(Walker {
            host, land, floor, tall, numbers, route, walk, unit,
            known: BTreeMap::new(), avoids: vec![], lines: vec![], on_way: route.line[0],
            next: 0, began_s: now, moved_s: now, straight_until_s: 0.0, leaving: true, seen_any_s: now,
            trouble: None, calm_since_s: now,
        })
    }

    /// Before each rules tick: where the walker goes. False at the end of the way.
    pub fn go(&mut self, dt: f32) -> Result<bool, String> {
        let Some(p) = self.host.player(ME) else { return Err("the walker left the world".into()) };
        let (feet, saddled) = (p.feet, p.ride.in_saddle());
        let here = [feet[0], feet[2]];
        if self.route.line.iter().all(|p| flat::dist(*p, here) > LOST_M) {
            self.walk.lost = Some([self.on_way, here]);
            return Ok(false);
        }
        if flat::dist(self.route.line[self.next], here) < LOST_M * 0.5 {
            self.on_way = here;
        }
        self.get_on(here);
        if self.next + 1 >= self.route.line.len() && self.trouble.is_none() {
            return Ok(false);
        }
        if self.walk.turn.mounted && !saddled && self.trouble.is_none() {
            self.host.apply_intent(ME, Intent::Ride);
        }
        let stands = self.trouble.as_ref().is_some_and(|t| t.fought) || self.next + 1 >= self.route.line.len();
        self.host.apply_intent(ME, Intent::AutoRun(!stands));
        if !stands && self.host.tick_count() % LOOK_EVERY == 0 {
            let yaw_deg = self.heading(here);
            self.host.apply_intent(ME, Intent::Face { yaw_deg });
        }
        let Some(order) = self.host.move_order(ME) else { return Ok(true) };
        let mut to = order.teleport.unwrap_or(feet);
        to[0] += order.velocity[0] * dt;
        to[2] += order.velocity[2] * dt;
        to[1] = (self.floor)(to[0], to[2], Some(feet[1] + 0.6))?;
        if let Some(t) = &mut self.trouble {
            t.ran_m += flat::dist(feet, to);
        }
        self.host.report_motion(ME, Motion { feet: to, grounded: true, velocity: order.velocity, ..Default::default() });
        Ok(true)
    }

    /// Which point of the way comes next.
    fn get_on(&mut self, here: [f32; 2]) {
        let line = &self.route.line;
        let far = (self.next + 8).min(line.len());
        // Round an obstacle the way goes on beside its line, never back.
        let near = (self.next..far).min_by(|&a, &b| flat::dist(line[a], here).total_cmp(&flat::dist(line[b], here)));
        let now = self.host.time_s();
        if let Some(i) = near.filter(|&i| i > self.next) {
            self.next = i;
            self.moved_s = now;
        } else if now - self.moved_s > STUCK_S {
            self.moved_s = now;
            self.straight_until_s = now + STUCK_S;
        }
    }

    /// The heading that goes on without walking into anybody's sight, if there is one.
    fn heading(&self, here: [f32; 2]) -> f32 {
        let line = &self.route.line;
        let mut goal = self.next;
        while goal + 1 < line.len() && flat::dist(line[goal], here) < AHEAD_M {
            goal += 1;
        }
        let want = flat::yaw_to(here, line[goal]);
        if self.host.time_s() < self.straight_until_s {
            return want;
        }
        let chased = self.trouble.is_some();
        let cost = |yaw: f32| {
            let mut cost = angle::turn_deg(want, yaw).abs() / 90.0;
            for m in [6.0, 14.0, 24.0, 36.0] {
                let to = flat::toward(yaw);
                let p = [here[0] + to[0] * m, here[1] + to[1] * m];
                if m < 20.0 && !open(self.land, p, STEEPEST[1]) {
                    cost += 4.0;
                }
                for (at, r) in self.known.values().chain(&self.avoids) {
                    let into = 1.0 - flat::dist(*at, p) / r;
                    // Who is already nearer than that only has to get away again.
                    if into > 0.0 && flat::dist(*at, p) < flat::dist(*at, here) {
                        cost += (1.0 + 2.0 * into) * if chased { 0.5 } else { 1.0 };
                    }
                }
            }
            cost
        };
        (-9..=9).map(|k| want + k as f32 * 14.0).map(|yaw| (yaw, cost(yaw)))
            .min_by(|a, b| a.1.total_cmp(&b.1)).map_or(want, |b| b.0)
    }

    /// After each rules tick: who is about, and who comes.
    pub fn look(&mut self) -> Result<(), String> {
        let now = self.host.time_s();
        let events = self.host.take_events();
        let blows = events.iter().filter(|e| matches!(&e.event,
            Event::Fight(FightEvent::Hit { target, .. } | FightEvent::Missed { target, .. }) if *target == self.unit)).count() as u32;
        self.walk.caught += events.iter().filter(|e| matches!(&e.event, Event::TrapSprung { unit, .. } if *unit == self.unit)).count();
        if self.host.tick_count() % LOOK_EVERY == 0 {
            self.dangers();
            self.round(now)?;
        }
        self.troubles(now, blows);
        Ok(())
    }

    /// What lies near the way that is nobody's body.
    fn dangers(&mut self) {
        let Some(me) = self.host.player(ME).map(|p| p.feet) else { return };
        self.walk.tracks.extend(self.lines.iter().filter(|l| l.crosses(me)).map(|l| (l.id.clone(), l.seen)));
        let traps = self.host.traps_near(ME, DANGER_M).into_iter().map(|(id, is, at, notices_m)| {
            let what = match is {
                Hides::Pit => "pit",
                Hides::Web => "web",
                _ => "snare",
            };
            (id.to_string(), what, at, 0.0, notices_m)
        });
        let vents = self.host.hazards_near(me, DANGER_M).map(|z| (z.id.clone(), "vent", z.center, z.radius_m, DANGER_M));
        self.avoids.clear();
        // Through a standing doorway (the Circle of Nations) one is in another land.
        let sills = self.host.doorways().iter().flat_map(|d| [d.near, d.far].map(|end| (end.at, d.size.map_or(DOOR_WIDE_M, |s| s[0]))));
        self.avoids.extend(sills.filter(|(at, _)| flat::dist(*at, me) < DANGER_M).map(|(at, wide_m)| ([at[0], at[2]], wide_m + ROUND_IT_M)));
        for (id, what, at, radius_m, notices_m) in traps.chain(vents).collect::<Vec<_>>() {
            let d = flat::dist(at, me) - radius_m;
            let new = || Danger { what, hides: what != "vent", nearest_m: f32::MAX, seen_m: None };
            let danger = self.walk.dangers.entry(id).or_insert_with(new);
            danger.nearest_m = danger.nearest_m.min(d);
            if d <= notices_m {
                danger.seen_m.get_or_insert(d);
            }
            if danger.seen_m.is_some() {
                self.avoids.push(([at[0], at[2]], radius_m + ROUND_IT_M));
            }
        }
    }

    fn round(&mut self, now: f32) -> Result<(), String> {
        let (Some(p), Some(eyes)) = (self.host.player(ME), self.host.group_eyes(ME)) else { return Ok(()) };
        let me = p.feet;
        self.known.clear();
        let mut seen_any = false;
        for &u in self.host.awake_mobs() {
            let Some(m) = self.host.mob(u) else { continue };
            let d = flat::dist(m.feet, me);
            if m.wild.is_some() || m.underground || !self.host.fight().unit(u).alive() || d > 250.0 {
                continue;
            }
            let hostile = self.host.stance(u, ME) == Stance::Hostile;
            let (notice, _) = self.host.notices(ME, &eyes, u, (self.tall)(&m.creature)?);
            // Whoever's time is over is about to leave.
            if notice.is_none() && (d > PASSED_M || !self.host.camp_out(m.camp)) {
                continue;
            }
            let camp = &self.host.camps()[m.camp];
            let g = self.walk.groups.entry(camp.id.clone()).or_insert_with(|| {
                let mut g = Group { nearest_m: f32::MAX, levels: [u32::MAX, 0], starter: camp.starter, ..Default::default() };
                for one in &camp.mobs {
                    *g.who.entry(one.creature.clone()).or_insert(0) += 1;
                    g.levels = [g.levels[0].min(one.level), g.levels[1].max(one.level)];
                }
                g
            });
            g.hostile |= hostile;
            g.nearest_m = g.nearest_m.min(d);
            g.hides |= m.hangs_up() || self.host.rules().perception.bodies.lurkers.contains_key(&m.creature);
            if notice.is_some() {
                seen_any |= hostile;
                g.seen_m.get_or_insert(d);
                g.seen_s.get_or_insert(now - self.began_s);
                let near_m = self.host.noticed_from_m(u, ME).filter(|_| hostile && !m.returning);
                self.known.extend(near_m.map(|r| (u, ([m.feet[0], m.feet[2]], r + ROOM_M))));
            }
        }
        if seen_any {
            self.seen_any_s = now;
        }
        if self.leaving && !self.known.values().any(|(at, near_m)| flat::dist(*at, me) < *near_m) {
            self.leaving = false;
            self.host.apply_intent(ME, Intent::Cheat(Cheat::AggroOff(false)));
        }
        self.walk.alone_s = self.walk.alone_s.max(now - self.seen_any_s);
        Ok(())
    }

    fn troubles(&mut self, now: f32, blows: u32) {
        let fight = self.host.fight();
        let foes: Vec<UnitId> = self.host.awake_mobs().iter().copied()
            .filter(|&u| fight.unit(u).alive() && fight.unit(u).engaged() && fight.unit(u).target() == Some(self.unit)).collect();
        let me = self.host.player(ME).map_or([0.0; 3], |p| p.feet);
        let fog = self.host.sky_at(me).fog;
        self.walk.fog |= fog;
        if !foes.is_empty() {
            let known = |u: &UnitId| self.known.contains_key(u);
            // Fog hides everybody (principle 6 makes an exception of it).
            let unseen = !foes.iter().any(known) && !fog;
            let t = self.trouble.get_or_insert_with(|| Trouble { at: [me[0], me[2]], at_s: now - self.began_s, unseen, ..Default::default() });
            t.most = t.most.max(foes.len());
            t.blows += blows;
            t.groups.extend(foes.iter().filter_map(|&u| self.host.mob(u)).map(|m| self.host.camps()[m.camp].id.clone()));
            t.foes.extend(foes.iter().copied());
            self.calm_since_s = now;
        }
        let Some(t) = &mut self.trouble else { return };
        let since = now - self.began_s - t.at_s;
        if !t.fought && since > self.numbers.runs_s {
            t.fought = true;
        }
        if t.fought && since > self.numbers.runs_s + self.numbers.fight_s {
            for u in foes {
                self.host.apply_intent(ME, Intent::Target(Some(u as u32)));
                self.host.apply_intent(ME, Intent::Cheat(Cheat::KillTarget));
            }
        }
        if now - self.calm_since_s > 2.0 {
            self.moved_s = now;
            self.walk.troubles.extend(self.trouble.take());
        }
    }

    pub fn done(mut self) -> Walk {
        self.walk.minutes = (self.host.time_s() - self.began_s) / 60.0;
        self.walk.troubles.extend(self.trouble.take());
        self.host.apply_intent(ME, Intent::AutoRun(false));
        self.walk
    }
}
