//! Somebody who swims round a room in the air. Where they are goes by the
//! world's clock, so everyone sees them in one place. To whoever comes near they
//! stop and tread the air, at the post or wherever they are met, and catch up
//! with themselves afterwards.

use crate::bodies::heading::Heading;
use crate::bodies::tilt::Tilt;
use engine::prelude::*;
use serde::Deserialize;
use solvane_base::flat;

/// The clips by what they do.
const TREADS: &str = "swim tread water";
const STROKES: &str = "swim breaststroke";
const DIVES: &str = "swim underwater";
pub(super) const CLIPS: [&str; 3] = [TREADS, STROKES, DIVES];

/// Who talks, or is waited for already, may stand this much farther off.
const STAYS_M: f32 = 1.5;
/// They glide on for so long before they wait (s).
const GLIDES_S: f32 = 0.6;

/// How fast they get going, and how fast they catch up (m/s², m/s).
const SETS_OFF: f32 = 0.8;
const EAGER: f32 = 2.2;
const CATCHES_UP_MPS: f32 = 1.5;
/// Points of the way between two of its marks.
const FINE: usize = 24;

/// The laps, as they are written down. Places are metres from the post, to its
/// left, up from the floor and ahead; the body's middle goes there.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Laps {
    /// `[left, up, ahead, seconds they stay there]`, round and round.
    pub way: Vec<[f32; 4]>,
    pub mps: f32,
    /// What they look at while they stay.
    pub looks: [f32; 3],
    /// How high their middle is while they talk.
    pub talks_m: f32,
    /// Who comes this near the post is received there. Who comes this near the
    /// swimmer anywhere else is waited for on the spot.
    pub near_m: f32,
}

impl Laps {
    pub fn check(&self) -> Result<(), String> {
        let ok = self.way.len() >= 3 && self.mps > 0.2 && self.way.iter().any(|w| w[3] > 0.0);
        if ok { Ok(()) } else { Err("laps need three marks, a pace and a place to stay".into()) }
    }

    /// How far from the post the way leads, over the floor (m).
    pub(super) fn roams_m(&self) -> f32 {
        let way = Way::new(self, Mat4::IDENTITY);
        way.legs.iter().flat_map(|l| &l.line).map(|(p, _)| flat::dist(Vec3::ZERO, *p)).fold(0.0, f32::max)
    }
}

/// From one stay to the next.
#[derive(Clone, Debug)]
struct Leg {
    from_s: f32,
    /// The way, and how far along it each point is.
    line: Vec<(Vec3, f32)>,
}

impl Leg {
    fn long(&self) -> f32 {
        self.line[self.line.len() - 1].1
    }

    /// How long it takes at `mps`, getting going and coming to rest.
    fn takes(&self, mps: f32) -> f32 {
        let long = self.long();
        if long > mps * mps / SETS_OFF { long / mps + mps / SETS_OFF } else { 2.0 * (long / SETS_OFF).sqrt() }
    }

    fn at(&self, t: f32, mps: f32) -> Vec3 {
        let (long, takes) = (self.long(), self.takes(mps));
        let half = |t: f32| {
            let going = mps / SETS_OFF;
            if t < going { 0.5 * SETS_OFF * t * t } else { mps * (t - 0.5 * going) }
        };
        let s = if t < 0.5 * takes { half(t.max(0.0)) } else { long - half((takes - t).max(0.0)) };
        let next = self.line.partition_point(|(_, m)| *m <= s).clamp(1, self.line.len() - 1);
        let ((a, m), (b, n)) = (self.line[next - 1], self.line[next]);
        a.lerp(b, ((s - m) / (n - m).max(1e-5)).clamp(0.0, 1.0))
    }
}

/// The laps ready to be swum, in the world.
#[derive(Clone, Debug)]
pub(super) struct Way {
    legs: Vec<Leg>,
    round_s: f32,
    mps: f32,
    looks: Vec3,
    /// Over the post, as high as they talk.
    desk: Vec3,
    near_m: f32,
}

