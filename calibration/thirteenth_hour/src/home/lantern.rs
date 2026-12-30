//! The body of the room as one sees it from outside: a lantern of glass and
//! brass that hangs between the other houses. The panes are lit from behind
//! and show nothing: her floors lie right behind them.
use super::kit::{gilding, knob, shade, wire, Kit};
use super::shell::{quad, vines};
use super::windows::{ground_by, hull, Window, THICK};
use super::{at, brass, Made, Make};
use crate::room::{Side, ROOM, HALF, LEVEL, PASSAGE};
use engine::prelude::*;
use std::f32::consts::TAU;

/// Half the width of a lancet.
const WIDE: f32 = 0.6;

/// Rows of pointed lights round the body, wherever no window is.
fn lancets(panes: &mut Mesh, kit: &mut Kit, windows: &[Window]) -> EngineResult<()> {
    let point = WIDE * 3f32.sqrt();
    for (k, side) in [Side::EAST, Side::WEST, Side::NORTH, Side::SOUTH].into_iter().enumerate() {
        for column in -4..=4 {
            for (row, foot, high) in [(0u32, -6.7f32, 5.0f32), (1, 0.55, 4.9)] {
                let mid = column as f32 * 1.6;
                let half = |h: f32| if h <= high { WIDE } else { (4. * WIDE * WIDE - (h - high).powi(2)).max(0.).sqrt() - WIDE };
                let spot = |x: f32, h: f32, off: f32| {
                    let (p, out) = hull(ROOM.at(side, mid + x, foot + h).0);
                    (p + out * off, out)
                };
                let tip = high + point;
                let free = [0., 0.5, 1.].into_iter().flat_map(|t| [-WIDE, WIDE].map(|x| ROOM.at(side, mid + x, foot + tip * t).0)).all(|p| {
                    let passage = p.z > 0. && p.x.abs() < PASSAGE + 0.6 && p.y > HALF - 5.2;
                    !passage && windows.iter().all(|w| w.mid.distance(p) > w.r + 0.35)
                });
                if !free {
                    continue;
                }
                let seed = (k * 64) as u32 + row * 32 + (column + 8) as u32;
                const ROWS: usize = 14;
                let level = |j: usize| tip * j as f32 / ROWS as f32;
                for j in 0..ROWS {
                    for [a, b] in [[-1f32, 0.], [0., 1.]] {
                        let mut ids = vec![];
                        for (s, h) in [(a, level(j)), (a, level(j + 1)), (b, level(j + 1)), (b, level(j))] {
                            let (p, out) = spot(s * half(h).max(0.004), h, 0.03);
                            let id = panes.add_point(p)?;
                            panes.set_point_normal(id, out)?;
                            // Honey low down, rose toward the point.
                            let t = h / tip;
                            let c = |low: f32, top: f32| (low + (top - low) * t * t) as u8;
                            panes.set_point_color(id, shade((c(232., 176.), c(142., 74.), c(62., 84.)), seed * 31 + j as u32 / 2, 0.36))?;
                            ids.push(id);
                        }
                        panes.add_face(&ids)?;
                    }
                }
                // Its frame, a mullion and the leads across.
                let frame: Vec<_> = (0..=ROWS)
                    .map(|j| spot(-half(level(j)), level(j), 0.03).0)
                    .chain((0..ROWS).rev().map(|j| spot(half(level(j)), level(j), 0.03).0))
                    .collect();
                wire(&mut kit.gilt, &frame, 0.055, gilding())?;
                wire(&mut kit.gilt, &[spot(-WIDE, 0., 0.04).0, spot(WIDE, 0., 0.04).0], 0.08, gilding())?;
                let mullion: Vec<_> = (0..=6).map(|i| spot(0., high * i as f32 / 6., 0.03).0).collect();
                wire(&mut kit.gilt, &mullion, 0.026, gilding())?;
                for i in 1..=6 {
                    let h = high * i as f32 / 6.;
                    wire(&mut kit.gilt, &[spot(-WIDE, h, 0.03).0, spot(WIDE, h, 0.03).0], 0.017, gilding())?;
                }
                // A round light in the head.
                let eye: Vec<_> = (0..=12)
                    .map(|i| {
                        let (s, c) = (TAU * i as f32 / 12.).sin_cos();
                        spot(0.24 * s, high + 0.36 + 0.24 * c, 0.03).0
                    })
                    .collect();
                wire(&mut kit.gilt, &eye, 0.022, gilding())?;
            }
        }
    }
    Ok(())
}

pub(super) fn build(enamel: &mut Mesh, kit: &mut Kit, windows: &[Window], made: &mut Made) -> EngineResult<()> {
    let mut panes = Mesh::new();
    crowns(enamel, &mut panes, kit)?;
    bands(kit, windows)?;
    lancets(&mut panes, kit, windows)?;
    panes.set_surface_material(SurfaceMaterial { emission: 0.5, roughness: 0.16, ..Default::default() });
    made.add(panes, at(Vec3::ZERO), Make::Plain, false);
    Ok(())
}

