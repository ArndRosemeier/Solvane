//! Architecture follows the same cross sections as the walkable shell.
//! The high and low doors are recognisable from either side by their different signs.
use super::{samples, Section, HALF_WIDTH, LENGTH, QUARTER, TOP, WALL};
use engine::architecture::{sweep, Section as Rib};
use engine::prelude::*;
use std::f32::consts::TAU;

fn pipe(mesh: &mut Mesh, points: &[Vec3], radius: f32, color: Color) -> EngineResult<()> {
    let shape: Vec<_> = (0..8)
        .map(|i| Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.))
        .collect();
    let path: Vec<_> = points
        .iter()
        .map(|&center| Rib {
            center,
            scale: Vec2::splat(radius),
        })
        .collect();
    mesh.append_translated(&sweep(&shape, &path, Vec3::Z, color)?, Vec3::ZERO)
}

fn pane(m: &mut Mesh, quad: [Vec3; 4], color: Color) -> EngineResult<()> {
    let mut ids = Vec::with_capacity(4);
    for p in quad {
        let id = m.add_point(p)?;
        m.set_point_color(id, color)?;
        ids.push(id);
    }
    m.add_face(&ids)
}

fn amber() -> Color {
    rgb(227, 164, 72)
}
fn ice() -> Color {
    rgb(178, 224, 242)
}
fn night() -> Color {
    rgb(47, 62, 107)
}

#[derive(Default)]
struct Glasshouse {
    ribs: Mesh,
    glow: Mesh,
    panes: Vec<Mesh>,
    lamps: Vec<Vec3>,
}

impl Glasshouse {
    fn arch(&mut self, s: f32) -> EngineResult<()> {
        let a = Section::at(s);
        let point = |z, h| a.point(z, h);
        let mut bow = Vec::new();
        for sign in [-1., 1.] {
            let col = |r, h| point(r * sign, h);
            let foot = col(HALF_WIDTH, 0.);
            let top = col(HALF_WIDTH, 2.4);
            pipe(&mut self.ribs, &[foot, top], 0.125, ice())?;
            for h in [0.2, 0.36, 1.08, 2.21, 2.35] {
                pipe(
                    &mut self.ribs,
                    &[col(HALF_WIDTH, h), col(HALF_WIDTH, h + 0.075)],
                    0.168,
                    amber(),
                )?;
            }
            let mut half = vec![
                top,
                col(3.12, 2.81),
                col(2.84, 3.2),
                col(2.23, 3.54),
                col(1.34, 3.79),
                col(0., 4.18),
            ];
            if sign > 0. {
                half.pop();
                half.reverse();
            }
            bow.extend(half);
            pipe(
                &mut self.ribs,
                &[
                    col(3.2, 1.65),
                    col(3.04, 2.29),
                    col(2.66, 2.94),
                    col(2.23, 3.54),
                ],
                0.045,
                amber(),
            )?;
            pipe(
                &mut self.glow,
                &[col(3.11, 1.48), col(3.11, 1.93)],
                0.047,
                rgb(255, 215, 132),
            )?;
        }
        pipe(&mut self.ribs, &bow, 0.085, amber())?;
        let trim: Vec<_> = bow.iter().map(|&p| p - a.up * 0.17).collect();
        pipe(&mut self.ribs, &trim, 0.034, ice())?;
        let jewel = [
            point(0., 3.1),
            point(-0.25, 3.52),
            point(0., 3.95),
            point(0.25, 3.52),
            point(0., 3.1),
        ];
        pipe(&mut self.ribs, &jewel, 0.038, amber())?;
        self.glow
            .append_translated(&Shape::ball(point(0., 3.52), 0.105, ice())?, Vec3::ZERO)?;
        Ok(())
    }