impl Way {
    /// `post`: the frame of the post in the world.
    pub fn new(laps: &Laps, post: Mat4) -> Self {
        let first = laps.way.iter().position(|w| w[3] > 0.0).unwrap_or(0);
        let n = laps.way.len();
        let mark = |i: usize| laps.way[(first + i) % n];
        let p = |i: usize| Vec3::from_slice(&mark(i)[..3]);
        let (mut legs, mut clock, mut line) = (vec![], 0.0, vec![]);
        for i in 0..n {
            let (a, b, c, d) = (p(i + n - 1), p(i), p(i + 1), p(i + 2));
            for k in 0..FINE {
                line.push(through(a, b, c, d, k as f32 / FINE as f32));
            }
            if mark(i + 1)[3] > 0.0 || i + 1 == n {
                line.push(c);
                let mut far = 0.0;
                let mut last = line[0];
                let measured = std::mem::take(&mut line).into_iter().map(|q| {
                    far += q.distance(last);
                    last = q;
                    (post.transform_point3(q), far)
                });
                let leg = Leg { from_s: clock, line: measured.collect() };
                clock += leg.takes(laps.mps) + mark(i + 1)[3];
                legs.push(leg);
            }
        }
        let desk = post.transform_point3(Vec3::Y * laps.talks_m);
        Self { legs, round_s: clock, mps: laps.mps, looks: post.transform_point3(laps.looks.into()), desk, near_m: laps.near_m }
    }

    /// Where they are at a moment of the world.
    pub fn at(&self, now_s: f64) -> Vec3 {
        let t = now_s.rem_euclid(f64::from(self.round_s)) as f32;
        let leg = &self.legs[self.legs.partition_point(|l| l.from_s <= t).max(1) - 1];
        leg.at(t - leg.from_s, self.mps)
    }

    /// Whether somebody at `feet` is within `m` of `spot`, on this floor.
    fn beside(&self, feet: Vec3, spot: Vec3, m: f32) -> bool {
        flat::dist(feet, spot) < m && (feet.y - self.desk.y).abs() < 4.0
    }

    /// `spot`, or beside it: never in the face of who stands there.
    fn before(&self, feet: Vec3, spot: Vec3) -> Vec3 {
        let off = (spot - feet).with_y(0.0);
        let room = 1.7;
        if off.length() < room { (feet + off.normalize_or(Vec3::X) * room).with_y(self.desk.y) } else { spot }
    }
}

/// A smooth way from `b` to `c`, coming from `a` and going on to `d`.
fn through(a: Vec3, b: Vec3, c: Vec3, d: Vec3, u: f32) -> Vec3 {
    let (v, w) = (u * u, u * u * u);
    0.5 * (2.0 * b + (c - a) * u + (2.0 * a - 5.0 * b + 4.0 * c - d) * v + (3.0 * b - a - 3.0 * c + d) * w)
}

/// The body on its laps.
#[derive(Clone, Debug)]
pub(super) struct Swimmer {
    pub way: Way,
    pub at: Vec3,
    velocity: Vec3,
    /// Where they wait for somebody they met on the way.
    waits: Option<Vec3>,
    /// Where they mean to look, and what the body makes of it.
    aim_deg: f32,
    heading: Heading,
    tilt: Tilt,
    bank: Heading,
    pub clip: &'static str,
    /// How fast the clip goes: never faster than it was filmed, or the kick
    /// of the feet is a jerk.
    pub pace: f32,
}

impl Swimmer {
    pub fn new(way: Way, now_s: f64) -> Self {
        let at = way.at(now_s);
        let ahead = way.at(now_s + 0.1);
        let velocity = (ahead - at) / 0.1;
        let to = if velocity.length() > 0.3 { ahead } else { way.looks };
        let aim_deg = flat::yaw_to(at, to);
        Self { way, at, velocity, waits: None, aim_deg, heading: Heading::new(aim_deg), tilt: Tilt::default(), bank: Heading::new(0.0), clip: TREADS, pace: 1.0 }
    }

