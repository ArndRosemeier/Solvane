//! The great migration: a herd that walks one way across open country. The
//! way is the host's choice and travels with the [`Happening`]; where every
//! beast is follows from it and the world clock, so all seats see the same
//! herd and nothing about it has to be sent or saved.
use super::Happening;
use crate::load::{err, LoadError};
use crate::rng::Rng;
use serde::Deserialize;
use solvane_base::flat;
use std::f32::consts::TAU;

/// The herd grazes and walks in waves: how long one is in time and along
/// the column, and how much of the pace it takes and gives.
const WAVE_S: f32 = 84.0;
const WAVE_M: f32 = 46.0;
const WAVE: f32 = 0.86;
/// Paths the column braids itself into.
const BRAIDS: u64 = 3;
/// It comes to rest over this long at its way's end.
const RESTS_S: f32 = 40.0;
/// Nobody walks this near the two ends of the column, so that the waves
/// never carry one past the end of the way.
const SPARE_M: f32 = 26.0;

/// A way's heading is taken over this far to both sides of a place, and the line
/// across it, on which others walk beside it, over the second: the lattice it
/// was found on has corners of 50 degrees, and in a corner taken faster those
/// on the inside would walk backwards and those outside would shoot ahead.
const ROUNDS_M: f32 = 9.0;
const ACROSS_M: f32 = 30.0;
/// A beast's own heading and pace are taken over this far to both sides.
const GAIT_M: f32 = 3.0;

/// One kind of animal of the herd.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drove {
    /// A stock of `animals.json`, with its coats.
    pub stock: String,
    pub count: u32,
}

/// Who follows it, where the land has these levels.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hunters {
    pub creature: String,
    pub levels: [u32; 2],
    pub pack: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HerdDef {
    /// The open country it crosses.
    pub regions: Vec<String>,
    /// How long its way is, metres.
    pub way_m: [f32; 2],
    /// How near to a player it passes.
    pub passes_m: [f32; 2],
    /// It sets out no nearer than this to anyone.
    pub starts_m: f32,
    /// The column: how long and how wide.
    pub strung_m: f32,
    pub wide_m: f32,
    pub animals: Vec<Drove>,
    pub hunters: Vec<Hunters>,
}

/// A line over the land, walked by its length.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Way {
    points: Vec<[f32; 2]>,
    /// The length up to each point.
    arcs: Vec<f32>,
}

impl Way {
    pub fn new(points: &[[f32; 2]]) -> Self {
        let mut far = 0.0;
        let mut arcs = vec![0.0; points.len().min(1)];
        for w in points.windows(2) {
            far += flat::dist(w[0], w[1]);
            arcs.push(far);
        }
        Self {
            points: points.to_vec(),
            arcs,
        }
    }

    pub fn long(&self) -> f32 {
        self.arcs.last().copied().unwrap_or(0.0)
    }

    /// The point `s` metres along.
    pub fn at(&self, s: f32) -> [f32; 2] {
        let i = self
            .arcs
            .partition_point(|&a| a <= s)
            .clamp(1, self.points.len() - 1);
        let ([a, b], [from, to]) = (
            [self.points[i - 1], self.points[i]],
            [self.arcs[i - 1], self.arcs[i]],
        );
        let t = ((s - from) / (to - from).max(1e-3)).clamp(0.0, 1.0);
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    }

    /// The heading there, its corners rounded off.
    pub fn yaw(&self, s: f32) -> f32 {
        self.heading(s, ROUNDS_M)
    }

    fn heading(&self, s: f32, over_m: f32) -> f32 {
        let s = s.clamp(0.0, self.long());
        flat::yaw_to(
            self.at((s - over_m).max(0.0)),
            self.at((s + over_m).min(self.long())),
        )
    }

    /// The point `s` metres along and `side` metres to the right of it.
    pub fn beside(&self, s: f32, side: f32) -> [f32; 2] {
        flat::Frame::new(self.at(s), self.heading(s, ACROSS_M)).to_world([-side, 0.0])
    }
}

/// One animal: its place in the column.
#[derive(Clone, Copy, Debug)]
pub struct Beast {
    /// Which of [`HerdDef::animals`].
    pub drove: usize,
    /// Its coat and its size, 0..1.
    pub coat: f32,
    pub size: f32,
    behind_m: f32,
    braid: f32,
    side_m: f32,
    phase: f32,
}

/// Where a beast is along the way and beside it, how it is headed, and its
/// pace over the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stride {
    pub along_m: f32,
    pub side_m: f32,
    pub yaw_deg: f32,
    pub mps: f32,
}

