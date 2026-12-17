//! The hall and the street watches carry the same bronze-sleeved tusks.
use super::{beam, Batch, Bay, SIDES, Y};
use crate::land::quad;
use engine::prelude::*;
use std::f32::consts::TAU;

/// Bend the horn out of its socket then turn the tip back towards its
/// partner. The short bronze sleeve and the enamel share their end ring.
pub(in crate::towns) fn tusk(
    bronze: &mut Mesh,
    ivory: &mut Mesh,
    frame: Mat4,
    hand: f32,
    size: f32,
) -> EngineResult<()> {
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
            let mesh = if i < 2 { &mut *bronze } else { &mut *ivory };
            quad(mesh, &frame, [a, d, c, b], outward, colour)?;
        }
    }
    Ok(())
}

impl Bay {
    // A broad foot under a narrower tower. Keep a lane at the back for
    // flues, and never let a wide hall scale the gallery out to its eaves.
    pub(super) fn watch(&self, b: &mut Batch) -> EngineResult<()> {
        let w = self.across.length().min(5.2);
        let d = self.into.length().min(4.6);
        let bay = Bay {
            centre: self.centre - self.into * 0.12,
            across: self.across.normalize() * w,
            into: self.into.normalize() * d,
            rise: 3.8 + ((self.seed >> 6) % 4) as f32 * 0.76,
            seed: self.seed,
        };
        bay.gallery(b)
    }

    fn gallery(&self, b: &mut Batch) -> EngineResult<()> {
        let iron = rgb(60, 45, 43);
        let brass = rgb(193, 118, 53);
        let red = rgb(146, 69, 44);
        let h = self.rise;
        let roof = h + 2.25;
        self.slab(&mut b.masonry, 0.61, 0.65, 0.76, 0.66, red)?;
        self.slab(&mut b.frame, 1.26, 0.12, 0.78, 0.67, iron)?;
        self.slab(
            &mut b.masonry,
            (h + 1.2) * 0.5,
            (h - 1.2) * 0.5,
            0.59,
            0.49,
            red,
        )?;
        self.slab(&mut b.wood, h - 0.18, 0.21, 0.8, 0.68, iron)?;
        self.slab(&mut b.frame, h, 0.063, 0.81, 0.69, brass)?;
        self.slab(&mut b.wood, roof, 0.17, 0.82, 0.7, iron)?;
        self.slab(&mut b.frame, roof + 0.19, 0.065, 0.83, 0.71, brass)?;
        for side in SIDES {
            let at = |x, y, z| self.at(x * side, y, z);
            for z in SIDES {
                let base = at(0.65, 0., 0.57 * z);
                let top = at(0.55, h - 0.44, 0.44 * z);
                beam(&mut b.masonry, base, top, 0.76, rgb(176, 89, 51))?;
                beam(
                    &mut b.wood,
                    at(0.59, h - 1.43, 0.47 * z),
                    at(0.76, h, 0.63 * z),
                    0.33,
                    iron,
                )?;
                beam(
                    &mut b.wood,
                    at(0.67, h, 0.56 * z),
                    at(0.67, roof, 0.56 * z),
                    0.38,
                    iron,
                )?;
                for y in [h + 0.36, roof - 0.38] {
                    beam(
                        &mut b.frame,
                        at(0.67, y, 0.56 * z),
                        at(0.67, y + 0.15, 0.56 * z),
                        0.45,
                        brass,
                    )?;
                }
            }
            self.canopy(b, side)?;
        }
        let lamp = self.at(0., roof - 0.96, 0.);
        beam(&mut b.frame, lamp, self.at(0., roof, 0.), 0.12, iron)?;
        beam(&mut b.glow, lamp, lamp - Y * 0.52, 0.45, rgb(250, 123, 36))
    }

    fn canopy(&self, b: &mut Batch, side: f32) -> EngineResult<()> {
        let axis = self.across.normalize();
        let back = self.into.normalize();
        let iron = rgb(60, 45, 43);
        let brass = rgb(193, 118, 53);
        let h = self.rise;
        let roof = h + 2.25;
        let peak = roof + 1.66;
        let at = |x, y, z| self.at(x * side, y, z);
        let a = at(0.82, roof + 0.23, -0.7);
        let d = at(0.82, roof + 0.23, 0.7);
        let l = at(0., peak, -0.39);
        let r = at(0., peak, 0.39);
        b.hide_panel([a, d, r, l], rgb(151, 38, 24))?;
        beam(&mut b.wood, a, l, 0.17, iron)?;
        beam(&mut b.wood, d, r, 0.17, iron)?;
        let socket = at(0.61, roof + 0.23, -0.57);
        let frame = Mat4::from_cols(
            axis.extend(0.),
            Y.extend(0.),
            back.extend(0.),
            socket.extend(1.),
        );
        tusk(
            &mut b.frame,
            &mut b.masonry,
            frame,
            side,
            (self.across.length() * 0.99).min(4.6),
        )?;
        for z in SIDES {
            beam(
                &mut b.frame,
                at(0., h + 0.72, z * 0.56),
                at(0.67, h + 0.72, z * 0.56),
                0.16,
                iron,
            )?;
        }
        beam(
            &mut b.frame,
            at(0.67, h + 0.72, -0.56),
            at(0.67, h + 0.72, 0.56),
            0.16,
            iron,
        )?;
        let end = [
            at(-0.82, roof + 0.23, side * 0.7),
            at(0.82, roof + 0.23, side * 0.7),
            at(0., peak, side * 0.39),
        ];
        super::super::crown::panel(&mut b.hide, end, rgb(122, 38, 23))?;
        let a = at(0.25, h - 0.23, -0.72);
        let mid = at(0., 0.38, -0.79);
        b.hide_panel(
            [a, at(0., h - 0.23, -0.72), mid, at(0.25, 1.04, -0.79)],
            rgb(175, 41, 23),
        )?;
        beam(&mut b.frame, a, at(0.25, 1.04, -0.79), 0.081, brass)?;
        beam(
            &mut b.frame,
            at(0., 1.24, -0.8),
            at(0.2, 2.1, -0.78),
            0.116,
            brass,
        )?;
        Ok(())
    }
}
