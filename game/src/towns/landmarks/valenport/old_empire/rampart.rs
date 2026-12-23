//! The old wall. The town's wall follows the line of the empire's, which
//! was twice as high and twice as thick; lengths of it still stand outside
//! today's wall where nobody had a use for the stone, ragged at both ends,
//! turf on top and ivy down the face, their fallen blocks in the grass.

use super::super::super::Art;
use super::colonnade::frame;
use super::fit::Ground;
use super::stone::{cut, fine, tumbled, Stonework};
use engine::prelude::*;
use engine::rng::SplitMix64;
use engine::settlement::town::TownPlan;
use engine::settlement::town_wall::{inside_wall, TownWall};

/// From the middle of today's wall out to the middle of the old one, m.
const OFF: f32 = 7.;
/// A bay of the old wall: from buttress to buttress, m.
pub(super) const BAY: f32 = 8.5;
/// The curtain's thickness and a buttress across and deep, m.
pub(super) const THICK: f32 = 3.8;
const BUTTRESS: Vec2 = Vec2::new(2.7, 5.6);
/// A foot this wide must be clear under every bay, m.
const FOOT_R: f32 = 3.1;
/// No length stands nearer a gate than this, or nearer the next length
/// along the wall than `APART`, m.
const GATE_GAP: f32 = 34.;
const APART: f32 = 240.;
/// The most lengths that stand.
const MOST: usize = 6;

/// One length of the old wall.
pub(super) struct Length {
    /// The middle of its foot and the way out of the town.
    pub at: Vec2,
    pub out: Vec2,
    /// How high each bay still stands, m.
    pub bays: Vec<f32>,
}

impl Length {
    /// The middle of bay `i` on the ground.
    fn bay(&self, i: usize) -> Vec2 {
        let along = Vec2::new(self.out.y, -self.out.x);
        self.at + along * ((i as f32 + 0.5 - self.bays.len() as f32 * 0.5) * BAY)
    }
}

/// How many bays fit at `at`, 3 at most: each on clear, dry ground that
/// runs beside today's wall.
fn fits(ground: &Ground, at: Vec2, out: Vec2) -> usize {
    let ok = |n: usize| {
        let probe = Length {
            at,
            out,
            bays: vec![0.; n],
        };
        (0..n).all(|i| {
            let p = probe.bay(i);
            ground.free(p, FOOT_R) && (ground.to_wall(p) - OFF).abs() < 1.6
        })
    };
    (2..=3).rev().find(|n| ok(*n)).unwrap_or(0)
}

/// Where the old wall still stands: walked round the ring from a start the
/// seed picks, taking each place that fits and lies far enough from the last.
pub(super) fn survey(plan: &TownPlan, ground: &Ground) -> Vec<Length> {
    let Some(w) = &plan.wall else {
        return vec![];
    };
    let mut rng = SplitMix64::new(plan.seed as u64 ^ 0x01D_3A11);
    let n = w.ring.len() / 2;
    let p = |i: usize| Vec2::new(w.ring[(i % n) * 2] as f32, w.ring[(i % n) * 2 + 1] as f32);
    let start = (rng.next_u64() % n as u64) as usize;
    let mut out = vec![];
    let mut since = APART;
    for k in 0..n {
        let i = start + k;
        since += (p(i + 1) - p(i)).length();
        if since < APART || out.len() >= MOST {
            continue;
        }
        if let Some(length) = stand(w, ground, p(i), p(i + 3), &mut rng) {
            out.push(length);
            since = 0.;
        }
    }
    out
}

