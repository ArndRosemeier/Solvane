//! Who does what at which beat. Chopping is answered by the lid, the rolling
//! pin by the spoon; the carrots go into the pot, the salt after them, the
//! pancake flies, and at the end the bread sinks with a sigh. Then again.
use solvane_base::ease::{ease, s_curve};
use std::f32::consts::{PI, TAU};

pub const BEAT_S: f64 = 0.52;
pub const BEATS: f64 = 64.;

/// How far something is that takes from one beat to another, 0 to 1.
#[derive(Clone, Copy)]
pub struct Hand(pub f32);

impl Hand {
    pub fn over(beat: f32, from: f32, to: f32) -> Self {
        Self(((beat - from) / (to - from)).clamp(0., 1.))
    }
    /// Up and down again.
    pub fn bump(self) -> f32 {
        (self.0 * PI).sin()
    }
    pub fn soft(self) -> f32 {
        ease(self.0)
    }
}

/// The first beat of each: a knife at work for twelve, a pin for twelve.
const PIN: f32 = 16.;
const TAPS: [f32; 2] = [29., 30.];
const THROWN: f32 = 32.;
const EACH: f32 = 0.5;
const FLIGHT: f32 = 2.2;
const SALT: f32 = 41.;
const TOSS: f32 = 47.;
const LANDS: f32 = 49.;
const SIGH: f32 = 54.5;
const BROUGHT: f32 = 59.;
/// The lid lifts at these.
const LIDS: [f32; 4] = [13., 25., 50.2, 57.5];

pub struct Cue {
    pub beat: f64,
    pub what: &'static str,
}

pub fn cues() -> impl Iterator<Item = Cue> {
    let at = |what: &'static str| move |beat: f32| Cue { beat: f64::from(beat), what };
    (0..12)
        .map(|k| k as f32)
        .map(at("kitchen_chop"))
        .chain(LIDS.map(|b| b + 1.1).map(at("kitchen_lid")))
        .chain((0..6).map(|k| PIN + 2. * k as f32).map(at("kitchen_roll")))
        .chain(TAPS.map(at("kitchen_tap")))
        .chain((0..12).step_by(2).map(|k| THROWN + EACH * k as f32 + FLIGHT).map(at("kitchen_plop")))
        .chain([4., 10., 22., 38., 44., 52., 60.].map(at("kitchen_stir")))
        .chain([at("kitchen_pancake")(LANDS), at("kitchen_sigh")(SIGH)])
}

/// Whether `beat` of the round comes up after `from` and not after `to`.
/// A leap (a clock set, a night slept through) is silent.
pub fn passed(beat: f64, from: f64, to: f64) -> bool {
    let on = (to - beat).div_euclid(BEATS) * BEATS + beat;
    to > from && to - from < 2. && on > from
}

pub struct Knife {
    /// The round it cuts, 0 at the tip; between two it moves on.
    pub at: f32,
    /// 0 on the board, 1 raised.
    pub up: f32,
    /// 1 laid down beside the board.
    pub rest: f32,
}

pub fn knife(beat: f32) -> Knife {
    // It comes back a beat before the round begins again.
    let away = Hand::over(beat, 11.4, 13.).0 * (1. - Hand::over(beat, 62., 63.4).0);
    let b = if beat > 60. { beat - BEATS as f32 } else { beat.min(11.) };
    let next = b.floor().max(-1.) + 1.;
    // Down fast on the beat, up slowly after it.
    let since = b - b.floor();
    let up = if since > 0.8 { (1. - since) / 0.2 } else { ease((since / 0.6).min(1.)) };
    let step = ease(((since - 0.15) / 0.5).clamp(0., 1.));
    Knife { at: (next - 1. + step).clamp(0., 11.), up: if beat < 60. && beat > 11. { 0. } else { up * (1. - away) }, rest: away }
}

pub struct Slice {
    /// 0 in the basket, 1 on the board.
    pub brought: f32,
    pub fallen: f32,
    /// 0 on the board, 1 in the pot.
    pub flown: f32,
}

pub fn slice(beat: f32, k: usize) -> Slice {
    if beat >= BROUGHT {
        return Slice { brought: Hand::over(beat, BROUGHT, BROUGHT + 2.6).0, fallen: 0., flown: 0. };
    }
    let k = k as f32;
    Slice {
        brought: 1.,
        // The last round is the one with the green: it stays on its side of the knife.
        fallen: s_curve(Hand::over(beat, k, k + 0.55).0),
        flown: Hand::over(beat, THROWN + EACH * k, THROWN + EACH * k + FLIGHT).0,
    }
}

pub struct Roll {
    /// Where the pin is on its way to and fro, -1 to 1.
    pub along: f32,
    /// 1 on the dough, 0 laid down beside it.
    pub on: f32,
    pub flat: f32,
}

pub fn roll(beat: f32) -> Roll {
    let b = (beat - PIN).clamp(0., 12.);
    let on = Hand::over(beat, PIN - 1.5, PIN).soft() * (1. - Hand::over(beat, PIN + 12., PIN + 13.5).soft());
    // Every way of the pin makes it flatter; much later it draws together again.
    let pressed = (0..6).map(|i| Hand::over(b, 2. * i as f32, 2. * i as f32 + 2.).soft() / 6.).sum::<f32>();
    Roll { along: (b / 4. * TAU).sin(), on, flat: pressed * (1. - Hand::over(beat, 51., 54.).soft()) }
}