    /// Where they receive whoever is at `feet`: at the post, or where the two met.
    fn call(&mut self, feet: Option<Vec3>, talks: bool) -> Option<Vec3> {
        let near_m = self.way.near_m;
        let post_m = near_m + if talks { STAYS_M } else { 0.0 };
        let met_m = near_m + if talks || self.waits.is_some() { STAYS_M } else { 0.0 };
        let (waited, feet) = (self.waits.take(), feet?);
        if self.way.beside(feet, self.way.desk, post_m) {
            return Some(self.way.before(feet, self.way.desk));
        }
        if !self.way.beside(feet, self.at, met_m) {
            return None;
        }
        let spot = waited.unwrap_or((self.at + self.velocity * GLIDES_S).with_y(self.way.desk.y));
        self.waits = Some(spot);
        Some(self.way.before(feet, spot))
    }

    /// One frame. `feet`: whoever may want to talk, `talks`: they do.
    pub fn swim(&mut self, now_s: f64, dt: f32, feet: Option<Vec3>, talks: bool) -> Place {
        if dt > 0.0 {
            let call = self.call(feet, talks);
            let (to, flows, looks) = match (call, feet) {
                (Some(spot), Some(feet)) => (spot, Vec3::ZERO, feet),
                _ => (self.way.at(now_s), (self.way.at(now_s) - self.way.at(now_s - f64::from(dt))) / dt, self.way.looks),
            };
            let want = flows + ((to - self.at) * 1.4).clamp_length_max(CATCHES_UP_MPS);
            self.velocity += (want - self.velocity).clamp_length_max(EAGER * dt);
            self.at += self.velocity * dt;
            self.turn(looks, dt);
        }
        Place::new(self.at.x, self.at.y, self.at.z)
            .with_yaw_deg(self.heading.deg())
            .with_pitch_deg(self.tilt.pitch_deg())
            .with_roll_deg(self.bank.deg())
    }