    fn gallery(&mut self) -> EngineResult<()> {
        let stations = [
            -LENGTH,
            -7.,
            -3.5,
            0.,
            QUARTER / 2.,
            QUARTER,
            QUARTER + WALL / 2.,
            QUARTER + WALL,
            TOP - QUARTER / 2.,
            TOP,
            TOP + 3.5,
            TOP + 7.,
            TOP + LENGTH,
        ];
        for (i, s) in stations.into_iter().enumerate() {
            self.arch(s)?;
            let a = Section::at(s);
            if i % 2 == 1 {
                self.lamps.push(a.point(0., 2.85));
            }
        }
        let path: Vec<_> = samples().map(Section::at).collect();
        for sign in [-1., 1.] {
            let rail = |z, h| {
                path.iter()
                    .map(|p| p.point(sign * z, h))
                    .collect::<Vec<_>>()
            };
            for (z, h, w, color) in [
                (3.2, 0.09, 0.11, night()),
                (3.2, 0.91, 0.045, amber()),
                (3.2, 1.07, 0.07, amber()),
                (3.2, 2.42, 0.09, ice()),
                (2.23, 3.54, 0.055, amber()),
                (2.89, 0.014, 0.022, amber()),
                (1.92, 0.016, 0.026, night()),
                (1.84, 0.02, 0.018, amber()),
            ] {
                pipe(&mut self.ribs, &rail(z, h), w, color)?;
            }
            pipe(&mut self.glow, &rail(2.81, 0.014), 0.021, ice())?;
            for win in stations.windows(2) {
                let mut m = Mesh::new();
                let a = Section::at(win[0]);
                let b = Section::at(win[1]);
                let z = sign * HALF_WIDTH;
                let mut left = a;
                for end in samples()
                    .filter(|&v| v > win[0] + 0.001 && v < win[1] - 0.001)
                    .map(Section::at)
                    .chain([b])
                {
                    pane(
                        &mut m,
                        [
                            left.point(z, 0.14),
                            end.point(z, 0.14),
                            end.point(z, 1.03),
                            left.point(z, 1.03),
                        ],
                        rgb(108, 192, 218),
                    )?;
                    left = end;
                }
                self.panes.push(m);
                for i in 0..4 {
                    let p = Section::at(win[0] + (win[1] - win[0]) * (i as f32 + 0.5) * 0.25);
                    pipe(
                        &mut self.ribs,
                        &[p.point(z, 0.1), p.point(z, 1.06)],
                        0.031,
                        ice(),
                    )?;
                }
            }
        }
        for i in -10..=(TOP + 10.) as i32 {
            let a = Section::at(i as f32);
            pipe(
                &mut self.ribs,
                &[a.point(-3.13, 0.008), a.point(3.13, 0.008)],
                0.011,
                night(),
            )?;
        }
        Ok(())
    }

    // One sign on the inner face of each end screen. A sun at the start, a spoon overhead.
    fn window(&mut self, top: bool) -> EngineResult<()> {
        let section = Section::at(if top { TOP + LENGTH } else { -LENGTH });
        let p = |x, h| section.point(x, h) + Vec3::X * 0.055;
        let mut pane_mesh = Mesh::new();
        let rim = |a: f32| section.point(1.22 * a.cos(), 1.86 + 1.22 * a.sin());
        for i in 0..24 {
            let a = TAU * i as f32 / 24.;
            let b = TAU * (i + 1) as f32 / 24.;
            let mut face = Vec::new();
            for v in [section.point(0., 1.86), rim(a), rim(b)] {
                face.push(pane_mesh.add_point(v)?);
            }
            pane_mesh.add_face(&face)?;
        }
        pane_mesh.paint_all(if top {
            rgb(122, 104, 224)
        } else {
            rgb(90, 188, 198)
        });
        self.panes.push(pane_mesh);
        for r in [1.05, 1.23] {
            let circle: Vec<_> = (0..=48)
                .map(|i| {
                    let a = TAU * i as f32 / 48.;
                    p(r * a.cos(), 1.86 + r * a.sin())
                })
                .collect();
            pipe(&mut self.ribs, &circle, 0.046, amber())?;
        }
        for side in [-1., 1.] {
            pipe(
                &mut self.ribs,
                &[
                    p(1.51 * side, 0.),
                    p(1.51 * side, 1.95),
                    p(1.29 * side, 2.72),
                    p(0., 3.94),
                ],
                0.076,
                ice(),
            )?;
            for z in [1.86, 2.26, 2.66] {
                pipe(
                    &mut self.ribs,
                    &[p(z * side, 0.), p(z * side, 3.52 - (z - 1.86) * 0.43)],
                    0.035,
                    amber(),
                )?;
            }
        }
        if top {
            let bowl: Vec<_> = (0..=32)
                .map(|i| {
                    let a = TAU * i as f32 / 32.;
                    p(a.cos() * 0.22, 2.27 + a.sin() * 0.33)
                })
                .collect();
            pipe(&mut self.glow, &bowl, 0.043, rgb(255, 223, 151))?;
            pipe(
                &mut self.glow,
                &[p(0., 1.94), p(0., 1.12)],
                0.051,
                rgb(255, 223, 151),
            )?;
        } else {
            self.glow.append_translated(
                &Shape::ball(p(0., 1.86), 0.35, rgb(255, 190, 75))?,
                Vec3::ZERO,
            )?;
            for i in 0..13 {
                let a = TAU * i as f32 / 13.;
                let ray = |r| p(r * a.cos(), 1.86 + r * a.sin());
                pipe(
                    &mut self.glow,
                    &[ray(0.48), ray(0.87)],
                    0.038,
                    rgb(254, 182, 65),
                )?;
            }
        }
        Ok(())
    }

