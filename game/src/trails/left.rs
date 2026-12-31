//! What is left along a trail and at its end, as meshes: a stretch of prints, the things beside
//! it, disturbed earth and the hole that is there once somebody has dug.
use crate::dungeon::landmarks::forms::dimmed;
use crate::dungeon::landmarks::hewn::{block, stone_of, SPLIT};
use crate::prints::Ground;
use engine::prelude::*;
use solvane_areas::life::trails::{Print, Sign};
use solvane_areas::noise::Rng;
use std::f32::consts::TAU;

/// What feet press down to: earth, or snow over earth.
const EARTH: [u8; 3] = [74, 60, 45];
const SNOW: [u8; 3] = [150, 164, 186];

/// What one stretch of a trail is made from.
pub(super) struct Stretch {
    /// Its way, and what share of the whole trail lies behind its first and last point.
    pub way: Vec<Vec2>,
    pub share: [f32; 2],
    pub prints: Vec<Print>,
    pub sign: Option<Sign>,
    pub walkers: u32,
    /// How big whoever went is beside a wolf or a man (1).
    pub size: f32,
    pub age: f32,
    pub snow: bool,
    /// Rain has taken the prints: only what lies beside is left.
    pub washed: bool,
    pub seed: u64,
}

/// A stretch as it is drawn: its mesh, where that stands, and where its sign is.
pub(super) struct Laid {
    pub mesh: Option<PreparedMesh>,
    pub at: Vec3,
    pub sign: Option<Vec3>,
}

/// How far apart the feet of a kind come down along the way and to its sides
/// (m, for the size 1), and how large its print is beside the shape's own.
fn gait(print: Print) -> Option<[f32; 3]> {
    match print {
        Print::Paw => Some([0.42, 0.1, 2.9]),
        Print::Claw => Some([0.5, 0.09, 3.0]),
        Print::Hoof => Some([0.46, 0.1, 2.4]),
        Print::Boot => Some([0.7, 0.13, 1.12]),
        Print::Drag | Print::Slither => None,
    }
}

impl Stretch {
    /// Work for a thread beside the frame. `height` is the ground as it is drawn.
    pub fn lay(&self, height: &dyn Fn(f32, f32) -> f32) -> EngineResult<Laid> {
        let from = self.way[0];
        let at = Vec3::new(from.x, height(from.x, from.y), from.y);
        let near = |x: f32, z: f32| height(from.x + x, from.y + z) - at.y;
        let ground = Ground(&near);
        let mut m = Mesh::new();
        let mut rng = Rng::new(self.seed);
        if !self.washed {
            for walker in 0..self.walkers.min(4) {
                self.walk(&mut m, &ground, walker, &mut rng)?;
            }
        }
        let sign = match self.sign {
            Some(sign) => {
                let (p, along) = self.point(rng.range([0.2, 0.8]) * self.long());
                let side = Vec2::new(-along.y, along.x) * if rng.f32() < 0.5 { 1. } else { -1. };
                let p = p + side * if matches!(sign, Sign::Dung | Sign::Blood) { 0.12 } else { 0.7 };
                leave(&mut m, &ground, sign, p, &mut rng)?;
                Some(at + Vec3::new(p.x, near(p.x, p.y), p.y))
            }
            None => None,
        };
        m.smooth_normals(60.);
        Ok(Laid { mesh: (m.face_count() > 0).then(|| m.prepare()), at, sign })
    }

