//! The copper workers fit standing seams and ridge lanterns over the actual
//! roof planes. Nothing extends into the playable storeys.
use super::{beam, brass, copper, drum, iron, patina, Works};
use crate::{land::quad, towns::architecture::CopperRoof};
use engine::prelude::*;
use engine::settlement::building::{eave_of, house_shape, roof_at};
use engine::settlement::town::{BuildingKind, RoofCover, RoofKind, TownBuilding};
use std::f32::consts::TAU;

pub(super) fn dress(
    w: &mut Works,
    b: &TownBuilding,
    base: Vec3,
    role: CopperRoof,
) -> EngineResult<()> {
    if b.cover != RoofCover::Copper || b.sanctuary.is_some() || matches!(b.kind, BuildingKind::Mill)
    {
        return Ok(());
    }
    let s = house_shape(b);
    let mid = (s.front + s.back) * 0.5;
    let depth = (s.back - s.front) * 0.5;
    let (a, d) = if b.ridge_along_u {
        (b.hu, depth)
    } else {
        (depth, b.hu)
    };
    let (u, v) = crate::towns::architecture::plot_axes(b);
    let centre = Vec3::new(b.cx as f32, b.floor_y as f32, b.cz as f32) - base;
    // The street profile already trims every face on workshop plots.
    if crate::towns::architecture::landmark(b) {
        ironwork(w, b, &s, centre, u, v)?;
    }
    let point = |p: f64, q: f64| {
        let (x, z) = if b.ridge_along_u {
            (p, q + mid)
        } else {
            (q, p + mid)
        };
        centre + u * x as f32 + v * z as f32 + Vec3::Y * roof_at(b, &s, x, z) as f32
    };
    let hip = b.roof == RoofKind::Hip && a > d * 0.6;
    let e = d + eave_of(b);
    let end = if hip {
        a + eave_of(b)
    } else if b.attached && b.ridge_along_u {
        // Through the party wall, which hides the ends.
        a + 0.05
    } else {
        a + 0.31
    };
    let ridge = if hip { (a - d).max(0.) } else { end };
    let trim = if b.seed % 3 == 0 { brass() } else { copper() };
    if ridge > 0.1 {
        beam(
            &mut w.frame,
            point(-ridge, 0.),
            point(ridge, 0.),
            0.252,
            trim,
        )?;
    }
    for side in [-1., 1.] {
        let q = side * e;
        beam(&mut w.frame, point(-end, q), point(end, q), 0.22, trim)?;
        for sign in [-1., 1.] {
            beam(
                &mut w.frame,
                point(sign * ridge, 0.),
                point(sign * end, q),
                0.21,
                brass(),
            )?;
        }
        let ribs = (end / 0.85).ceil() as i32;
        for i in (1 - ribs)..ribs {
            let p = end * i as f64 / ribs as f64;
            // Where a seam meets a hip, end it at the changing roof plane.
            let fraction = if hip {
                ((p.abs() - ridge) / (end - ridge)).max(0.)
            } else {
                0.
            };
            beam(
                &mut w.frame,
                point(p, q * fraction),
                point(p, q),
                0.085,
                if i % 3 == 0 { trim } else { iron() },
            )?;
        }
    }
    if role == CopperRoof::Lantern && a.min(d) > 2.25 {
        let p = point(0., 0.);
        let scale = (a.min(d) as f32 * 0.36).clamp(0.86, 1.9);
        let rise = if b.seed % 3 == 0 { 3.8 } else { 1.8 };
        lantern(w, p, scale, rise, b.seed)?;
    }
    Ok(())
}

