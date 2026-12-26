//! The models of the open sea floor. Each is a patch about two metres wide
//! round its middle, low enough to swim over, with its foot in the sand.
use crate::{
    shallows::reef::{living, turned},
    towns::architecture::{panel, rib, sheet},
};
use engine::prelude::*;
use solvane_base::rng::Rng;
use std::f32::consts::TAU;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;

fn radial(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0., a.sin())
}

/// Sea grass: tufts of ribbons that lean with the current (+X), thick in the
/// middle and thin at the edge. From afar broad ribbons stand for a tuft.
pub(super) fn meadow(k: u64, level: usize) -> EngineResult<Mesh> {
    const TUFTS: usize = 26;
    // Fewer and broader blades from farther off.
    let (near, blades, broad) = [(true, 6, 0.), (false, 5, 0.023), (false, 2, 0.05)][level];
    let mut m = Mesh::new();
    let mut rng = Rng::new(0x6EA5 + k);
    // (The blade's own picture darkens them by half.)
    let (dark, mid, tip) = [
        (rgb(58, 104, 60), rgb(136, 196, 82), rgb(228, 242, 132)),
        (rgb(48, 104, 78), rgb(104, 188, 118), rgb(204, 246, 168)),
        (rgb(76, 106, 54), rgb(164, 194, 78), rgb(246, 236, 140)),
    ][k as usize % 3];
    for i in 0..TUFTS {
        // The golden angle spreads them evenly, the draw breaks the pattern.
        let out = ((i as f32 + rng.f32()) / TUFTS as f32).powf(0.6) * 1.02;
        let tuft = radial(i as f32 * 2.4 + rng.range([-0.4, 0.4])) * out;
        let grown = rng.range([0.72, 1.]) * (1.1 - 0.4 * out);
        let turn = rng.range([0., TAU]);
        let mut own = Rng::new(rng.next_u64());
        for j in 0..blades {
            let away = radial(turn + j as f32 * if level < 2 { 2.4 } else { 1.7 });
            let tall = own.range([0.3, 0.54]) * grown;
            let lean = X * tall * own.range([0.14, 0.4]) + away * tall * own.range([0.12, 0.5]);
            let root = tuft + away * 0.03;
            let wide = if near { own.range([0.009, 0.015]) } else { broad };
            let half = Y.cross(away) * wide;
            let bend = root + lean * 0.28 + Y * tall * 0.6;
            let end = root + lean + Y * tall * 0.97;
            let dye = mid.lerp(tip, own.range([0., 0.55]));
            // Old blades are brown.
            let dye = if own.chance(0.12) { dye.lerp(rgb(206, 160, 88), 0.7) } else { dye };
            let foot = root - Y * 0.05;
            if near {
                sheet(&mut m, [foot - half, foot + half, bend + half, bend - half], dark.lerp(dye, 0.6))?;
                panel(&mut m, [bend - half, bend + half, end], dye.lerp(tip, 0.3))?;
            } else {
                panel(&mut m, [foot - half, foot + half, end], dark.lerp(dye, 0.75))?;
            }
        }
    }
    Ok(m)
}

/// A stone the sand half covers, with pink crusts on its crown.
fn stone(m: &mut Mesh, rng: &mut Rng, at: Vec3, r: f32, h: f32) -> EngineResult<()> {
    let phase = rng.range([0., TAU]);
    let dark = rgb(66, 68, 72);
    let pale = rgb(150, 144, 126).lerp(rgb(128, 108, 118), rng.f32());
    turned(
        m,
        9,
        &[
            (r * 0.94, -0.13, dark),
            (r, h * 0.3, dark.lerp(pale, 0.5)),
            (r * 0.83, h * 0.74, pale),
            (r * 0.45, h, pale.lerp(rgb(190, 120, 140), rng.range([0., 0.6]))),
        ],
        |p, a| {
            // Broken, not moulded: the faces turn at uneven corners.
            let k = 1. + 0.17 * (a * 3. + phase).cos() + 0.09 * (a * 5. - phase).sin();
            at + Vec3::new(p.x * k, p.y + p.x * 0.14 * (phase.cos()), p.z * k * 0.84)
        },
    )
}