/// A bell of enamel with gilded ribs over the body and a drop of the same
/// under it, so that it hangs in the air like a lantern.
fn crowns(enamel: &mut Mesh, panes: &mut Mesh, kit: &mut Kit) -> EngineResult<()> {
    const N: usize = 48;
    // Half its width, how high, and how square it still is.
    let bell = [
        (7.3f32, 0f32, 6f32), (7.36, 0.3, 6.), (6.9, 0.55, 5.5), (6.5, 1.0, 5.), (5.6, 2.1, 4.), (4.3, 3.2, 3.2),
        (3.0, 4.1, 2.6), (2.0, 5.1, 2.2), (1.3, 6.5, 2.), (0.85, 8.2, 2.), (0.5, 10.2, 2.), (0.16, 12.4, 2.),
    ];
    for (sign, tall) in [(1f32, 1f32), (-1., 1.2)] {
        let spot = |k: usize, i: usize, out: f32| {
            let (half, high, square) = bell[k];
            let (s, c) = (TAU * i as f32 / N as f32).sin_cos();
            let r = (half + out) / (c.abs().powf(square) + s.abs().powf(square)).powf(1. / square);
            Vec3::new(c * r, sign * (HALF + THICK - 0.04 + high * tall), s * r)
        };
        for k in 1..bell.len() {
            for i in 0..N {
                let q = [spot(k - 1, i + 1, 0.), spot(k - 1, i, 0.), spot(k, i, 0.), spot(k, i + 1, 0.)];
                let q = if sign > 0. { q } else { [q[1], q[0], q[3], q[2]] };
                if k < 3 {
                    quad(enamel, q, shade((196, 150, 84), (k * N + i / 3) as u32, 0.18), false)?;
                } else {
                    // Sea-green glass between the ribs, lit from below.
                    let deep = 1. - 0.07 * k as f32;
                    let f = |v: f32| (v * deep) as u8;
                    quad(panes, q, shade((f(74.), f(150.), f(138.)), (k * N + i / 3) as u32, 0.3), false)?;
                }
            }
        }
        for i in (0..N).step_by(3) {
            let rib: Vec<_> = (3..bell.len()).map(|k| (spot(k, i, 0.02), if i % 6 == 0 { 0.09 } else { 0.05 })).collect();
            super::kit::bar(&mut kit.gilt, &rib, 6, brass())?;
        }
        for k in [3, 6, 8, 10] {
            let ring: Vec<_> = (0..=N).map(|i| spot(k, i, 0.05)).collect();
            wire(&mut kit.gilt, &ring, if k == 3 { 0.12 } else { 0.08 }, brass())?;
        }
        let tip = Vec3::Y * sign * (HALF + THICK + 12.3 * tall);
        for (up, r) in [(0.1, 0.42), (0.8, 0.26), (1.3, 0.16)] {
            knob(&mut kit.gilt, tip + Vec3::Y * sign * up, r)?;
        }
        super::kit::bar(&mut kit.gilt, &[(tip, 0.1), (tip + Vec3::Y * sign * 3.4, 0.015)], 8, brass())?;
        // Lamps under the eaves: it can be seen at night.
        for i in (0..N).step_by(6) {
            let p = spot(1, i, 0.16);
            kit.glow.append_translated(&Shape::ball(p, 0.16, rgb(255, 208, 140))?, Vec3::ZERO)?;
        }
    }
    Ok(())
}

/// Gilded bands about the body and vines of gold leaf over its rounded
/// edges, between its windows.
fn bands(kit: &mut Kit, windows: &[Window]) -> EngineResult<()> {
    let clear = |p: Vec3| {
        let porch = p.x.abs() < PASSAGE + 0.5 && p.z > LEVEL && p.y > HALF - 4.7;
        !porch && windows.iter().all(|w| w.mid.distance(p) > w.r + 0.3)
    };
    for (axis, a, b) in [(Vec3::X, Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z, Vec3::X)] {
        for (s, t) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
            vines(kit, axis, (a * s + b * t) * HALF, true, &|p, more| clear(p) && windows.iter().all(|w| w.mid.distance(p) > w.r + 0.3 + more))?;
        }
        for off in if axis == Vec3::Y { [-7.3f32, 0., 7.3].as_slice() } else { &[-7.45, 7.45] } {
            let mut run: Vec<Vec3> = vec![];
            for i in 0..=240 {
                let (s, c) = (TAU * i as f32 / 240.).sin_cos();
                let (p, _) = ground_by((a * c + b * s) * 40. / c.abs().max(s.abs()).max(0.1) * 0.3 + axis * *off);
                let open = clear(p);
                if open {
                    let (p, out) = hull(p);
                    run.push(p + out * 0.02);
                }
                if !open || i == 240 {
                    if run.len() > 2 {
                        wire(&mut kit.gilt, &run, 0.13, gilding())?;
                    }
                    run.clear();
                }
            }
        }
    }
    Ok(())
}
