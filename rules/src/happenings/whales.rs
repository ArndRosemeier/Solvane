//! The whale passage: a pod that swims one way along a coast. As with the
//! great herd the way is the host's choice, and where every whale is, how
//! it lies in the water and when it blows, dives or leaps follows from the
//! event and the world clock alone.
use super::herd::Way;
use super::Happening;
use crate::load::{err, LoadError};
use crate::rng::Rng;
use serde::Deserialize;
use solvane_base::ease::smoothstep;

/// The time from one dive to the next, seconds.
pub const ROUND_S: f32 = 92.0;
/// One round in so many ends in a leap.
const LEAPS: u64 = 5;
/// How deep a whale swims between breaths, and when it is down.
const SHALLOW_M: f32 = -5.0;
pub const DEEP_M: f32 = -11.0;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PodDef {
    /// How long its way is, metres, and how near to a player it passes: the
    /// first if the sea is deep enough there, farther out where it is not.
    pub way_m: [f32; 2],
    pub passes_m: [f32; 2],
    /// The sea is at least this deep all along it.
    pub depth_m: f32,
    pub whales: u32,
    /// From the smallest to the largest, nose to tail, metres.
    pub long_m: [f32; 2],
    /// How long and how wide the pod is.
    pub strung_m: f32,
    pub wide_m: f32,
}

/// What a whale does near the surface, beside swimming.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// Its back rolls through the surface, and it blows.
    Breath,
    /// The last one: its fluke comes up, and it is gone.
    Dive,
    /// Out of the water and down on its side.
    Leap,
}

/// A move at one of its times: seconds from its start, the height of the
/// body's middle over the sea (metres of a whale of 14 m), the nose up and
/// the roll, degrees.
type Key = [f32; 4];

const BREATH: [Key; 5] = [
    [0.0, -5.0, 0.0, 0.0],
    [2.5, -2.7, 14.0, 0.0],
    [4.8, -1.0, 2.0, 0.0],
    [7.2, -2.7, -14.0, 0.0],
    [10.0, -5.0, 0.0, 0.0],
];
const DIVE: [Key; 8] = [
    [0.0, -5.0, 0.0, 0.0],
    [2.5, -2.7, 14.0, 0.0],
    [5.0, -0.9, -4.0, 0.0],
    [7.6, -1.5, -36.0, 0.0],
    [9.8, -1.3, -60.0, 0.0],
    [12.4, -5.6, -62.0, 0.0],
    [15.2, -9.9, -30.0, 0.0],
    [18.0, -11.0, 0.0, 0.0],
];
const LEAP: [Key; 8] = [
    [0.0, -11.0, 0.0, 0.0],
    [1.8, -9.8, 42.0, 0.0],
    [3.3, -4.0, 62.0, 6.0],
    [4.8, 2.6, 50.0, 38.0],
    [6.3, -2.6, 8.0, 96.0],
    [7.6, -6.4, -6.0, 90.0],
    [10.0, -8.6, -4.0, 34.0],
    [14.0, -10.0, 0.0, 0.0],
];

impl Move {
    fn keys(self) -> &'static [Key] {
        match self {
            Move::Breath => &BREATH,
            Move::Dive => &DIVE,
            Move::Leap => &LEAP,
        }
    }

    pub fn lasts_s(self) -> f32 {
        self.keys()[self.keys().len() - 1][0]
    }

    /// When it is at its height: the blow, the fluke in the air, the fall.
    pub fn peak_s(self) -> f32 {
        match self {
            Move::Breath => 3.9,
            Move::Dive => 9.6,
            Move::Leap => 6.2,
        }
    }
}

/// A smooth line through `keys` at `t`.
fn through(keys: &[Key], t: f32) -> [f32; 3] {
    let i = keys.partition_point(|k| k[0] <= t).clamp(1, keys.len() - 1);
    let (a, b) = (&keys[i - 1], &keys[i]);
    let span = b[0] - a[0];
    let u = ((t - a[0]) / span).clamp(0.0, 1.0);
    std::array::from_fn(|c| {
        let c = c + 1;
        // Flat at both ends of the move, so moves join.
        let lean = |j: usize| match (j.checked_sub(1).map(|p| &keys[p]), keys.get(j + 1)) {
            (Some(p), Some(n)) => (n[c] - p[c]) / (n[0] - p[0]),
            _ => 0.0,
        };
        let (from, to) = (lean(i - 1) * span, lean(i) * span);
        let (u2, u3) = (u * u, u * u * u);
        a[c] * (2.0 * u3 - 3.0 * u2 + 1.0)
            + from * (u3 - 2.0 * u2 + u)
            + b[c] * (3.0 * u2 - 2.0 * u3)
            + to * (u3 - u2)
    })
}

