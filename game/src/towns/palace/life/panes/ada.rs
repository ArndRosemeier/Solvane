//! Ada, Theodric's wife, who died before supper. She walks beside whoever
//! walks along the glass, from pane to pane, and is each player's own: nobody
//! else sees her where you do. Only what she does is here; how it looks is
//! `ghost.wgsl`. Places are local to the house.
use super::runs::Run;
use super::*;
use std::f32::consts::PI;

/// The drawings of her, as `ghost.wgsl` counts them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Pose {
    #[default]
    Walk = 0,
    Hurry = 1,
    Front = 2,
    Hand = 3,
    Sit = 4,
}

/// Where her raised palm is, from under her feet.
pub(super) const PALM: Vec2 = Vec2::new(-0.35 * LARGER, 1.5 * LARGER);
/// From this pace (m/s) she lifts her skirt, and she lets it go below that.
const HURRY: [f32; 2] = [3.3, 2.5];
const FASTEST: f32 = 9.5;
/// Seconds of company until she is no longer shy.
const SHY_S: f32 = 16.;
/// She is this far past a post when it hides her whole.
const WIDE: f32 = 0.95;

/// The post she comes out from behind, or goes behind.
#[derive(Clone, Copy, Debug)]
struct Door {
    at: f32,
    way: f32,
    out: bool,
}

/// Frost that grew from her hand, on the pane where it grew.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Frost {
    pub run: usize,
    pub s: f32,
    pub grown: f32,
    pub left: f32,
}

#[derive(Default)]
pub(super) struct Ada {
    /// The glass she is in, and how far along it.
    pub run: Option<usize>,
    pub s: f32,
    speed: f32,
    way: f32,
    /// How far she has turned round: 0 to the right, PI to the left.
    turn: f32,
    pub steps: f32,
    pub from: Pose,
    pub to: Pose,
    pub mix: f32,
    door: Option<Door>,
    /// How much of her shows; she is more of a guess while she is shy.
    pub there: f32,
    trust: f32,
    still_s: f32,
    close_s: f32,
    gone_s: f32,
    last: Option<Vec3>,
    pace: Vec3,
    pub frost: Frost,
    /// Her palm meets the glass in this very frame.
    pub touched: bool,
}

/// Who walks here.
#[derive(Clone, Copy)]
struct Walker {
    /// Level, the way they look; none if that cannot be told.
    look: Option<Vec3>,
    /// Along the run she is in, and how fast.
    t: f32,
    pace: f32,
    /// How far before the glass, and which way that is.
    off: f32,
    inward: Vec3,
}

impl Ada {
    /// 1 as drawn, -1 mirrored, between them as she turns.
    pub fn width(&self) -> f32 {
        self.turn.cos()
    }

    /// The part of the run she may be seen in.
    pub fn seen(&self, run: &Run) -> [f32; 2] {
        match self.door {
            // Out from behind it, or in: on her way either side is glass.
            Some(d) if d.out == (d.way > 0.) => [d.at, run.len],
            Some(d) => [0., d.at],
            None => [0., run.len],
        }
    }

    /// How much of the walk her drawing shows.
    pub fn gait(&self) -> f32 {
        smooth(0.05, 0.8, self.speed.abs())
    }

