//! Built on the existing weather roof, in the plot's actual frame.
//! Normalised horizontal coordinates stop inside the party walls. Heights
//! are metres above the wall plate, so ornament never blocks a threshold.
use super::{crown::rib, Batch, Street};
use crate::{dungeon::add_turned_box, towns::landmarks::beam};
use engine::{
    architecture::{sweep, Section},
    prelude::*,
    settlement::{
        building::{roof_rise, HouseShape},
        town::TownBuilding,
    },
};
use std::f32::consts::TAU;
mod copper;
mod hide;
mod watch;
pub(super) use copper::boiler;
pub(in crate::towns) use watch::tusk;

const SIDES: [f32; 2] = [-1., 1.];
const Y: Vec3 = Vec3::Y;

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
            // A finger over the walls below, whose plane it would share.
            Vec3::new(
                self.across.length() * w + 0.028,
                half,
                self.into.length() * d + 0.028,
            ),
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
                    // Its ends lie past the rim's own.
                    let (a, d) = (edge(i), edge(i + 1));
                    beam(
                        &mut b.glow,
                        a.lerp(d, -0.015) + Y * 0.14,
                        a.lerp(d, 1.015) + Y * 0.14,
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
                    // (They cross at the ridge and on the tie: no two equally thick.)
                    beam(
                        &mut b.wood,
                        foot,
                        ridge,
                        if s > 0. { 0.23 } else { 0.243 },
                        tone,
                    )?;
                    let join = foot.lerp(ridge, 0.54);
                    beam(&mut b.wood, join, self.at(s * 0.22, 0., z), 0.15, tone)?;
                }
            }
            beam(
                &mut b.wood,
                self.at(-1., 0., z),
                self.at(1., 0., z),
                0.256,
                tone,
            )?;
            if i == 0 || i == n {
                beam(
                    &mut b.wood,
                    ridge - Y * 0.02,
                    self.at(0., 0., z),
                    0.21,
                    tone,
                )?;
                let out = self.into.normalize() * z.signum();
                let at = self.at(0., rise * 0.39, z) + out * 0.1;
                roundel(&mut b.frame, at, out, if bone { 0.42 } else { 0.27 })?;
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
        use super::RoofCraft::*;
        let bay = Bay {
            centre: base + Y * shell.top as f32 + v * ((shell.back + shell.front) * 0.5) as f32,
            across: u * (b.hu as f32 - if b.attached { 0.34 } else { 0. }),
            into: v * ((shell.back - shell.front) * 0.5) as f32,
            rise: roof_rise(b, shell.front, shell.back) as f32,
            seed: b.seed,
        };
        match profile.craft.roof {
            Stepped | Fire => bay.stepped(self, profile.craft.roof == Fire),
            Ribbed => bay.ribs(self, Street::Longhouse),
            Gable => bay.ribs(
                self,
                if profile.craft.street == Street::Quay {
                    Street::Quay
                } else {
                    Street::Timber
                },
            ),
            Eclipse => bay.eclipse(self),
            Copper => bay.copper(self, b, shell, profile.copper),
            Fortress if profile.watch => bay.watch(self),
            Fortress | Hide => bay.hide(self, b),
            Original => unreachable!("handled before roofline"),
        }
    }
}

/// A round shield on a gable's post, `r` metres across the half: a hammered
/// rim, a painted board, four straps and a boss.
fn roundel(mesh: &mut Mesh, at: Vec3, out: Vec3, r: f32) -> EngineResult<()> {
    const FACETS: usize = 14;
    let (metal, board) = (rgb(158, 112, 58), rgb(84, 50, 38));
    let ring: [_; FACETS] =
        std::array::from_fn(|i| Vec2::from_angle(TAU * i as f32 / FACETS as f32));
    let mut turned = |path: &[(f32, f32)], color| {
        #[cfg(test)]
        crate::flicker::note(&[at + out * path[0].0], r);
        let samples: Vec<_> = (path.iter())
            .map(|&(along, share)| Section {
                center: at + out * along,
                scale: Vec2::splat(r * share),
            })
            .collect();
        mesh.append_translated(&sweep(&ring, &samples, Y, color)?, Vec3::ZERO)
    };
    turned(&[(0., 1.), (0.07, 0.98), (0.085, 0.88)], metal)?;
    turned(&[(0.03, 0.8), (0.095, 0.77)], board)?;
    turned(&[(0.08, 0.27), (0.13, 0.21), (0.16, 0.07)], metal)?;
    let side = out.cross(Y);
    for i in 0..4 {
        let (up, along) = (TAU * (i as f32 + 0.5) / 4.).sin_cos();
        let way = (Y * up + side * along) * r;
        let from = at + out * 0.095;
        beam(mesh, from + way * 0.2, from + way * 0.85, r * 0.09, metal)?;
    }
    Ok(())
}
