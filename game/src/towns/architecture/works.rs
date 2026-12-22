//! Fabrication shared by rooftop installations and cross-street services.
//! Work in metres so a railing or valve keeps its scale on any plot.
use super::{crown::rib, Batch};
use crate::{dungeon::add_turned_box, towns::landmarks::beam};
use engine::prelude::*;
use std::f32::consts::TAU;

const Y: Vec3 = Vec3::Y;
pub(super) fn iron() -> Color {
    rgb(49, 64, 65)
}
pub(super) fn brass() -> Color {
    rgb(229, 156, 63)
}
pub(super) fn copper() -> Color {
    rgb(189, 82, 39)
}
pub(super) fn patina() -> Color {
    rgb(35, 122, 113)
}

pub(super) struct Deck {
    pub centre: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub half: f32,
    pub depth: f32,
}

impl Deck {
    pub fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.centre + self.u * x + Y * y + self.v * z
    }

    pub fn planks(&self, batch: &mut Batch) -> EngineResult<()> {
        let n = (self.half * 5.).ceil() as usize;
        let width = self.half / n as f32;
        for i in 0..n {
            let p = self.at((2 * i + 1) as f32 * width - self.half, -0.062, 0.);
            add_turned_box(
                &mut batch.wood,
                p,
                [self.u, Y, self.v],
                Vec3::new(width - 0.007, 0.062, self.depth),
                rgb(158, 91 + ((i * 7) % 23) as u8, 49),
            )?;
        }
        for d in [-self.depth, self.depth] {
            let end = |s| self.at(self.half * s, -0.15, d);
            beam(&mut batch.frame, end(-1.), end(1.), 0.19, iron())?;
            beam(
                &mut batch.frame,
                // Its top stands proud of the boards.
                end(-1.) + Y * 0.132,
                end(1.) + Y * 0.132,
                0.061,
                brass(),
            )?;
        }
        Ok(())
    }

    pub fn rail(&self, m: &mut Mesh, d: f32) -> EngineResult<()> {
        let n = (self.half * 1.35).ceil() as usize;
        for i in 0..=n {
            let p = self.at(self.half * (2. * i as f32 / n as f32 - 1.), -0.09, d);
            beam(m, p, p + Y * 1.07, 0.085, patina())?;
            beam(m, p + Y * 0.88, p + Y * 1.09, 0.13, brass())?;
        }
        for h in [0.46, 0.94] {
            beam(
                m,
                self.at(-self.half, h, d),
                self.at(self.half, h, d),
                0.081,
                iron(),
            )?;
        }
        Ok(())
    }
}

/// A handwheel facing out from a pipe. The spindle seats in the pipe itself.
pub(super) fn valve(m: &mut Mesh, p: Vec3, across: Vec3, out: Vec3, r: f32) -> EngineResult<()> {
    let c = p + out * (r + 0.07);
    rib(m, [(p, 0.081), (c + out * 0.07, 0.081)], brass())?;
    let rim = |i: usize| {
        let (s, k) = (i as f32 * TAU / 12.).sin_cos();
        c + (Y * s + across * k) * r
    };
    for i in 0..12 {
        beam(m, rim(i), rim(i + 1), 0.069, rgb(184, 47, 19))?;
        if i % 3 == 0 {
            beam(m, c, rim(i), 0.05, brass())?;
        }
    }
    Ok(())
}
