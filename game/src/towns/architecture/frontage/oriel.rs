//! Grow a workshop out around one or two real windows. The inner panes
//! keep their light and view, and the extension never needs a new room.
use super::super::{
    crown::panel,
    works::{brass, copper, iron, patina},
    Overhangs,
};
use super::{beam, workshop::Riser, Batch, Front, TownBuilding, WallOpening, Y};
use engine::prelude::*;

struct Bay<'a> {
    windows: &'a [WallOpening],
    left: f32,
    right: f32,
    depth: f32,
    sill: f32,
    lintel: f32,
}

impl<'a> Bay<'a> {
    fn fit(
        front: &Front,
        windows: &'a [WallOpening],
        seed: u32,
        pipe: Option<Riser>,
    ) -> Option<Self> {
        let first = windows.first()?;
        let last = windows.last()?;
        let sill = first.t0 as f32;
        let lintel = first.t1 as f32;
        if sill < 0.72
            || lintel > front.h - 0.58
            || windows
                .windows(2)
                .any(|pair| pair[1].s0 - pair[0].s1 < 0.27)
            || windows
                .iter()
                .any(|o| o.door || o.t0 != first.t0 || o.t1 != first.t1 || o.s1 - o.s0 < 0.65)
        {
            return None;
        }
        let margin = 0.46 + ((seed >> 9) % 4) as f32 * 0.095;
        let left = (first.s0 as f32 - margin).max(0.31).max(
            pipe.filter(|p| p.centre < first.s0 as f32)
                .map_or(0., |p| p.centre + 0.46),
        );
        let right = (last.s1 as f32 + margin).min(front.plane.len - 0.31).min(
            pipe.filter(|p| p.centre > last.s1 as f32)
                .map_or(front.plane.len, |p| p.centre - 0.46),
        );
        if first.s0 as f32 - left < 0.27
            || right - (last.s1 as f32) < 0.27
            || pipe.is_some_and(|p| p.centre >= left && p.centre <= right)
        {
            return None;
        }
        let depth = 0.94 + ((seed >> 13) % 4) as f32 * 0.18;
        Some(Self {
            windows,
            left,
            right,
            depth,
            sill,
            lintel,
        })
    }

    fn piers(&self, f: &Front, b: &mut Batch, paint: Color, seed: u32) -> EngineResult<()> {
        let (l, r, d) = (self.left, self.right, self.depth);
        let top = self.lintel + 0.22;
        let pos = |x, y| f.pos(x, y, d);
        // Fill only the solid piers. Keep the whole rectangle of each
        // engine window clear all the way to the projected face.
        let mut start = l;
        for (i, x) in self
            .windows
            .iter()
            .map(|o| o.s0 as f32)
            .chain([r])
            .enumerate()
        {
            let w = x - start - 0.08;
            let mid = (start + x) * 0.5;
            let y = (self.sill + self.lintel) * 0.5;
            f.wall_piece(
                &mut b.wood,
                mid,
                y,
                w,
                self.lintel - self.sill + 0.1,
                d + 0.02,
                paint,
            )?;
            for edge in [start + 0.072, x - 0.072] {
                beam(
                    &mut b.frame,
                    pos(edge, self.sill - 0.03),
                    pos(edge, top - 0.02),
                    0.105,
                    iron(),
                )?;
            }
            if w > 0.88 && seed & 256 != 0 {
                f.gauge(b, pos(mid, y) + f.plane.out * 0.135, (w * 0.42).min(0.54))?;
            } else if w > 0.63 {
                for j in -2..=2 {
                    let h = y + j as f32 * 0.19;
                    beam(
                        &mut b.frame,
                        pos(start + 0.16, h),
                        pos(x - 0.16, h),
                        0.13,
                        patina(),
                    )?;
                }
            }
            if let Some(o) = self.windows.get(i) {
                start = o.s1 as f32;
            }
        }
        Ok(())
    }

