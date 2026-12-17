//! Built on the existing weather roof, in the plot's actual frame.
//! Normalised horizontal coordinates stop inside the party walls. Heights
//! are metres above the wall plate, so ornament never blocks a threshold.
use super::{crown::rib, Batch, Street};
use crate::{dungeon::add_turned_box, towns::landmarks::beam};
use engine::{
    prelude::*,
    settlement::{
        building::{roof_rise, HouseShape},
        town::{RoofCover, TownBuilding},
    },
};
mod watch;
pub(in crate::towns) use watch::tusk;

const SIDES: [f32; 2] = [-1., 1.];
const Y: Vec3 = Vec3::Y;

/// Shared anchor for the kettle and the copper return to the street.
pub(super) fn kettle(seed: u32, half: f32, depth: f32) -> (f32, f32) {
    let side = if seed & 1 == 0 { 1. } else { -1. };
    (half * side * 0.43, depth * 0.285)
}

struct Bay {
    centre: Vec3,
    across: Vec3,
    into: Vec3,
    rise: f32,
    seed: u32,
}

impl Bay {
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.centre + self.across * x + Y * y + self.into * z
    }

    fn slab(
        &self,
        mesh: &mut Mesh,
        level: f32,
        half: f32,
        w: f32,
        d: f32,
        c: Color,
    ) -> EngineResult<()> {
        add_turned_box(
            mesh,
            self.centre + Y * level,
            [self.across.normalize(), Y, self.into.normalize()],
            Vec3::new(self.across.length() * w, half, self.into.length() * d),
            c,
        )
    }

    fn stepped(&self, b: &mut Batch, fire: bool) -> EngineResult<()> {
        let (stone, trim) = if fire {
            (rgb(99, 60, 55), rgb(222, 144, 63))
        } else {
            (rgb(72, 79, 94), rgb(166, 126, 69))
        };
        let count = if fire { 3 } else { 2 };
        let mut y = -0.08;
        for i in 0..count {
            let outer = 1. - i as f32 * if fire { 0.24 } else { 0.13 };
            let h = if i == 0 {
                self.rise + 0.29
            } else if fire {
                0.53
            } else {
                0.37
            };
            self.slab(&mut b.masonry, y + h * 0.5, h * 0.5, outer, outer, stone)?;
            y += h;
            self.slab(&mut b.frame, y, 0.07, outer + 0.019, outer + 0.019, trim)?;
        }
        if fire {
            let lip = self.at(0., y + 0.18, 0.);
            let r = self.across.length().min(self.into.length()) * 0.33;
            for i in 0..8 {
                let edge = |j| {
                    let a = j as f32 * std::f32::consts::FRAC_PI_4;
                    lip + (self.across.normalize() * a.cos() + self.into.normalize() * a.sin()) * r
                };
                beam(&mut b.frame, edge(i), edge(i + 1), 0.29, trim)?;
                if self.seed % 4 == 0 {
                    beam(
                        &mut b.glow,
                        edge(i) + Y * 0.14,
                        edge(i + 1) + Y * 0.14,
                        0.085,
                        rgb(192, 75, 18),
                    )?;
                }
            }
        } else {
            for s in SIDES {
                for t in SIDES {
                    let foot = self.at(0.84 * s, -0.09, t * 0.84);
                    beam(&mut b.masonry, foot, foot + Y * (y + 0.48), 0.64, stone)?;
                    beam(
                        &mut b.frame,
                        foot + Y * y,
                        foot + Y * (y + 0.13),
                        0.68,
                        trim,
                    )?;
                }
            }
        }
        Ok(())
    }

    fn eclipse(&self, b: &mut Batch) -> EngineResult<()> {
        let stone = rgb(54, 44, 74);
        let edge = rgb(177, 134, 91);
        self.slab(
            &mut b.masonry,
            self.rise * 0.5,
            0.14 + self.rise * 0.5,
            1.,
            1.,
            stone,
        )?;
        self.slab(&mut b.frame, self.rise + 0.17, 0.055, 1.01, 1.01, edge)?;
        let h = 2.8 + (self.seed % 5) as f32 * 0.39;
        for s in SIDES {
            for t in SIDES {
                let p = self.at(s * 0.83, self.rise, t * 0.82);
                let height = if t < 0. { h } else { h * 0.59 };
                rib(
                    &mut b.masonry,
                    [
                        (p, 0.53),
                        (p + Y * height * 0.54, 0.34),
                        (p + Y * height, 0.035),
                    ],
                    stone,
                )?;
                let low = p - self.into.normalize() * 0.43 + Y * 0.25;
                beam(&mut b.frame, low, p + Y * height * 0.77, 0.115, edge)?;
            }
            let start = self.at(s * 0.83, self.rise + 0.21, -0.82);
            let peak = self.at(0., self.rise + h * 0.77, -0.82);
            rib(
                &mut b.frame,
                [
                    (start, 0.13),
                    (start + Y * 0.75, 0.12),
                    (start.lerp(peak, 0.56) + Y * 0.42, 0.095),
                    (peak, 0.064),
                ],
                edge,
            )?;
        }
        let pendant = self.at(0., self.rise + h * 0.77, -0.82);
        rib(
            &mut b.glow,
            [
                (pendant - Y * 0.88, 0.016),
                (pendant - Y * 0.46, 0.132),
                (pendant, 0.028),
            ],
            rgb(130, 79, 170),
        )
    }

    fn ribs(&self, b: &mut Batch, style: Street) -> EngineResult<()> {
        let bone = style == Street::Longhouse;
        let tone = match style {
            Street::Longhouse => rgb(220, 201, 158),
            Street::Quay => rgb(60, 102, 98),
            _ => rgb(100, 65, 41),
        };
        let depth = self.into.length();
        let n = if bone {
            2 + (depth * 0.65).floor() as i32
        } else {
            1
        };
        let rise = self.rise;
        for i in 0..=n {
            let z = (-1. + 2. * i as f32 / n as f32) * (1. + 0.26 / depth);
            let ridge = self.at(0., rise + 0.12, z);
            for s in SIDES {
                let foot = self.at(s, 0., z);
                if bone {
                    rib(
                        &mut b.wood,
                        [
                            (foot - Y * 0.18, 0.22),
                            (foot.lerp(ridge, 0.32) + Y * 0.34, 0.2),
                            (ridge, 0.13),
                            (ridge - self.across.normalize() * s * 0.6 + Y * 0.73, 0.026),
                        ],
                        tone,
                    )?;
                } else {
                    beam(&mut b.wood, foot, ridge, 0.23, tone)?;
                    let join = foot.lerp(ridge, 0.54);
                    beam(&mut b.wood, join, self.at(s * 0.22, 0., z), 0.15, tone)?;
                }
            }
            beam(
                &mut b.wood,
                self.at(-1., 0., z),
                self.at(1., 0., z),
                0.23,
                tone,
            )?;
            if i == 0 || i == n {
                beam(&mut b.wood, ridge, self.at(0., 0., z), 0.21, tone)?;
                let boss = self.at(0., rise * 0.39, z) + self.into.normalize() * z.signum() * 0.15;
                beam(
                    &mut b.frame,
                    boss,
                    boss + self.into.normalize() * z.signum() * 0.11,
                    if bone { 0.64 } else { 0.36 },
                    rgb(186, 133, 66),
                )?;
            }
        }
        if style == Street::Quay {
            let peak = self.at(0., rise + 0.12, -1.);
            let tip = peak - self.into.normalize() * 1.28;
            beam(&mut b.wood, peak, tip, 0.24, tone)?;
            beam(&mut b.wood, tip, peak - Y * 0.83, 0.17, tone)?;
            beam(&mut b.frame, tip, tip - Y * 0.53, 0.075, rgb(70, 49, 32))?;
            beam(
                &mut b.glow,
                tip - Y * 0.51,
                tip - Y * 0.8,
                0.21,
                rgb(181, 109, 48),
            )?;
        }
        Ok(())
    }

    fn still(&self, b: &mut Batch) -> EngineResult<()> {
        let copper = rgb(170, 90, 44);
        let patina = rgb(58, 119, 107);
        let s = if self.seed & 1 == 0 { 1. } else { -1. };
        let (x, z) = kettle(self.seed, self.across.length(), self.into.length() * 2.);
        let p = self.at(
            x / self.across.length(),
            self.rise,
            z / self.into.length() - 1.,
        );
        let q = self.at(-s * 0.41, self.rise, 0.28);
        let h = 1.6 + (self.seed % 7) as f32 * 0.27;
        rib(
            &mut b.frame,
            [
                (p - Y * (self.rise + 0.08), 0.47),
                (p + Y * 0.54, 0.6),
                (p + Y * 1.03, 0.2),
                (p + Y * h, 0.21),
            ],
            copper,
        )?;
        let bend = p + Y * h * 0.8;
        rib(
            &mut b.frame,
            [
                (bend, 0.135),
                (bend.lerp(q + Y * h * 0.8, 0.84), 0.135),
                (q + Y * h * 0.64, 0.14),
                (q - Y * (self.rise + 0.08), 0.19),
            ],
            patina,
        )?;
        for level in [0.28, 0.63, h - 0.09] {
            let r = if level < 1. { 0.64 } else { 0.32 };
            rib(
                &mut b.frame,
                [(p + Y * level, r), (p + Y * (level + 0.12), r)],
                patina,
            )?;
        }
        Ok(())
    }

    fn hide(&self, b: &mut Batch) -> EngineResult<()> {
        let oxblood = rgb(134, 49, 32);
        let iron = rgb(63, 52, 55);
        let ridge = self.at(0., 2.2, -0.16);
        let pole = self.at(0., 0., -0.16);
        beam(&mut b.wood, pole, ridge + Y * 0.51, 0.21, iron)?;
        for s in SIDES {
            let a = self.at(s * 0.81, 0.32, -0.78);
            let d = self.at(s * 0.81, 0.32, 0.61);
            beam(
                &mut b.wood,
                a - Y * 0.38,
                a + self.across.normalize() * s * 0.26 + Y * 0.8,
                0.18,
                iron,
            )?;
            beam(&mut b.wood, d - Y * 0.38, d + Y * 0.49, 0.18, iron)?;
            let side = [a, d, ridge + self.into * 0.27, ridge - self.into * 0.27];
            b.hide_panel(side, oxblood)?;
            for (p, q) in [(a, side[3]), (d, side[2])] {
                beam(&mut b.frame, p, q, 0.12, iron)?;
            }
        }
        Ok(())
    }
}

