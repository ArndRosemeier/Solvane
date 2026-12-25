//! Supports and thresholds follow real gaps in the walls. Work in metres
//! along a wall, leaving party walls, moving doors and windows untouched.
use super::{facade::Plane, Batch, Street};
use crate::dungeon::add_turned_box_on_wall;
use crate::towns::landmarks::beam;
use engine::{
    prelude::*,
    settlement::{
        building::{HouseShape, WallOpening, WallSide},
        town::TownBuilding,
    },
};
mod oriel;
mod shade;
mod terrace;
mod workshop;

const Y: Vec3 = Vec3::Y;

/// Clear intervals in metres along a wall, after projecting every relevant
/// opening. A tall pipe must also miss the windows on the floors above.
fn gaps(len: f32, openings: impl Iterator<Item = (f32, f32)>) -> Vec<(f32, f32)> {
    let mut holes: Vec<_> = openings.collect();
    holes.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut spans = Vec::new();
    let mut start = 0.04f32;
    for (a, b) in holes.into_iter().chain([(len, len)]) {
        if a - start > 0.12 {
            spans.push((start, a - 0.04));
        }
        start = start.max(b + 0.04);
    }
    spans
}

/// A pier hugs an outside corner and centres itself between openings.
/// The inward sign lets a post lean without crossing a window or doorway.
struct Support {
    x: f32,
    width: f32,
    inward: f32,
}

fn supports(
    len: f32,
    holes: &[WallOpening],
    outside: f32,
    inside: f32,
) -> impl Iterator<Item = Support> {
    let spans = gaps(len, holes.iter().map(|o| (o.s0 as f32, o.s1 as f32)));
    spans.into_iter().map(move |(l, r)| {
        let inward = if l < 0.05 {
            1.
        } else if r > len - 0.05 {
            -1.
        } else {
            0.
        };
        let width = (r - l).min(if inward == 0. { inside } else { outside });
        let x = (l + r - inward * (r - l - width)) * 0.5;
        Support { x, width, inward }
    })
}

/// How much wider a string course is than what it wraps: its ends stand proud.
const WRAP: f32 = 0.014;

struct Front {
    plane: Plane,
    h: f32,
    style: Street,
    body: Color,
    trim: Color,
}

impl Front {
    fn new(plane: Plane, h: f32, style: Street) -> Self {
        use Street::*;
        let (body, trim) = match style {
            StoneHall => (rgb(69, 78, 97), rgb(202, 144, 61)),
            Terrace => (rgb(110, 56, 40), rgb(228, 147, 55)),
            Eclipse => (rgb(53, 42, 71), rgb(173, 125, 89)),
            Still => (rgb(49, 102, 93), rgb(193, 103, 50)),
            WarTent => (rgb(104, 48, 35), rgb(59, 51, 52)),
            Longhouse => (rgb(91, 61, 44), rgb(217, 191, 145)),
            Timber => (rgb(105, 65, 41), rgb(178, 132, 72)),
            Quay => (rgb(44, 88, 84), rgb(183, 139, 72)),
            _ => unreachable!("canopies supply their own walls"),
        };
        Self {
            plane,
            h,
            style,
            body,
            trim,
        }
    }

    fn pos(&self, x: f32, y: f32, d: f32) -> Vec3 {
        self.plane.origin + self.plane.along * x + Y * y + self.plane.out * d
    }

    // Keep the back embedded even where the joist flares towards the road.
    // It is left out: only the wall is behind it.
    fn wall_piece(
        &self,
        m: &mut Mesh,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        d: f32,
        c: Color,
    ) -> EngineResult<()> {
        add_turned_box_on_wall(
            m,
            self.pos(x, y, d * 0.5 - 0.02),
            [self.plane.along, Y, -self.plane.out],
            Vec3::new(w, h, d) * 0.5,
            c,
        )
    }