    fn draw(&self, f: &Front, b: &mut Batch, seed: u32) -> EngineResult<()> {
        let (l, r, d) = (self.left, self.right, self.depth);
        let timber = rgb(98, 49, 28);
        let paint = [
            rgb(167, 65, 30),
            rgb(205, 128, 45),
            rgb(45, 133, 117),
            rgb(172, 105, 62),
        ][(seed >> 6) as usize % 4];
        let top = self.lintel + 0.22;
        let pos = |x, y| f.pos(x, y, d);
        let centre = (l + r) * 0.5;
        // A deep boarded apron, with a pair of flaring knees beneath it.
        f.wall_piece(
            &mut b.wood,
            centre,
            // Up into the sill board, clear of the windows' own sills.
            (self.sill + 0.355) * 0.5,
            r - l,
            self.sill - 0.475,
            d + 0.02,
            paint,
        )?;
        f.wall_piece(
            &mut b.frame,
            centre,
            self.sill - 0.072,
            r - l + 0.12,
            0.12,
            d + 0.14,
            patina(),
        )?;
        f.wall_piece(
            &mut b.wood,
            centre,
            0.31,
            r - l + 0.13,
            0.15,
            d + 0.12,
            timber,
        )?;
        f.wall_piece(
            &mut b.wood,
            centre,
            top - 0.09,
            r - l,
            0.18,
            d + 0.045,
            timber,
        )?;
        self.piers(f, b, paint, seed)?;
        let n = ((r - l) / 0.42).ceil() as usize;
        for i in 1..n {
            let x = l + (r - l) * i as f32 / n as f32;
            beam(
                &mut b.frame,
                pos(x, 0.36),
                pos(x, self.sill - 0.1),
                0.047,
                copper(),
            )?;
        }
        for (x, sign) in [(l, 1.), (r, -1.)] {
            let knee = x + sign * 0.18;
            let root = f.pos(knee, 0.056, 0.);
            let tip = f.pos(knee, 0.35, d + 0.12);
            beam(&mut b.frame, root, tip, 0.17, iron())?;
            beam(&mut b.frame, tip, tip + Y * 0.17, 0.213, brass())?;
            let edge = x + 0.062 * sign;
            beam(
                &mut b.frame,
                pos(edge, 0.32),
                pos(edge, top),
                0.177,
                patina(),
            )?;
            beam(
                &mut b.frame,
                f.pos(edge, self.sill, 0.),
                pos(edge, top - 0.11),
                0.1,
                brass(),
            )?;
            for h in [0.35, self.sill, top - 0.18] {
                beam(
                    &mut b.frame,
                    pos(edge, h),
                    pos(edge, h + 0.105),
                    0.213,
                    brass(),
                )?;
            }
        }
        f.copper_hood(b, l - 0.13, r + 0.13, top + 0.02, d + 0.22, seed)
    }
}