/// One of the pod: its place in it.
#[derive(Clone, Copy, Debug)]
pub struct Whale {
    pub long_m: f32,
    ahead_m: f32,
    side_m: f32,
    phase_s: f32,
    seed: u64,
}

/// Where a whale is and how it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub along_m: f32,
    pub side_m: f32,
    /// The body's middle over the sea, metres.
    pub up_m: f32,
    pub pitch_deg: f32,
    pub roll_deg: f32,
    /// What it is doing, since when, and which one of its life that is.
    pub act: Option<(Move, f32, u64)>,
}

#[derive(Clone, Debug)]
pub struct Pod {
    pub way: Way,
    pub whales: Vec<Whale>,
    starts_s: f64,
    lasts_s: f32,
    strung_m: f32,
}

impl Pod {
    pub fn new(now: &Happening, def: &PodDef) -> Self {
        let mut rng = Rng::new(now.seed() ^ 0x3A1E);
        let n = def.whales;
        let whales = (0..n)
            .map(|i| {
                let share = (i as f32 + rng.range([0.2, 0.8])) / n as f32;
                let side = if i % 2 == 0 { 0.5 } else { -0.5 };
                Whale {
                    // The oldest goes ahead.
                    long_m: def.long_m[1]
                        + (def.long_m[0] - def.long_m[1]) * i as f32 / (n - 1).max(1) as f32,
                    ahead_m: (0.5 - share) * def.strung_m,
                    side_m: side * rng.range([0.3, 1.0]) * def.wide_m,
                    phase_s: (i as f32 / n as f32 + rng.range([0.0, 0.12])) * ROUND_S,
                    seed: rng.next_u64(),
                }
            })
            .collect();
        let lasts_s = (now.ends_s - now.starts_s) as f32;
        Self {
            way: Way::new(&now.way),
            whales,
            starts_s: now.starts_s,
            lasts_s,
            strung_m: def.strung_m,
        }
    }

    /// How far along its way the middle of the pod is.
    pub fn middle_m(&self, clock_s: f64) -> f32 {
        let share = ((clock_s - self.starts_s) as f32 / self.lasts_s).clamp(0.0, 1.0);
        self.strung_m * 0.5 + (self.way.long() - self.strung_m) * share
    }

    pub fn middle(&self, clock_s: f64) -> [f32; 2] {
        self.way.at(self.middle_m(clock_s))
    }

    /// How fast it swims, metres a second.
    pub fn mps(&self) -> f32 {
        (self.way.long() - self.strung_m) / self.lasts_s
    }

    /// Where `whale` is at `clock_s`. Near both ends of its time it is down
    /// deep, so that none is seen to come from nowhere.
    pub fn pose(&self, whale: &Whale, clock_s: f64) -> Pose {
        let since = clock_s - self.starts_s;
        let round_s = f64::from(ROUND_S);
        let own = since + f64::from(whale.phase_s);
        let (round, t) = (
            (own / round_s).floor() as i64,
            own.rem_euclid(round_s) as f32,
        );
        let leaps = Rng::new(whale.seed ^ round as u64).next_u64() % LEAPS == 0;
        let act =
            act_at(t, leaps).map(|(m, n, at)| (m, at, round.rem_euclid(1 << 32) as u64 * 8 + n));
        let (up, pitch, roll) = match act {
            Some((m, at, _)) => {
                let [up, pitch, roll] = through(m.keys(), at);
                (up, pitch, if whale.seed & 1 == 0 { roll } else { -roll })
            }
            // Down below, and up again for the next breath.
            None => {
                let from = if leaps && t > LEAP_AT_S {
                    LEAP[LEAP.len() - 1][1]
                } else {
                    DEEP_M
                };
                let rises = if leaps && t < LEAP_AT_S {
                    0.0
                } else {
                    ((t - RISES_S) / (ROUND_S - RISES_S)).clamp(0.0, 1.0)
                };
                let smooth = smoothstep(0.0, 1.0, rises);
                (
                    from + (SHALLOW_M - from) * smooth,
                    14.0 * (rises * std::f32::consts::PI).sin(),
                    0.0,
                )
            }
        };
        let left = (since as f32).min(self.lasts_s - since as f32);
        let down = 1.0 - smoothstep(0.0, FADES_S, left);
        let size = whale.long_m / 14.0;
        Pose {
            along_m: self.middle_m(clock_s) + whale.ahead_m,
            side_m: whale.side_m,
            up_m: (up + (DEEP_M - up) * down) * size,
            pitch_deg: pitch * (1.0 - down),
            roll_deg: roll * (1.0 - down),
            act: act.filter(|_| down == 0.0),
        }
    }
}