/// A dome of brain coral, its folds running over it.
fn dome(m: &mut Mesh, rng: &mut Rng, at: Vec3, r: f32, dye: Color) -> EngineResult<()> {
    let phase = rng.range([0., TAU]);
    let deep = dye.lerp(rgb(40, 24, 34), 0.62);
    let ring = |t: f32, c: Color| {
        let (s, c1) = (t * TAU * 0.25).sin_cos();
        (r * c1, r * 0.78 * s, c)
    };
    turned(
        m,
        22,
        &[
            (r * 0.8, -0.06, deep),
            ring(0.08, deep),
            ring(0.26, dye),
            ring(0.38, deep.lerp(dye, 0.4)),
            ring(0.52, dye),
            ring(0.64, deep.lerp(dye, 0.45)),
            ring(0.78, dye),
            ring(0.93, dye.lerp(Color::WHITE, 0.16)),
        ],
        |p, a| {
            let fold = 1. + 0.045 * (a * 9. + p.y * 19. + phase).sin() + 0.05 * (a * 2. - phase).cos();
            at + Vec3::new(p.x * fold, p.y, p.z * fold)
        },
    )
}

/// A barrel or a chimney of sponge with a dark throat.
fn sponge(m: &mut Mesh, at: Vec3, lean: Vec3, r: f32, h: f32, dye: Color) -> EngineResult<()> {
    let lip = dye.lerp(rgb(255, 240, 200), 0.4);
    let throat = dye.lerp(rgb(20, 12, 20), 0.82);
    turned(
        m,
        9,
        &[
            (r * 0.62, -0.06, dye.lerp(throat, 0.5)),
            (r * 0.95, h * 0.42, dye),
            (r, h * 0.84, dye),
            (r * 0.84, h, lip),
            (r * 0.58, h * 0.97, lip),
            (r * 0.44, h * 0.62, throat),
        ],
        |p, a| {
            let rib = 1. + 0.07 * (a * 4.).sin();
            at + Vec3::new(p.x * rib, p.y, p.z * rib) + lean * p.y.max(0.) * (0.5 + p.y)
        },
    )
}

/// Antlers of branching coral, each fork paler to its tip.
fn antlers(m: &mut Mesh, rng: &mut Rng, at: Vec3, arms: u32, h: f32, dye: Color) -> EngineResult<()> {
    let pale = dye.lerp(rgb(255, 242, 220), 0.62);
    let phase = rng.range([0., TAU]);
    for i in 0..arms {
        let out = radial(phase + i as f32 * TAU / arms as f32 + rng.range([-0.2, 0.2]));
        let lean = rng.range([0.35, 0.95]);
        let elbow = at + out * h * 0.3 * lean + Y * h * 0.42;
        let end = at + out * h * 0.78 * lean + Y * h * rng.range([0.8, 1.05]);
        rib(m, [(at - Y * 0.04, 0.034), (elbow, 0.026), (end, 0.011)], dye)?;
        for side in [-1., 1.] {
            let way = (out + Y.cross(out) * side * 0.9 + Y * 0.8).normalize() * h * rng.range([0.26, 0.4]);
            let from = elbow.lerp(end, rng.range([0.05, 0.5]));
            rib(m, [(from, 0.02), (from + way, 0.009)], pale)?;
        }
    }
    Ok(())
}

/// A sea fan: a flat lattice of fine branches in one plane, across the
/// current.
fn lace(m: &mut Mesh, rng: &mut Rng, at: Vec3, h: f32, dye: Color) -> EngineResult<()> {
    let plane = radial(TAU * 0.25 + rng.range([-0.3, 0.3]));
    let pale = dye.lerp(rgb(255, 214, 196), 0.4);
    let knot = at + Y * h * 0.2;
    rib(m, [(at - Y * 0.05, 0.026), (knot, 0.018)], dye)?;
    let tip = |t: f32| {
        let a = t * 1.25;
        knot + (plane * a.sin() + Y * a.cos()) * h * (0.8 - 0.1 * t.abs()) + X * 0.05 * (t * 5.).sin()
    };
    for i in -4..=4 {
        let end = tip(i as f32 / 4.);
        let mid = knot.lerp(end, 0.55) + plane * i as f32 * 0.008;
        rib(m, [(knot, 0.013), (mid, 0.009), (end, 0.004)], dye)?;
        if i < 4 {
            // The bars between the branches, two steps out.
            let next = tip((i + 1) as f32 / 4.);
            for (a, b) in [(0.5, 0.64), (0.78, 0.9)] {
                rib(m, [(knot.lerp(end, a), 0.006), (knot.lerp(next, b), 0.004)], pale)?;
            }
        }
    }
    Ok(())
}

