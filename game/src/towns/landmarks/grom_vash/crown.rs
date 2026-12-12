//! Iron-Tusk metalwork. The tusk and lozenge on the clan poles recur on
//! the bronze drums, the awning pendants and the hall's broken skyline.
//! Work in hall axes and keep every piece in one of Hall's six batches.

use super::{add_box, beam, patch, quad, wall_frame, Hall, Tier};
use engine::prelude::*;
use std::f32::consts::TAU;

/// Bend the horn out of its socket then turn the tip back towards its
/// partner. The short bronze sleeve and the enamel share their end ring.
pub(super) fn tusk(h: &mut Hall, frame: Mat4, hand: f32, size: f32) -> EngineResult<()> {
    let sections = [
        (0., -0.07, 0.138),
        (0.094, 0.16, 0.129),
        (0.144, 0.31, 0.104),
        (0.171, 0.55, 0.079),
        (0.147, 0.76, 0.052),
        (0.044, 1., 0.006),
    ];
    let ring = |i: usize, j: usize| {
        let (x, y, r) = sections[i];
        let (s, c) = (TAU * j as f32 / 7.).sin_cos();
        Vec3::new(hand * x + r * c, y, r * s - 0.24 * y) * size
    };
    for i in 0..sections.len() - 1 {
        for j in 0..7 {
            let a = ring(i, j);
            let b = ring(i, j + 1);
            let c = ring(i + 1, j + 1);
            let d = ring(i + 1, j);
            let outward = (d - a).cross(b - a).normalize();
            let colour = [
                rgb(111, 62, 40),
                rgb(215, 151, 72),
                rgb(180, 135, 86),
                rgb(213, 176, 112),
                rgb(235, 209, 161),
            ][i];
            let mesh = if i < 2 { &mut h.bronze } else { &mut h.basalt };
            quad(mesh, &frame, [a, d, c, b], outward, colour)?;
        }
    }
    Ok(())
}

/// Paired stacks of red sandstone clasp the upper tiers. Keep an uninterrupted
/// field of thinner courses between them so the higher crown stands out.
pub(super) fn shoulders(h: &mut Hall, t: Tier, level: usize) -> EngineResult<()> {
    let iron = rgb(74, 54, 46);
    let gold = rgb(205, 134, 64);
    for side in 0..4 {
        let (frame, width) = wall_frame(t, side);
        for hand in [-1., 1.] {
            let to = |x, y, z| frame.transform_point3(Vec3::new(hand * x, y, z));
            // An iron tie wraps over the two faces of a corner. Its
            // projecting bosses have a backing plate and a hammered cap.
            let y = t.half.y - 0.65;
            let w = 2.45_f32.min(width * 0.68);
            let plate = frame
                * Mat4::from_translation(Vec3::new(
                    hand * (width - 0.5 * w + 0.36),
                    y - 0.21,
                    -0.69,
                ));
            add_box(&mut h.iron, &plate, Vec3::new(w, 0.44, 0.44), iron)?;
            for dx in [0.26, w * 0.62] {
                let centre = to(width - dx, y, -0.942);
                h.bronze.add_box(centre, Vec3::splat(0.17), gold)?;
            }
            if level == 0 || side % 2 == 1 {
                continue;
            }
            // Stacked offsets carry the corner above the small merlons.
            let corner = frame
                * Mat4::from_translation(Vec3::new(hand * (width - 0.82), t.half.y - 0.14, 0.49));
            let lift = if level == 2 { 2.03 } else { 1.52 };
            add_box(
                &mut h.basalt,
                &corner,
                Vec3::new(1.58, lift, 1.58),
                rgb(119, 87, 72),
            )?;
            add_box(
                &mut h.basalt,
                &(corner * Mat4::from_translation(Vec3::Y * (lift - 0.08))),
                Vec3::new(1.77, 0.37, 1.75),
                rgb(171, 81, 48),
            )?;
        }
    }
    Ok(())
}