/// When a leap begins, and the rise to the first breath of a round.
const LEAP_AT_S: f32 = 58.0;
const RISES_S: f32 = 76.0;
/// It goes down for good, and comes up at first, over this long.
const FADES_S: f32 = 20.0;

/// The move at `t` seconds of a round, its number and the time in it.
fn act_at(t: f32, leaps: bool) -> Option<(Move, u64, f32)> {
    let breath = Move::Breath.lasts_s();
    let breaths = (t / breath) as u64;
    if breaths < 3 {
        return Some((Move::Breath, breaths, t - breaths as f32 * breath));
    }
    let (dive, leap) = (t - breath * 3.0, t - LEAP_AT_S);
    if dive < Move::Dive.lasts_s() {
        Some((Move::Dive, 3, dive))
    } else {
        (leaps && (0.0..Move::Leap.lasts_s()).contains(&leap)).then_some((Move::Leap, 4, leap))
    }
}

impl PodDef {
    pub(super) fn validate(&self, lasts_s: f64) -> Result<(), LoadError> {
        let rising = |r: [f32; 2]| 0.0 < r[0] && r[0] <= r[1];
        if !(rising(self.way_m)
            && rising(self.passes_m)
            && rising(self.long_m)
            && self.way_m[0] > self.strung_m * 2.0)
        {
            return err("events.json pod: distances must be more than 0 and rise, and its way twice as long as the pod");
        }
        if self.depth_m < 3.0 - DEEP_M * self.long_m[1] / 14.0 {
            return err("events.json pod: the largest whale needs deeper water to dive");
        }
        if !(1..=12).contains(&self.whales)
            || !(0.6..=3.0).contains(&(f64::from(self.way_m[1]) / lasts_s))
        {
            return err("events.json pod: needs 1 to 12 whales that swim at a whale's pace");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::happenings::Kind;
    use crate::test_rules;

    #[test]
    fn whales_swim_on_without_a_jerk_and_breathe_blow_and_leap() {
        let e = &test_rules().events;
        let lasts = e.kinds[&Kind::WhalePassage].lasts_s;
        let now = Happening {
            kind: Kind::WhalePassage,
            at: [0.0; 3],
            way: vec![[0.0, 0.0], [e.pod.way_m[0], 0.0]],
            leg: Default::default(),
            starts_s: 700.0,
            ends_s: 700.0 + lasts,
            level: 1,
        };
        let pod = Pod::new(&now, &e.pod);
        let mut seen = std::collections::BTreeMap::new();
        for whale in &pod.whales {
            let mut was = pod.pose(whale, 700.0);
            assert!(was.up_m < -10.0, "one comes from nowhere at {} m", was.up_m);
            for step in 1..=(lasts * 5.0) as usize {
                let now = pod.pose(whale, 700.0 + step as f64 * 0.2);
                let size = whale.long_m / 14.0;
                assert!(
                    (now.up_m - was.up_m).abs() < 1.5 * size,
                    "{was:?} to {now:?}"
                );
                assert!(
                    (now.pitch_deg - was.pitch_deg).abs() < 9.0
                        && (now.roll_deg - was.roll_deg).abs() < 12.0
                );
                assert!(
                    now.along_m >= was.along_m && now.up_m > -e.pod.depth_m,
                    "{now:?}"
                );
                if let (Some((m, ..)), true) =
                    (now.act, now.act.map(|a| a.2) != was.act.map(|a| a.2))
                {
                    *seen.entry(format!("{m:?}")).or_insert(0) += 1;
                }
                was = now;
            }
            assert!(was.up_m < -10.0, "one is gone from {} m", was.up_m);
        }
        assert!(
            seen["Breath"] > seen["Dive"] && seen["Dive"] > seen["Leap"] && seen["Leap"] >= 5,
            "{seen:?}"
        );
    }
}