/// Coral heads on a stone: five small gardens, each led by another growth.
pub(super) fn head(k: u64) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(0x4EAD + k * 31);
    let top = rng.range([0.15, 0.24]);
    stone(&mut m, &mut rng, Vec3::ZERO, bearing_m(k), top)?;
    let beside = radial(k as f32 * 1.7) * 0.42;
    stone(&mut m, &mut rng, beside, 0.17, 0.09)?;
    let mut grown = Mesh::new();
    let g = &mut grown;
    match k % 5 {
        0 => {
            dome(g, &mut rng, Y * top * 0.6, 0.25, rgb(206, 158, 62))?;
            dome(g, &mut rng, beside * 1.05 + Y * 0.02, 0.14, rgb(168, 118, 78))?;
            sponge(g, -beside * 0.8, X * 0.1, 0.05, 0.24, rgb(214, 92, 128))?;
        }
        1 => {
            for i in 0..5 {
                let out = radial(i as f32 * 1.35) * (0.07 + 0.035 * i as f32);
                let h = rng.range([0.24, 0.5]);
                sponge(g, out + Y * top * 0.5, out, 0.058, h, rgb(232, 178, 52))?;
            }
            dome(g, &mut rng, beside, 0.13, rgb(150, 74, 118))?;
        }
        2 => {
            antlers(g, &mut rng, Y * top * 0.8, 8, 0.42, rgb(214, 134, 78))?;
            dome(g, &mut rng, beside * 0.95, 0.12, rgb(126, 156, 84))?;
        }
        3 => {
            lace(g, &mut rng, Y * top * 0.9, 0.74, rgb(192, 62, 110))?;
            lace(g, &mut rng, beside * 0.8 + Y * 0.06, 0.42, rgb(150, 66, 158))?;
            sponge(g, -beside * 0.7, X * 0.1, 0.07, 0.2, rgb(238, 128, 58))?;
        }
        _ => {
            antlers(g, &mut rng, Y * top * 0.8, 6, 0.36, rgb(172, 92, 176))?;
            sponge(g, beside * 0.9 + Y * 0.05, X * 0.16, 0.11, 0.3, rgb(140, 66, 138))?;
            sponge(g, beside * 0.5 + radial(4.) * 0.1, -X * 0.1, 0.06, 0.24, rgb(140, 66, 138))?;
        }
    }
    living(&mut grown);
    m.append_translated(&grown, Vec3::ZERO)?;
    Ok(m)
}

/// How wide the bearing stone of a head is.
fn bearing_m(k: u64) -> f32 {
    [0.36, 0.3, 0.34, 0.27, 0.32][k as usize % 5]
}

/// Growth of the dim water: forking whips and tube sponges, pale so that the
/// last light finds them.
pub(super) fn whips(k: u64) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(0x3B1F + k);
    stone(&mut m, &mut rng, Vec3::ZERO, 0.3, 0.15)?;
    let mut g = Mesh::new();
    if k % 3 == 2 {
        for i in 0..6 {
            let out = radial(i as f32 * 2.4) * rng.range([0.08, 0.2]);
            let dye = rgb(222, 158, 40).lerp(rgb(236, 196, 92), rng.f32());
            sponge(&mut g, out + Y * 0.04, out * 1.8, rng.range([0.045, 0.07]), rng.range([0.24, 0.6]), dye)?;
        }
    } else {
        let dye = [rgb(226, 104, 58), rgb(186, 134, 214)][k as usize % 3];
        for i in 0..7 {
            let out = radial(i as f32 * 2.4);
            let foot = out * rng.range([0.02, 0.1]) + Y * 0.02;
            let (h, wide) = (rng.range([0.45, 0.9]), rng.range([0.6, 1.]));
            let curl = radial(rng.range([0., TAU])) * rng.range([0.06, 0.12]);
            let spread = rng.range([0.16, 0.42]);
            // Out from the stone first and then up, like the arms of a
            // candlestick, the tip bent over by the current.
            let at = |t: f32| {
                let away = out * spread * (1. - (1. - t).powi(3)) + X * 0.2 * t.powi(3);
                foot + (away + curl * (t * 5.).sin() + Y * (0.45 * t + 0.55 * t * t)) * h
            };
            let thick = |t: f32| 0.012 * wide * (1. - 0.72 * t);
            rib(&mut g, [0., 0.2, 0.4, 0.6, 0.8, 1.].map(|t| (at(t), thick(t))), dye)?;
            // Side whips part low and run up beside it, paler at their ends.
            for (n, from) in [0.22, 0.42].into_iter().enumerate() {
                let way = radial(i as f32 * 2.4 + if n == 0 { 1.3 } else { -1.5 }) * 0.17;
                let twig = |t: f32| at(from + (0.9 - from) * t) + way * h * (t * 2.4).min(1.) * (1. + t) * 0.6;
                let path = [0., 0.25, 0.6, 1.].map(|t| (twig(t), thick(from) * (0.75 - 0.5 * t)));
                rib(&mut g, path, dye.lerp(Color::WHITE, 0.12))?;
            }
        }
    }
    living(&mut g);
    m.append_translated(&g, Vec3::ZERO)?;
    Ok(m)
}

