//! The street receiver and its boiler share one outlet, in metres from the
//! front wall. Fit the machinery over the front slope, clear of the flue.
use super::super::{works::*, CopperRoof};
use super::{beam, rib, roof_rise, Batch, Bay, HouseShape, TownBuilding, SIDES, Y};
use crate::dungeon::add_turned_box;
use engine::{
    prelude::*,
    settlement::building::{chimney_stack, roof_at},
};

const OUTLET: f32 = 1.22;

pub(in crate::towns::architecture) fn boiler(b: &TownBuilding, s: &HouseShape) -> (f32, f32, f32) {
    let sign = if b.seed & 1 == 0 { 1. } else { -1. };
    let width = (b.hu as f32 * 0.41).min(2.04);
    let mut z = ((s.back - s.front) as f32 * 0.235).min(2.4);
    if let Some(flue) = chimney_stack(b, s) {
        z = z.min((flue.b - flue.half - s.front) as f32 * 0.5 - 0.06);
    }
    let h = (s.top + roof_rise(b, s.front, s.back)) as f32 + 0.61 + OUTLET;
    (sign * width, h, z)
}

impl Bay {
    pub(super) fn copper(
        &self,
        batch: &mut Batch,
        b: &TownBuilding,
        s: &HouseShape,
        role: Option<CopperRoof>,
    ) -> EngineResult<()> {
        use CopperRoof::*;
        let Some(role @ (Still | Loft)) = role else {
            return Ok(());
        };
        let (x, h, z) = boiler(b, s);
        let u = self.across.normalize();
        let v = self.into.normalize();
        let base = self.centre - Y * s.top as f32 - v * ((s.back + s.front) * 0.5) as f32;
        let deck = Deck {
            centre: base + Y * (h - OUTLET) + v * (s.front as f32 + z),
            u,
            v,
            half: (self.across.length() - 0.16).min(3.42),
            depth: (z - 0.09).min(1.43),
        };
        deck.planks(batch)?;
        for side in SIDES {
            let a = side * (deck.half - 0.21);
            for end in SIDES {
                let d = end * (deck.depth - 0.12);
                let top = deck.at(a, -0.1, d);
                let y = roof_at(b, s, a as f64, s.front + (z + d) as f64);
                let foot = top - Y * (h - OUTLET - y as f32 + 0.02);
                beam(&mut batch.frame, foot, top, 0.19, iron())?;
                beam(
                    &mut batch.frame,
                    foot - Y * 0.02,
                    foot + Y * 0.15,
                    0.29,
                    brass(),
                )?;
                beam(
                    &mut batch.wood,
                    foot,
                    top - u * side * 0.82,
                    0.14,
                    rgb(118, 62, 34),
                )?;
            }
        }
        deck.rail(&mut batch.frame, -deck.depth)?;
        if role == Loft {
            loft(batch, &deck, x.signum())
        } else {
            deck.rail(&mut batch.frame, deck.depth)?;
            distillery(batch, &deck, x, b.seed)
        }
    }
}

fn distillery(batch: &mut Batch, d: &Deck, x: f32, seed: u32) -> EngineResult<()> {
    let p = |y| d.at(x, y, 0.);
    let q = |y| d.at(-x, y, 0.);
    let h = 2.44 + ((seed >> 3) % 6) as f32 * 0.29;
    let m = &mut batch.frame;
    let r = (d.depth - 0.12).min(0.86).min(d.half - x.abs() - 0.07);
    rib(
        m,
        [
            (p(0.), r * 0.73),
            (p(0.34), r),
            (p(1.36), r),
            (p(1.68), r * 0.81),
            (p(1.98), 0.29),
            (p(h), 0.24),
            (p(h + 0.19), 0.4),
        ],
        copper(),
    )?;
    for (y, r, tint) in [
        (0.23, r, iron()),
        (0.48, r + 0.05, brass()),
        (1.26, r + 0.05, patina()),
        (1.84, r * 0.49 + 0.18, brass()),
        (h + 0.13, 0.43, patina()),
    ] {
        rib(m, [(p(y), r), (p(y + 0.105), r)], tint)?;
    }
    rib(m, [(p(h + 0.23), 0.32), (p(h + 0.25), 0.33)], iron())?;
    // Only the first few well-separated stacks tap the town's steam budget.
    let vent = p(h + 0.26);
    if batch.vents.len() < 5
        && batch
            .vents
            .iter()
            .all(|v| v.distance_squared(vent) > 22. * 22.)
    {
        batch.vents.push(vent);
    }
    let elbow = q(h - 0.3);
    let step = d.u * x.signum();
    rib(
        m,
        [
            (p(h - 0.3), 0.18),
            (elbow + step * 0.48, 0.18),
            (elbow + step * 0.15 - Y * 0.09, 0.18),
            (elbow - Y * 0.32, 0.18),
            (q(1.28), 0.18),
            (q(1.16), 0.34),
            (q(0.), 0.36),
        ],
        patina(),
    )?;
    for y in [0.12, 1., 1.41] {
        let r = if y > 1.3 { 0.24 } else { 0.41 };
        rib(m, [(q(y), r), (q(y + 0.11), r)], brass())?;
    }
    valve(m, q(1.51), d.u, -d.v, 0.34)?;
    let sight = p(0.59) - d.v * (r * 0.91);
    beam(
        &mut batch.glow,
        sight,
        sight + Y * 0.58,
        0.135,
        rgb(252, 137, 35),
    )?;
    for y in [0., 0.58] {
        let end = sight + Y * y;
        beam(m, end - d.v * 0.11, end + d.v * 0.21, 0.19, iron())?;
    }
    Ok(())
}