impl Front {
    pub(super) fn oriel(
        &self,
        batch: &mut Batch,
        house: &TownBuilding,
        holes: &[WallOpening],
        pipe: Option<Riser>,
        space: &mut Overhangs<'_>,
    ) -> EngineResult<bool> {
        let seed = house.seed;
        let count = if seed & 32 == 0 { 2 } else { 1 };
        for n in (1..=count).rev() {
            let mut choices = holes.windows(n);
            while let Some(windows) = if seed & 8 == 0 {
                choices.next()
            } else {
                choices.next_back()
            } {
                let Some(bay) = Bay::fit(self, windows, seed, pipe) else {
                    continue;
                };
                let reach = (bay.depth + 0.34) * 0.5;
                let centre = self.pos((bay.left + bay.right) * 0.5, 0., reach);
                if space.claim(
                    house.id,
                    centre,
                    self.plane.along * ((bay.right - bay.left) * 0.5 + 0.24),
                    self.plane.out * reach,
                ) {
                    bay.draw(self, batch, seed)?;
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The same folded metal cap shelters a single-storey counter. Its
    /// profile alternates between a raised vent and an off-centre ridge.
    pub(super) fn copper_hood(
        &self,
        b: &mut Batch,
        l: f32,
        r: f32,
        y: f32,
        d: f32,
        seed: u32,
    ) -> EngineResult<()> {
        let width = r - l;
        // Allow for the rise at the wall and the full width of the ridge trim.
        let lift = (self.h - y - 0.18).min(width * 0.32).min(0.87);
        let short = if seed & 1 == 0 { 0.33 } else { 0.67 };
        let peak = l + short * width;
        let top = |x| self.pos(x, y, d);
        let raised = |x| top(x) + Y * lift;
        let flat = seed & 256 != 0;
        let line: &[Vec3] = if flat {
            &[
                top(l),
                raised(l + 0.19 * width),
                raised(r - 0.19 * width),
                top(r),
            ]
        } else {
            &[top(l), raised(peak), top(r)]
        };
        let rear = |p: Vec3| p - self.plane.out * d + Y * 0.055;
        let dye = if seed & 16 == 0 { patina() } else { copper() };
        let m = &mut b.frame;
        for segment in line.windows(2) {
            let (a, z) = (segment[0], segment[1]);
            panel(m, [rear(a), rear(z), z], dye)?;
            panel(m, [rear(a), z, a], dye)?;
            beam(m, a, z, 0.13, brass())?;
            let count = (a.distance(z) / 0.59).ceil() as usize;
            for j in 0..count {
                let t = j as f32 / count as f32;
                beam(
                    m,
                    rear(a).lerp(rear(z), t),
                    a.lerp(z, t),
                    if j == 0 { 0.12 } else { 0.055 },
                    if j == 0 { brass() } else { iron() },
                )?;
            }
        }
        beam(m, rear(top(r)), top(r), 0.132, brass())?;
        for pair in line[1..].windows(2) {
            panel(&mut b.wood, [top(l), pair[0], pair[1]], rgb(88, 45, 24))?;
        }
        // Each bar of the frame stands its own depth out, never two alike.
        beam(m, top(l), top(r), 0.142, iron())?;
        if flat {
            for i in 1..=4 {
                let x = l + width * (0.1 + 0.16 * i as f32);
                beam(m, top(x), raised(x), 0.08, self.body)?;
            }
            if lift > 0.33 {
                let at = |t| top(l + t * width) + Y * (lift * 0.47) + self.plane.out * 0.018;
                beam(&mut b.glow, at(0.26), at(0.74), 0.081, rgb(115, 59, 18))?;
            }
        } else {
            beam(m, top(peak), raised(peak), 0.096, brass())?;
            for end in [l, r] {
                beam(
                    m,
                    top(peak),
                    raised(peak).lerp(top(end), 0.47),
                    0.071,
                    self.body,
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Plane, Street};
    use super::*;

    fn wall() -> Front {
        Front::new(
            Plane {
                origin: Vec3::ZERO,
                along: Vec3::X,
                out: -Vec3::Z,
                len: 7.,
            },
            3.6,
            Street::Still,
        )
    }

    #[test]
    fn both_panes_stay_open_to_the_street() -> EngineResult<()> {
        let f = wall();
        let windows = [1., 4.].map(|s0| WallOpening {
            s0,
            s1: s0 + 1.,
            t0: 0.91,
            t1: 2.41,
            door: false,
        });
        for seed in [0, 256] {
            let bay = Bay::fit(&f, &windows, seed, None).unwrap();
            let mut batch = Batch::default();
            bay.draw(&f, &mut batch, seed)?;
            let mut faces = 0;
            for mesh in [batch.wood, batch.frame, batch.glow] {
                if mesh.face_count() == 0 {
                    continue;
                }
                faces += mesh.face_count();
                let built = mesh.build();
                assert!(built.normals.iter().all(|n| n.is_finite()));
                for tri in built.indices.chunks_exact(3) {
                    let pts = [0, 1, 2].map(|i| built.positions[tri[i] as usize]);
                    assert!(
                        pts.iter()
                            .all(|p| p.is_finite() && p.x >= 0. && p.x <= f.plane.len && p.y < f.h),
                        "{pts:?}"
                    );
                    for o in windows {
                        assert!(
                            pts.iter().all(|p| p.x <= o.s0 as f32)
                                || pts.iter().all(|p| p.x >= o.s1 as f32)
                                || pts.iter().all(|p| p.y <= o.t0 as f32)
                                || pts.iter().all(|p| p.y >= o.t1 as f32),
                            "obstructed pane {o:?} with {pts:?}"
                        );
                    }
                }
            }
            assert!(faces < 950, "{faces} faces");
        }
        Ok(())
    }

    #[test]
    fn shop_caps_stay_above_the_door_and_inside_their_mounts() -> EngineResult<()> {
        for seed in [4, 5, 21, 260] {
            let f = wall();
            let mut batch = Batch::default();
            f.copper_hood(&mut batch, 0.12, 6.7, 2.95, 1.36, seed)?;
            let (low, high) = batch.frame.bounds().unwrap();
            assert!(low.x >= 0. && high.x <= 7. && low.y > 2.8 && high.y < f.h);
            assert!(low.z < -1.32);
        }
        Ok(())
    }
}