    fn long(&self) -> f32 {
        self.way.windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    /// The point `s` metres along, from the first, and the way it goes there.
    fn point(&self, s: f32) -> (Vec2, Vec2) {
        let mut left = s;
        for w in self.way.windows(2) {
            let d = w[0].distance(w[1]);
            if left <= d {
                return (w[0].lerp(w[1], left / d) - self.way[0], (w[1] - w[0]) / d);
            }
            left -= d;
        }
        let [.., a, b] = self.way[..] else { return (Vec2::ZERO, Vec2::Y) };
        (b - self.way[0], (b - a).normalize())
    }

    fn walk(&self, m: &mut Mesh, ground: &Ground, walker: u32, rng: &mut Rng) -> EngineResult<()> {
        let press = if self.snow { SNOW } else { EARTH };
        // It dries, and wind goes over it.
        let press = rgb(press[0], press[1], press[2]).lerp(rgb(122, 106, 84), if self.snow { 0. } else { 0.55 * self.age });
        let long = self.long();
        let lane = (walker as f32 - (self.walkers.min(4) - 1) as f32 * 0.5) * 0.62;
        let (swing, off) = (rng.range([0.05, 0.16]), rng.range([0., TAU]));
        // (Each stretch starts and ends in its lane, so the next one goes on from there.)
        let place = |s: f32| {
            let (p, along) = self.point(s);
            let side = Vec2::new(-along.y, along.x);
            (p + side * (lane + swing * (s * 0.5 + off).sin()), along)
        };
        for &print in &self.prints {
            let Some([stride, apart, size]) = gait(print) else {
                if walker == 0 {
                    self.trail_of(m, ground, print, press, rng)?;
                }
                continue;
            };
            let (stride, apart) = (stride * self.size, apart * self.size);
            let mut s = rng.range([0., stride]);
            let mut left = 1.;
            while s < long {
                // Clearer towards the end, and less of it the older it is.
                let share = self.share[0] + (self.share[1] - self.share[0]) * s / long;
                if rng.f32() < 0.5 + 0.5 * share - 0.3 * self.age {
                    let (p, along) = place(s);
                    let c = p + Vec2::new(-along.y, along.x) * left * apart;
                    let turned = Vec2::from_angle(left * 0.1 + rng.range([-0.1, 0.1])).rotate(along);
                    let shade = dimmed(press, rng.range([0.8, 1.1]));
                    let size = size * self.size;
                    match print {
                        Print::Paw => ground.paw(m, c, turned, size, shade)?,
                        Print::Claw => ground.claw(m, c, turned, size, shade)?,
                        Print::Hoof => ground.hoof(m, c, turned, size, shade)?,
                        _ => ground.sole(m, c, turned, size, shade)?,
                    }
                }
                left = -left;
                s += stride * rng.range([0.9, 1.1]);
            }
        }
        Ok(())
    }

    /// The scrapes of what was dragged, or of what has no legs: many short ones side by side, with
    /// the turf between them.
    fn trail_of(&self, m: &mut Mesh, ground: &Ground, print: Print, press: Color, rng: &mut Rng) -> EngineResult<()> {
        const STEP_M: f32 = 0.16;
        let long = self.long();
        let creeps = print == Print::Slither;
        let (lanes, half) = if creeps { (4, 0.075 * self.size) } else { (8, 0.23) };
        for lane in 0..lanes {
            let off = (lane as f32 / (lanes - 1) as f32 * 2. - 1.) * half;
            let mut s = rng.range([0., 0.8]);
            while s < long {
                let to = (s + if creeps { rng.range([0.7, 2.]) } else { rng.range([0.25, 1.3]) }).min(long);
                let steps = ((to - s) / STEP_M).ceil().max(1.) as usize;
                let own = off + rng.range([-0.03, 0.03]);
                let way: Vec<Vec2> = (0..=steps)
                    .map(|i| {
                        let s = s + (to - s) * i as f32 / steps as f32;
                        let (p, along) = self.point(s);
                        let bend = if creeps { 0.24 * self.size * (s * 3.2 / self.size).sin() } else { 0.05 * (s * 1.7).sin() };
                        p + Vec2::new(-along.y, along.x) * (own + bend + rng.range([-0.008, 0.008]))
                    })
                    .collect();
                let wide = if creeps { rng.range([0.018, 0.034]) * self.size } else { rng.range([0.008, 0.032]) };
                ground.scrape(m, &way, wide, dimmed(press, rng.range([0.8, 1.35])))?;
                s = to + if creeps { rng.range([0.03, 0.25]) } else { rng.range([0.1, 0.9]) + 0.5 * self.age };
            }
        }
        // Crumbs of earth thrown up beside it.
        for _ in 0..(long * if creeps { 2. } else { 5. }) as usize {
            let (p, along) = self.point(rng.range([0., long]));
            let c = p + Vec2::new(-along.y, along.x) * rng.range([-1.5, 1.5]) * half;
            ground.drop(m, c, rng.range([0.008, 0.022]), dimmed(press, rng.range([0.9, 1.5])))?;
        }
        Ok(())
    }
}

/// A thing somebody left behind, at `p`.
fn leave(m: &mut Mesh, ground: &Ground, sign: Sign, p: Vec2, rng: &mut Rng) -> EngineResult<()> {
    let foot = Vec3::new(p.x, (ground.0)(p.x, p.y), p.y);
    match sign {
        Sign::Blood => {
            for _ in 0..9 {
                let c = p + Vec2::from_angle(rng.range([0., TAU])) * 0.45 * rng.f32().powi(2);
                ground.drop(m, c, rng.range([0.008, 0.034]), rgb(112, 18, 14))?;
            }
            Ok(())
        }
        Sign::Dung => {
            for i in 0..6 {
                let out = Vec2::from_angle(i as f32 * 1.13 + rng.f32()) * if i == 0 { 0. } else { 0.06 };
                let up = if i == 0 { 0.05 } else { 0.022 };
                let c = foot + Vec3::new(out.x, up, out.y);
                let shade = dimmed(rgb(72, 54, 34), rng.range([0.75, 1.1]));
                m.append_translated(&Shape::ball(c, rng.range([0.03, 0.042]), shade)?, Vec3::ZERO)?;
            }
            Ok(())
        }
        Sign::Twig => {
            // Bent over in the direction of whoever pushed by, white where it broke.
            let bark = rgb(92, 74, 56);
            let lean = Vec3::new(rng.range([-1., 1.]), 0., rng.range([-1., 1.])).normalize_or(Vec3::X);
            let knee = foot + Vec3::Y * 0.42 - lean * 0.05;
            stick(m, foot - Vec3::Y * 0.1, knee, 0.008, bark)?;
            let tip = knee + lean * 0.36 - Vec3::Y * 0.24;
            stick(m, knee, tip, 0.006, bark)?;
            stick(m, knee - Vec3::Y * 0.015, knee + lean * 0.03 + Vec3::Y * 0.03, 0.0085, rgb(222, 198, 150))?;
            // Its side shoots, with a few leaves that have wilted.
            for k in 0..7 {
                let (a, b) = if k < 4 { (knee, tip) } else { (foot, knee) };
                let from = a.lerp(b, rng.range([0.25, 0.95]));
                let out = Vec2::from_angle(rng.range([0., TAU])) * rng.range([0.07, 0.16]);
                let to = from + Vec3::new(out.x, if k < 4 { -0.05 } else { 0.09 }, out.y);
                stick(m, from, to, 0.0035, bark)?;
                let leaf = dimmed(rgb(126, 118, 58), rng.range([0.7, 1.1]));
                m.append_translated(&Shape::cylinder(to, (to - from).normalize_or(Vec3::Y).any_orthonormal_vector(), 0.02, 0.002, 6, leaf)?, Vec3::ZERO)?;
            }
            Ok(())
        }
        Sign::Hair => {
            let brown = rgb(84, 68, 52);
            let top = foot + Vec3::new(0.08, 0.62, 0.05);
            stick(m, foot - Vec3::Y * 0.1, top, 0.012, brown)?;
            for k in 0..4 {
                let from = foot.lerp(top, 0.4 + 0.16 * k as f32);
                let out = Vec2::from_angle(k as f32 * 2.3) * 0.2;
                stick(m, from, from + Vec3::new(out.x, 0.13, out.y), 0.007, brown)?;
            }
            // The tuft it tore out, hanging where the twigs fork.
            let tuft = foot.lerp(top, 0.72);
            for _ in 0..22 {
                let way = Vec3::new(rng.range([-1., 1.]), rng.range([-1.7, -0.2]), rng.range([-1., 1.])).normalize();
                stick(m, tuft, tuft + way * rng.range([0.05, 0.12]), 0.0022, dimmed(rgb(150, 132, 108), rng.range([0.6, 1.2])))?;
            }
            Ok(())
        }
    }
}

fn stick(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, color: Color) -> EngineResult<()> {
    m.append_translated(&Shape::cylinder((a + b) * 0.5, (b - a).normalize(), r, a.distance(b), 5, color)?, Vec3::ZERO)
}

/// Earth that was turned over not long ago, for everybody to see; or, `open`, the hole somebody
/// has dug there. In metres from the ground at its middle.
pub(super) fn earth(height: &dyn Fn(f32, f32) -> f32, open: bool, seed: u64) -> EngineResult<PreparedMesh> {
    let ground = Ground(height);
    let mut rng = Rng::new(seed);
    let mut m = Mesh::new();
    let dark = rgb(126, 108, 90);
    if open {
        ground.drop(&mut m, Vec2::ZERO, 0.62, rgb(66, 54, 44))?;
    }
    let (many, wide) = if open { (110, 1.25) } else { (120, 0.95) };
    for i in 0..many {
        let turn = rng.range([0., TAU]);
        // A low heap; round a hole a rim that is higher where the digger threw it.
        let out = if open { rng.range([0.6, 1.]) } else { rng.f32().sqrt() } * wide;
        let high = if open { 0.13 * (1.3 + turn.cos()) } else { 0.2 } * (1. - (if open { (out / wide - 0.8).abs() * 4. } else { out / wide }).powi(2)).max(0.);
        let p = Vec2::from_angle(turn) * out;
        let big = rng.range([0.05, 0.12]) + if i % 9 == 0 { 0.05 } else { 0. };
        let half = Vec3::new(big * 1.2, big * rng.range([0.5, 0.75]), big);
        let c = Vec3::new(p.x, height(p.x, p.y) + high * rng.range([0.7, 1.]) + half.y * 0.1, p.y);
        let lean = Quat::from_rotation_y(rng.range([0., TAU])) * Quat::from_rotation_x(rng.range([-0.4, 0.4])) * Quat::from_rotation_z(rng.range([-0.4, 0.4]));
        let shade = dimmed(dark, rng.range([0.72, 1.12]));
        block(&mut m, c, [Vec3::X, Vec3::Y, Vec3::Z].map(|a| lean * a), half, shade, SPLIT, &mut rng)?;
    }
    stone_of("trodden_earth", 0.8, &mut m)?;
    Ok(m.prepare())
}
