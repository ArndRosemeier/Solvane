//! The four round galleries under the hall: dark broken basalt, a picture and
//! a history of a dungeon in every bay, and a pendulum down the open well to
//! the brass dial on the deepest floor. The storeys, the stairs and where the
//! pictures hang are `solvane_areas::cellars`.
use super::*;
use crate::dungeon::landmarks::{
    finish,
    hewn::{self, Dress, SAWN, SPLIT},
};
use solvane_areas::cellars::{landing, Gallery, Picture, BAYS, FLOORS, GAP, PICTURE_ASIDE_M};
use solvane_areas::noise::Rng;

/// Where the masonry of a cellar stops being drawn: nobody sees it from
/// outside, and down here the far side of the well is 34 m off.
const REACH: f32 = 95.;
/// A course of the wall, m, and how far the courses lie under the paving, so
/// that no joint shares a plane with a floor.
const COURSE: f32 = H / 8.;
const SUNK: f32 = 0.17;
/// The pillars stand on this circle, just inside the rail.
const PILLAR: f32 = RIM + 0.86;
/// How far the piers between the pictures stand into the gallery.
const PIER: f32 = 1.05;
/// Where the arches over the gallery spring.
const SPRING: f32 = 3.72;

/// Stone of its own, away from the hall's cream and enamel.
#[derive(Default)]
struct Rock {
    wall: Mesh,
    /// Piers, pillars and arches: squared stone, seen from arm's length.
    dressed: Mesh,
    flags: Mesh,
    wood: Mesh,
}

fn basalt(rng: &mut Rng) -> Color {
    let t = rng.range([0.72, 1.06]);
    let warm = rng.range([-6., 10.]);
    let c = |v: f32| (v * t).clamp(0., 255.) as u8;
    rgb(c(166. + warm), c(172.), c(184. - warm))
}

fn slate(rng: &mut Rng) -> Color {
    let t = rng.range([0.8, 1.08]);
    let c = |v: f32| (v * t) as u8;
    rgb(c(96.), c(106.), c(119.))
}

fn bronze() -> Color {
    rgb(141, 92, 48)
}

/// The slope of a pendulum as long as the well is deep, swung by the world's
/// clock: the whole party sees it on the same side.
fn swinging(mut at: Place, now: Moment, long_m: f32) -> Place {
    let period = f64::from(TAU * (long_m / 9.81).sqrt());
    at.pitch_degrees += 3.1 * (now.cycle(period) * TAU).sin();
    at
}