/// Lean-to winding house with a pulley over the open end of the deck.
fn loft(batch: &mut Batch, d: &Deck, sign: f32) -> EngineResult<()> {
    let a = d.half * 0.62;
    let depth = d.depth * 0.67;
    let mid = d.at(-sign * d.half * 0.26, 0., 0.17);
    let at = |x, y, z| mid + d.u * x + Y * y + d.v * z;
    let axes = [d.u, Y, d.v];
    let wood = rgb(137, 63, 34);
    add_turned_box(
        &mut batch.wood,
        at(0., 0.72, 0.),
        axes,
        Vec3::new(a, 0.72, depth),
        wood,
    )?;
    let m = &mut batch.frame;
    // The high side of the roof looks over the street.
    let slope = 0.36;
    let top = |z: f32| 1.93 - slope * z;
    for side in SIDES {
        for end in SIDES {
            let z = depth * end;
            beam(
                m,
                at(side * a, 0., z),
                at(side * a, top(z), z),
                0.17,
                iron(),
            )?;
        }
        beam(
            m,
            at(side * a, 0.24, depth),
            at(side * a, 1.3, -depth),
            0.12,
            brass(),
        )?;
    }
    // Keep broad panes dimmer than the point-like gauge lights.
    for i in 0..8 {
        let x = (i as f32 - 3.5) * a * 0.25;
        let tint = match i {
            0 | 5 => rgb(54, 34, 18),
            1 | 2 | 6 => rgb(101, 65, 28),
            _ => rgb(80, 46, 21),
        };
        add_turned_box(
            &mut batch.glow,
            at(x, 1.61, -depth),
            axes,
            Vec3::new(a * 0.124, 0.25, 0.035),
            tint,
        )?;
    }
    beam(m, at(-a, 1.88, -depth), at(a, 1.88, -depth), 0.109, brass())?;
    for side in SIDES {
        let x = side * a;
        beam(
            m,
            at(x, 0.2, -depth),
            at(x * 0.27, 1.31, -depth),
            0.115,
            patina(),
        )?;
    }
    beam(m, at(-a, 1.34, -depth), at(a, 1.34, -depth), 0.18, iron())?;
    for i in -3..=3 {
        let x = i as f32 * a / 4.;
        beam(
            m,
            at(x, 1.36, -depth),
            at(x, top(-depth), -depth),
            0.119,
            patina(),
        )?;
    }
    let along = (d.v - Y * slope).normalize();
    let up = (Y + d.v * slope).normalize();
    add_turned_box(
        m,
        at(0., top(0.), 0.),
        [d.u, up, along],
        Vec3::new(a + 0.21, 0.104, depth * 1.07 + 0.25),
        patina(),
    )?;
    for i in -4..=4 {
        let x = i as f32 * a / 4.;
        let seam = |z| at(x, top(z) + 0.101, z);
        beam(m, seam(-depth - 0.18), seam(depth + 0.18), 0.074, brass())?;
    }
    let post = d.at(sign * (d.half - 0.52), 0., 0.);
    let tip = post + Y * 2.39 - d.v * (d.depth + 0.44);
    beam(m, post, post + Y * 2.5, 0.21, iron())?;
    beam(
        &mut batch.wood,
        post + Y * 2.39 + d.v * 0.63,
        tip,
        0.18,
        wood,
    )?;
    beam(m, post + Y * 1.16, tip + d.v * 0.35, 0.135, patina())?;
    rib(
        m,
        [(tip - d.u * 0.15, 0.27), (tip + d.u * 0.15, 0.27)],
        brass(),
    )?;
    valve(m, post + Y * 0.94, d.v, d.u * sign, 0.29)?;
    let load = tip - Y * 1.35;
    beam(m, tip, load, 0.046, iron())?;
    rib(
        m,
        [
            (load, 0.14),
            (load - Y * 0.24, 0.24),
            (load - Y * 0.48, 0.19),
        ],
        copper(),
    )?;
    beam(
        m,
        load - Y * 0.4 - d.u * 0.22,
        load - Y * 0.4 + d.u * 0.22,
        0.09,
        brass(),
    )
}
