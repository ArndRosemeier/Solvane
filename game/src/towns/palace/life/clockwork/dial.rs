//! What the hands of the four dials do, and how they look.
use super::*;
use solvane_base::ease::{ease, smoothstep};

/// Marks round a dial. The thirteenth is at the top, where others have twelve.
const MARKS: f32 = 13.;
/// The clock waits: once in so many seconds the minute hand tries again.
pub(super) const WAIT_S: f64 = 52.;
/// It creeps for so long, trembles just short of the thirteenth mark, and
/// lands back on the tenth with a clang.
const CREEP_S: f32 = 41.;
const LET_GO_S: f32 = 48.;
pub(super) const CLANG_S: f64 = 49.1;
const BACK: f32 = 10.;
const SHORT: f32 = 12.9;

/// Where the hands point, in marks from the top.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hands {
    pub hour: f32,
    pub minute: f32,
}

impl Hands {
    /// Before the supper: thirteen, and never quite the end of it.
    pub fn waiting(seconds: f64) -> Self {
        let t = seconds.rem_euclid(WAIT_S) as f32;
        let clang = CLANG_S as f32;
        let minute = if t < CREEP_S {
            // A tick a second, each with a little jerk.
            let gone = t.floor() + ease(t.fract() / 0.22);
            BACK + (SHORT - BACK) * gone / CREEP_S
        } else if t < LET_GO_S {
            let strain = smoothstep(CREEP_S, LET_GO_S, t);
            SHORT + (0.02 + 0.1 * strain) * (t * TAU * 3.1).sin()
        } else if t < clang {
            let fall = (t - LET_GO_S) / (clang - LET_GO_S);
            SHORT + (BACK - SHORT) * fall * fall
        } else {
            let after = t - clang;
            BACK + 0.55 * (-2.6 * after).exp() * (after * TAU * 1.1).sin().abs()
        };
        Self { hour: MARKS, minute }
    }

    /// After it: the world's hour. The marks one to twelve are the hours one
    /// knows, at their own places, so three o'clock is the third mark. The
    /// thirteenth lies between twelve and one: in that hour the hand goes
    /// twice as fast and passes it at half past. The long hand goes round once
    /// an hour, its full hour at the top.
    pub fn telling(hours: f64) -> Self {
        let h = hours.rem_euclid(12.) as f32;
        let hour = if h < 1. { 12. + 2. * h } else { h };
        Self { hour, minute: hours.rem_euclid(1.) as f32 * MARKS }
    }

    /// `t` of the way to `other`, each hand by the short way round.
    pub fn toward(self, other: Self, t: f32) -> Self {
        let go = |a: f32, b: f32| a + ((b - a + MARKS * 0.5).rem_euclid(MARKS) - MARKS * 0.5) * t;
        Self { hour: go(self.hour, other.hour), minute: go(self.minute, other.minute) }
    }

    /// The minute hand as an angle clockwise from the top.
    pub fn minute_rad(self) -> f32 {
        self.minute / MARKS * TAU
    }
}

/// 0 while the clock waits, 1 once the supper is over.
#[derive(Default)]
pub(super) struct Peace(pub f32, bool);

impl Peace {
    pub fn step(&mut self, done: bool, dt: f32) {
        // Whoever comes to a house at peace finds it so.
        let whole = if self.1 { dt / 8. } else { 1. };
        self.1 = true;
        self.0 = (self.0 + if done { whole } else { -whole }).clamp(0., 1.);
    }

    pub fn made(&self) -> bool {
        self.0 > 0.
    }
}

/// How far the dials stand out from the middle of the tower, how high over
/// the floor of the clock room, and how wide they are (`glass/silhouette.rs`).
pub(super) const OUT_M: f32 = 18. + 1.18;
pub(super) const UP_M: f32 = 8.46 + 30.45 * 0.515;
const DIAL_R: f32 = 12.1;
/// The hands are dull, not metal: polished they take on the gold of the dial
/// and are lost before it from afar.
const MATT: f32 = 0.;

pub(super) struct Dial {
    /// The middle of its face.
    pub at: Vec3,
    pub out: Vec3,
    /// Its hour hand in the cast; the minute hand is the next.
    first: usize,
}

impl Dial {
    pub fn point(&self, world: &mut World, cast: &Cast, hands: Hands) -> EngineResult<()> {
        for (k, (marks, proud)) in [(hands.hour, 0.72), (hands.minute, 1.24)].into_iter().enumerate() {
            // Clockwise for whoever stands before it.
            let place = at(self.at + self.out * proud)
                .with_yaw_deg(solvane_base::flat::yaw_of(self.out))
                .with_roll_deg(-360. * marks / MARKS)
                .with_stretch(Vec3::new(1., 1., 0.4));
            cast.put(world, self.first + k, place)?;
        }
        Ok(())
    }
}

