//! One giant kelp: a clawed holdfast, a pillar of stems wound round each
//! other, long blades that hang from them all the way up, and a crown that
//! floats on down-current (+X) under the surface and lets its blades fall
//! like a curtain. Three levels of detail grow from one seed, blade by blade.

use crate::shallows::skin;
use crate::towns::architecture::rib;
use engine::prelude::*;
use solvane_base::ease::smoothstep;
use solvane_base::rng::Rng;
use std::f32::consts::{PI, TAU};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;

/// How far the crown swings in the surge, m.
pub(super) const REACH: f32 = 0.55;

/// What a level draws of the plant.
struct Detail {
    /// Every so many of the blades, each that much wider.
    each: usize,
    widen: f32,
    /// Pieces along a blade, and whether it is folded along its middle.
    cuts: usize,
    folded: bool,
    /// Metres of stem to a piece.
    stem_m: f32,
    floats: bool,
}

const LEVELS: [Detail; 3] = [
    Detail { each: 1, widen: 1., cuts: 7, folded: true, stem_m: 0.7, floats: true },
    Detail { each: 2, widen: 1.35, cuts: 5, folded: false, stem_m: 2., floats: false },
    Detail { each: 4, widen: 2., cuts: 4, folded: false, stem_m: 4.5, floats: false },
];

fn radial(a: f32) -> Vec3 {
    X * a.cos() + Vec3::Z * a.sin()
}

/// One stem, by the metres along it.
struct Stem {
    height: f32,
    /// Its crown: which way it floats and how far.
    away: Vec3,
    trail: f32,
    turn: f32,
    wide: f32,
    wave: f32,
}

impl Stem {
    fn new(rng: &mut Rng, i: usize, height: f32) -> Self {
        Self {
            // They reach the light one after the other.
            height: height - 0.28 - 0.13 * i as f32,
            away: radial(rng.range([-0.75, 0.75])),
            trail: rng.range([2.4, 4.4]),
            turn: i as f32 * TAU / 4. + rng.range([-0.4, 0.4]),
            wide: rng.range([0.13, 0.2]),
            wave: rng.range([0., TAU]),
        }
    }

    fn long(&self) -> f32 {
        self.height + self.trail
    }

    fn at(&self, s: f32) -> Vec3 {
        let up = s.min(self.height) / self.height;
        // Tight at the foot, open under the crown.
        let round = self.wide * (0.75 + 1.7 * up.powi(3)) + 0.16 * (1. - up).powi(6);
        let bow = X * (0.5 * up * up) + Vec3::Z * 0.16 * (up * PI * 1.6 + 0.6).sin();
        let pillar = radial(self.turn + up * 5.2) * round + bow;
        // The bend at the top takes a metre of the stem.
        let over = smoothstep(self.height - 0.9, self.height + 0.6, s);
        let on = (s - self.height + 0.45).max(0.) * over;
        let y = s.min(self.height) - 0.1 * over + 0.09 * (on * 1.9 + self.wave).sin() * over;
        let side = self.away.cross(Y) * (0.22 * (on * 1.3 + self.wave).sin());
        pillar + Y * (y - 0.05) + self.away * on + side
    }
}

