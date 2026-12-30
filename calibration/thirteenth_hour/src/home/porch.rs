//! Where the passage ends in the room: a bower of brass trellis with ivy on
//! it, open to the front. It has no glass, so whoever comes in sees all of
//! the room at once.
use super::kit::{bar, chance, ivy_leaf, shade, wire, Kit};
use super::shell::quad;
use super::windows::{ground_by, hull};
use super::{brass, Light, Made};
use crate::room::{HALF, LEVEL, PASSAGE, PORCH, ROUND};
use engine::prelude::*;
use std::f32::consts::PI;

/// Between two bars of the trellis.
const MESH_M: f32 = 0.46;

/// Where the ground's curve stands `h` over the floor of the porch.
fn back(h: f32) -> f32 {
    LEVEL + (ROUND * ROUND - (ROUND - h) * (ROUND - h)).max(0.).sqrt()
}

/// A place in the porch: across, over its floor, along.
fn v(x: f32, h: f32, z: f32) -> Vec3 {
    Vec3::new(x, HALF - h, z)
}

/// The barrel over it: 0 at one side, 1 at the other.
fn arch(t: f32) -> Vec2 {
    let (s, c) = (PI * t).sin_cos();
    Vec2::new(PASSAGE * c, PORCH + 0.9 * s)
}

pub(super) fn build(kit: &mut Kit, made: &mut Made) -> EngineResult<()> {
    for s in [-1f32, 1.] {
        let x = s * PASSAGE;
        let foot: Vec<_> = (0..=10)
            .map(|i| {
                let h = PORCH * i as f32 / 10.;
                v(x, h, back(h))
            })
            .collect();
        wire(&mut kit.gilt, &foot, 0.05, brass())?;
        // The posts of its front, turned, each with a lamp.
        bar(
            &mut kit.gilt,
            &[
                (v(x, 0., LEVEL), 0.13), (v(x, 0.12, LEVEL), 0.12), (v(x, 0.2, LEVEL), 0.06),
                (v(x, 1.5, LEVEL), 0.05), (v(x, 1.56, LEVEL), 0.09), (v(x, 1.62, LEVEL), 0.05),
                (v(x, PORCH - 0.12, LEVEL), 0.06), (v(x, PORCH, LEVEL), 0.12),
            ],
            10,
            brass(),
        )?;
        let lamp = v(x, PORCH + 0.24, LEVEL);
        kit.glow.append_translated(&Shape::ball(lamp, 0.15, rgb(230, 142, 62))?, Vec3::ZERO)?;
        made.lights.push(Light { at: lamp + Vec3::new(0., -0.3, -0.3), bright: 7., reach: 6., color: rgb(255, 206, 140) });
        wire(&mut kit.gilt, &[v(x, PORCH, LEVEL), v(x, PORCH, back(PORCH))], 0.045, brass())?;
        trellis(kit, x)?;
        ivy(kit, x)?;
    }
    for i in [2, 4, 6, 8, 10] {
        let a = arch(i as f32 / 12.);
        wire(&mut kit.gilt, &[v(a.x, a.y, LEVEL), v(a.x, a.y, back(a.y))], 0.016, brass())?;
    }
    for (k, z) in [LEVEL, LEVEL + 1.55, LEVEL + 3.1, back(PORCH)].into_iter().enumerate() {
        let hoop: Vec<_> = (0..=24).map(|i| arch(i as f32 / 24.)).map(|p| v(p.x, p.y, z)).collect();
        wire(&mut kit.gilt, &hoop, if k == 0 { 0.055 } else { 0.022 }, brass())?;
    }
    Ok(())
}