    pub fn step(&mut self, runs: &[Run], dt: f32, feet: Option<Vec3>, eye: Vec3) {
        self.touched = false;
        self.melt(dt);
        self.pace = match (self.last, feet) {
            (Some(a), Some(b)) if a.distance(b) < 8. && dt > 0. => self.pace.lerp((b - a) / dt, (dt * 7.).min(1.)),
            _ => Vec3::ZERO,
        };
        self.last = feet;
        let best = feet.and_then(|feet| self.nearest(runs, feet));
        let Some((k, feet)) = self.run.zip(feet) else {
            self.arrive(runs, dt, best, feet);
            return;
        };
        let run = &runs[k];
        let (t, off) = run.of(feet);
        let look = (feet + Y * 1.5 - eye).with_y(0.);
        let look = (look.length() > 0.4).then(|| look.normalize());
        let who = Walker { inward: run.inward, look, t, pace: self.pace.dot(run.along), off };
        let goal = self.goal(run, &who);
        // Their glass ends here, or they are far ahead: she goes behind the
        // next post and comes out where they are.
        if self.door.is_none() && (best != Some(k) || (goal - self.s).abs() > 9.) {
            let way = if (goal - self.s).abs() < 0.5 { self.way } else { (goal - self.s).signum() };
            let way = if way == 0. { 1. } else { way };
            let here = self.s / run.len * run.bays as f32;
            let post = if way > 0. { here.ceil() } else { here.floor() };
            self.door = Some(Door { at: run.post(post.max(0.) as usize), way, out: false });
        }
        self.walk(goal, run.len, &who, dt);
        self.pose(&who, dt);
        if let Some(d) = self.door {
            if (self.s - d.at) * d.way > WIDE {
                self.door = None;
                if !d.out {
                    (self.run, self.there, self.gone_s, self.speed) = (None, 0., 0., 0.);
                    return;
                }
            }
        }
        self.trust = (self.trust + dt / SHY_S).min(1.);
        self.there += (0.62 + 0.38 * self.trust - self.there) * (dt * 5.).min(1.);
    }

    /// The glass closest to them. She does not change it for a hand's breadth.
    fn nearest(&self, runs: &[Run], feet: Vec3) -> Option<usize> {
        let near = |k: usize| {
            let run = &runs[k];
            let (t, off) = run.of(feet);
            let past = (-t).max(t - run.len).max(0.);
            let there = (feet.y - run.a.y).abs() < 1.5 && (0. ..8.).contains(&off) && past < 2.;
            there.then(|| off + 1.5 * past - if self.run == Some(k) { 1.4 } else { 0. })
        };
        (0..runs.len()).filter_map(|k| Some((k, near(k)?))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|b| b.0)
    }

    /// She steps out from behind a post, a little ahead of them.
    fn arrive(&mut self, runs: &[Run], dt: f32, best: Option<usize>, feet: Option<Vec3>) {
        self.gone_s += dt;
        let Some((k, feet)) = best.zip(feet).filter(|_| self.gone_s > 0.35) else { return };
        let run = &runs[k];
        let (t, _) = run.of(feet);
        let pace = self.pace.dot(run.along);
        let way = if pace.abs() > 0.4 { pace.signum() } else if t < run.len * 0.5 { 1. } else { -1. };
        let ahead = t + way * (0.4 + (3. * (1. - self.trust)) + 0.12 * pace.abs());
        let post = (ahead / run.len * run.bays as f32).round().clamp(0., run.bays as f32) as usize;
        let at = run.post(post);
        // (Never out of the glass at its end.)
        let way = if at + way * 2. > run.len || at + way * 2. < 0. { -way } else { way };
        (self.run, self.s, self.way) = (Some(k), at - way * 0.7, way);
        self.speed = way * pace.abs().max(1.);
        self.turn = if way > 0. { 0. } else { PI };
        self.door = Some(Door { at, way, out: true });
        self.from = if pace.abs() > HURRY[0] { Pose::Hurry } else { Pose::Walk };
        (self.to, self.mix, self.still_s, self.close_s) = (self.from, 1., 0., 0.);
    }

    /// Where she would like to be: beside them, half a step ahead.
    fn goal(&self, run: &Run, who: &Walker) -> f32 {
        let ahead = 0.9 + 3.4 * (1. - self.trust);
        let goal = if who.pace.abs() > 0.5 {
            who.t + who.pace.signum() * ahead
        } else if self.trust < 0.6 {
            self.s // Shy: she waits to see what they do.
        } else if self.wanted(who) {
            who.t - PALM.x * self.turn.cos().signum() // Her palm before them.
        } else if (self.s - who.t).abs() > 1.7 {
            who.t + (self.s - who.t).signum() * 1.2
        } else {
            self.s
        };
        goal.clamp(0.8, run.len - 0.8)
    }