fn ironwork(
    w: &mut Works,
    b: &TownBuilding,
    s: &engine::settlement::building::HouseShape,
    centre: Vec3,
    u: Vec3,
    v: Vec3,
) -> EngineResult<()> {
    // Fix the ironwork to each actual wall (including upper jetties).
    // Only the outside edges of openings get mouldings. Keep doors clear.
    for (level, floor) in s.storeys.iter().enumerate() {
        for wall in &floor.walls {
            use engine::settlement::building::WallSide::*;
            if (b.attached && matches!(wall.id, Left | Right))
                || (level == 0 && wall.id == Front && b.style.arcade)
            {
                continue;
            }
            let delta = u * (wall.a1 - wall.a0) as f32 + v * (wall.b1 - wall.b0) as f32;
            let len = delta.length();
            if len < 2.5 {
                continue;
            }
            let along = delta / len;
            let out = match wall.id {
                Front => -v,
                Back => v,
                Left => -u,
                Right => u,
            };
            let start =
                centre + u * wall.a0 as f32 + v * wall.b0 as f32 + Vec3::Y * floor.y0 as f32;
            let pt = |x: f32, y: f32, z: f32| start + along * x + Vec3::Y * y + out * z;
            let high = (floor.y1 - floor.y0) as f32;
            beam(
                &mut w.oak,
                pt(-0.018, high - 0.18, 0.07),
                pt(len + 0.018, high - 0.18, 0.07),
                0.23,
                rgb(183, 139, 92),
            )?;
            for opening in &wall.opens {
                let (l, r) = (opening.s0 as f32, opening.s1 as f32);
                let top = opening.t1 as f32;
                if top + 0.29 > high {
                    continue;
                }
                beam(
                    &mut w.frame,
                    pt(l - 0.12, top + 0.13, 0.12),
                    pt(r + 0.12, top + 0.13, 0.12),
                    0.147,
                    copper(),
                )?;
                if !opening.door {
                    let sill = opening.t0 as f32 - 0.08;
                    beam(
                        &mut w.frame,
                        pt(l - 0.11, sill, 0.13),
                        pt(r + 0.11, sill, 0.13),
                        0.16,
                        patina(),
                    )?;
                }
            }
            if wall.opens.iter().any(|o| o.s0 < 0.58) {
                continue;
            }
            let pipe = pt(0.265, high * 0.5, 0.085);
            drum(&mut w.frame, pipe, Vec3::Y, 0.119, high, copper())?;
            for h in [0.24, high * 0.52, high - 0.32] {
                drum(
                    &mut w.frame,
                    pt(0.265, h, 0.085),
                    Vec3::Y,
                    0.16,
                    0.116,
                    brass(),
                )?;
            }
            if level == 0 && high > 2.9 {
                let light = pt(0.265, 2.52, 0.52);
                beam(
                    &mut w.frame,
                    pt(0.265, 2.86, 0.),
                    light + Vec3::Y * 0.34,
                    0.089,
                    iron(),
                )?;
                drum(&mut w.lit, light, Vec3::Y, 0.152, 0.52, rgb(255, 154, 42))?;
                for y in [-0.28, 0.28] {
                    drum(
                        &mut w.frame,
                        light + Vec3::Y * y,
                        Vec3::Y,
                        0.21,
                        0.083,
                        brass(),
                    )?;
                }
            }
        }
    }
    Ok(())
}

// Octagonal glass drum, rolled brass flashing, flared verdigris hood and finial.
fn lantern(w: &mut Works, p: Vec3, r: f32, h: f32, seed: u32) -> EngineResult<()> {
    let up = |y: f32| p + Vec3::Y * y * r;
    let ring = |k: usize, y: f32, radius: f32| {
        let (x, z) = (TAU * k as f32 / 8.).sin_cos();
        up(y) + Vec3::new(x, 0., z) * radius * r
    };
    drum(&mut w.frame, p, Vec3::Y, 0.72 * r, 1.5 * r, iron())?;
    drum(
        &mut w.lit,
        up(1.09),
        Vec3::Y,
        0.637 * r,
        0.88 * r,
        rgb(255, 154, 53),
    )?;
    for (y, width, depth) in [
        (0.56, 0.88, 0.23),
        (1.6, 0.85, 0.2),
        // (Between the band under it and the hood it closes from below.)
        (1.77, 1.29, 0.15),
        (2.37, 0.62, 0.12),
        (1.7 + h, 0.19, 0.3),
    ] {
        drum(&mut w.frame, up(y), Vec3::Y, width * r, depth * r, brass())?;
    }
    for i in 0..8 {
        beam(
            &mut w.frame,
            ring(i, 0.62, 0.68),
            ring(i, 1.67, 0.68),
            0.15 * r,
            iron(),
        )?;
        for (lo, hi, a, b) in [(1.8, 2.4, 1.32, 0.51), (2.4, 1.7 + h, 0.51, 0.09)] {
            let l = ring(i, lo, a);
            let u = ring(i, hi, b);
            let edge = ring(i + 1, lo, a) - l;
            quad(
                &mut w.frame,
                &Mat4::IDENTITY,
                [l, u, ring(i + 1, hi, b), l + edge],
                edge.cross(u - l),
                if seed % 4 == 0 { copper() } else { patina() },
            )?;
            beam(&mut w.frame, l, u, r * 0.087, brass())?;
        }
    }
    drum(
        &mut w.frame,
        up(2.2 + h),
        Vec3::Y,
        0.072 * r,
        1.12 * r,
        brass(),
    )?;
    Ok(())
}
