//! What comes of a knock: the leaves fly open on a small party of dough. They
//! dance to a tune of 24 beats, one of them throws the visitor a warm bun, and
//! one is forgotten outside. All of it goes by the seconds since the knock, so
//! that a whole party of players sees the same.
use super::*;
use crate::host::CUPBOARD_BUN_S;

const OPENS_S: f32 = 1.9;
/// The tune (`cook/party`, `tools/sounds/cupboard_tune.py`) and its beats.
const TUNE_S: f32 = 2.4;
const BEATS: f32 = 24.;
const ENDS_S: f32 = TUNE_S + BEATS * BEAT_S;
const SHUTS_S: f32 = ENDS_S + 0.5;
/// The one that goes out to dance, and is let in again.
const OUT_S: f32 = TUNE_S + 14. * BEAT_S;
const TAPS_S: [f32; 2] = [14.4, 14.8];
const LETS_IN_S: f32 = 15.4;
const IN_S: f32 = 15.8;
const SHUTS_AGAIN_S: f32 = 16.9;
/// The bun is held up this long before it is thrown, and flies this long.
const HELD_S: f32 = 0.7;
const FLIES_S: f32 = 0.9;
/// Who stands within this of the front is thrown one.
const CATCHES_M: f32 = 6.;

/// Where they live: the two that look out of the windows on the shelf, three
/// small ones above them and two below. How large each is, too.
pub(super) const HOMES: [(Vec3, f32); 7] = [
    (Vec3::new(-0.5, SHELF, 0.06), 1.),
    (Vec3::new(0.5, SHELF, 0.06), 1.),
    (Vec3::new(-0.6, LOFT, 0.17), 0.5),
    (Vec3::new(0.02, LOFT, 0.17), 0.54),
    (Vec3::new(0.62, LOFT, 0.17), 0.46),
    (Vec3::new(-0.42, SILL + 0.001, -0.06), 0.62),
    (Vec3::new(0.36, SILL + 0.001, -0.06), 0.55),
];
/// The one that is forgotten, and where it dances: clear of both leaves.
const LAST: usize = 6;
const OUTSIDE: Vec3 = Vec3::new(0., 0.004, -DEEP * 0.5 - 0.82);

/// How one of them stands: where, which way (0 looks out), how it leans, and
/// how much taller than wide it is just now (0: as it was made).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Pose {
    pub at: Vec3,
    pub turn: f32,
    pub lean: f32,
    pub tall: f32,
}

/// 0 before `from`, 1 after `long` seconds more.
fn over(t: f32, from: f32, long: f32) -> f32 {
    ease(((t - from) / long).clamp(0., 1.))
}

/// A hop on every beat: how high (0 to 1), and how much the dough gives.
fn hop(beat: f32) -> (f32, f32) {
    let f = beat.rem_euclid(1.);
    let high = 4. * f * (1. - f);
    (high, 0.16 * high - 0.2 * (1. - high).powi(6))
}

/// How far a leaf (0 the left one) stands open, in degrees.
pub(super) fn open(t: f32, leaf: usize) -> f32 {
    let x = ((t - OPENS_S) / 0.42).clamp(0., 1.) - 1.;
    // Flung: a little too far, and back.
    let flung = if t < OPENS_S { 0. } else { 1. + 2.7 * x * x * x + 1.7 * x * x };
    let again = if leaf == 1 { over(t, LETS_IN_S, 0.35) * (1. - over(t, SHUTS_AGAIN_S - 0.3, 0.3)) } else { 0. };
    118. * flung * (1. - over(t, SHUTS_S, 0.38)) + 74. * again
}

/// How bright it is within.
pub(super) fn light(t: f32) -> f32 {
    over(t, OPENS_S, 0.2) * (1. - over(t, SHUTS_S, 0.38))
}

/// How much of the two at the windows has gone down to the dance.
pub(super) fn dances(t: f32) -> f32 {
    over(t, OPENS_S - 0.1, 0.4) * (1. - over(t, SHUTS_S + 0.3, 0.5))
}