    /// They stand close to her glass and look at it.
    fn wanted(&self, who: &Walker) -> bool {
        let inward = who.look.is_none_or(|look| look.dot(who.inward) < -0.35);
        self.trust >= 0.6 && self.door.is_none() && inward && who.off < 2.0 && (self.s - who.t).abs() < 1.9 && who.pace.abs() < 0.4
    }

    fn walk(&mut self, goal: f32, len: f32, who: &Walker, dt: f32) {
        let far = goal - self.s;
        let want = match self.door {
            Some(d) => d.way * who.pace.abs().max(1.5) * if d.out { 1. } else { 1.2 },
            None if who.pace.abs() < 0.5 && far.abs() < 0.06 => 0.,
            // (She keeps their pace, and makes up what is missing.)
            None if who.pace.abs() < 0.5 => (far * 2.5).clamp(-1.6, 1.6),
            None => who.pace + far * 1.6,
        };
        let more = if self.to == Pose::Hurry { 16. } else { 7. } * dt;
        self.speed += (want.clamp(-FASTEST, FASTEST) - self.speed).clamp(-more, more);
        if want == 0. && self.speed.abs() < 0.12 {
            self.speed = 0.;
        }
        if self.door.is_none() {
            // (She stops in time for the end of the glass, however she runs.)
            let room = if self.speed > 0. { len - self.s } else { self.s } - 0.5;
            let fastest = (20. * room.max(0.)).sqrt();
            self.speed = self.speed.clamp(-fastest, fastest);
        }
        self.s += self.speed * dt;
        let stride = if self.to == Pose::Hurry { STRIDE_RUN } else { STRIDE_WALK };
        self.steps = (self.steps + self.speed.abs() * dt / (stride * LARGER)).rem_euclid(1.);
        if self.speed.abs() > 0.25 {
            self.way = self.speed.signum();
        }
        let to = if self.way < 0. { PI } else { 0. };
        self.turn += (to - self.turn).clamp(-dt * 7.5, dt * 7.5);
    }

    fn pose(&mut self, who: &Walker, dt: f32) {
        let fast = self.speed.abs();
        self.still_s = if fast < 0.1 { self.still_s + dt } else { 0. };
        self.close_s = if self.still_s > 0. && self.wanted(who) { self.close_s + dt } else { 0. };
        let near = (self.s - who.t).hypot(who.off) < 9.;
        let to = if fast > HURRY[0] || self.to == Pose::Hurry && fast > HURRY[1] {
            Pose::Hurry
        } else if self.close_s > 0.9 {
            Pose::Hand
        } else if self.still_s > 0.45 && near {
            Pose::Front
        } else {
            Pose::Walk
        };
        self.mix = (self.mix + dt / if fast > 0.1 { 0.3 } else { 0.75 }).min(1.);
        if to != self.to && (self.mix >= 1. || fast > 0.3) {
            // While one is half drawn, it goes on from what shows more of it.
            if self.mix > 0.5 {
                self.from = self.to;
            }
            (self.to, self.mix) = (to, 0.);
            if self.from == to {
                self.mix = 1.;
            }
        }
        if self.to == Pose::Hand && self.mix >= 1. {
            self.freeze(dt);
        }
    }

    /// Frost flowers under her palm, for as long as somebody stays.
    fn freeze(&mut self, dt: f32) {
        let Some(run) = self.run else { return };
        let s = self.s + PALM.x * self.width().signum();
        if self.frost.grown == 0. {
            self.touched = true;
            self.frost = Frost { run, s, grown: 0.001, left: 1. };
        }
        if self.frost.run == run && (self.frost.s - s).abs() < 0.03 {
            // (More than what melts meanwhile.)
            self.frost.grown = (self.frost.grown + dt / 8.).min(1.);
            self.frost.left = (self.frost.left + dt / 3.).min(1.);
        }
    }

    fn melt(&mut self, dt: f32) {
        self.frost.left -= dt / 24.;
        if self.frost.left <= 0. {
            self.frost = Frost::default();
        }
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    engine::rng::smoothstep(a, b, x)
}