pub(super) fn raise(cast: &mut Cast, tower: Vec3) -> EngineResult<Vec<Dial>> {
    let mut all = vec![];
    for out in [X, Z, -X, -Z] {
        let c = tower + out * OUT_M + Y * UP_M;
        let first = cast.add(hour_hand()?, at(c));
        cast.add(minute_hand()?, at(c));
        all.push(Dial { at: c, out, first });
    }
    Ok(all)
}

/// A flat ring in the plane of the hands.
fn moon(m: &mut Mesh, up: f32, r: f32, gauge: f32, c: Color) -> EngineResult<()> {
    let path: Vec<_> = (0..=28)
        .map(|i| {
            let (s, cos) = (TAU * i as f32 / 28.).sin_cos();
            (Vec3::new(s * r, up + cos * r, 0.), gauge)
        })
        .collect();
    rib(m, &path, c)
}

/// Upright from the hub, dark, with a gold seam to its face and a light at the tip.
fn blade(path: &[(f32, f32)], ring: (f32, f32, f32)) -> EngineResult<Piece> {
    let mut hand = Piece::default();
    let along = |k: f32, z: f32| path.iter().map(|&(y, r)| (Y * y + Z * r * z, r * k)).collect::<Vec<_>>();
    let (up, r, gauge) = ring;
    // Two pieces, below and above the ring they carry.
    let split = path.iter().position(|p| p.0 > up).expect("a hand ends past its ring");
    for part in [&along(1., 0.)[..split], &along(1., 0.)[split..]] {
        rib(&mut hand.metal, part, ink())?;
    }
    for part in [&along(0.13, 1.05)[..split], &along(0.13, 1.05)[split..]] {
        rib(&mut hand.metal, part, gold())?;
    }
    moon(&mut hand.metal, up, r, gauge, ink())?;
    moon(&mut hand.metal, up, r - gauge * 0.9, gauge * 0.45, gold())?;
    hand.glow.append_translated(&Mesh::ball(Y * up, r * 0.42, light())?, Vec3::ZERO)?;
    hand.metal.append_translated(&Mesh::cylinder(Vec3::ZERO, Z, 0.95, 0.5, 24, ink())?, Vec3::ZERO)?;
    Ok(hand)
}

fn hour_hand() -> EngineResult<PreparedMesh> {
    let r = DIAL_R;
    blade(
        &[(-2.6, 0.9), (-1.6, 0.6), (0., 0.7), (r * 0.2, 0.95), (r * 0.31, 0.5), (r * 0.53, 1.0), (r * 0.57, 0.8), (r * 0.68, 0.04)],
        (r * 0.42, 1.3, 0.42),
    )?
    .join(MATT)
}

fn minute_hand() -> EngineResult<PreparedMesh> {
    let r = DIAL_R;
    let mut hand = blade(
        &[(-3.3, 0.4), (0., 0.55), (r * 0.3, 0.8), (r * 0.65, 0.42), (r * 0.81, 0.72), (r * 0.85, 0.55), (r * 0.96, 0.04)],
        (r * 0.73, 0.95, 0.32),
    )?;
    // The weight at its heel: a crescent.
    moon(&mut hand.metal, -4., 0.85, 0.42, ink())?;
    hand.join(MATT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_long_hand_tries_for_thirteen_and_falls_back_with_one_clang() {
        let mut clang = Beat::new(WAIT_S, CLANG_S);
        let (mut heard, mut high, mut last) = (0, 0f32, Hands::waiting(0.).minute);
        for i in 0..=(WAIT_S * 60.) as i32 * 2 {
            let seconds = 5200. + f64::from(i) / 60.;
            let m = Hands::waiting(seconds).minute;
            assert!(m < MARKS + 0.1 && m > BACK - 0.1);
            assert!((m - last).abs() < 0.2, "it never jumps: {last} to {m}");
            (high, last) = (high.max(m), m);
            if clang.falls(seconds) {
                heard += 1;
                assert!((m - BACK).abs() < 0.3, "it lands when it sounds: {m}");
            }
        }
        assert_eq!(heard, 2);
        assert!(high > SHORT);
    }

    #[test]
    fn a_dial_of_thirteen_marks_tells_the_hours_one_knows() {
        let hour = |h: f64| Hands::telling(h).hour.rem_euclid(MARKS);
        for h in 1..=12 {
            assert_eq!(hour(f64::from(h)), h as f32);
            assert_eq!(hour(f64::from(h) + 12.), h as f32 % 13.);
        }
        assert!(hour(12.5).abs() < 0.001, "the thirteenth mark at half past twelve");
        assert!((hour(12.999) - 1.).abs() < 0.01);
        assert!((Hands::telling(9.5).minute - 6.5).abs() < 0.001);
    }
}