fn star(m: &mut Mesh, at: Vec3, turn: f32, r: f32, dye: Color) -> EngineResult<()> {
    let edge = dye.lerp(rgb(70, 26, 34), 0.45);
    turned(
        m,
        20,
        &[(r, -0.012, edge), (r * 0.86, r * 0.1, dye), (r * 0.28, r * 0.24, dye.lerp(Color::WHITE, 0.22))],
        |p, a| {
            let arm = 0.27 + 0.73 * (0.5 + 0.5 * (5. * (a - turn)).cos()).powi(3);
            at + Vec3::new(p.x * arm, p.y, p.z * arm)
        },
    )
}

/// A ball of long spines, black, with a violet sheen at the root.
fn urchin(m: &mut Mesh, rng: &mut Rng, at: Vec3, r: f32) -> EngineResult<()> {
    let ink = rgb(28, 20, 36);
    let mid = at + Y * r * 0.4;
    // A knob of three rings is ball enough: only the spines show.
    let knob = rgb(52, 30, 62);
    turned(m, 8, &[(r * 0.2, -r * 0.34, knob), (r * 0.36, 0., knob), (r * 0.2, r * 0.3, knob)], |p, _| mid + p)?;
    for i in 0..30 {
        // Evenly over the upper two thirds of the ball.
        let y = 1. - (i as f32 + 0.5) / 30. * 1.3;
        let a = i as f32 * 2.4;
        let way = radial(a) * (1. - y * y).max(0.).sqrt() + Y * y;
        let root = mid + way * r * 0.3;
        let half = way.any_orthonormal_vector() * r * 0.035;
        let end = mid + way * r * rng.range([0.85, 1.25]);
        panel(m, [root - half, root + half, end], ink)?;
        let half = way.cross(half);
        panel(m, [root - half, root + half, end], ink)?;
    }
    Ok(())
}

/// What crawls on the sand: stars, urchins and a sea cucumber.
pub(super) fn crawlers(k: u64) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(0xC4A1 + k * 7);
    let dyes = [rgb(226, 96, 44), rgb(206, 62, 72), rgb(232, 168, 84), rgb(96, 120, 196)];
    for i in 0..2 + k % 2 {
        let at = radial(i as f32 * 2.2 + k as f32) * rng.range([0.15, 0.6]);
        star(&mut m, at, rng.range([0., TAU]), rng.range([0.09, 0.15]), dyes[(i + k) as usize % 4])?;
    }
    if k != 1 {
        for i in 0..2 {
            let at = radial(4.1 + i as f32 * 0.9 + k as f32) * (0.4 + 0.14 * i as f32);
            urchin(&mut m, &mut rng, at, 0.13 - 0.03 * i as f32)?;
        }
    } else {
        let way = radial(0.7) * 0.14;
        let from = radial(3.) * 0.4 + Y * 0.022;
        let skin = rgb(92, 58, 42);
        rib(&mut m, [(from - way, 0.018), (from, 0.042), (from + way * 0.8 + X * 0.03, 0.038), (from + way * 1.5 + X * 0.07, 0.014)], skin)?;
    }
    m.set_surface_material(SurfaceMaterial { roughness: 0.62, ..SurfaceMaterial::DEFAULT.with_variation(29., 11.) });
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_of_floor_stays_low_rooted_and_cheap() {
        for k in 0..5 {
            for (name, mesh, wide, tall, most) in [
                ("meadow", meadow(k, true).unwrap(), 1.6, 0.6, 940),
                ("far meadow", meadow(k, false).unwrap(), 1.6, 0.6, 110),
                ("head", head(k).unwrap(), 0.95, 1.05, 1500),
                ("whips", whips(k).unwrap(), 1.05, 0.95, 1100),
                ("crawlers", crawlers(k).unwrap(), 0.95, 0.25, 700),
            ] {
                let (lo, hi) = mesh.bounds().unwrap();
                let built = mesh.build();
                assert!(lo.y < -0.004 && hi.y < tall, "{name} {k}: {lo:?} to {hi:?}");
                assert!(built.positions.iter().all(|p| p.x.hypot(p.z) < wide), "{name} {k}: {lo:?} {hi:?}");
                assert!(built.triangle_count() <= most, "{name} {k}: {} triangles", built.triangle_count());
            }
        }
    }
}