    fn pier(&self, b: &mut Batch, x: f32, w: f32, h: f32) -> EngineResult<()> {
        use Street::*;
        let body = match self.style {
            Timber | Quay | Longhouse => &mut b.wood,
            Still => &mut b.frame,
            _ => &mut b.masonry,
        };
        let pier = |mesh: &mut Mesh, y: f32, ht: f32, width: f32, d: f32| {
            self.wall_piece(mesh, x, y, width * w, ht, d, self.body)
        };
        // A shaft ends a finger short of the storey's own beams and floors.
        match self.style {
            StoneHall | Terrace => {
                let depth = if self.style == StoneHall { 0.32 } else { 0.22 };
                pier(body, h * 0.5 + 0.005, h - 0.03, 0.68, depth)?;
                // The foot goes into the ground, the cap ends under the storey's top.
                pier(body, h * 0.13 - 0.015, h * 0.26 + 0.03, 1., depth + 0.07)?;
                pier(body, h - 0.235, 0.45, 1., depth + 0.06)?;
                for y in [h * 0.26, h - 0.46] {
                    self.wall_piece(
                        &mut b.frame,
                        x,
                        y,
                        w + WRAP,
                        0.072,
                        depth + 0.085,
                        self.trim,
                    )?;
                }
            }
            Eclipse => {
                pier(body, h * 0.5, h - 0.02, 0.85, 0.24)?;
                pier(body, 0.225, 0.51, 1., 0.31)?;
                self.wall_piece(
                    &mut b.frame,
                    x,
                    h * 0.5,
                    w * 0.17,
                    h - 0.35,
                    0.27,
                    self.trim,
                )?;
            }
            WarTent => {
                // Step the basalt shoe out to meet the splayed timber.
                // Keep its full width inside the gap beside the opening.
                pier(body, 0.31, 0.62, 1., 0.37)?;
                pier(body, 0.75, 0.26, 0.82, 0.3)?;
                let a = self.pos(x, 0.6, 0.23);
                let d = self.pos(x, h - 0.04, 0.39);
                beam(&mut b.wood, a, d, w * 0.72, rgb(82, 48, 34))?;
                for t in [0.13, 0.82] {
                    beam(
                        &mut b.frame,
                        a.lerp(d, t),
                        a.lerp(d, t + 0.058),
                        w * 0.94,
                        rgb(175, 96, 44),
                    )?;
                }
                self.wall_piece(&mut b.wood, x, h - 0.18, w - 0.02, 0.31, 0.57, self.trim)?;
            }
            Longhouse => {
                pier(body, h * 0.5, h - 0.02, 0.68, 0.18)?;
                beam(
                    &mut b.wood,
                    self.pos(x, 0.04, 0.26),
                    self.pos(x, h - 0.04, 0.14),
                    w * 0.48,
                    self.trim,
                )?;
                for y in [0.41, h - 0.39] {
                    self.wall_piece(&mut b.frame, x, y, w * 0.87, 0.135, 0.395, self.body)?;
                }
            }
            Still => {
                pier(body, h * 0.5, h - 0.02, 0.46, 0.22)?;
                for y in [0.36, h - 0.34] {
                    self.wall_piece(body, x, y, w, 0.16, 0.29, self.trim)?;
                }
            }
            _ => pier(body, h * 0.5, h - 0.02, 0.75, 0.18)?,
        }
        Ok(())
    }

    fn door(&self, b: &mut Batch, o: &WallOpening, holes: &[WallOpening]) -> EngineResult<()> {
        use Street::*;
        let (l, r, y) = (o.s0 as f32, o.s1 as f32, o.t1 as f32);
        let mut left = l;
        let mut right = self.plane.len - r;
        for other in holes {
            if other.s1 <= o.s0 {
                left = left.min(l - other.s1 as f32);
            }
            if other.s0 >= o.s1 {
                right = right.min(other.s0 as f32 - r);
            }
        }
        let w = (left.min(right) * 0.5 - 0.055).min(match self.style {
            StoneHall => 0.78,
            Terrace | Longhouse | WarTent => 0.56,
            Eclipse => 0.4,
            _ => 0.26,
        });
        let head = self.h - y - 0.06;
        if w < 0.11 || head < 0.18 {
            return Ok(());
        }
        let mid = (l + r) * 0.5;
        let width = r - l + 2. * w + 0.08;
        let bottom = y + 0.045;
        let ht = (head * 0.32).min(0.31);
        for x in [l - w * 0.5 - 0.04, r + w * 0.5 + 0.04] {
            self.pier(b, x, w, bottom)?;
        }
        match self.style {
            StoneHall | Terrace => {
                self.wall_piece(
                    &mut b.masonry,
                    mid,
                    bottom + ht * 0.5,
                    width,
                    ht,
                    0.38,
                    self.body,
                )?;
                self.wall_piece(
                    &mut b.frame,
                    mid,
                    bottom + ht,
                    width + WRAP,
                    0.08,
                    0.4,
                    self.trim,
                )?;
                let k = if self.style == StoneHall { 0.64 } else { 0.86 };
                self.wall_piece(
                    &mut b.masonry,
                    mid,
                    bottom + ht * 1.52,
                    width * k,
                    ht,
                    0.325,
                    self.body,
                )?;
                self.wall_piece(
                    &mut b.frame,
                    mid,
                    // The keystone stands proud of both courses, above and below.
                    bottom + ht + 0.005,
                    width * 0.14,
                    ht * 2. + 0.05,
                    0.42,
                    self.trim,
                )?;
            }
            Eclipse | Longhouse | WarTent => {
                let peak = self.pos(mid, bottom + head * 0.77, 0.2);
                for (s, x) in [(-1., l - 0.5 * w), (1., r + 0.5 * w)] {
                    let foot = self.pos(x, bottom + 0.09, 0.2);
                    if self.style == Eclipse {
                        let bend = foot.lerp(peak, 0.32) + Y * (head * 0.18);
                        beam(&mut b.frame, foot, bend, 0.12, self.trim)?;
                        beam(&mut b.frame, bend, peak, 0.12, self.trim)?;
                    } else {
                        beam(
                            &mut b.wood,
                            foot,
                            peak - self.plane.along * s * 0.17,
                            0.17,
                            self.trim,
                        )?;
                    }
                }
                self.wall_piece(
                    &mut b.frame,
                    mid,
                    bottom + 0.065,
                    width,
                    0.13,
                    0.27,
                    self.body,
                )?;
            }
            _ => {
                self.wall_piece(
                    &mut b.wood,
                    mid,
                    bottom + ht * 0.5,
                    width,
                    ht,
                    0.3,
                    self.body,
                )?;
                // Wraps the string course the port's fronts lay at the same height.
                self.wall_piece(
                    &mut b.frame,
                    mid,
                    bottom + ht + 0.0415,
                    width + WRAP,
                    0.097,
                    0.32,
                    self.trim,
                )?;
            }
        }
        Ok(())
    }