/// A length beside the stretch of today's wall from `a` to `b`, if one fits.
fn stand(w: &TownWall, ground: &Ground, a: Vec2, b: Vec2, rng: &mut SplitMix64) -> Option<Length> {
    let along = (b - a).normalize_or_zero();
    let mid = (a + b) * 0.5;
    let side = Vec2::new(-along.y, along.x);
    let out = if inside_wall(w, (mid + side * OFF).x as f64, (mid + side * OFF).y as f64) {
        -side
    } else {
        side
    };
    let at = mid + out * OFF;
    let gate = |g: &engine::settlement::town_wall::TownGate| Vec2::new(g.x as f32, g.z as f32);
    if w.gates.iter().any(|g| (gate(g) - at).length() < GATE_GAP) {
        return None;
    }
    let n = fits(ground, at, out);
    if n == 0 {
        return None;
    }
    // Highest in the middle, broken down towards both ends.
    let bays = (0..n)
        .map(|i| {
            if n == 3 && i == 1 {
                rng.range(14.5, 18.)
            } else {
                rng.range(6.5, 12.)
            }
        })
        .collect();
    Some(Length { at, out, bays })
}

fn raise(
    length: &Length,
    ground: &Ground,
    art: &mut Art,
    rng: &mut SplitMix64,
) -> EngineResult<()> {
    let n = length.bays.len();
    let reach = n as f32 * BAY * 0.5;
    let base = ground.foot(length.at, reach) - 0.7;
    // Local +X runs along the wall, +Z out of the town.
    let at = frame(length.at, base, Vec2::new(length.out.y, -length.out.x));
    let turned = at.to_matrix();
    let mut s = Stonework::new(rng.next_u64() as u32);
    for (i, high) in length.bays.iter().enumerate() {
        let x = (i as f32 + 0.5) * BAY - reach;
        let ragged = if *high > 14. { 0.55 } else { 0.9 };
        s.ashlar(
            Vec3::new(x, 0., 0.),
            Vec3::new(BAY, *high, THICK),
            &cut(ragged),
        )?;
        let middle = turned.transform_point3(Vec3::new(x, high * 0.5, 0.));
        art.solid(
            Place {
                position: middle,
                ..at
            },
            Vec3::new(BAY, *high, THICK) * 0.5,
        );
        // A buttress at each joint, a little lower than the taller bay.
        let next = length.bays.get(i + 1).copied().unwrap_or(0.);
        if i + 1 < n {
            let up = high.max(next) - 2.2;
            s.ashlar(
                Vec3::new(x + BAY * 0.5, 0., 0.9),
                Vec3::new(BUTTRESS.x, up, BUTTRESS.y),
                &cut(0.5),
            )?;
        }
        if *high > 14. {
            // What is left of the cornice under the lost battlements.
            s.ashlar(
                Vec3::new(x, high - 3.4, 0.25),
                Vec3::new(BAY - 0.6, 1.3, THICK + 0.9),
                &fine(0.5),
            )?;
        }
        let top = high - 0.5;
        s.sod(
            Vec3::new(x - BAY * 0.5, top, THICK * 0.5),
            Vec3::new(x + BAY * 0.5, top, THICK * 0.5),
            Vec3::Z,
            THICK,
        );
        if rng.chance(0.6) {
            s.climb(
                Vec3::new(x, 0.7, THICK * 0.5 + 0.03),
                Vec3::X,
                Vec3::Z,
                [BAY * 0.8, (high - 1.5).min(11.)],
            );
        }
        if rng.chance(0.5) {
            s.climb(
                Vec3::new(x, 0.7, -THICK * 0.5 - 0.03),
                Vec3::NEG_X,
                Vec3::NEG_Z,
                [BAY * 0.7, (high - 1.5).min(9.)],
            );
        }
    }
    s.publish(art, at)?;
    // What came off the top lies before it.
    for _ in 0..4 {
        let p = length.at
            + length.out * rng.range(6., 15.)
            + Vec2::new(length.out.y, -length.out.x) * rng.range(-reach, reach);
        if ground.free(p, 2.6) {
            tumbled(art, ground, p, rng)?;
        }
    }
    Ok(())
}

pub(super) fn build(plan: &TownPlan, ground: &Ground, art: &mut Art) -> EngineResult<()> {
    let mut rng = SplitMix64::new(plan.seed as u64 ^ 0x0A3_7E11);
    for length in survey(plan, ground) {
        raise(&length, ground, art, &mut rng)?;
    }
    Ok(())
}
