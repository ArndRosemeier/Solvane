//! A second, smaller scale than culture. Follow the inhabitants' work
//! along a street, out to their barns and into the hill homes.
use super::{
    crown::rib, facade::Plane, landmark, Batch, BuildingForm, BuildingKind, Overhangs, TownBuilding,
};
use crate::towns::landmarks::beam;
use engine::{
    prelude::*,
    settlement::building::{HouseShape, WallSide},
};
use solvane_areas::world::LocalWork::{self, *};

mod fittings;
mod shelter;

const Y: Vec3 = Vec3::Y;
const BOTH: [f32; 2] = [-1., 1.];

/// A bracketed projection, measured from the front edge of the shelter.
struct Bay {
    tip: Vec3,
    across: Vec3,
    out: Vec3,
    half: f32,
    depth: f32,
    work: LocalWork,
    grand: bool,
    dye: Color,
    balcony: bool,
}

fn colours(work: LocalWork) -> (Color, Color) {
    match work {
        Forestry => (rgb(34, 84, 66), rgb(74, 114, 80)),
        Coaching => (rgb(38, 75, 126), rgb(59, 95, 134)),
        Market => (rgb(158, 45, 34), rgb(201, 105, 38)),
        Orchard | HopFarm => (rgb(95, 121, 42), rgb(52, 101, 49)),
        Vigil => (rgb(92, 30, 40), rgb(56, 44, 52)),
        HotSprings => (rgb(35, 120, 128), rgb(47, 102, 107)),
        Hearth => (rgb(150, 44, 37), rgb(172, 70, 43)),
        RainGarden => (rgb(26, 128, 112), rgb(31, 103, 84)),
        Shipwrights => (rgb(36, 93, 125), rgb(38, 107, 114)),
        Ferry => (rgb(85, 59, 114), rgb(54, 48, 80)),
    }
}

// Use the same dye for street woodwork, doors and covers. Retain the
// existing plaster, masonry, quarter palettes and specialist buildings.
pub(super) fn dye(work: LocalWork, b: &mut TownBuilding) {
    if landmark(b) || b.style.people != 0 || !participates(work, b) {
        return;
    }
    let (a, c) = match work {
        Forestry => ([51, 95, 66], [64, 48, 30]),
        Coaching => ([55, 85, 134], [85, 54, 34]),
        Market => ([161, 66, 33], [104, 59, 35]),
        Orchard | HopFarm => ([94, 117, 43], [108, 64, 34]),
        Vigil => ([109, 36, 39], [50, 41, 38]),
        HotSprings => ([44, 116, 122], [73, 68, 57]),
        Hearth => ([151, 52, 37], [98, 49, 32]),
        RainGarden | Shipwrights | Ferry => return,
    };
    b.style.paint = Some(a);
    b.style.timber = Some(c);
}

fn participates(work: LocalWork, b: &TownBuilding) -> bool {
    use BuildingKind::*;
    match (work, b.kind) {
        (HopFarm, _) => matches!(b.kind, Farmhouse | Barn),
        (_, House | Cottage) => b.seed % 3 != 0,
        (_, Temple | Mill | Hall) => false,
        _ => true,
    }
}