/// Number `i` of them in the dance `which`, `t` seconds after the knock.
pub(super) fn pose(which: u32, i: usize, t: f32) -> Pose {
    let (home, size) = HOMES[i];
    let beat = (t - TUNE_S) / BEAT_S;
    let mut p = Pose { at: home, ..Pose::default() };
    if i == LAST && t > OUT_S {
        return forgotten(p, t);
    }
    if !(0. ..BEATS).contains(&beat) {
        return p;
    }
    let nth = i as f32;
    // They stand straight again for the end.
    let sways = 1. - over(beat, 20., 0.9);
    // Two bits: whatever they dance, they end it together.
    let (high, tall, lift) = if beat >= 21. {
        let (high, tall) = hop(beat);
        (high, tall, 0.15)
    } else {
        match which % 3 {
            // One after the other, and once round.
            0 => {
                let own = (beat - nth * 0.25).max(0.);
                p.turn = 360. * ease(((own - 12.) / 2.).clamp(0., 1.));
                let (high, tall) = hop(own);
                (high, tall, 0.13)
            }
            // The two large ones by turns, the small ones to and fro.
            1 if i < 2 => {
                let (high, tall) = hop(beat);
                let mine = (beat as usize % 2 == i) as u8 as f32;
                p.lean = 9. * sways * (beat * TAU / 4.).sin();
                (high * mine, tall * mine, 0.2)
            }
            1 => {
                let (sin, cos) = (beat * TAU / 8.).sin_cos();
                p.at.x += 0.13 * sways * sin;
                p.turn = -38. * sways * cos * ((beat / 2.).min(1.));
                let (high, tall) = hop(beat * 2.);
                (high, tall * 0.6, 0.05)
            }
            // All sway, and leap at every fourth beat.
            _ => {
                p.lean = 15. * sways * (beat * TAU / 4.).sin();
                let (high, tall) = if beat % 4. >= 3. { hop(beat) } else { (0., 0.03 * (beat * TAU).sin()) };
                (high, tall, 0.15)
            }
        }
    };
    p.at.y += high * lift * (0.45 + 0.55 * size);
    p.tall = tall;
    if i == LAST {
        // It comes to rest before it goes out.
        let still = over(t, OUT_S - 0.6, 0.55);
        p = Pose { at: p.at.lerp(home, still), turn: if which % 3 == 0 { 0. } else { p.turn * (1. - still) }, lean: p.lean * (1. - still), tall: p.tall * (1. - still) };
    }
    p
}

/// It has gone out to dance where there is room, and does not hear the leaves
/// shut. Then it looks round, and knocks.
fn forgotten(mut p: Pose, t: f32) -> Pose {
    let home = p.at;
    let (out, back) = (over(t, OUT_S, 0.7), over(t, IN_S, 0.6));
    p.at = home.lerp(OUTSIDE, out).lerp(home, back) + Y * 0.8 * (out * (1. - out) + back * (1. - back));
    // Two beats longer than all the others.
    let beat = (t - TUNE_S) / BEAT_S;
    if t > OUT_S + 0.8 && beat < BEATS + 2. {
        let (high, tall) = hop(beat);
        p.at.y += 0.13 * high;
        p.tall = tall;
        p.turn = 720. * ((t - OUT_S - 0.8) / (ENDS_S + 2. * BEAT_S - OUT_S - 0.8)).clamp(0., 1.);
    }
    // The visitor, the shut door, the visitor once more, the door.
    let door = over(t, 13.1, 0.3) - 0.75 * over(t, 13.55, 0.25) + 0.75 * over(t, 13.95, 0.25);
    p.turn += 180. * (door + over(t, IN_S + 0.6, 0.4));
    p.lean = TAPS_S.iter().map(|s| 0.5 - 0.5 * (((t - s) / 0.24).clamp(-0.5, 0.5) * TAU).cos()).sum::<f32>();
    // (Forward against the wood, not to the side.)
    p.at.z += 0.05 * (TAPS_S.len() as f32 - p.lean).min(1.) * over(t, TAPS_S[0] - 0.2, 0.1) * (1. - back);
    p.lean = 0.;
    p
}

/// The bun over the cupboard's foot: on its shelf, held up, and on its way to
/// `hands`. Nothing once it is caught, until the leaves have shut.
pub(super) fn bun(t: f32, hands: Option<Vec3>) -> Option<(Vec3, f32)> {
    let shelf = Vec3::new(0., SHELF + 0.002, 0.1);
    let Some(hands) = hands else { return Some((shelf, 0.)) };
    let thrown = CUPBOARD_BUN_S - FLIES_S;
    let up = Vec3::new(0., LOFT - 0.42, -0.34);
    if t < thrown {
        return Some((shelf.lerp(up, over(t, thrown - HELD_S, 0.45)), 0.));
    }
    let on = (t - thrown) / FLIES_S;
    if on < 1. {
        return Some((up.lerp(hands, on) + Y * 2.2 * on * (1. - on), 540. * on));
    }
    (t > SHUTS_S + 1.).then_some((shelf, 0.))
}

/// The hands of whoever stands at `feet` (from the cupboard's foot), if near.
pub(super) fn hands(feet: Option<Vec3>) -> Option<Vec3> {
    let feet = feet?;
    (feet.y.abs() < 1.5 && feet.length() < CATCHES_M).then_some(feet + Y * 1.15)
}