impl Batch {
    pub(super) fn roofline(
        &mut self,
        profile: super::Profile,
        b: &TownBuilding,
        shell: &HouseShape,
        base: Vec3,
        u: Vec3,
        v: Vec3,
    ) -> EngineResult<()> {
        let style = profile.street;
        let bay = Bay {
            centre: base + Y * shell.top as f32 + v * ((shell.back + shell.front) * 0.5) as f32,
            across: u * (b.hu as f32 - if b.attached { 0.34 } else { 0. }),
            into: v * ((shell.back - shell.front) * 0.5) as f32,
            rise: roof_rise(b, shell.front, shell.back) as f32,
            seed: b.seed,
        };
        match style {
            Street::StoneHall | Street::Terrace => bay.stepped(self, style == Street::Terrace),
            Street::Longhouse | Street::Timber | Street::Quay => bay.ribs(self, style),
            Street::Eclipse => bay.eclipse(self),
            Street::Still if profile.still => bay.still(self),
            Street::Still => Ok(()),
            Street::WarTent
                if b.cover == RoofCover::Flat
                    && b.hu.min(b.hv) >= 2.85
                    && (matches!(b.kind, engine::settlement::town::BuildingKind::Hall)
                        || b.seed % 5 == 0) =>
            {
                bay.watch(self)
            }
            Street::WarTent if b.cover == RoofCover::Flat && b.seed % 3 == 0 => bay.hide(self),
            Street::WarTent => Ok(()),
            Street::Local | Street::Crystal | Street::Arbor => {
                unreachable!("handled before roofline")
            }
        }
    }
}