/// Crossed bars from the floor's curve to the front: nobody steps off sideways.
fn trellis(kit: &mut Kit, x: f32) -> EngineResult<()> {
    let deep = back(PORCH) - LEVEL;
    let inside = |h: f32, z: f32| (0. ..=PORCH).contains(&h) && z >= LEVEL && z <= back(h);
    for lean in [-1f32, 1.] {
        // Two layers, a bar's width apart, so that no two lie in one plane.
        let x = x + lean * 0.012;
        let from = ((-PORCH - deep) / MESH_M) as i32;
        for k in from..=-from {
            let off = k as f32 * MESH_M * std::f32::consts::SQRT_2;
            let line: Vec<_> = (0..=120)
                .map(|i| {
                    let h = PORCH * i as f32 / 120.;
                    (h, LEVEL + off + lean * h)
                })
                .filter(|&(h, z)| inside(h, z))
                .collect();
            let (Some(a), Some(b)) = (line.first(), line.last()) else { continue };
            if (b.0 - a.0) > 0.15 {
                wire(&mut kit.gilt, &[v(x, a.0, a.1), v(x, b.0, b.1)], 0.011, brass())?;
            }
        }
    }
    Ok(())
}

/// Ivy that came over from the garden: it climbs the front post and runs
/// along the top, and thins out from there.
fn ivy(kit: &mut Kit, x: f32) -> EngineResult<()> {
    let salt = if x > 0. { 9000 } else { 0 };
    let roll = |i: u32| chance(salt + i);
    let vine = rgb(92, 70, 44);
    let mut leaf = |i: u32, p: Vec3, out: Vec3| {
        let turn = roll(i * 7 + 3) * 6.3;
        let a = out.any_orthonormal_vector();
        let way = (a * turn.cos() + out.cross(a) * turn.sin() + out * 0.35).normalize();
        let green = shade([(52, 84, 38), (70, 104, 46), (38, 66, 34)][i as usize % 3], salt + i, 0.4);
        ivy_leaf(&mut kit.fine, p + out * 0.05, way, out, 0.1 + 0.09 * roll(i * 7 + 5), green)
    };
    let mut n = 0;
    for stem in 0..5u32 {
        // Up the post in turns, then along the top toward the wall.
        let high = PORCH * (0.62 + 0.1 * stem as f32).min(1.);
        let at = |t: f32| {
            let wind = t * 17. + stem as f32 * 1.3;
            if t < 0.5 {
                v(x + 0.09 * wind.cos(), high * t * 2., LEVEL + 0.09 * wind.sin())
            } else {
                let along = (t - 0.5) * 2. * (back(PORCH) - LEVEL) * (0.4 + 0.15 * stem as f32);
                v(x + 0.05 * wind.cos(), high + (PORCH - high) * (t - 0.5) * 2. - 0.12 * (wind * 0.6).sin().abs(), LEVEL + along)
            }
        };
        let line: Vec<_> = (0..=60).map(|i| at(i as f32 / 60.)).collect();
        for part in line.chunks(20) {
            if part.len() > 1 {
                wire(&mut kit.wood, part, 0.011, vine)?;
            }
        }
        for i in 0..70u32 {
            n += 1;
            let t = roll(stem * 100 + i + 40);
            let out = Vec3::new(roll(n * 11) - 0.5, roll(n * 13) - 0.5, roll(n * 17) - 0.5).normalize_or(Vec3::X);
            leaf(n, at(t), out)?;
        }
    }
    Ok(())
}

/// The wall's thickness round the porch's opening.
pub(super) fn jambs(m: &mut Mesh) -> EngineResult<()> {
    let spot = |x: f32, h: f32| {
        let (p, _) = ground_by(Vec3::new(x, HALF - h, back(h)));
        [p, hull(p).0]
    };
    let wood = rgb(150, 104, 78);
    for i in 0..10 {
        let (a, b) = (PORCH * i as f32 / 10., PORCH * (i as f32 + 1.) / 10.);
        for s in [-1f32, 1.] {
            let ([p, q], [r, t]) = (spot(s * PASSAGE, a), spot(s * PASSAGE, b));
            let face = if s > 0. { [p, r, t, q] } else { [p, q, t, r] };
            quad(m, face, wood, false)?;
        }
    }
    for i in 0..4 {
        let x = |i: usize| PASSAGE * (i as f32 / 2. - 1.);
        let ([p, q], [r, t]) = (spot(x(i), PORCH), spot(x(i + 1), PORCH));
        quad(m, [p, r, t, q], wood, false)?;
    }
    Ok(())
}