    fn turn(&mut self, looks: Vec3, dt: f32) {
        let mps = self.velocity.length();
        let goes = mps > if self.clip == TREADS { 0.5 } else { 0.4 };
        let along = self.velocity.with_y(0.0);
        let to = if goes && along.length() > 0.25 { flat::yaw_of(along) } else { flat::yaw_to(self.at, looks) };
        let step = engine::angle::turn_deg(self.aim_deg, to).clamp(-130.0 * dt, 130.0 * dt);
        self.aim_deg += step;
        self.heading.turn(self.aim_deg, dt);
        // Into the bend, as a swimmer drops a shoulder.
        let lean = if goes { (step / dt * 0.55).clamp(-38.0, 38.0) } else { 0.0 };
        self.bank.turn(self.bank.deg() + (lean - self.bank.deg()) * (dt * 3.0).min(1.0), dt);
        self.tilt.follow(self.velocity, true, dt);
        let steep = self.tilt.pitch_deg().abs() > if self.clip == DIVES { 12.0 } else { 22.0 };
        self.clip = if !goes { TREADS } else if steep { DIVES } else { STROKES };
        self.pace = if goes { (mps / 1.1).clamp(0.75, 1.0) } else { 0.85 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::jitter::Track;

    fn laps() -> Laps {
        let spec = super::super::FolkSpec::load(solvane_base::repo::game()).unwrap();
        spec.givers["th_accountant"].gesture.as_ref().unwrap().swims.clone().unwrap()
    }

    /// A party sees the same: the way is the clock's alone, it closes, and it
    /// stays inside the Office of Fine Weather, over its floor.
    #[test]
    fn the_accountants_laps_close_and_stay_in_the_office() {
        let map = solvane_areas::world::WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        let survey = map.palace().unwrap();
        let (_, key, x, z, yaw) = survey.residents.iter().find(|r| r.0 == "th_accountant").unwrap();
        let half = survey.decks[key][3];
        let post = Place::new(*x, 0.0, *z).with_yaw_deg(90.0 - yaw).to_matrix();
        let way = Way::new(&laps(), post);
        let round = f64::from(way.round_s);
        assert!((40.0..150.0).contains(&round), "{round} s a round");
        let mut last = way.at(0.0);
        for i in 1..=(round * 20.0) as usize {
            let at = way.at(i as f64 / 20.0);
            assert!(at.x.abs() < half - 3.0 && at.z.abs() < half - 3.0, "out of the room at {at}");
            assert!((0.7..4.4).contains(&at.y), "too low or in the chandelier at {at}");
            assert!(at.distance(last) < way.mps / 20.0 * 1.3, "a jump at {at}");
            last = at;
        }
        assert!(way.at(round * 3.0).distance(way.at(0.0)) < 0.05);
    }

    #[test]
    fn he_comes_to_who_wants_to_talk_and_goes_back_without_a_jerk() {
        let way = Way::new(&laps(), Mat4::IDENTITY);
        let feet = Vec3::new(0.3, 0.0, 2.2);
        let mut body = Swimmer::new(way.clone(), 7.0);
        let mut track = Track::new(1.2);
        let dt = 1.0 / 60.0;
        let mut met = false;
        for i in 0..60 * 100 {
            let now = 7.0 + f64::from(i) * f64::from(dt);
            let there = (20.0..60.0).contains(&(now - 7.0)).then_some(feet);
            let place = body.swim(now, dt, there, false);
            track.step(place.position, place.yaw_degrees, dt);
            if (50.0..60.0).contains(&(now - 7.0)) {
                met = true;
                assert!(flat::dist(body.at, feet) < 3.0 && body.clip == TREADS, "{} {}", body.at, body.clip);
                let off = engine::angle::turn_deg(place.yaw_degrees, flat::yaw_to(body.at, feet));
                assert!(off.abs() < 10.0, "looks {off} past");
            }
        }
        assert!(met && track.finds().is_empty(), "{:?}", track.finds());
        assert!(body.at.distance(way.at(107.0)) < 0.4, "he is where the clock says again");
    }

    /// Arnd, 2026-12-30: "always says I am too far away", until Pip stood still.
    #[test]
    fn he_waits_for_who_meets_him_on_his_way_and_can_be_talked_to_there() {
        let laps = laps();
        let mut body = Swimmer::new(Way::new(&laps, Mat4::IDENTITY), 0.0);
        let (mut track, mut now, dt) = (Track::new(1.2), 0.0, 1.0 / 60.0);
        let mut swim = |body: &mut Swimmer, feet, talks, seconds: f32| {
            for _ in 0..(seconds / dt) as usize {
                now += f64::from(dt);
                let place = body.swim(now, dt, feet, talks);
                track.step(place.position, place.yaw_degrees, dt);
            }
        };
        while flat::dist(body.at, Vec3::ZERO) < 11.0 {
            swim(&mut body, None, false, 0.1);
        }
        let feet = (body.at + Vec3::X * 3.0).with_y(0.0);
        swim(&mut body, Some(feet), false, 4.0);
        let met = body.at;
        assert!(flat::dist(met, feet) < 4.0 && body.clip == TREADS, "{met} {}", body.clip);
        // They step back while they talk: he stays.
        swim(&mut body, Some(feet + Vec3::X), true, 20.0);
        assert!(body.at.distance(met) < 0.3, "he went from {met} to {}", body.at);

        // The game measures to the body, and the host lets them talk there.
        let giver = super::super::Giver { id: "th_accountant".into(), name: String::new(), entity: None, feet: Vec3::ZERO, seen: body.at, yaw_deg: 0.0, town: String::new(), in_dungeon: false };
        assert!(giver.off(feet) <= crate::host::TALK_M && flat::dist(feet, giver.feet) > 10.0);
        assert!(flat::dist(met, Vec3::ZERO) <= laps.roams_m() + 1.0);
        swim(&mut body, None, false, 60.0);
        assert!(body.at.distance(body.way.at(now)) < 0.4, "he is where the clock says again");
        assert!(track.finds().is_empty(), "{:?}", track.finds());
    }
}