pub struct Stir {
    pub round: f32,
    /// 1 out of the soup, over the rim.
    pub lifted: f32,
    pub tap: f32,
}

pub fn stir(beat: f32) -> Stir {
    let lifted = Hand::over(beat, 27., 28.6).soft() * (1. - Hand::over(beat, 30.8, 32.).soft());
    let tap = TAPS.iter().map(|t| (1. - (beat - t).abs() / 0.32).max(0.)).sum::<f32>();
    // It goes round at an even pace, and stops for the taps: whole rounds, or
    // it would leap when the score begins again.
    let b = (beat - 32.).rem_euclid(BEATS as f32).min(59.5) / 59.5;
    let even = b + 0.012 * (TAU * b).sin();
    Stir { round: even * TAU * 11., lifted, tap: tap.min(1.) }
}

/// How far the lid is up.
pub fn lid(beat: f32) -> f32 {
    LIDS.iter()
        .map(|b| {
            let t = beat - b;
            // Steam lifts it by and by, then it drops.
            Hand::over(t, 0., 0.9).soft() * (1. - Hand::over(t, 0.95, 1.1).0) + 0.16 * Hand::over(t, 1.1, 1.5).bump()
        })
        .sum()
}

/// What a clatter leaves behind in the pans over the ranges.
pub fn stir_of_air(beat: f32) -> f32 {
    LIDS.iter().map(|b| (beat - b - 1.).rem_euclid(BEATS as f32)).map(|t| (1. - t / 7.).max(0.)).fold(0., f32::max)
}

/// The bread: all the round to rise, a breath to sink.
pub fn rise(beat: f32) -> f32 {
    let up = beat / SIGH;
    if beat < SIGH { up * up.sqrt() } else { 1. - Hand::over(beat, SIGH, SIGH + 4.).soft() }
}

pub struct Salt {
    pub over: f32,
    pub shake: f32,
}

pub fn salt(beat: f32) -> Salt {
    let over = Hand::over(beat, SALT - 1.8, SALT).soft() * (1. - Hand::over(beat, SALT + 2.6, SALT + 4.4).soft());
    Salt { over, shake: (Hand::over(beat, SALT, SALT + 2.4).0 * 3. * PI).sin().abs() * over }
}

pub struct Pan {
    /// Towards the cook, m.
    pub back: f32,
    pub up: f32,
    pub tip: f32,
    /// How high the pancake is over the pan, m, and how far it has turned.
    pub fly: f32,
    pub turn: f32,
}

pub fn pan(beat: f32) -> Pan {
    // Two shakes to loosen it, a swing, the throw, the catch.
    let shakes = (Hand::over(beat, 43., 45.).0 * 2. * TAU).sin() * 0.05;
    let wind = Hand::over(beat, 45.6, 46.6).soft() * (1. - Hand::over(beat, 46.6, TOSS + 0.1).0);
    let throw = Hand::over(beat, 46.6, 48.).bump();
    let t = Hand::over(beat, TOSS, LANDS).0;
    Pan {
        back: -0.12 * wind - shakes,
        up: 0.1 * throw * (1. - wind) + 0.05 * wind + 0.04 * Hand::over(beat, LANDS - 0.4, LANDS + 0.6).bump(),
        tip: 9. * wind - 12. * throw,
        fly: 1.45 * 4. * t * (1. - t),
        // One and a half times over: the other side is up now.
        turn: 540. * t,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_beat_is_heard_once_and_a_leap_is_silent() {
        let heard = |from: f64, to: f64| cues().filter(|c| passed(c.beat, from, to)).count();
        let step = 0.031;
        let all: usize = (0..(BEATS / step) as usize + 1).map(|i| heard(500. + i as f64 * step, 500. + (i + 1) as f64 * step)).sum();
        assert!((all as i32 - cues().count() as i32).abs() <= 1, "{all}");
        assert_eq!(heard(63.99, 64.001), 1, "the first chop of the next round");
        assert_eq!(heard(10., 400.), 0);
    }

    /// Nothing leaps from one frame to the next, nor when the score begins again.
    #[test]
    fn everything_moves_without_a_jump() {
        let pose = |b: f32| {
            let (k, r, s, p, a) = (knife(b), roll(b), stir(b), pan(b), salt(b));
            // Laid down, it lies beside the board wherever it cut last.
            [k.at * 0.1 * (1. - k.rest), k.up, k.rest, r.along * r.on, r.on, r.flat, s.round.sin(), s.round.cos(), s.lifted, lid(b), rise(b), p.back, p.up, p.fly, a.over, a.shake * 0.3]
        };
        let step = 0.02;
        for i in 0..(BEATS as f32 / step) as usize {
            let b = i as f32 * step;
            let (now, next) = (pose(b), pose((b + step) % BEATS as f32));
            for (k, (x, y)) in now.iter().zip(next).enumerate() {
                assert!((x - y).abs() < 0.14, "{k} leaps from {x} to {y} at beat {b}");
            }
        }
    }
}