/// The cap has a gridded bronze-fronted vent. The narrow red returns and
/// banded horns rise out of masonry on the opposite ends of its cornice.
pub(super) fn crest(h: &mut Hall, cap: Tier) -> EngineResult<()> {
    let (frame, width) = wall_frame(cap, 0);
    let fire = rgb(229, 105, 25);
    let brass = rgb(191, 115, 53);
    let iron = rgb(44, 34, 32);
    let at = |x, y, z| frame.transform_point3(Vec3::new(x, y, z));
    let half = (width * 0.43).min(2.35);
    let block = |m: &mut Mesh, x, y, z, w, height, depth, colour| {
        add_box(
            m,
            &(frame * Mat4::from_translation(Vec3::new(x, y, z))),
            Vec3::new(w, height, depth),
            colour,
        )
    };
    block(&mut h.iron, 0., -1.63, -0.51, 2. * half, 3.54, 0.58, iron)?;
    for k in -3..=3 {
        let x = k as f32 * half * 0.266;
        block(&mut h.coals, x, -1.34, -0.813, 0.095, 2.77, 0.045, fire)?;
    }
    for i in 0..=8 {
        let x = half * (i as f32 * 0.266 - 1.064);
        beam(
            &mut h.bronze,
            at(x, -1.58, -0.89),
            at(x, 1.77, -0.89),
            0.14,
            brass,
        )?;
    }
    for y in [-1.57, -0.73, 0.85, 1.71] {
        block(
            &mut h.iron,
            0.,
            y - 0.10,
            -0.90,
            2. * half + 0.55,
            0.20,
            0.29,
            rgb(109, 73, 54),
        )?;
    }
    for hand in [-1., 1.] {
        block(
            &mut h.basalt,
            hand * (half + 0.42),
            -1.88,
            -0.42,
            0.58,
            3.88,
            1.36,
            rgb(167, 72, 48),
        )?;
        let root = at(hand * (width - 0.83), cap.half.y + 2.03, 0.52);
        tusk(h, Mat4::from_translation(root), hand, 3.1)?;
    }
    Ok(())
}

/// A woven pennon below the dial ending in a bronze drop. All hanging
/// pieces remain on the post, well above the pedestrian clearance.
pub(super) fn drum_mount(h: &mut Hall, centre: Vec3) -> EngineResult<()> {
    let at = |x, y, z| centre + Vec3::new(x, y, z);
    for hand in [-1., 1.] {
        let base = at(hand * 1.35, -0.6, -0.81);
        beam(
            &mut h.iron,
            base,
            at(hand * 1.35, -0.6, 0.12),
            0.34,
            rgb(83, 51, 39),
        )?;
        tusk(h, Mat4::from_translation(base), hand, 1.96)?;
        for (i, c) in [rgb(193, 66, 33), rgb(219, 153, 75), rgb(161, 54, 31)]
            .into_iter()
            .enumerate()
        {
            let row = |r: usize, x: f32| {
                let t = [0., 0.62, 0.72, 1.][r];
                at(
                    hand * x * (1.12 - 0.32 * t),
                    -0.6 - t * (1.93 - 0.55 * x),
                    -0.50 - 0.16 * t,
                )
            };
            patch(
                &mut h.hide,
                [row(i, 0.), row(i, 1.), row(i + 1, 1.), row(i + 1, 0.)],
                c,
            )?;
        }
    }
    // A timber crossbar let into the masonry behind the drum takes the hide.
    beam(
        &mut h.timber,
        at(-1.27, -0.64, -0.47),
        at(1.27, -0.64, -0.47),
        0.19,
        rgb(98, 58, 39),
    )?;
    h.bronze.add_box(
        at(0., -2.5, -0.66),
        Vec3::new(0.23, 0.24, 0.12),
        rgb(209, 140, 64),
    )?;
    Ok(())
}