/// Sounds in their order: when, which, how hard it shoves the leaves, and
/// where from the middle of the front.
pub(super) const CUES: [(f32, &str, f32, Vec3); 12] = [
    (0., "pantry_answer", -48., Vec3::new(0.2, 1.3, 0.)),
    (0.36, "pantry_answer", -48., Vec3::new(0.2, 1.3, 0.)),
    (1.05, "pantry_knock", 60., Vec3::new(0., 1.2, 0.)),
    (OPENS_S, "pantry_hatch", 0., Vec3::new(0., 1.2, 0.)),
    (OPENS_S + 0.36, "pantry_knock", 0., Vec3::new(1., 1.2, 0.)),
    (TUNE_S, "pantry_party", 0., Vec3::new(0., 1.2, 0.)),
    (OUT_S + 0.7, "kitchen_plop", 0., OUTSIDE),
    (SHUTS_S + 0.36, "pantry_knock", 90., Vec3::new(0., 1.2, 0.)),
    (TAPS_S[0], "pantry_answer", 0., Vec3::new(0., 0.3, 0.)),
    (TAPS_S[1], "pantry_answer", 0., Vec3::new(0., 0.3, 0.)),
    (LETS_IN_S, "pantry_hatch", 0., Vec3::new(0.3, 1.2, 0.)),
    (SHUTS_AGAIN_S, "pantry_knock", 74., Vec3::new(0.3, 1.2, 0.)),
];

/// Clouds of flour: when, how many puffs.
pub(super) const CLOUDS: [(f32, u32); 4] = [(OPENS_S + 0.1, 34), (TUNE_S + 22. * BEAT_S, 9), (TUNE_S + 23. * BEAT_S, 14), (SHUTS_S + 0.36, 12)];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::CUPBOARD_PARTY_S;

    /// Nobody leaps through a shelf, a wall or a shut leaf, and nobody jerks.
    #[test]
    fn they_dance_in_their_own_room_and_never_jump_from_place_to_place() {
        for which in 0..3 {
            for (i, (home, size)) in HOMES.into_iter().enumerate() {
                let mut was = pose(which, i, 0.);
                let tall = if i < 2 { TALL } else { TALL * size };
                let roof = if home.y == SHELF { LOFT - 0.03 } else if home.y == LOFT { SILL + LEAF.y } else { SHELF - 0.02 };
                for n in 0..=(CUPBOARD_PARTY_S * 60.) as usize {
                    let t = n as f32 / 60.;
                    let p = pose(which, i, t);
                    assert!(p.at.distance(was.at) < 0.09, "{which}/{i} at {t}: {} to {}", was.at, p.at);
                    let within = p.at.z > -DEEP * 0.5;
                    if within {
                        assert!(p.at.y + tall * (1. + p.tall) < roof, "{which}/{i} at {t} through the board over it");
                        assert!(p.at.x.abs() + 0.5 * tall < WIDE * 0.5 - 0.1, "{which}/{i} at {t} through the side");
                    } else {
                        assert!(p.at.y > -0.001);
                    }
                    // It goes out and comes in while the way is free.
                    if (-DEEP * 0.5 - 0.25..-DEEP * 0.5 + 0.2).contains(&p.at.z) {
                        assert!(open(t, 1) > 40., "{which}/{i} at {t} through a shut leaf");
                    }
                    let turned = engine::angle::wrap_deg(p.turn - was.turn);
                    assert!(turned.abs() < 16. && (p.lean - was.lean).abs() < 3., "{which}/{i} at {t} spins");
                    was = p;
                }
                assert_eq!(was.at, home, "{which}/{i} is home again");
            }
        }
        assert_eq!((open(0., 0), open(CUPBOARD_PARTY_S, 1), light(CUPBOARD_PARTY_S)), (0., 0., 0.));
    }

    #[test]
    fn the_bun_reaches_the_hands_as_the_host_feeds_them() {
        let hands = hands(Some(Vec3::new(0.4, 0., -1.8))).unwrap();
        let (at, _) = bun(CUPBOARD_BUN_S - 0.001, Some(hands)).unwrap();
        assert!(at.distance(hands) < 0.02);
        assert!(bun(CUPBOARD_BUN_S + 0.01, Some(hands)).is_none());
        assert_eq!(bun(CUPBOARD_PARTY_S, Some(hands)).unwrap().0, bun(0., None).unwrap().0);
        assert!(super::hands(Some(Vec3::new(0., 0., -9.))).is_none());
    }
}