/// A herd on its way.
#[derive(Clone, Debug)]
pub struct Herd {
    pub way: Way,
    pub beasts: Vec<Beast>,
    strung_m: f32,
    wide_m: f32,
    starts_s: f64,
    lasts_s: f32,
    /// Metres a second, the grazing included.
    pace: f32,
}

impl Herd {
    pub fn new(now: &Happening, def: &HerdDef) -> Self {
        let way = Way::new(&now.way);
        let lasts_s = (now.ends_s - now.starts_s) as f32;
        let mut rng = Rng::new(now.seed() ^ 0x4E2D);
        let mut kinds: Vec<usize> = (def.animals.iter().enumerate())
            .flat_map(|(i, d)| std::iter::repeat_n(i, d.count as usize))
            .collect();
        for i in (1..kinds.len()).rev() {
            kinds.swap(i, (rng.next_u64() % (i as u64 + 1)) as usize);
        }
        let (n, long) = (kinds.len() as f32, def.strung_m - 2.0 * SPARE_M);
        let beasts = (kinds.into_iter().enumerate())
            .map(|(i, drove)| {
                let behind_m = SPARE_M + (i as f32 + rng.f32()) / n * long;
                let braid = (rng.next_u64() % BRAIDS) as f32 - (BRAIDS - 1) as f32 * 0.5;
                Beast {
                    drove,
                    coat: rng.f32(),
                    size: rng.f32(),
                    behind_m,
                    braid,
                    side_m: rng.range([-0.12, 0.12]) * def.wide_m,
                    phase: behind_m / WAVE_M * TAU + braid * 1.9 + rng.range([-0.35, 0.35]),
                }
            })
            .collect();
        let pace = (way.long() - def.strung_m).max(0.0) / (lasts_s - RESTS_S * 0.5).max(1.0);
        Self {
            way,
            beasts,
            strung_m: def.strung_m,
            wide_m: def.wide_m,
            starts_s: now.starts_s,
            lasts_s,
            pace,
        }
    }

    /// How long the herd has walked at its full pace by `clock_s`, seconds,
    /// and which share of that pace it has now.
    fn walked(&self, clock_s: f64) -> (f32, f32) {
        let t = ((clock_s - self.starts_s) as f32).clamp(0.0, self.lasts_s);
        let slows = self.lasts_s - RESTS_S;
        let u = (t - slows).max(0.0);
        (
            t.min(slows) + u - u * u / (2.0 * RESTS_S),
            1.0 - u / RESTS_S,
        )
    }

    /// Where `beast` is at `clock_s`.
    pub fn stride(&self, beast: &Beast, clock_s: f64) -> Stride {
        let (t, pace) = self.walked(clock_s);
        let turn = TAU / WAVE_S;
        let sway = WAVE * self.pace / turn;
        let wave = beast.phase + turn * t;
        let along_m = self.strung_m - beast.behind_m
            + self.pace * t
            + sway * (wave.sin() - beast.phase.sin());
        let mps = pace * self.pace * (1.0 + WAVE * wave.cos());
        let side = |s: f32| {
            let braid = beast.braid * 0.3 + 0.1 * (s / 41.0 + beast.braid * 2.1).sin();
            braid * self.wide_m + beast.side_m + 0.9 * (s / 15.0 + beast.phase).sin()
        };
        // Outside in a bend it goes farther than the way does, inside less far.
        let (from, to) = (
            (along_m - GAIT_M).max(0.0),
            (along_m + GAIT_M).min(self.way.long()),
        );
        let [a, b] = [from, to].map(|s| self.way.beside(s, side(s)));
        Stride {
            along_m,
            side_m: side(along_m),
            yaw_deg: flat::yaw_to(a, b),
            mps: mps * flat::dist(a, b) / (to - from),
        }
    }

    /// How far along its way the middle of the column is.
    pub fn middle_m(&self, clock_s: f64) -> f32 {
        self.strung_m * 0.5 + self.pace * self.walked(clock_s).0
    }

    /// The middle of the column, for the map.
    pub fn middle(&self, clock_s: f64) -> [f32; 2] {
        self.way.at(self.middle_m(clock_s))
    }
}

impl HerdDef {
    /// Who hunts it where the land's level is `level`.
    pub fn hunters_at(&self, level: u32) -> Option<&Hunters> {
        self.hunters
            .iter()
            .find(|h| (h.levels[0]..=h.levels[1]).contains(&level))
    }