impl Hall<'_> {
    /// The paving of the ground floor, open over the stairs down.
    pub(super) fn paving(&mut self) -> EngineResult<()> {
        const DEEP: f32 = 0.5;
        let c = rgb(48, 68, 76);
        self.f.enamel.append_translated(
            &Mesh::cylinder(-UP * DEEP * 0.5, UP, INNER, DEEP, N as u32, c)?,
            Vec3::ZERO,
        )?;
        for i in 0..N {
            let a = i as f32 * STEP;
            let m = a + STEP * 0.5;
            self.segment(a, EDGE, R + 0.52, 0., DEEP, c)?;
            self.solid(
                frame(p(m, INNER * 0.5, -0.23), m),
                v(0.24, 0.23, INNER * 0.5),
            );
            let out = (EDGE + R + 0.4) * 0.5;
            self.solid(frame(p(m, out, -0.23), m), v(0.6, 0.23, out - EDGE));
            if (GAP[0]..GAP[1]).contains(&i) {
                self.rail(p(a, INNER - 0.06, 0.), p(a + STEP, INNER - 0.06, 0.), true)?;
                self.rail(p(a, EDGE + 0.08, 0.), p(a + STEP, EDGE + 0.08, 0.), true)?;
            } else {
                self.segment(a, INNER, EDGE, 0., DEEP, c)?;
                let mid = (INNER + EDGE) * 0.5;
                self.solid(
                    frame(p(m, mid, -0.23), m),
                    v(0.3, 0.23, (EDGE - INNER) * 0.5 + 0.01),
                );
            }
        }
        // The blind end, over the heads of those who come down.
        let a = GAP[0] as f32 * STEP - 0.004;
        self.rail(p(a, INNER - 0.06, 0.), p(a, EDGE + 0.08, 0.), true)?;
        // A collar of stone round the hall: the hill is cut away under it.
        for i in 0..N {
            if (2..N - 2).contains(&i) {
                self.segment(
                    i as f32 * STEP,
                    R + 0.56,
                    R + 2.3,
                    -0.045,
                    0.6,
                    rgb(66, 82, 87),
                )?;
            }
        }
        self.sign_to_the_cellars()
    }

    /// A brass board beside the head of the stairs, for whoever comes in.
    fn sign_to_the_cellars(&mut self) -> EngineResult<()> {
        let a = (GAP[1] + 1) as f32 * STEP;
        let foot = p(a, EDGE + 0.72, 0.);
        let yaw = 0.42;
        for s in [-1., 1.] {
            let q = foot + p(yaw + PI * 0.5, 1.3 * s, 0.);
            beam(&mut self.f.metal, q, q + UP * 2.35, 0.09, brass())?;
        }
        self.solid(frame(foot + UP * 1.1, yaw), v(1.36, 1.1, 0.08));
        let board = frame(foot + UP * 1.72, yaw);
        add_box(
            &mut self.f.enamel,
            &frame(foot + UP * 1.2, yaw).to_matrix(),
            v(2.7, 1.04, 0.07),
            deep(),
        )?;
        let lift = p(yaw, 0.045, 0.);
        let mut name = Inscription::new(SignFont::Noble, 2.5, 0.5).raised(
            "The Dark Galleries",
            0.03,
            brass(),
        )?;
        collection::finish(&mut name, 0.1);
        let at = self.place(Place {
            position: board.position + lift + UP * 0.2,
            ..board
        });
        self.art.levels(vec![(name, collection::WORK_REACH)], at);
        let mut line = Inscription::new(SignFont::Calligraphy, 2.5, 0.34).raised(
            "Pictures of the dungeons, four floors down",
            0.012,
            cream(),
        )?;
        collection::finish(&mut line, 0.1);
        let at = self.place(Place {
            position: board.position + lift - UP * 0.24,
            ..board
        });
        self.art.levels(vec![(line, collection::WORK_REACH)], at);
        Ok(())
    }

    pub(super) fn cellars(&mut self, gallery: &Gallery) -> EngineResult<()> {
        // The hall's own pieces wait: these stop being drawn sooner.
        let above = std::mem::take(&mut self.f);
        for floor in 0..FLOORS {
            let mut rock = Rock::default();
            let mut rng = Rng::new(0x5eed_ce11 + floor as u64);
            self.cellar_wall(&mut rock, floor, &mut rng)?;
            self.cellar_floor(&mut rock, floor, &mut rng)?;
            self.cellar_piers(&mut rock, floor, &mut rng)?;
            self.cellar_things(&mut rock, floor, &mut rng)?;
            for work in gallery.pictures.iter().filter(|w| w.floor == floor) {
                self.hang_dungeon(work)?;
                if work.dungeon == seep::LEAKS {
                    self.seep(work)?;
                }
            }
            self.floor_name(floor, &gallery.floors[floor])?;
            self.lay(rock)?;
        }
        self.cellar_vault()?;
        self.compass()?;
        self.pendulum()?;
        let below = std::mem::replace(&mut self.f, above);
        self.publish(below, Some(REACH))
    }

    fn lay(&mut self, rock: Rock) -> EngineResult<()> {
        let Rock {
            mut wall,
            mut dressed,
            mut flags,
            mut wood,
        } = rock;
        for m in [&mut wall, &mut dressed, &mut flags] {
            m.set_surface_material(SurfaceMaterial::STONE.with_variation(9., 1.4));
        }
        hewn::stone_of("split_granite", 3.4, &mut wall)?;
        hewn::stone_of("split_granite", 1.5, &mut dressed)?;
        hewn::stone_of("conclave_floor", 3.1, &mut flags)?;
        if wood.face_count() > 0 {
            finish::oak()?.apply_triplanar(&mut wood)?;
        }
        for m in [wall, dressed, flags, wood]
            .into_iter()
            .filter(|m| m.face_count() > 0)
        {
            self.art.levels(vec![(m, REACH)], self.at);
        }
        Ok(())
    }

    /// Courses of split blocks, none flush with its neighbour, on a dark bed
    /// that shows in the joints. Behind a picture there are none.
    fn cellar_wall(&mut self, rock: &mut Rock, floor: usize, rng: &mut Rng) -> EngineResult<()> {
        let y = -((floor + 1) as f32) * H;
        for i in 0..N {
            let a = i as f32 * STEP;
            let m = a + STEP * 0.5;
            let r = R + 0.14;
            let (low, high) = (y - SUNK, y + H - SUNK);
            let bed = [
                p(a, r, low),
                p(a + STEP, r, low),
                p(a + STEP, r, high),
                p(a, r, high),
            ];
            quad(
                &mut rock.wall,
                &Mat4::IDENTITY,
                bed,
                p(m + PI, 1., 0.),
                rgb(44, 47, 52),
            )?;
            let half = v((R + 0.6) * (STEP * 0.5).tan(), H * 0.5, 0.3);
            self.solid(frame(p(m, R + 0.28, y + H * 0.5), m), half);
        }
        for course in 0..8 {
            let blocks = 58 + rng.count([0, 10]) as usize;
            let wide = TAU / blocks as f32;
            let from = rng.range([0., wide]);
            for k in 0..blocks {
                let a = from + k as f32 * wide;
                let h = y - SUNK + (course as f32 + 0.5) * COURSE;
                if behind_a_picture(a, h - y, wide) {
                    continue;
                }
                let proud = rng.range([-0.02, 0.075]);
                let half = v(R * wide * 0.5 - 0.011, COURSE * 0.5 - 0.009, 0.2);
                let c = p(a, R + 0.2 - proud, h);
                hewn::block(
                    &mut rock.wall,
                    c,
                    hewn::axes(a.to_degrees()),
                    half,
                    basalt(rng),
                    WALL,
                    rng,
                )?;
            }
        }
        Ok(())
    }

    /// Flagstones in rings with brass let in between them, the rim over the
    /// well and its rail. The deepest floor runs on under the stairs.
    fn cellar_floor(&mut self, rock: &mut Rock, floor: usize, rng: &mut Rng) -> EngineResult<()> {
        let level = -(floor as i32) - 1;
        let y = level as f32 * H;
        let deepest = floor + 1 == FLOORS;
        let rings = [RIM, 10.4, 12.1, 13.9, 15.5, R + 0.1];
        for (k, ring) in rings.windows(2).enumerate() {
            // Twice as many slabs in every other ring breaks up the joints.
            let wide = [3, 4, 3, 4, 2][k];
            for i in (0..N).step_by(wide) {
                let (a, b) = (i as f32 * STEP, (i + wide) as f32 * STEP);
                flag(
                    &mut rock.flags,
                    [a, b],
                    [ring[0], ring[1]],
                    y,
                    wide,
                    slate(rng),
                )?;
            }
        }
        let deep_m = if deepest { 0.72 } else { 0.38 };
        for i in 0..N {
            let a = i as f32 * STEP;
            let m = a + STEP * 0.5;
            let mid = frame(p(m, (RIM + R) * 0.5, y - 0.19), m);
            self.solid(mid, v(0.57, 0.19, (R - RIM) * 0.5 + 0.025));
            let (low, c) = (y - deep_m, rgb(88, 92, 99));
            let under = [
                p(a, RIM, low),
                p(a + STEP, RIM, low),
                p(a + STEP, R + 0.1, low),
                p(a, R + 0.1, low),
            ];
            let edge = [
                p(a, RIM, y),
                p(a + STEP, RIM, y),
                p(a + STEP, RIM, low),
                p(a, RIM, low),
            ];
            if deepest {
                self.solid(
                    frame(p(m, RIM * 0.5, y - 0.23), m),
                    v(0.34, 0.23, RIM * 0.5 + 0.02),
                );
                continue;
            }
            quad(&mut rock.wall, &Mat4::IDENTITY, under, -UP, c)?;
            quad(&mut rock.wall, &Mat4::IDENTITY, edge, p(m + PI, 1., 0.), c)?;
            let landing = landing(level);
            if landing.contains(&i) {
                let slab = [
                    p(a, INNER, y),
                    p(a + STEP, INNER, y),
                    p(a + STEP, RIM, y),
                    p(a, RIM, y),
                ];
                self.landing_slab(rock, slab, rng)?;
                self.rail(p(a, INNER + 0.05, y), p(a + STEP, INNER + 0.05, y), true)?;
            } else {
                self.rail(p(a, RIM + 0.07, y), p(a + STEP, RIM + 0.07, y), true)?;
            }
        }
        for (r, dy, w) in [
            (RIM + 0.02, -0.33, 0.13),
            (RIM + 0.02, -0.078, 0.08),
            (10.4, 0.004, 0.045),
            (15.5, 0.004, 0.045),
        ] {
            if !deepest || dy > 0. {
                hoop(&mut self.f.metal, r, y + dy, w, brass())?;
            }
        }
        Ok(())
    }

    /// The first gallery's ceiling, under the polished floor of the hall:
    /// rough slabs on ribs of squared stone that run in to the middle.
    fn cellar_vault(&mut self) -> EngineResult<()> {
        let mut rock = Rock::default();
        let mut rng = Rng::new(0x0ce1_1146);
        let y = -0.513;
        let rings = [0.4, 2.4, 4.4, INNER, EDGE, 11.4, 14.1, R + 0.1];
        for i in 0..N {
            let (a, b) = (i as f32 * STEP, (i + 1) as f32 * STEP);
            for ring in rings.windows(2) {
                if ring[0] == INNER && (GAP[0]..GAP[1]).contains(&i) {
                    continue;
                }
                let slab = [
                    p(a, ring[0], y),
                    p(b, ring[0], y),
                    p(b, ring[1], y),
                    p(a, ring[1], y),
                ];
                quad(
                    &mut rock.wall,
                    &Mat4::IDENTITY,
                    slab,
                    -UP,
                    rgb(96, 100, 108),
                )?;
            }
        }
        for k in 0..BAYS {
            let a = k as f32 * TAU / BAYS as f32;
            for (from, to) in [(0.7, INNER - 0.1), (EDGE + 0.25, R + 0.05)] {
                let blocks = ((to - from) / 1.3f32).round();
                let each = (to - from) / blocks;
                for i in 0..blocks as usize {
                    let c = p(a, from + (i as f32 + 0.5) * each, y - 0.13);
                    let half = v(0.27, 0.19, each * 0.5 - 0.006);
                    hewn::block(
                        &mut rock.dressed,
                        c,
                        hewn::axes(a.to_degrees()),
                        half,
                        basalt(&mut rng),
                        HEWN,
                        &mut rng,
                    )?;
                }
            }
        }
        for r in [INNER - 0.16, EDGE + 0.2] {
            hoop(&mut self.f.metal, r, y - 0.05, 0.14, bronze())?;
        }
        self.lay(rock)
    }

    fn landing_slab(&mut self, rock: &mut Rock, top: [Vec3; 4], rng: &mut Rng) -> EngineResult<()> {
        const DEEP: f32 = 0.31;
        let low = top.map(|q| q - UP * DEEP);
        let mid = (top[0] + top[2]) * 0.5;
        let out = (top[3] - top[0]).normalize();
        quad(&mut rock.flags, &Mat4::IDENTITY, top, UP, slate(rng))?;
        quad(&mut rock.wall, &Mat4::IDENTITY, low, -UP, rgb(88, 92, 99))?;
        quad(
            &mut rock.wall,
            &Mat4::IDENTITY,
            [top[0], top[1], low[1], low[0]],
            -out,
            rgb(96, 100, 108),
        )?;
        let a = flat_yaw(mid);
        self.solid(
            frame(mid - UP * DEEP * 0.5, a),
            v(0.32, DEEP * 0.5, (RIM - INNER) * 0.5 + 0.06),
        );
        Ok(())
    }

    /// Between two pictures a pier of rough blocks bound in bronze, an arch
    /// over the gallery and a pillar at the well that takes its foot. Where
    /// the stairs come in two pillars stand aside for them.
    fn cellar_piers(&mut self, rock: &mut Rock, floor: usize, rng: &mut Rng) -> EngineResult<()> {
        let y = -((floor + 1) as f32) * H;
        let gate = landing(-(floor as i32) - 1);
        for bay in 0..BAYS {
            let i = bay * 12;
            let a = i as f32 * STEP;
            self.pier(rock, a, y, rng)?;
            if gate.contains(&i) {
                for s in [-1., 1.] {
                    let b = a + s * 4.6 * STEP;
                    self.pillar(rock, b, y, H - 0.4, rng)?;
                    // A lantern on each lights the landing.
                    let q = p(b, PILLAR - 0.72, y + 2.7);
                    beam(
                        &mut self.f.metal,
                        p(b, PILLAR - 0.3, y + 3.3),
                        q + UP * 0.6,
                        0.05,
                        bronze(),
                    )?;
                    beam(
                        &mut self.f.metal,
                        q + UP * 0.6,
                        q + UP * 0.3,
                        0.03,
                        bronze(),
                    )?;
                    self.lantern(q)?;
                    self.lamp(q - p(b, 0.25, 0.), 7.5, 8.);
                }
            } else {
                self.pillar(rock, a, y, SPRING, rng)?;
                self.arch(rock, a, y, rng)?;
            }
        }
        Ok(())
    }

    fn pier(&mut self, rock: &mut Rock, a: f32, y: f32, rng: &mut Rng) -> EngineResult<()> {
        let axes = hewn::axes(a.to_degrees());
        let mut h = y - 0.06;
        for k in 0..9 {
            let tall = [0.5, 0.62, 0.7, 0.64, 0.72, 0.6, 0.68, 0.7, 0.66][k];
            let (wide, deep) = match k {
                0 => (1.86, PIER + 0.2),
                8 => (1.8, PIER + 0.12),
                k if k % 2 == 0 => (1.5, PIER),
                _ => (1.38, PIER - 0.07),
            };
            let half = v(wide * 0.5, tall * 0.5 - 0.008, (deep + 0.2) * 0.5);
            let c = p(a, R + 0.2 - half.z, h + tall * 0.5);
            hewn::block(&mut rock.dressed, c, axes, half, basalt(rng), HEWN, rng)?;
            h += tall;
        }
        self.solid(
            frame(p(a, R - PIER * 0.5, y + H * 0.5), a),
            v(0.78, H * 0.5, PIER * 0.5 + 0.03),
        );
        for (up, tall) in [(1.42, 0.15), (3.62, 0.17)] {
            let face = p(a, R - PIER * 0.5 - 0.02, y + up);
            add_box(
                &mut self.f.metal,
                &frame(face, a).to_matrix(),
                v(1.6, tall, PIER + 0.12),
                bronze(),
            )?;
            for s in [-0.62, -0.21, 0.21, 0.62] {
                let q = p(a, R - PIER - 0.09, y + up + tall * 0.5) + axes[0] * s;
                self.f.trim.add_box(q, v(0.05, 0.05, 0.04), brass())?;
            }
        }
        // The lantern between the straps.
        let q = p(a, R - PIER - 0.42, y + 2.62);
        beam(
            &mut self.f.metal,
            p(a, R - PIER + 0.02, y + 3.24),
            q + UP * 0.62,
            0.05,
            bronze(),
        )?;
        beam(
            &mut self.f.metal,
            q + UP * 0.62,
            q + UP * 0.3,
            0.03,
            bronze(),
        )?;
        self.lantern(q)?;
        self.lamp(q - axes[2] * 0.25, 8.6, 9.);
        Ok(())
    }

    fn lantern(&mut self, q: Vec3) -> EngineResult<()> {
        self.f
            .light
            .add_box(q, v(0.13, 0.3, 0.13), rgb(255, 178, 74))?;
        for (dy, w, h) in [(-0.22, 0.32, 0.06), (0.22, 0.32, 0.06), (0.3, 0.18, 0.09)] {
            self.f.metal.add_box(q + UP * dy, v(w, h, w), bronze())?;
        }
        for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            let c = q + v(x * 0.13, 0., z * 0.13);
            beam(
                &mut self.f.trim,
                c - UP * 0.2,
                c + UP * 0.2,
                0.022,
                bronze(),
            )?;
        }
        Ok(())
    }

    fn pillar(
        &mut self,
        rock: &mut Rock,
        a: f32,
        y: f32,
        tall: f32,
        rng: &mut Rng,
    ) -> EngineResult<()> {
        let axes = hewn::axes(a.to_degrees());
        let drums = (tall / 0.8).round() as usize;
        let each = tall / drums as f32;
        for k in 0..drums {
            let half = match k {
                0 => 0.56,
                k if k + 1 == drums => 0.58,
                _ => 0.4 + rng.range([0., 0.035]),
            };
            let c = p(a, PILLAR, y - 0.04 + (k as f32 + 0.5) * each);
            hewn::block(
                &mut rock.dressed,
                c,
                axes,
                v(half, each * 0.5 - 0.007, half),
                basalt(rng),
                HEWN,
                rng,
            )?;
        }
        for up in [each * 1.06, tall - each * 1.1] {
            let at = frame(p(a, PILLAR, y + up), a);
            add_box(
                &mut self.f.metal,
                &at.to_matrix(),
                v(0.93, 0.11, 0.93),
                bronze(),
            )?;
            for turned in 0..4 {
                let out = axes[turned % 2 * 2] * if turned < 2 { 0.47 } else { -0.47 };
                for s in [-0.33, 0., 0.33] {
                    let q = at.position + UP * 0.055 + out + axes[2 - turned % 2 * 2] * s;
                    self.f.trim.add_box(q, v(0.036, 0.036, 0.036), brass())?;
                }
            }
        }
        self.solid(
            frame(p(a, PILLAR, y + tall * 0.5), a),
            v(0.44, tall * 0.5, 0.44),
        );
        Ok(())
    }

    /// Voussoirs from the pier to the pillar, the bronze rib under them.
    fn arch(&mut self, rock: &mut Rock, a: f32, y: f32, rng: &mut Rng) -> EngineResult<()> {
        const STONES: usize = 13;
        let (from, to) = (PILLAR + 0.1, R - PIER + 0.12);
        let (mid, wide) = ((from + to) * 0.5, (to - from) * 0.5);
        let rise = H - 0.38 - 0.26 - SPRING;
        let on = |t: f32, over: f32| {
            let w = PI * t;
            p(
                a,
                mid - (wide + over) * w.cos(),
                y + SPRING + (rise + over) * w.sin(),
            )
        };
        for k in 0..STONES {
            let t = (k as f32 + 0.5) / STONES as f32;
            let (b, c) = (
                on(t - 0.5 / STONES as f32, 0.),
                on(t + 0.5 / STONES as f32, 0.),
            );
            let along = (c - b).normalize();
            let side = p(a + PI * 0.5, 1., 0.);
            let half = v(0.36, 0.23, b.distance(c) * 0.5 - 0.006);
            let axes = [side, along.cross(side), along];
            hewn::block(
                &mut rock.dressed,
                on(t, 0.02),
                axes,
                half,
                basalt(rng),
                HEWN,
                rng,
            )?;
            // The stones behind them fill the joints, which gape on a curve.
            beam(
                &mut rock.dressed,
                b - along * 0.05,
                c + along * 0.05,
                0.36,
                rgb(74, 78, 86),
            )?;
        }
        for s in [-0.3, 0.3] {
            let aside = p(a + PI * 0.5, s, 0.);
            for k in 0..24 {
                let q = |k: usize| on(k as f32 / 24., -0.25) + aside;
                beam(&mut self.f.metal, q(k), q(k + 1), 0.06, bronze())?;
            }
        }
        Ok(())
    }

    /// The picture under its brass lamp, its name and its history beside it.
    fn hang_dungeon(&mut self, work: &Picture) -> EngineResult<()> {
        let y = -((work.floor + 1) as f32) * H;
        let a = work.turn();
        let pos = self.place(frame(p(a, R - 0.18, y + 2.88), a + PI));
        let oil = collection::painting(&format!("cellars/{}", work.dungeon), 0.16)?;
        self.art.levels(vec![(oil, collection::WORK_REACH)], pos);
        self.frame_art(a, y + 2.88, 6.76, 4.44)?;
        self.picture_lamp(a, y)?;
        let b = Picture::bay_turn(work.bay) - PLAQUE_ASIDE / R;
        let at = |r: f32, h: f32| frame(p(b, r, y + h), b + PI);
        self.frame_art(b, y + 2.0, 2.6, 2.3)?;
        let text = format!(
            "Levels {} to {}\n{}",
            work.levels[0], work.levels[1], work.history
        );
        let mut plate = Inscription::new(SignFont::Calligraphy, 2.6, 2.3)
            .curved(R - 0.18)
            .paragraph()
            .painted(&text, rgb(34, 15, 5), rgb(214, 182, 136))?;
        collection::finish(&mut plate, 0.05);
        self.art.levels(
            vec![(plate, collection::WORK_REACH)],
            self.place(at(R - 0.18, 2.0)),
        );
        let mut name = Inscription::new(SignFont::Roman, 2.6, 0.56)
            .curved(R - 0.18)
            .raised(&work.name, 0.034, brass())?;
        collection::finish(&mut name, 0.08);
        self.art.levels(
            vec![(name, collection::WORK_REACH)],
            self.place(at(R - 0.18, 3.72)),
        );
        let panel = Inscription::new(SignFont::Roman, 2.86, 0.86)
            .curved(R - 0.12)
            .panel(deep())?;
        self.art.levels(
            vec![(panel, collection::WORK_REACH)],
            self.place(at(R - 0.12, 3.72)),
        );
        self.lamp(p(b, R - 1.5, y + 3.3), 4.6, 2.6);
        Ok(())
    }

    fn picture_lamp(&mut self, a: f32, y: f32) -> EngineResult<()> {
        let top = y + 5.36;
        let side = p(a + PI * 0.5, 1., 0.);
        for s in [-0.9, 0.9] {
            let wall = p(a, R - 0.02, top - 0.1) + side * s;
            let out = p(a, R - 1.02, top + 0.06) + side * s;
            beam(&mut self.f.metal, wall, out, 0.05, brass())?;
        }
        let at = p(a, R - 1.06, top);
        let turned = frame(at, a).to_matrix();
        add_box(&mut self.f.metal, &turned, v(2.7, 0.13, 0.3), brass())?;
        add_box(
            &mut self.f.light,
            &(turned * Mat4::from_translation(-UP * 0.035)),
            v(2.5, 0.05, 0.17),
            rgb(255, 205, 132),
        )?;
        self.lamp(p(a, R - 1.7, top - 0.5), 8.2, 9.5);
        Ok(())
    }

    /// The name of the floor on the pier across from the landing.
    fn floor_name(&mut self, floor: usize, name: &str) -> EngineResult<()> {
        let y = -((floor + 1) as f32) * H;
        let a = (landing(-(floor as i32) - 1).start + 3) as f32 * STEP;
        let r = R - PIER - 0.13;
        let at = frame(p(a, r, y + 4.42), a + PI);
        add_box(
            &mut self.f.enamel,
            &frame(p(a, r + 0.06, y + 4.05), a).to_matrix(),
            v(3.3, 0.76, 0.1),
            deep(),
        )?;
        for dy in [4.05, 4.77] {
            add_box(
                &mut self.f.metal,
                &frame(p(a, r + 0.05, y + dy), a).to_matrix(),
                v(3.42, 0.06, 0.16),
                brass(),
            )?;
        }
        let mut text = Inscription::new(SignFont::Noble, 3.1, 0.6).raised(name, 0.04, brass())?;
        collection::finish(&mut text, 0.12);
        self.art
            .levels(vec![(text, collection::WORK_REACH)], self.place(at));
        Ok(())
    }

    /// The deepest floor inside the ring: a compass of all the ways down,
    /// one long ray for every picture on the walls above.
    fn compass(&mut self) -> EngineResult<()> {
        let y = -(FLOORS as f32) * H;
        let mut stone = Mesh::new();
        let mut rng = Rng::new(0xd1a1);
        for (r, s, wide) in [(DIAL, 6.9, 4), (6.9, RIM, 3)] {
            for i in (0..N).step_by(wide) {
                let turn = [i as f32 * STEP, (i + wide) as f32 * STEP];
                flag(&mut stone, turn, [r, s], y, wide, slate(&mut rng))?;
            }
        }
        self.lay(Rock {
            flags: stone,
            ..Rock::default()
        })?;
        let plate = Mesh::cylinder(
            UP * (y - 0.1),
            UP,
            DIAL + 0.02,
            0.23,
            N as u32,
            rgb(28, 52, 58),
        )?;
        self.f.enamel.append_translated(&plate, Vec3::ZERO)?;
        let top = y + 0.017;
        for (r, w) in [
            (DIAL, 0.17),
            (4.55, 0.05),
            (3.9, 0.09),
            (2.3, 0.05),
            (1.05, 0.11),
        ] {
            hoop(&mut self.f.metal, r, top, w, brass())?;
        }
        for i in 0..N {
            let a = i as f32 * STEP;
            let long = i % 3 == 0;
            beam(
                &mut self.f.metal,
                p(a, if long { 3.96 } else { 4.6 }, top),
                p(a, 4.95, top),
                if long { 0.05 } else { 0.028 },
                brass(),
            )?;
        }
        for i in 0..16 {
            let a = i as f32 * TAU / 16.;
            let (tip, c) = if i % 2 == 0 {
                (3.86, brass())
            } else {
                (2.26, bronze())
            };
            for s in [-1., 1.] {
                beam(
                    &mut self.f.metal,
                    p(a, tip, top),
                    p(a + s * 0.36, 1.08, top),
                    0.055,
                    c,
                )?;
            }
        }
        Ok(())
    }

    /// From under the paving of the hall to a man's height over the dial.
    fn pendulum(&mut self) -> EngineResult<()> {
        let top = -0.52;
        let long = FLOORS as f32 * H + top - 2.75;
        self.f
            .metal
            .add_box(UP * (top - 0.06), v(1.1, 0.14, 1.1), bronze())?;
        self.f
            .metal
            .add_box(UP * (top - 0.2), v(0.34, 0.2, 0.34), brass())?;
        let mut bob = Mesh::new();
        beam(&mut bob, Vec3::ZERO, -UP * (long - 0.5), 0.06, brass())?;
        for (dy, r, h, c) in [
            (0.42, 0.13, 0.18, bronze()),
            (0.2, 0.3, 0.2, brass()),
            (0., 0.46, 0.2, brass()),
            (-0.13, 0.5, 0.06, bronze()),
            (-0.27, 0.44, 0.22, brass()),
            (-0.48, 0.27, 0.2, brass()),
            (-0.68, 0.1, 0.22, bronze()),
        ] {
            bob.append_translated(
                &Mesh::cylinder(UP * (dy - long), UP, r, h, 24, c)?,
                Vec3::ZERO,
            )?;
        }
        bob.set_surface_material(METAL);
        let at = self.place(frame(UP * (top - 0.2), 0.));
        self.art.animate(bob, at, Motion::Timed(swinging, long));
        // Seen from the dial, it needs a light of its own.
        self.lamp(UP * (-(FLOORS as f32) * H + 4.6), 9., 5.);
        Ok(())
    }

    /// What Tivik has not found a shelf for: a bench of stone along the wall,
    /// chests, rolled maps, a ladder, and chips off the walls in the corners.
    fn cellar_things(&mut self, rock: &mut Rock, floor: usize, rng: &mut Rng) -> EngineResult<()> {
        let y = -((floor + 1) as f32) * H;
        for bay in 0..BAYS {
            let a = Picture::bay_turn(bay);
            for k in 0..7 {
                let b = a + (k as f32 - 3.) * 1.62 / R;
                let half = v(0.8, 0.21, 0.29);
                let c = p(b, R - 0.19, y + 0.17);
                hewn::block(
                    &mut rock.wall,
                    c,
                    hewn::axes(b.to_degrees()),
                    half,
                    basalt(rng),
                    SAWN,
                    rng,
                )?;
            }
            self.solid(frame(p(a, R - 0.22, y + 0.19), a), v(5.6, 0.19, 0.26));
            for s in [-1., 1.] {
                self.corner(rock, a + s * 5.05 / R, y, rng)?;
            }
        }
        Ok(())
    }

    fn corner(&mut self, rock: &mut Rock, a: f32, y: f32, rng: &mut Rng) -> EngineResult<()> {
        for _ in 0..7 {
            let size = rng.range([0.035, 0.13]);
            let c = p(
                a + rng.range([-0.05, 0.05]),
                R - rng.range([0.7, 2.1]),
                y + size * 0.45,
            );
            let half = v(size * rng.range([0.8, 1.6]), size * 0.55, size);
            hewn::block(
                &mut rock.wall,
                c,
                hewn::axes(rng.range([0., 360.])),
                half,
                basalt(rng),
                SPLIT,
                rng,
            )?;
        }
        let yaw = a.to_degrees() + rng.range([-14., 14.]);
        let at = |r: f32| {
            Place {
                position: p(a, r, y),
                ..Place::default()
            }
            .with_yaw_deg(yaw)
        };
        match rng.count([0, 5]) {
            0 | 1 => {
                let at = self.place(at(R - 1.05));
                self.art.prop("pockets/prop_crate.glb", at)?;
            }
            2 => {
                let at = self.place(at(R - 1.0));
                self.art.prop("pockets/prop_barrel.glb", at)?;
            }
            3 => self.maps(rock, a, y, rng)?,
            4 => self.ladder(rock, a, y)?,
            _ => {}
        }
        Ok(())
    }

    /// Rolled maps in an open box, one that rolled away.
    fn maps(&mut self, rock: &mut Rock, a: f32, y: f32, rng: &mut Rng) -> EngineResult<()> {
        let c = p(a, R - 1.0, y);
        let turned = frame(c, a + rng.range([-0.2, 0.2])).to_matrix();
        // Three boards a side with gaps between them, on corner posts.
        for (x, z, w, d) in [
            (0., -0.33, 0.92, 0.04),
            (0., 0.33, 0.92, 0.04),
            (-0.44, 0., 0.04, 0.61),
            (0.44, 0., 0.04, 0.61),
        ] {
            for k in 0..3 {
                let t = rng.range([0.75, 1.1]);
                let c = |v: f32| (v * t) as u8;
                let at = v(x, 0.02 + k as f32 * 0.205, z)
                    + v(rng.range([-0.012, 0.012]), 0., rng.range([-0.012, 0.012]));
                let board = turned
                    * Mat4::from_translation(at)
                    * Mat4::from_rotation_y(rng.range([-0.012, 0.012]));
                add_box(
                    &mut rock.wood,
                    &board,
                    v(w, 0.185, d),
                    rgb(c(178.), c(128.), c(88.)),
                )?;
            }
        }
        for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            let post = turned * Mat4::from_translation(v(x * 0.385, 0., z * 0.275));
            add_box(
                &mut rock.wood,
                &post,
                v(0.07, 0.66, 0.07),
                rgb(140, 100, 70),
            )?;
        }
        add_box(
            &mut rock.wood,
            &(turned * Mat4::from_translation(UP * 0.03)),
            v(0.8, 0.05, 0.58),
            rgb(140, 100, 70),
        )?;
        self.solid(frame(c + UP * 0.4, a), v(0.45, 0.4, 0.36));
        for _ in 0..8 {
            let foot = v(rng.range([-0.3, 0.3]), 0.1, rng.range([-0.2, 0.2]));
            let lean = v(rng.range([-0.2, 0.2]), 1., rng.range([-0.2, 0.2])).normalize();
            let long = rng.range([0.8, 1.15]);
            let axis = turned.transform_vector3(lean);
            let mid = turned.transform_point3(foot + lean * long * 0.5);
            let paper = rgb(214, 190, 148);
            let roll = Mesh::cylinder(mid, axis, rng.range([0.035, 0.06]), long, 10, paper)?;
            self.f.enamel.append_translated(&roll, Vec3::ZERO)?;
        }
        let gone = turned.transform_point3(v(0.2, 0.05, -0.9));
        let along = turned.transform_vector3(v(1., 0., 0.35).normalize());
        let roll = Mesh::cylinder(gone, along, 0.05, 1.1, 10, rgb(205, 180, 138))?;
        self.f.enamel.append_translated(&roll, Vec3::ZERO)
    }

    fn ladder(&mut self, rock: &mut Rock, a: f32, y: f32) -> EngineResult<()> {
        let wood = rgb(186, 134, 92);
        let side = p(a + PI * 0.5, 0.27, 0.);
        let (foot, head) = (p(a, R - 1.15, y), p(a, R - 0.16, y + 4.1));
        for s in [-1., 1.] {
            beam(&mut rock.wood, foot + side * s, head + side * s, 0.07, wood)?;
        }
        for k in 1..12 {
            let q = foot.lerp(head, k as f32 / 12.);
            beam(&mut rock.wood, q - side, q + side, 0.045, wood)?;
        }
        self.solid(frame(p(a, R - 0.65, y + 1.), a), v(0.34, 1., 0.4));
        Ok(())
    }
}

