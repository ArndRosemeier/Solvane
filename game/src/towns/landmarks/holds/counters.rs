//! Countertop work is in the keeper's frame. All pieces sit on the
//! existing slab, leaving both sides of the counter open to visitors.
use super::*;
use solvane_areas::world::VenueKind;

struct Bench {
    top: Vec3,
    across: Vec3,
    front: Vec3,
    trim: Color,
}

impl Works<'_> {
    pub(super) fn furnish(
        &mut self,
        top: Vec3,
        across: Vec3,
        front: Vec3,
        trim: Color,
        kind: VenueKind,
    ) -> EngineResult<()> {
        let bench = Bench {
            top,
            across,
            front,
            trim,
        };
        match (self.site.style, kind) {
            (Style::Forge, VenueKind::Hall) => bench.anvil(self),
            (Style::Forge, VenueKind::Market) => bench.scales(self),
            (Style::Moot, VenueKind::Market) => bench.kettle(self),
            (Style::Moot, VenueKind::Hall) => bench.shields(self),
            (Style::Underroots, VenueKind::Hall) => bench.chimes(self),
            (Style::Underroots, VenueKind::Market) => bench.scales(self),
            _ => bench.vigil(self),
        }
    }
}

impl Bench {
    fn at(&self, x: f32, y: f32) -> Vec3 {
        self.top + self.across * x + Vec3::Y * y
    }

    fn size(&self, width: f32, h: f32, depth: f32) -> Vec3 {
        self.across.abs() * width + Vec3::Y * h + self.front.abs() * depth
    }

    fn anvil(&self, b: &mut Works<'_>) -> EngineResult<()> {
        let iron = rgb(66, 63, 68);
        let x = -1.32;
        for (height, width, thick) in [(0.11, 1.21, 0.22), (0.44, 0.62, 0.46), (0.82, 1.31, 0.36)] {
            b.metal
                .add_box(self.at(x, height), self.size(width, thick, 0.7), iron)?;
        }
        taper(
            &mut b.metal,
            self.at(x + 0.63, 0.81),
            self.at(x + 1.35, 0.95),
            0.23,
            0.04,
            iron,
            7,
        )?;
        b.metal.add_box(
            self.at(x, 1.),
            self.size(1.34, 0.08, 0.74),
            rgb(148, 151, 154),
        )?;
        let haft = self.at(1.56, 0.24);
        beam(
            &mut b.wood,
            haft,
            self.at(0.35, 0.08),
            0.16,
            rgb(129, 68, 31),
        )?;
        b.metal.add_box(haft, self.size(0.46, 0.49, 0.82), iron)?;
        self.bars(b, 2.1, 2)
    }

    fn bars(&self, b: &mut Works<'_>, x: f32, rows: usize) -> EngineResult<()> {
        for j in 0..rows {
            let count = rows - j;
            for k in 0..count {
                let p = self.at(x, 0.093 + j as f32 * 0.186)
                    + self.front * (k as f32 - (count - 1) as f32 * 0.5) * 0.295;
                b.metal
                    .add_box(p, self.size(0.61, 0.186, 0.28), self.trim)?;
            }
        }
        Ok(())
    }

    fn scales(&self, b: &mut Works<'_>) -> EngineResult<()> {
        let x = -1.13;
        let y = Vec3::Y;
        let p = self.at(x, 0.);
        taper(&mut b.metal, p, p + y * 0.26, 0.47, 0.19, self.trim, 8)?;
        beam(&mut b.metal, p, self.at(x, 1.77), 0.091, self.trim)?;
        let tip = |s: f32| self.at(x + s * 0.83, 1.49 + s * 0.1);
        beam(&mut b.metal, tip(-1.), tip(1.), 0.083, self.trim)?;
        for s in SIDES {
            let pan = tip(s) - y * 0.76;
            taper(&mut b.metal, pan - y * 0.18, pan, 0.18, 0.4, self.trim, 10)?;
            for d in [self.across, -self.across, self.front, -self.front] {
                beam(&mut b.metal, tip(s), pan + d * 0.38, 0.026, self.trim)?;
            }
        }
        self.bars(b, 1.36, 3)?;
        self.bars(b, 2.1, 2)
    }