impl Batch {
    pub(super) fn provide(
        &mut self,
        work: LocalWork,
        b: &TownBuilding,
        shell: &HouseShape,
        base: Vec3,
        (u, v): (Vec3, Vec3),
        space: &mut Overhangs<'_>,
    ) -> EngineResult<()> {
        if landmark(b) || b.style.people != 0 || b.style.awning.is_some() || !participates(work, b)
        {
            return Ok(());
        }
        let Some(level) = shell.storeys.first() else {
            return Ok(());
        };
        let Some(w) = level.walls.iter().find(|w| w.id == WallSide::Front) else {
            return Ok(());
        };
        let Some(door) = w.opens.iter().find(|o| o.door) else {
            return Ok(());
        };
        let plane = Plane::new(w, base, u, v);
        let x = (door.s0 + door.s1) as f32 * 0.5;
        let grand = matches!(
            b.kind,
            BuildingKind::Inn
                | BuildingKind::Workshop
                | BuildingKind::Farmhouse
                | BuildingKind::Bakery
                | BuildingKind::Barn
        );
        let half = (x.min(plane.len - x) - 0.25).min(if grand { 3.15 } else { 1.85 });
        // Leave the entire swing and lintel clear. The braces run above
        // all openings, with extra headroom for the pendant at each end.
        let top = w.opens.iter().map(|o| o.t1 as f32).fold(2.35, f32::max);
        // Engine scales the door with storey height. An arcade can
        // leave as little as 45 cm between its crown and the next floor.
        let high = level.y1 as f32;
        let y = top + 0.13;
        if half < 1.1 || high - y < 0.30 || y < 2.67 || (work == Market && grand && y < 2.92) {
            return Ok(());
        }
        let depth = if grand { 2.35 } else { 1.53 };
        let wall = plane.origin + plane.along * x + Y * y;
        let reach = plane.out * (depth + 0.46) * 0.5;
        if !space.claim(b.id, wall + reach, plane.along * (half + 0.24), reach) {
            return Ok(());
        }
        let (a, c) = colours(work);
        let bay = Bay {
            balcony: shell.balcony.is_some(),
            tip: wall + plane.out * depth,
            across: plane.along,
            out: plane.out,
            half,
            depth,
            work,
            grand,
            dye: if b.seed & 1 == 0 { a } else { c },
        };
        bay.shelter(self)?;
        bay.fittings(self)
    }

    /// The round opening is centred at the cut face. A bowed trellis
    /// crosses above its stone surround, between the first two windows.
    pub(super) fn bower(
        &mut self,
        b: &TownBuilding,
        base: Vec3,
        u: Vec3,
        out: Vec3,
        work: Option<LocalWork>,
        space: &mut Overhangs<'_>,
    ) -> EngineResult<()> {
        debug_assert_eq!(b.form, BuildingForm::Burrow);
        if !matches!(work, Some(Orchard)) {
            return Ok(());
        }
        let wall = base + out * b.hv as f32;
        if !space.claim(b.id, wall + out * 0.68, u * 1.52, out * 0.68) {
            return Ok(());
        }
        let oak = rgb(107, 62, 34);
        let arc = |i: f32| wall + u * (1.22 * i) + Y * (2.49 - 0.58 * i * i);
        for s in BOTH {
            let foot = arc(s);
            beam(
                &mut self.wood,
                foot - Y * 0.68,
                foot + out * 1.03,
                0.12,
                oak,
            )?;
        }
        for d in [0., 1.04] {
            for i in -4..4 {
                let p = arc(i as f32 * 0.25) + out * d;
                let q = arc((i + 1) as f32 * 0.25) + out * d;
                beam(&mut self.wood, p, q, 0.11, oak)?;
            }
        }
        for i in -4..=4 {
            let p = arc(i as f32 * 0.25);
            beam(&mut self.wood, p - out * 0.12, p + out * 1.19, 0.075, oak)?;
            self.fruit(p + out * 1.08, i + ((b.seed & 3) as i32))?;
        }
        Ok(())
    }

    fn fruit(&mut self, p: Vec3, i: i32) -> EngineResult<()> {
        self.leaves
            .push((p - Y * 0.21, 0.57 + 0.14 * (i & 1) as f32));
        if i % 3 != 0 {
            let red = if i & 1 == 0 {
                rgb(188, 53, 25)
            } else {
                rgb(223, 145, 39)
            };
            beam(&mut self.wood, p, p - Y * 0.15, 0.024, rgb(87, 66, 29))?;
            rib(
                &mut self.frame,
                [
                    (p - Y * 0.09, 0.04),
                    (p - Y * 0.15, 0.103),
                    (p - Y * 0.22, 0.066),
                    (p - Y * 0.235, 0.025),
                ],
                red,
            )?;
        }
        Ok(())
    }
}