/// The plaque hangs on the other side of the bay from the picture.
const PLAQUE_ASIDE: f32 = 3.72;
/// The dial on the deepest floor, m from its middle.
const DIAL: f32 = 5.1;
/// How the wall's blocks were dressed: split, their long edges knocked off.
const WALL: Dress = Dress {
    chip_m: 0.09,
    worn: 0.8,
};
/// Squared for a pier, a pillar or an arch: true, but for a few old knocks.
const HEWN: Dress = Dress {
    chip_m: 0.055,
    worn: 0.6,
};

fn flat_yaw(at: Vec3) -> f32 {
    engine::flat::yaw_of(at).to_radians()
}

/// Whether a block of the wall is hidden by a picture or a plaque.
fn behind_a_picture(a: f32, up: f32, wide: f32) -> bool {
    let bay = TAU / BAYS as f32;
    let off = (a.rem_euclid(bay) - bay * 0.5) * R;
    let half = wide * R * 0.5;
    let hides = |mid: f32, w: f32, low: f32, high: f32| {
        off - half > mid - w
            && off + half < mid + w
            && up - COURSE * 0.5 > low
            && up + COURSE * 0.5 < high
    };
    hides(PICTURE_ASIDE_M, 3.4, 0.66, 5.1) || hides(-PLAQUE_ASIDE, 1.3, 0.85, 3.15)
}

/// One flagstone of a ring, its edges true to the circle, with a dark joint
/// round it a little below its face.
fn flag(
    m: &mut Mesh,
    turn: [f32; 2],
    r: [f32; 2],
    y: f32,
    slices: usize,
    c: Color,
) -> EngineResult<()> {
    for k in 0..slices {
        let at = |k: usize| turn[0] + (turn[1] - turn[0]) * k as f32 / slices as f32;
        let (a, b) = (at(k), at(k + 1));
        let bed = [
            p(a, r[0], y - 0.03),
            p(b, r[0], y - 0.03),
            p(b, r[1], y - 0.03),
            p(a, r[1], y - 0.03),
        ];
        quad(m, &Mat4::IDENTITY, bed, UP, rgb(30, 31, 33))?;
        const JOINT: f32 = 0.012;
        let a = if k == 0 { a + JOINT / r[0] } else { a };
        let b = if k + 1 == slices { b - JOINT / r[0] } else { b };
        let (i, o) = (r[0] + JOINT, r[1] - JOINT);
        quad(
            m,
            &Mat4::IDENTITY,
            [p(a, i, y), p(b, i, y), p(b, o, y), p(a, o, y)],
            UP,
            c,
        )?;
    }
    Ok(())
}