/// A ribbon along `line` with its two halves folded up from the middle.
fn ribbon(m: &mut Mesh, line: &[(Vec3, Vec3, f32, Color)], fold: Option<f32>) -> EngineResult<()> {
    // Front and back have points of their own: each is lit from its side.
    for back in [false, true] {
        let mut before: Option<Vec<PointId>> = None;
        for (i, &(at, side, wide, dye)) in line.iter().enumerate() {
            let along = if i + 1 < line.len() { line[i + 1].0 - at } else { at - line[i - 1].0 };
            let lift = along.cross(side).normalize_or_zero() * wide * fold.unwrap_or(0.);
            let mut row = vec![(at - side * wide + lift, dye)];
            if fold.is_some() {
                row.push((at, dye.lerp(rgb(255, 236, 150), 0.12)));
            }
            row.push((at + side * wide + lift, dye));
            let now = row
                .into_iter()
                .map(|(p, dye)| {
                    let id = m.add_point(p)?;
                    m.set_point_color(id, dye)?;
                    Ok(id)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            if let Some(before) = &before {
                for j in 0..now.len() - 1 {
                    let [a, b, c, d] = [before[j], before[j + 1], now[j + 1], now[j]];
                    if back {
                        m.add_quad(d, c, b, a)?;
                    } else {
                        m.add_quad(a, b, c, d)?;
                    }
                }
            }
            before = Some(now);
        }
    }
    Ok(())
}

/// (The blade's own picture darkens them by half.)
struct Dyes {
    old: Color,
    green: Color,
    gold: Color,
}

/// One blade from the stem at `root`, `up` of the way to the light. It
/// stands out, bends over and streams down-current.
fn blade(m: &mut Mesh, rng: &mut Rng, d: &Detail, dyes: &Dyes, root: Vec3, out: Vec3, up: f32, crown: f32) -> EngineResult<()> {
    // Most are straps as long as an arm, some ribbons longer than a diver.
    let ribbon_like = rng.chance(0.3);
    let long = if ribbon_like { rng.range([1.7, 2.7]) } else { rng.range([0.8, 1.4]) } * (0.8 + 0.3 * up);
    let wide = rng.range([0.055, 0.09]) * d.widen;
    // In the crown they fall, lower down they stream.
    let (rise, fall) = (rng.range([0.1, 0.55]) * (1. - crown), rng.range([0.7, 1.35]) + 0.2 * crown);
    let stream = X * rng.range([0.1, 0.5]) * (1. - 0.6 * crown);
    let curl = rng.range([-0.35, 0.35]);
    let across = Y.cross(out);
    let dye = dyes.green.lerp(dyes.gold, (0.35 + 0.6 * up * up + rng.range([0., 0.35])).min(1.));
    let dye = if rng.chance(0.09) { dye.lerp(dyes.old, 0.7) } else { dye };
    let phase = rng.range([0., TAU]);
    let at = |t: f32| {
        // It leaves the stem straight, hangs, and curls as it hangs.
        let bent = out * (t - 0.52 * t * t) + stream * t * t + across * curl * t * t;
        let waves = across * (t * 6.5 + phase).sin() + (Y + out) * 0.7 * (t * 7.7 + phase * 1.7).sin();
        root + (bent + Y * (rise * t - fall * t * t) + waves * 0.085 * t) * long
    };
    let line: Vec<_> = (0..=d.cuts)
        .map(|i| {
            let t = i as f32 / d.cuts as f32;
            let along = at(t + 0.02) - at(t);
            let twist = 1.1 * (t * 3.4 + phase).sin();
            let flat = along.cross(out + Y * 0.3).try_normalize().unwrap_or(across);
            let side = Quat::from_axis_angle(along.normalize_or(Y), twist) * flat;
            // Narrow at the foot, a strap from a quarter on, round at its end.
            let w = wide * (0.14 + 1.1 * smoothstep(0., 0.26, t)) * (1. - 0.96 * t.powi(7));
            (at(t), side, w, dyes.old.lerp(dye, (0.6 + t * 1.6).min(1.)))
        })
        .collect();
    ribbon(m, &line, d.folded.then_some(0.34))?;
    if d.floats && rng.chance(0.4) {
        // The float at its foot that carries it.
        let to = (out + Y * 0.5).normalize_or(Y);
        rib(m, [(root, 0.012), (root + to * 0.045, 0.03), (root + to * 0.1, 0.01)], dyes.gold)?;
    }
    Ok(())
}

fn holdfast(m: &mut Mesh, rng: &mut Rng, dye: Color, claws: usize) -> EngineResult<()> {
    for i in 0..claws {
        let out = radial(i as f32 * TAU / claws as f32 + rng.range([-0.2, 0.2]));
        let far = rng.range([0.36, 0.62]);
        rib(m, [(out * 0.06 + Y * 0.42, 0.075), (out * far * 0.5 + Y * 0.17, 0.06), (out * far - Y * 0.12, 0.03)], dye)?;
    }
    Ok(())
}

/// A plant that fills `height` metres of water, at one of three levels.
fn plant(seed: u64, height: f32, d: &Detail) -> EngineResult<Mesh> {
    skin::blades(grown(seed, height, d)?, height, REACH)
}

/// Its shape and colours, before the blades' picture is put on.
fn grown(seed: u64, height: f32, d: &Detail) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(0x9_1A7 ^ seed.wrapping_mul(0x9E37));
    let dyes = [
        Dyes { old: rgb(128, 94, 42), green: rgb(182, 178, 54), gold: rgb(250, 214, 70) },
        Dyes { old: rgb(120, 84, 48), green: rgb(200, 168, 52), gold: rgb(255, 204, 82) },
        Dyes { old: rgb(104, 98, 44), green: rgb(158, 180, 66), gold: rgb(226, 222, 84) },
    ];
    let dyes = &dyes[seed as usize % 3];
    let bark = dyes.old.lerp(dyes.green, 0.25);
    holdfast(&mut m, &mut rng, bark, if d.floats { 9 } else { 4 })?;
    for i in 0..4 {
        let stem = Stem::new(&mut rng, i, height);
        let mut own = Rng::new(rng.next_u64());
        let pieces = (stem.long() / d.stem_m).ceil() as usize;
        for k in 0..pieces {
            let s = |k: usize| k as f32 * stem.long() / pieces as f32;
            let thick = |s: f32| 0.068 - 0.05 * (s / stem.long());
            let (a, b) = (s(k), s(k + 1));
            let up = (a / stem.height).min(1.);
            rib(&mut m, [(stem.at(a), thick(a)), (stem.at(b), thick(b))], bark.lerp(dyes.green, 0.75 * up))?;
        }
        let mut s = 0.7 + 0.15 * i as f32;
        let mut n = i;
        while s < stem.long() - 0.1 {
            let crown = smoothstep(stem.height - 0.8, stem.height + 0.6, s);
            let mut one = Rng::new(own.next_u64());
            if n.is_multiple_of(d.each) {
                // Side by side along the stem, round it as they go.
                let a = stem.turn + n as f32 * 2.4 + one.range([-0.5, 0.5]);
                let sideways = stem.away.cross(Y) * if n / d.each % 2 == 0 { 1. } else { -1. };
                let out = (radial(a) * (1. - crown) + sideways * crown + X * 0.2).normalize_or(X);
                blade(&mut m, &mut one, d, dyes, stem.at(s), out, (s / stem.height).min(1.), crown)?;
            }
            n += 1;
            // Few near the ground, close together in the light.
            s += 0.3 - 0.13 * (s / stem.height).min(1.);
        }
    }
    Ok(m)
}

pub(super) fn levels(seed: u64, height: f32, until: [f32; 3]) -> EngineResult<Vec<LodLevel>> {
    LEVELS.iter().zip(until).map(|(d, until)| Ok(LodLevel::new(plant(seed, height, d)?, until))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It stands on its foot, fills the water but never leaves it, and the
    /// far levels cost little.
    #[test]
    fn a_giant_kelp_fills_its_water_at_every_level() {
        for (d, most) in LEVELS.iter().zip([16_000, 5_000, 1_500]) {
            let mesh = grown(2, 9., d).unwrap();
            let (lo, hi) = mesh.bounds().unwrap();
            let built = mesh.build();
            println!("{} triangles, {lo:?} to {hi:?}", built.triangle_count());
            assert!(lo.y < -0.08 && (8.4..9.).contains(&hi.y), "{lo:?} to {hi:?}");
            assert!(built.triangle_count() <= most, "{} triangles", built.triangle_count());
        }
    }
}