    fn wall(&self, b: &mut Batch, holes: &[WallOpening]) -> EngineResult<()> {
        let len = self.plane.len;
        let mut gap = [len * 0.5; 2];
        let mut top = 0f32;
        for o in holes {
            gap[0] = gap[0].min(o.s0 as f32);
            gap[1] = gap[1].min(len - o.s1 as f32);
            top = top.max(o.t1 as f32);
            if o.door {
                self.door(b, o, holes)?;
            } else if o.t0 > 0.21 {
                self.wall_piece(
                    &mut b.frame,
                    (o.s0 + o.s1) as f32 * 0.5,
                    o.t0 as f32 - 0.105,
                    (o.s1 - o.s0) as f32,
                    0.14,
                    0.21,
                    self.body,
                )?;
            }
        }
        for (i, d) in gap.into_iter().enumerate() {
            let w = (d * 0.5 - 0.05).min(match self.style {
                Street::StoneHall | Street::Terrace => 0.75,
                Street::Longhouse | Street::Eclipse => 0.48,
                Street::WarTent => 0.83,
                _ => 0.29,
            });
            if w > 0.12 {
                let x = w * 0.5 + 0.025;
                self.pier(b, if i == 0 { x } else { len - x }, w, self.h)?;
            }
        }
        if self.h - top > 0.26 {
            self.wall_piece(
                &mut b.frame,
                len * 0.5,
                self.h - 0.125,
                len - 0.02,
                0.21,
                0.245,
                self.body,
            )?;
        }
        Ok(())
    }
}

impl Batch {
    pub(super) fn frontage(
        &mut self,
        profile: super::Profile,
        b: &TownBuilding,
        shell: &HouseShape,
        base: Vec3,
        (u, v): (Vec3, Vec3),
        space: &mut super::Overhangs<'_>,
    ) -> EngineResult<()> {
        let style = profile.craft.supports;
        let riser = if profile.still() {
            workshop::Riser::fit(shell, 2. * b.hu as f32)
        } else {
            None
        };
        let mut projected = false;
        for level in &shell.storeys {
            for w in &level.walls {
                if b.attached && matches!(w.id, WallSide::Left | WallSide::Right) {
                    continue;
                }
                let plane = Plane::new(w, base + Y * level.y0 as f32, u, v);
                let height = (level.y1 - level.y0) as f32;
                if w.id == WallSide::Front && level.y0 == 0. {
                    use super::Entrance;
                    let top = w.opens.iter().map(|o| o.t1 as f32).fold(2.26, f32::max);
                    match profile.craft.entrance {
                        Entrance::Arcade => Front::new(plane, height, Street::Terrace)
                            .arcade(self, &w.opens, top)?,
                        Entrance::Hide => Front::new(plane, height, Street::WarTent)
                            .war_hide(self, &w.opens, top, b)?,
                        Entrance::Workshop => {
                            let front = Front::new(plane, height, Street::Still);
                            front.workshop(self, top, b, shell, riser)?;
                            front.wall(self, &w.opens)?;
                        }
                        Entrance::Wall => Front::new(plane, height, style).wall(self, &w.opens)?,
                    }
                    continue;
                }
                let front = Front::new(plane, height, style);
                if style == Street::Still
                    && level.y0 > 0.
                    && w.id != WallSide::Back
                    && !projected
                    && !b.style.balcony
                {
                    let pipe = if w.id == WallSide::Front { riser } else { None };
                    projected = front.oriel(self, b, &w.opens, pipe, space)?;
                }
                if style == Street::WarTent
                    && w.id == WallSide::Front
                    && level.y0 > 0.
                    && !b.style.balcony
                    && b.seed % 4 != 0
                {
                    front.standard(self, &w.opens, b.seed)?;
                }
                front.wall(self, &w.opens)?;
            }
        }
        Ok(())
    }
}

#[test]
fn riser_avoids_overlapping_windows_on_different_floors() {
    let clear = gaps(8., [(3.5, 6.), (0., 2.), (2.5, 4.), (7., 8.)].into_iter());
    assert_eq!(clear, vec![(2.04, 2.46), (6.04, 6.96)]);
}