/// Bronze corner lamps and plaited ties. Kept off the lighting list;
/// the two existing landing fires illuminate the square.
pub(super) fn pendant(h: &mut Hall, pin: Vec3) -> EngineResult<()> {
    let rim = rgb(187, 112, 53);
    let at = |i: usize, y: f32, r: f32| {
        let (s, c) = (TAU * i as f32 / 5.).sin_cos();
        pin + Vec3::new(r * c, y, r * s)
    };
    let top = pin - Vec3::Y * 0.35;
    let foot = pin - Vec3::Y * 1.04;
    beam(&mut h.iron, pin, top, 0.055, rgb(76, 52, 44))?;
    for i in 0..5 {
        let a = at(i, -0.78, 0.23);
        beam(&mut h.bronze, top, a, 0.054, rim)?;
        beam(&mut h.bronze, a, foot, 0.054, rim)?;
        beam(
            &mut h.iron,
            a,
            at(i + 1, -0.78, 0.23),
            0.05,
            rgb(80, 46, 32),
        )?;
    }
    h.coals.add_box(
        pin - Vec3::Y * 0.74,
        Vec3::new(0.16, 0.21, 0.16),
        rgb(255, 154, 48),
    )
}

/// Cloth bindings on a visitor's existing A-frame. The crossed ends are
/// carried by the ridge pole. Nothing extends outside its pegged footprint.
pub(super) fn tent(
    h: &mut Hall,
    f: Mat4,
    width: f32,
    height: f32,
    clan: usize,
) -> EngineResult<()> {
    let gold = rgb(213, 148, 74);
    let red = [rgb(181, 59, 39), rgb(185, 99, 36)][clan];
    let at = |x, y, z| f.transform_point3(Vec3::new(x, y, z));
    for hand in [-1., 1.] {
        beam(
            &mut h.timber,
            at(hand * 0.52, height - 0.71, 0.07),
            at(-hand * 0.58, height + 0.93, 0.07),
            0.14,
            rgb(110, 69, 42),
        )?;
        let lace =
            |t: f32, off: f32| at(hand * (t * (width + 0.12) + off), height * (1. - t), 0.095);
        for (i, c) in [red, gold, red, gold, red].into_iter().enumerate() {
            let t = [0., 0.22, 0.265, 0.71, 0.758, 0.93];
            patch(
                &mut h.hide,
                [
                    lace(t[i], -0.12),
                    lace(t[i], 0.13),
                    lace(t[i + 1], 0.13),
                    lace(t[i + 1], -0.12),
                ],
                c,
            )?;
        }
        let knot = at(hand * 0.48, height + 0.78, 0.075);
        beam(
            &mut h.bronze,
            knot,
            at(hand * 0.55, height + 0.9, 0.075),
            0.16,
            gold,
        )?;
        let tip = at(hand * 0.7, height + 0.12, 0.22);
        patch(
            &mut h.hide,
            [knot, knot + Vec3::Y * 0.13, tip + Vec3::Y * 0.14, tip],
            red,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tiers;
    use super::*;

    #[test]
    fn iron_tusk_craft_stays_on_its_supports_and_in_the_hall_batches() {
        for (u, v) in [(10.5, 7.5), (16.5, 11.25)] {
            let mut hall = Hall::new();
            let steps = tiers(u, v, 13.);
            for (i, t) in steps.into_iter().enumerate() {
                shoulders(&mut hall, t, i).unwrap();
            }
            crest(&mut hall, steps[2]).unwrap();
            for side in [-1., 1.] {
                drum_mount(&mut hall, Vec3::new(side * (u - 0.6), 5.25, -v - 1.5)).unwrap();
                pendant(&mut hall, Vec3::new(side * u, 5.9, -v)).unwrap();
            }
            let mut faces = 0;
            for m in [
                &hall.basalt,
                &hall.iron,
                &hall.bronze,
                &hall.timber,
                &hall.coals,
                &hall.hide,
            ] {
                let (lo, hi) = m.bounds().unwrap();
                assert!(lo.is_finite() && hi.is_finite() && lo.y > 2.3 && hi.y < 39.);
                faces += m.face_count();
            }
            assert!(faces < 1900, "{faces}");
        }
        let src = include_str!("crown.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(
            !src.contains("art.add(") && !src.contains("art.solid(") && !src.contains("world.")
        );
    }
}