    pub(super) fn validate(
        &self,
        lasts_s: f64,
        creature: impl Fn(&str) -> bool,
    ) -> Result<(), LoadError> {
        let rising = |r: [f32; 2]| 0.0 < r[0] && r[0] <= r[1];
        if !(rising(self.way_m)
            && rising(self.passes_m)
            && self.starts_m > self.passes_m[1]
            && self.wide_m > 0.0)
        {
            return err("events.json herd: distances must be more than 0 and rise, and it sets out beyond where it passes");
        }
        if !(self.strung_m > 4.0 * SPARE_M && self.way_m[0] > self.strung_m * 2.0) {
            return err("events.json herd: its way must be twice as long as the column, and that over 100 m");
        }
        let pace = f64::from(self.way_m[1]) / lasts_s;
        if !(0.3..=1.2).contains(&pace) {
            return err(format!(
                "events.json herd: {pace:.2} m a second is no pace for a grazing herd"
            ));
        }
        let count: u32 = self.animals.iter().map(|d| d.count).sum();
        if !(20..=600).contains(&count) || self.regions.is_empty() {
            return err("events.json herd: needs 20 to 600 animals and a region to cross");
        }
        for h in &self.hunters {
            if !creature(&h.creature) || !(1..=8).contains(&h.pack) || h.levels[0] > h.levels[1] {
                return err(format!(
                    "events.json herd: `{}` needs to be a creature, 1 to 8 of them",
                    h.creature
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::happenings::Kind;
    use crate::test_rules;

    fn herd() -> (Herd, f64) {
        let e = &test_rules().events;
        let now = Happening {
            kind: Kind::Migration,
            at: [0.0; 3],
            way: (0..=60)
                .map(|i| [i as f32 * 28.0, (i as f32 * 0.3).sin() * 40.0])
                .collect(),
            leg: Default::default(),
            starts_s: 500.0,
            ends_s: 500.0 + e.kinds[&Kind::Migration].lasts_s,
            level: 12,
        };
        (Herd::new(&now, &e.herd), now.ends_s)
    }

    #[test]
    fn every_beast_walks_its_way_forward_and_comes_to_rest_on_it() {
        let (herd, ends_s) = herd();
        for b in &herd.beasts {
            let mut was = herd.stride(b, 500.0).along_m;
            for step in 1..=80 {
                let clock = 500.0 + (ends_s - 500.0) * f64::from(step) / 80.0;
                let s = herd.stride(b, clock);
                assert!(
                    s.along_m >= was - 1e-2,
                    "one walks backwards: {was} to {}",
                    s.along_m
                );
                assert!(
                    (0.0..=herd.way.long()).contains(&s.along_m),
                    "one is off the way at {}",
                    s.along_m
                );
                assert!(
                    s.side_m.abs() < herd.wide_m * 0.7,
                    "one strays {} m",
                    s.side_m
                );
                was = s.along_m;
            }
            assert_eq!(herd.stride(b, ends_s).mps, 0.0);
            assert_eq!(herd.stride(b, ends_s), herd.stride(b, ends_s + 900.0));
        }
    }

    #[test]
    fn a_beast_moves_as_fast_as_it_says_and_never_backwards_in_a_bend() {
        let (mut herd, _) = herd();
        // The sharpest corners the lattice of `host_herd.rs` can have, cut once.
        let lanes = [0.0, 2.0, 0.0, 1.0, 1.0, -1.0, 0.0, 2.0, 2.0, 0.0];
        let sharp = |i: usize| [lanes[i % lanes.len()] * 18.0, i as f32 * 30.0];
        let cut = |i: usize| {
            let (a, b, t) = (sharp(i / 2), sharp(i / 2 + 1), [0.25, 0.75][i % 2]);
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        };
        herd.way = Way::new(&(0..120).map(cut).collect::<Vec<_>>());
        for b in herd.beasts.iter().step_by(9) {
            for i in 0..60 {
                let clock = 600.0 + f64::from(i) * 7.0;
                let at = |clock| {
                    let s = herd.stride(b, clock);
                    herd.way.beside(s.along_m, s.side_m)
                };
                let s = herd.stride(b, clock);
                let step = flat::Frame::new(at(clock - 0.5), s.yaw_deg).to_own(at(clock + 0.5));
                assert!(step[1] > 0.0, "{step:?} at {clock}");
                assert!((step[1] - s.mps).abs() < 0.25, "{step:?} at {} m/s", s.mps);
            }
        }
    }
}