    fn kettle(&self, b: &mut Works<'_>) -> EngineResult<()> {
        let iron = rgb(57, 46, 43);
        for x in [-1.34, 1.55] {
            let r = if x < 0. { 0.54 } else { 0.37 };
            let p = self.at(x, 0.);
            let up = Vec3::Y * r;
            taper(&mut b.metal, p, p + up * 0.54, r * 0.57, r, iron, 10)?;
            taper(
                &mut b.metal,
                p + up * 0.54,
                p + up * 1.35,
                r,
                r * 0.83,
                iron,
                10,
            )?;
            taper(
                &mut b.metal,
                p + up * 1.29,
                p + up * 1.47,
                r * 0.91,
                r * 0.91,
                self.trim,
                10,
            )?;
            let lip = p + up * 1.46;
            taper(
                &mut b.wood,
                lip,
                lip + up * 0.03,
                r * 0.8,
                r * 0.8,
                rgb(116, 51, 19),
                10,
            )?;
            beam(
                &mut b.wood,
                lip,
                lip + up * 1.11 + self.across * 0.54,
                0.092,
                rgb(114, 61, 23),
            )?;
            for s in SIDES {
                let handle = p + up + s * self.across * r;
                beam(
                    &mut b.metal,
                    handle - self.across * 0.23,
                    handle + self.across * 0.23,
                    0.12,
                    iron,
                )?;
            }
        }
        Ok(())
    }

    fn shields(&self, b: &mut Works<'_>) -> EngineResult<()> {
        for s in SIDES {
            let p = self.at(s * 1.66, 0.77);
            let d = self.front;
            taper(&mut b.metal, p - d * 0.17, p, 0.78, 0.78, self.trim, 12)?;
            taper(
                &mut b.wood,
                p,
                p + d * 0.04,
                0.68,
                0.68,
                rgb(118, 44, 31),
                12,
            )?;
            taper(
                &mut b.metal,
                p + d * 0.04,
                p + d * 0.28,
                0.26,
                0.13,
                self.trim,
                8,
            )?;
            for a in [self.across, Vec3::Y] {
                beam(
                    &mut b.metal,
                    p + d * 0.06 - a * 0.7,
                    p + d * 0.06 + a * 0.7,
                    0.07,
                    self.trim,
                )?;
            }
        }
        Ok(())
    }

    fn chimes(&self, b: &mut Works<'_>) -> EngineResult<()> {
        for s in SIDES {
            let x = s * 1.63;
            for t in SIDES {
                let foot = self.at(x + t * 0.66, 0.);
                beam(
                    &mut b.wood,
                    foot,
                    foot + Vec3::Y * 2.35,
                    0.11,
                    rgb(64, 41, 71),
                )?;
            }
            beam(
                &mut b.metal,
                self.at(x - 0.8, 2.32),
                self.at(x + 0.8, 2.32),
                0.11,
                self.trim,
            )?;
            for i in -2..=2 {
                let k = i as f32;
                let top = self.at(x + k * 0.241, 2.32);
                let end = top - Vec3::Y * (1.68 - 0.37 * k.abs());
                taper(&mut b.metal, top, end, 0.056, 0.089, self.trim, 6)?;
                taper(
                    &mut b.lights,
                    end,
                    end - Vec3::Y * 0.2,
                    0.089,
                    0.014,
                    rgb(166, 99, 199),
                    6,
                )?;
            }
        }
        Ok(())
    }

    fn vigil(&self, b: &mut Works<'_>) -> EngineResult<()> {
        let flame = if b.site.style == Style::Underroots {
            rgb(169, 107, 225)
        } else {
            rgb(255, 154, 58)
        };
        for s in SIDES {
            let foot = self.at(s * 1.7, 0.);
            taper(
                &mut b.metal,
                foot,
                foot + Vec3::Y * 0.13,
                0.46,
                0.42,
                self.trim,
                10,
            )?;
            for (dx, h) in [(-0.25, 0.76), (0., 1.14), (0.25, 0.54)] {
                let p = foot + self.across * dx;
                let wick = p + Vec3::Y * h;
                taper(
                    &mut b.carved,
                    p + Vec3::Y * 0.12,
                    wick,
                    0.107,
                    0.1,
                    rgb(240, 218, 156),
                    7,
                )?;
                taper(
                    &mut b.lights,
                    wick,
                    wick + Vec3::Y * 0.27,
                    0.081,
                    0.009,
                    flame,
                    5,
                )?;
            }
        }
        Ok(())
    }
}