    /// The spoon's window over the bowl, both its leaves swung out into the
    /// passage beyond, a clear way between them.
    fn open_window(&mut self) -> EngineResult<()> {
        let section = Section::at(TOP + LENGTH);
        let p = |x: f32, h: f32| section.point(x, h);
        for side in [-1., 1.] {
            pipe(
                &mut self.ribs,
                &[
                    p(1.51 * side, 0.),
                    p(1.51 * side, 1.95),
                    p(1.29 * side, 2.72),
                    p(0., 3.94),
                ],
                0.076,
                ice(),
            )?;
            for z in [1.86, 2.26, 2.66] {
                let top = p(z * side, 3.52 - (z - 1.86) * 0.43);
                pipe(&mut self.ribs, &[p(z * side, 0.), top], 0.035, amber())?;
            }
            self.leaf(section, side)?;
        }
        // The spoon hangs over the way out.
        let bowl: Vec<_> = (0..=32)
            .map(|i| {
                let a = TAU * i as f32 / 32.;
                p(a.cos() * 0.13, 3.28 + a.sin() * 0.19)
            })
            .collect();
        pipe(&mut self.glow, &bowl, 0.03, rgb(255, 223, 151))?;
        pipe(
            &mut self.glow,
            &[p(0., 3.09), p(0., 2.72)],
            0.032,
            rgb(255, 223, 151),
        )
    }

    /// Half of the round window on its hinge at the jamb.
    fn leaf(&mut self, section: Section, side: f32) -> EngineResult<()> {
        let (s, c) = 100f32.to_radians().sin_cos();
        let at =
            |t: f32, h: f32| section.point((1.44 - t * c) * side, h) + Vec3::NEG_X * (t * s + 0.06);
        let rim = |r: f32, i: usize| {
            let a = (i as f32 / 20. - 0.5) * TAU * 0.5;
            at(1.3 - r * a.cos(), 1.86 + r * a.sin())
        };
        let mut glass = Mesh::new();
        for i in 0..20 {
            let mut face = vec![];
            for v in [at(1.3, 1.86), rim(1.2, i), rim(1.2, i + 1)] {
                face.push(glass.add_point(v)?);
            }
            glass.add_face(&face)?;
        }
        glass.paint_all(rgb(122, 104, 224));
        self.panes.push(glass);
        for r in [0.72, 1.05, 1.23] {
            let arc: Vec<_> = (0..=20).map(|i| rim(r, i)).collect();
            pipe(&mut self.ribs, &arc, 0.034, amber())?;
        }
        pipe(
            &mut self.ribs,
            &[at(1.3, 0.63), at(1.3, 3.09)],
            0.04,
            amber(),
        )?;
        for h in [1.2, 2.5] {
            pipe(
                &mut self.ribs,
                &[section.point(1.51 * side, h), at(0.24, h)],
                0.03,
                ice(),
            )?;
        }
        Ok(())
    }
}

/// The calibration's arch is a room of its own. In the palace one walks in
/// from the bowl's landing and out of the window into Ada's passage.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Ends {
    Closed,
    Open,
}

/// Static meshes are prepared before the first interactive frame.
pub struct Gallery {
    ribs: PreparedMesh,
    glow: PreparedMesh,
    panes: Vec<PreparedMesh>,
    lamps: Vec<Vec3>,
}

impl Gallery {
    pub fn prepare() -> EngineResult<Self> {
        Self::built(Ends::Closed)
    }

    pub(super) fn built(ends: Ends) -> EngineResult<Self> {
        let mut house = Glasshouse::default();
        house.gallery()?;
        match ends {
            Ends::Closed => {
                house.window(false)?;
                house.window(true)?;
            }
            Ends::Open => house.open_window()?,
        }
        house.ribs.set_surface_material(SurfaceMaterial {
            metallic: 0.34,
            roughness: 0.24,
            ..Default::default()
        });
        house.glow.set_surface_material(SurfaceMaterial {
            emission: 2.6,
            ..Default::default()
        });
        Ok(Self {
            ribs: house.ribs.prepare(),
            glow: house.glow.prepare(),
            panes: house.panes.into_iter().map(|m| m.prepare()).collect(),
            lamps: house.lamps,
        })
    }

    pub fn place(self, world: &mut World) -> EngineResult<()> {
        world.set_physical_sky(Some(PhysicalSky::at_hour(16.7)));
        world.set_camera_lens(68., 0.055);
        world.set_sun(Vec3::new(0.36, 0.65, -0.83), 0.42);
        world.place_prepared(self.ribs, Place::default())?;
        world.place_prepared(self.glow, Place::default())?;
        let glass = world.add_material(engine_canopy::stained_glass())?;
        for pane in self.panes {
            let id = world.place_prepared(pane, Place::default())?;
            world.set_custom_material(id, glass)?;
            world.set_casts_shadow(id, false)?;
        }
        for p in self.lamps {
            world.add_lamp(Lamp::point(p, rgb(255, 212, 142), 4.8, 5.))?;
        }
        Ok(())
    }

    pub(super) fn pieces(self) -> ([PreparedMesh; 2], Vec<PreparedMesh>) {
        ([self.ribs, self.glow], self.panes)
    }
}
