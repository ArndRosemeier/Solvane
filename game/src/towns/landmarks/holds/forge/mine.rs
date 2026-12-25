//! The mine in the side of the great hall. The masons took out two bays of
//! the wall to follow a seam, and stopped only where it did: broken rock with
//! the ore still in it, galleries on timber before it, a headframe over the
//! shaft, and carts that run out along a trestle to the stamps.
//!
//! All in the hold's frame: the hall lies towards +X, the rock towards -X.
use super::super::super::machines::{brass, dyed_metal, facing, iron, Bench};
use super::super::super::{Art, Exposure, Moment, Motion};
use super::v;
use crate::dungeon::landmarks::forms::{beam, boss, hoop, lathe, turned};
use crate::dungeon::landmarks::hewn;
use engine::ease::ease;
use engine::prelude::*;
use solvane_areas::noise::Rng;
use std::f32::consts::{PI, TAU};

/// The wall it breaks through: the one across from the Weighing Floor.
pub(in crate::towns::landmarks::holds) const SIDE: f32 = -1.;
/// From where to where the wall is gone, and how high.
const FROM: f32 = 157.;
const TO: f32 = 190.;
const HIGH: f32 = 22.;
/// The enclosure's inner face, and the rock at the back of the mine.
const WALL: f32 = -62.;
const BACK: f32 = -73.;
/// The galleries' front edge, their floors and how far each one runs.
const EDGE: f32 = -66.8;
const GALLERIES: [(f32, f32, f32); 3] =
    [(5., 158.4, 188.8), (9.6, 158.4, 179.), (14.2, 164., 188.8)];
/// The ore carts' way out over the hall.
const TRACK_Z: f32 = 165.5;
const TRACK_END: f32 = -51.6;
/// The shaft with its headframe, and the drum that winds its rope.
const SHAFT: Vec3 = Vec3::new(-61., 0., 182.);
const SHEAVE_Y: f32 = 12.4;
const SHEAVE_R: f32 = 1.35;
const DRUM_Z: f32 = 173.;
/// How long a cart takes out and back, and a bucket up and down (s).
const CART_S: f64 = 100.;
const BUCKET_S: f64 = 38.;

/// Where the tunnels go into the rock: floor, middle, half width.
const ADITS: [(f32, f32, f32); 4] = [
    (0., 176.5, 1.7),
    (5., TRACK_Z, 1.6),
    (9.6, 172.4, 1.3),
    (14.2, 184., 1.3),
];

fn oak() -> Color {
    rgb(206, 186, 160)
}
fn old_oak() -> Color {
    rgb(142, 130, 118)
}

/// Whether the inhabited bay at `z` gave way to the mine.
pub(super) fn before(side: f32, z: f32) -> bool {
    side == SIDE && z - 5.5 > FROM - 2. && z + 5.5 < TO + 2.
}

/// Whether the mountain's buttress at `z` would stand in the mine.
pub(super) fn behind(side: f32, z: f32) -> bool {
    side == SIDE && z + 16. > FROM && z - 16. < TO
}

/// What is left of the hall's side wall round the opening (centre, size).
pub(in crate::towns::landmarks::holds) fn wall_round() -> [(Vec3, Vec3); 3] {
    let (foot, head) = (104., 248.);
    [
        (v(-70., 19., (foot + FROM) * 0.5), v(16., 44., FROM - foot)),
        (v(-70., 19., (TO + head) * 0.5), v(16., 44., head - TO)),
        (
            v(-70., (HIGH + 41.) * 0.5, (FROM + TO) * 0.5),
            v(16., 41. - HIGH, TO - FROM - 0.02),
        ),
    ]
}

pub(in crate::towns::landmarks) fn build(art: &mut Art, at: Place) -> EngineResult<()> {
    let mut m = Mine {
        b: Bench::new(0x04E5_EA11),
        rock: [Mesh::new(), Mesh::new()],
        art,
        at,
    };
    m.rock_faces()?;
    m.broken_rim()?;
    for a in ADITS {
        m.adit(a)?;
    }
    m.galleries()?;
    m.trestle()?;
    m.hopper()?;
    m.carts()?;
    m.headframe()?;
    m.bucket()?;
    m.stamps()?;
    m.floor()?;
    m.light()?;
    let Mine {
        b,
        rock: [mut rock, mut ore],
        ..
    } = m;
    hewn::stone_of("basalt_face", 3.6, &mut rock)?;
    ore.set_surface_material(SurfaceMaterial {
        roughness: 0.62,
        metallic: 0.4,
        ..SurfaceMaterial::DEFAULT
    });
    hewn::stone_of("ore_seam", 2.6, &mut ore)?;
    art.add(rock, at);
    art.add(ore, at);
    b.publish(art, at, "forge_basalt", 2.4)
}

struct Mine<'a> {
    b: Bench,
    /// Bare rock, and rock with ore in it.
    rock: [Mesh; 2],
    art: &'a mut Art,
    at: Place,
}

/// A face of broken rock: it starts at `foot`, runs along `u` and up `w`
/// and looks along `out`.
struct Face {
    foot: Vec3,
    u: Vec3,
    w: Vec3,
    long: f32,
    high: f32,
}

/// Blocks jointed along one strike and tilted by one dip: some have fallen
/// out, so the next ones stand proud.
fn broken(
    b: &mut Bench,
    [rock, ore]: &mut [Mesh; 2],
    f: &Face,
    cell: f32,
    free: impl Fn(Vec3) -> bool,
) -> EngineResult<()> {
    let rng = &mut b.rng;
    let out = f.u.cross(f.w);
    let rows = (f.high / (cell * 0.72)).ceil() as i32;
    let cols = (f.long / cell).ceil() as i32;
    for row in 0..=rows {
        for col in 0..=cols {
            let shift = if row % 2 == 0 { 0. } else { 0.5 };
            let along = (col as f32 + shift + rng.range([-0.16, 0.16])) * cell;
            let up = (row as f32 + rng.range([-0.12, 0.12])) * cell * 0.72;
            let proud = rng.f32().powi(2) * cell * 0.62 - cell * 0.42;
            let c = f.foot + f.u * along.min(f.long) + f.w * up.min(f.high) + out * proud;
            let half = v(
                rng.range([0.52, 0.74]),
                rng.range([0.38, 0.56]),
                rng.range([0.5, 0.7]),
            ) * cell;
            if !free(c) {
                continue;
            }
            let dip = Quat::from_axis_angle(out, 0.24 + rng.range([-0.09, 0.09]))
                * Quat::from_axis_angle(f.w, 0.3 + rng.range([-0.2, 0.2]))
                * Quat::from_axis_angle(f.u, rng.range([-0.16, 0.1]));
            let shade = rng.range([0.62, 1.]);
            let axes = [dip * f.u, dip * f.w, dip * out];
            let dress = hewn::Dress {
                chip_m: cell * 0.12,
                worn: 0.75,
            };
            let lode = Lode::at(c);
            let m = if matches!(lode, Lode::None) {
                &mut *rock
            } else {
                &mut *ore
            };
            hewn::block(m, c, axes, half, lode.dye(shade), dress, rng)?;
            if !matches!(lode, Lode::None) {
                // Ore breaks small: lumps stand out of the seam at every slant.
                for _ in 0..7 {
                    let (s, t) = (rng.range([-0.85, 0.85]), rng.range([-0.85, 0.85]));
                    let p =
                        c + axes[2] * half.z * 0.96 + axes[0] * s * half.x + axes[1] * t * half.y;
                    let turn = Quat::from_axis_angle(axes[2], rng.range([0., 3.]))
                        * Quat::from_axis_angle(axes[0], rng.range([-0.7, 0.7]));
                    let size = v(
                        rng.range([0.1, 0.3]),
                        rng.range([0.08, 0.22]),
                        rng.range([0.08, 0.2]),
                    ) * (cell / 1.5).min(1.);
                    let dress = hewn::Dress {
                        chip_m: size.min_element() * 0.5,
                        worn: 1.,
                    };
                    hewn::block(
                        &mut *ore,
                        p,
                        axes.map(|a| turn * a),
                        size,
                        lode.dye(rng.range([0.75, 1.])),
                        dress,
                        rng,
                    )?;
                }
            }
            if matches!(lode, Lode::Gold) {
                // Crystals grow out of the seam, square as pyrite is.
                for _ in 0..8 {
                    let p = c
                        + axes[2] * (half.z + 0.06)
                        + axes[0] * rng.range([-0.8, 0.8]) * half.x
                        + axes[1] * rng.range([-0.8, 0.8]) * half.y;
                    let turn = Quat::from_rotation_y(rng.range([0., 3.]))
                        * Quat::from_rotation_x(rng.range([0., 3.]));
                    let size = Vec3::splat(rng.range([0.035, 0.12]));
                    crate::dungeon::add_turned_box(
                        &mut b.alloy,
                        p,
                        [Vec3::X, Vec3::Y, Vec3::Z].map(|a| turn * a),
                        size,
                        rgb(255, 200, 84),
                    )?;
                }
            }
        }
    }
    Ok(())
}

/// What runs through the rock at a place. The seams cross every face of the
/// mine at one slant, so the eye follows them from the floor to the roof.
enum Lode {
    None,
    Iron,
    Gold,
}

impl Lode {
    fn at(p: Vec3) -> Self {
        let bent = 0.9 * (p.y * 0.33 + p.x * 0.4).sin() + 0.5 * (p.z * 0.71).sin();
        let across = ((p.z * 0.62 + p.y * 0.8 + p.x * 0.35 + bent) / 11.5).rem_euclid(1.);
        match across {
            a if a < 0.19 => Self::Iron,
            a if (0.52..0.63).contains(&a) => Self::Gold,
            _ => Self::None,
        }
    }

    fn dye(&self, shade: f32) -> Color {
        let [r, g, b] = match self {
            Self::None => [255., 250., 246.],
            Self::Iron => [255., 176., 150.],
            Self::Gold => [255., 214., 120.],
        }
        .map(|c| (c * shade) as u8);
        rgb(r, g, b)
    }
}

/// Whether rock at `p` keeps a tunnel open.
fn clear_of_adits(p: Vec3, by: f32) -> bool {
    ADITS.iter().all(|&(y, z, half)| {
        (p.z - z).abs() > half + by || p.y < y - by * 0.7 || p.y > y + 2.9 + by
    })
}

impl Mine<'_> {
    fn world(&self, p: Vec3) -> Place {
        Place {
            position: self.at.to_matrix().transform_point3(p),
            ..self.at
        }
    }

    /// A box one cannot walk through, from its lowest to its highest corner.
    fn solid(&mut self, lo: Vec3, hi: Vec3) {
        let place = self.world((lo + hi) * 0.5);
        self.art.solid(place, (hi - lo) * 0.5);
    }

    fn rock_faces(&mut self) -> EngineResult<()> {
        // Whatever a gap between the blocks shows is rock too.
        self.rock[0].add_box(
            [BACK - 2.1, HIGH * 0.5, (FROM + TO) * 0.5],
            [0.5, HIGH + 2., TO - FROM + 4.],
            rgb(62, 62, 68),
        )?;
        let back = Face {
            foot: v(BACK, -0.6, TO + 1.),
            u: -Vec3::Z,
            w: Vec3::Y,
            long: TO - FROM + 2.,
            high: HIGH + 1.,
        };
        broken(&mut self.b, &mut self.rock, &back, 2.7, |p| {
            clear_of_adits(p, 1.35)
        })?;
        broken(
            &mut self.b,
            &mut self.rock,
            &Face {
                foot: back.foot + Vec3::X * 0.75,
                ..back
            },
            1.15,
            |p| {
                clear_of_adits(p, 0.62)
                    && (!clear_of_adits(p, 2.4) || (p.y * 0.9 + p.z * 0.55).sin() > 0.35)
            },
        )?;
        for (z, u, foot) in [
            (FROM - 0.3, -Vec3::X, WALL + 0.6),
            (TO + 0.3, Vec3::X, BACK),
        ] {
            let side = Face {
                foot: v(foot, -0.5, z),
                u,
                w: Vec3::Y,
                long: WALL - BACK + 0.6,
                high: HIGH,
            };
            broken(&mut self.b, &mut self.rock, &side, 2.3, |_| true)?;
        }
        // The roof hangs lower at both ends, so the mouth reads as an arch.
        let mid = (FROM + TO) * 0.5;
        for i in 0..16 {
            let z = FROM + (i as f32 + 0.5) * (TO - FROM) / 16.;
            let sag = ((z - mid) / (TO - mid)).powi(4) * 5.;
            let strip = Face {
                foot: v(BACK, HIGH + 0.4 - sag, z),
                u: Vec3::X,
                w: Vec3::Z,
                long: WALL - BACK + 0.8,
                high: 0.1,
            };
            broken(&mut self.b, &mut self.rock, &strip, 2.4, |_| true)?;
        }
        self.solid(v(BACK - 2., 0., FROM - 1.), v(BACK + 1.1, HIGH, TO + 1.));
        Ok(())
    }

    /// Torn masonry where the wall was taken out: whole courses, then
    /// halves, then nothing.
    fn broken_rim(&mut self) -> EngineResult<()> {
        let rng = &mut self.b.rng;
        let mid = (FROM + TO) * 0.5;
        let tint = |rng: &mut Rng| {
            let s = rng.range([0.5, 0.8]);
            rgb((222. * s) as u8, (230. * s) as u8, (250. * s) as u8)
        };
        let axes = hewn::axes(0.);
        for (z, inward) in [(FROM, 1.), (TO, -1.)] {
            for row in 0..19 {
                let y = 0.55 + row as f32 * 1.13;
                let reach = rng.range([0.1, 1.7]) + (row as f32 / 18.).powi(3) * 3.6;
                let c = v(
                    WALL + 0.35 + rng.range([-0.1, 0.1]),
                    y,
                    z + inward * (reach * 0.5 - 0.6),
                );
                let h = v(1.1, 0.55, reach * 0.5 + 0.6);
                hewn::block(&mut self.b.stone, c, axes, h, tint(rng), hewn::SPLIT, rng)?;
            }
        }
        for i in 0..22 {
            let z = FROM + 0.7 + i as f32 * 1.5;
            let sag = ((z - mid) / (TO - mid)).powi(4) * 3.4;
            let drop = rng.range([0.1, 1.3]) + sag;
            let c = v(
                WALL + 0.4 + rng.range([-0.1, 0.12]),
                HIGH + 0.6 - drop * 0.5,
                z,
            );
            let h = v(1.08, drop * 0.5 + 0.7, 0.74);
            hewn::block(&mut self.b.stone, c, axes, h, tint(rng), hewn::SPLIT, rng)?;
        }
        Ok(())
    }

    /// A timbered tunnel mouth: two sets, the dark between, a lantern inside.
    fn adit(&mut self, (y, z, half): (f32, f32, f32)) -> EngineResult<()> {
        let dark = rgb(5, 5, 7);
        self.b
            .alloy
            .add_box([BACK - 1.5, y + 1.5, z], [0.1, 3.4, half * 2. + 1.6], dark)?;
        for (x, w) in [(BACK + 1.75, 0.36), (BACK + 0.4, 0.3), (BACK - 0.8, 0.3)] {
            for s in [-1., 1.] {
                let (foot, head) = (
                    v(x, y - 0.1, z + s * (half + 0.12)),
                    v(x, y + 2.7, z + s * (half - 0.12)),
                );
                self.b.timber(foot, head, w, oak())?;
                self.b.timber(
                    head - Vec3::Y * 0.75,
                    v(x, y + 2.72, z + s * (half - 0.8)),
                    w * 0.6,
                    old_oak(),
                )?;
            }
            let cap = y + 2.84;
            self.b.timber(
                v(x, cap, z - half - 0.45),
                v(x, cap, z + half + 0.45),
                w * 1.1,
                oak(),
            )?;
        }
        // Lagging over the caps and behind the posts.
        for k in 0..7 {
            let at = z - half + (k as f32 + 0.5) * half * 2. / 7.;
            self.b.timber(
                v(BACK - 1.3, y + 3.1, at),
                v(BACK + 2., y + 3.1, at),
                0.24,
                old_oak(),
            )?;
        }
        for s in [-1., 1.] {
            for k in 0..5 {
                let up = y + 0.35 + k as f32 * 0.55;
                let side = z + s * (half + 0.36);
                self.b.timber(
                    v(BACK - 1.3, up, side),
                    v(BACK + 1.7, up, side),
                    0.22,
                    old_oak(),
                )?;
            }
        }
        let hung = v(BACK + 0.4, y + 2.12, z + half * 0.5);
        self.b.lantern(self.art, self.at, hung)
    }

    fn galleries(&mut self) -> EngineResult<()> {
        for (level, &(y, from, to)) in GALLERIES.iter().enumerate() {
            let below = if level == 0 {
                0.
            } else {
                GALLERIES[level - 1].0
            };
            let planks = ((to - from) / 0.36) as usize;
            for i in 0..planks {
                let z = from + (i as f32 + 0.5) * 0.36;
                let short = self.b.rng.range([0., 0.24]);
                let lift = self.b.rng.range([-0.018, 0.018]);
                let dye = oak().lerp(old_oak(), self.b.rng.f32());
                self.b.oak.add_box(
                    [(BACK + EDGE) * 0.5 + 0.5 - short * 0.5, y - 0.04 + lift, z],
                    [EDGE - BACK - 0.7 - short, 0.09, 0.34],
                    dye,
                )?;
            }
            self.solid(v(BACK, y - 0.3, from), v(EDGE + 0.2, y, to));
            for x in [EDGE - 0.3, EDGE - 2.9] {
                self.b
                    .timber(v(x, y - 0.24, from), v(x, y - 0.24, to), 0.29, oak())?;
            }
            let bays = ((to - from) / 5.2).round() as usize;
            for i in 0..=bays {
                let z = from + 0.3 + i as f32 * (to - from - 0.6) / bays as f32;
                // A post never stands on the carts' track.
                let blocked = level == 1 && (z - TRACK_Z).abs() < 1.7;
                if !blocked {
                    self.b.timber(
                        v(EDGE - 0.3, below, z),
                        v(EDGE - 0.3, y - 0.36, z),
                        0.34,
                        oak(),
                    )?;
                    self.solid(
                        v(EDGE - 0.48, below, z - 0.18),
                        v(EDGE - 0.12, y - 0.3, z + 0.18),
                    );
                }
                self.b.timber(
                    v(BACK + 1., y - 0.45, z),
                    v(EDGE + 0.12, y - 0.45, z),
                    0.26,
                    oak(),
                )?;
                for s in [-1., 1.] {
                    let toe = v(EDGE - 0.3, y - 1.7, z + s * 0.1);
                    if !blocked {
                        self.b.timber(
                            toe,
                            v(EDGE - 0.3, y - 0.36, z + s * 1.35),
                            0.18,
                            old_oak(),
                        )?;
                    }
                }
                self.b.timber(
                    v(EDGE + 0.02, y - 0.1, z),
                    v(EDGE + 0.02, y + 1.16, z),
                    0.15,
                    oak(),
                )?;
                if i < bays {
                    let next = z + (to - from - 0.6) / bays as f32;
                    let open = level == 0 && z < TRACK_Z + 1.3 && next > TRACK_Z - 1.3;
                    for up in [0.6, 1.1] {
                        if open {
                            // The rail stops on both sides of the track.
                            self.b.timber(
                                v(EDGE + 0.02, y + up, z),
                                v(EDGE + 0.02, y + up, (TRACK_Z - 1.3).max(z + 0.1)),
                                0.1,
                                oak(),
                            )?;
                            self.b.timber(
                                v(EDGE + 0.02, y + up, (TRACK_Z + 1.3).min(next - 0.1)),
                                v(EDGE + 0.02, y + up, next),
                                0.1,
                                oak(),
                            )?;
                        } else {
                            self.b.timber(
                                v(EDGE + 0.02, y + up, z),
                                v(EDGE + 0.02, y + up, next),
                                0.1,
                                oak(),
                            )?;
                        }
                    }
                }
            }
        }
        for (foot, top, z) in [(0., 5., 186.6), (5., 9.6, 160.2), (9.6, 14.2, 177.4)] {
            self.ladder(v(EDGE + 0.34, foot, z), top - foot + 1.15)?;
        }
        Ok(())
    }

    fn ladder(&mut self, foot: Vec3, long: f32) -> EngineResult<()> {
        for s in [-0.3, 0.3] {
            self.b
                .timber(foot + Vec3::Z * s, foot + v(-0.1, long, s), 0.1, oak())?;
        }
        for i in 1..(long / 0.32) as usize {
            let p = foot + v(-0.1 * i as f32 * 0.32 / long, i as f32 * 0.32, 0.);
            self.b
                .timber(p - Vec3::Z * 0.3, p + Vec3::Z * 0.3, 0.055, old_oak())?;
        }
        self.solid(foot - v(0.12, 0., 0.34), foot + v(0.06, long, 0.34));
        Ok(())
    }

    /// The carts' road from the tunnel to the hopper, over the walkers' heads.
    fn trestle(&mut self) -> EngineResult<()> {
        let y = GALLERIES[0].0;
        for s in [-1., 1.] {
            let z = TRACK_Z + s * 0.62;
            self.b.timber(
                v(EDGE - 0.2, y - 0.26, z),
                v(TRACK_END + 0.6, y - 0.26, z),
                0.36,
                oak(),
            )?;
            beam(
                &mut self.b.alloy,
                v(BACK - 1.4, y + 0.13, TRACK_Z + s * 0.42),
                v(TRACK_END + 0.7, y + 0.13, TRACK_Z + s * 0.42),
                0.075,
                iron(),
            )?;
        }
        let sleepers = ((TRACK_END - BACK) / 0.62) as usize;
        for i in 0..sleepers {
            let x = BACK - 0.6 + i as f32 * 0.62 + self.b.rng.range([-0.05, 0.05]);
            let long = self.b.rng.range([1.02, 1.2]);
            self.b.timber(
                v(x, y + 0.035, TRACK_Z - long),
                v(x, y + 0.035, TRACK_Z + long),
                0.15,
                old_oak(),
            )?;
        }
        // A foot board beside the rails, and a hand line on that side.
        self.b.timber(
            v(EDGE + 0.2, y + 0.11, TRACK_Z + 0.95),
            v(TRACK_END, y + 0.11, TRACK_Z + 0.95),
            0.05,
            oak(),
        )?;
        for x in [-64.2, -60.2, -56.2, TRACK_END] {
            for s in [-1., 1.] {
                let (foot, head) = (
                    v(x, -0.1, TRACK_Z + s * 1.35),
                    v(x, y - 0.4, TRACK_Z + s * 0.62),
                );
                self.b.timber(foot, head, 0.34, oak())?;
                self.b.timber(
                    v(x + 0.2, 0.7, TRACK_Z + s * 1.25),
                    v(x + 0.2, 3.9, TRACK_Z - s * 0.78),
                    0.19,
                    old_oak(),
                )?;
                hewn::block(
                    &mut self.b.stone,
                    v(x, 0.1, TRACK_Z + s * 1.36),
                    hewn::axes(0.),
                    v(0.36, 0.24, 0.36),
                    rgb(150, 156, 170),
                    hewn::SAWN,
                    &mut self.b.rng,
                )?;
                self.solid(
                    v(x - 0.2, 0., TRACK_Z + s * 1.2 - 0.25),
                    v(x + 0.2, y - 0.4, TRACK_Z + s * 1.2 + 0.25),
                );
            }
            self.b.timber(
                v(x, y - 0.5, TRACK_Z - 1.05),
                v(x, y - 0.5, TRACK_Z + 1.05),
                0.36,
                oak(),
            )?;
            for s in [-1., 1.] {
                let post = v(x, y, TRACK_Z + s * 1.12);
                self.b
                    .timber(v(x, y - 0.5, post.z), post + Vec3::Y * 1.1, 0.13, oak())?;
            }
        }
        for s in [-1., 1.] {
            let z = TRACK_Z + s * 1.12;
            self.b.timber(
                v(EDGE + 0.1, y + 1.02, z),
                v(TRACK_END, y + 1.02, z),
                0.1,
                oak(),
            )?;
        }
        self.solid(
            v(EDGE, y - 0.45, TRACK_Z - 1.15),
            v(TRACK_END + 0.4, y + 0.06, TRACK_Z + 1.15),
        );
        Ok(())
    }

    /// Where the carts tip: a box on legs with a chute to the stamps.
    fn hopper(&mut self) -> EngineResult<()> {
        let c = v(TRACK_END + 1.85, 0., TRACK_Z);
        let (top, low, wide, narrow) = (4.55, 2.5, 1.25, 0.5);
        for (dx, dz) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            self.b.timber(
                c + v(dx * 1.3, -0.1, dz * 1.3),
                c + v(dx * 1.3, top + 0.12, dz * 1.3),
                0.3,
                oak(),
            )?;
            self.solid(
                c + v(dx * 1.3 - 0.16, 0., dz * 1.3 - 0.16),
                c + v(dx * 1.3 + 0.16, top, dz * 1.3 + 0.16),
            );
        }
        for turn in 0..4 {
            let q = Quat::from_rotation_y(turn as f32 * PI * 0.5);
            let to = |x: f32, y: f32, z: f32| c + q * v(x, y, z);
            // Boards of a side, each as wide as the box is at its height.
            for k in 0..7 {
                let t = (k as f32 + 0.5) / 7.;
                let r = narrow + (wide - narrow) * t;
                let y = low + (top - low) * t;
                self.b.timber(
                    to(-r, y, r),
                    to(r, y, r),
                    0.27,
                    oak().lerp(old_oak(), (k % 3) as f32 * 0.4),
                )?;
            }
            self.b
                .timber(to(-1.42, top, 1.3), to(1.42, top, 1.3), 0.26, oak())?;
            beam(
                &mut self.b.alloy,
                to(-narrow - 0.1, low + 0.3, narrow + 0.24),
                to(narrow + 0.1, low + 0.3, narrow + 0.24),
                0.09,
                iron(),
            )?;
        }
        let ore = ores();
        self.b
            .heap(c + Vec3::Y * (top - 0.75), 1.05, 0.55, 0.34, &ore)?;
        // The chute, and what slid down it.
        let (a, d) = (c + v(0., low + 0.05, 0.4), v(c.x, 1.75, 169.9));
        for s in [-1., 1.] {
            self.b.timber(
                a + v(s * 0.42, 0.2, 0.),
                d + v(s * 0.42, 0.2, 0.),
                0.16,
                oak(),
            )?;
        }
        for x in [-0.25, 0., 0.25] {
            self.b
                .timber(a + v(x, -0.05, 0.), d + v(x, -0.05, 0.), 0.23, old_oak())?;
        }
        for k in 0..5 {
            let p = a.lerp(d, 0.12 + k as f32 * 0.19);
            self.b.heap(p + Vec3::Y * 0.05, 0.27, 0.1, 0.2, &ore)?;
        }
        Ok(())
    }

    fn carts(&mut self) -> EngineResult<()> {
        let along = self.world(v(BACK - 3.2, GALLERIES[0].0 + 0.17, TRACK_Z));
        let start = facing(along, Vec3::ZERO, Vec3::X);
        for k in [0., 0.5] {
            let (mut body, mut load) = cart(&mut self.b)?;
            dyed_metal(&mut body)?;
            crate::dungeon::landmarks::pale_stone()?.apply_triplanar(&mut load)?;
            self.art.animate(body, start, Motion::Timed(hauling, k));
            self.art.animate(load, start, Motion::Timed(hauled, k));
        }
        // One stands loaded on the floor before the lowest tunnel.
        for (x, turn) in [(-64.6, 4.), (-67.9, -3.)] {
            let (mut body, mut load) = cart(&mut self.b)?;
            dyed_metal(&mut body)?;
            crate::dungeon::landmarks::pale_stone()?.apply_triplanar(&mut load)?;
            let spot = facing(
                self.world(v(x, 0.24, 176.5)),
                Vec3::ZERO,
                v(1., 0., turn * 0.004),
            );
            self.art.add(body, spot);
            self.art.add(load, spot);
            self.solid(v(x - 0.95, 0., 175.7), v(x + 0.95, 1.4, 177.3));
        }
        for s in [-1., 1.] {
            beam(
                &mut self.b.alloy,
                v(BACK - 1., 0.2, 176.5 + s * 0.42),
                v(-59.4, 0.2, 176.5 + s * 0.42),
                0.075,
                iron(),
            )?;
        }
        for i in 0..22 {
            let x = BACK - 0.4 + i as f32 * 0.65;
            self.b
                .timber(v(x, 0.1, 175.4), v(x, 0.1, 177.6), 0.15, old_oak())?;
        }
        Ok(())
    }

    fn headframe(&mut self) -> EngineResult<()> {
        let leg = |t: f32, dx: f32, dz: f32| {
            let half = 2.7 - 1.75 * t;
            SHAFT + v(dx * half * 0.86, t * (SHEAVE_Y - 0.5), dz * half)
        };
        let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
        for (i, &(dx, dz)) in corners.iter().enumerate() {
            self.b
                .timber(leg(-0.01, dx, dz), leg(1.02, dx, dz), 0.42, oak())?;
            hewn::block(
                &mut self.b.stone,
                leg(0., dx, dz) + Vec3::Y * 0.15,
                hewn::axes(0.),
                v(0.48, 0.32, 0.48),
                rgb(150, 156, 170),
                hewn::SAWN,
                &mut self.b.rng,
            )?;
            let foot = leg(0.1, dx, dz);
            self.solid(foot - v(0.34, 1.3, 0.34), foot + v(0.34, 1.6, 0.34));
            let (ex, ez) = corners[(i + 1) % 4];
            for level in 0..4 {
                let (a, d) = (0.04 + level as f32 * 0.24, 0.28 + level as f32 * 0.24);
                // One side stays open towards the hall at the foot.
                if level > 0 || dx < 0. || ex < 0. {
                    self.b
                        .timber(leg(a, dx, dz), leg(d, ex, ez), 0.2, old_oak())?;
                    self.b
                        .timber(leg(a, ex, ez), leg(d, dx, dz), 0.19, old_oak())?;
                }
                self.b.timber(leg(d, dx, dz), leg(d, ex, ez), 0.28, oak())?;
                boss(
                    &mut self.b.alloy,
                    leg(d, dx, dz) + v(dx, 0., 0.) * 0.22,
                    0.09,
                    iron(),
                )?;
            }
        }
        // The sheave: a spoked wheel that turns with the rope.
        let hub = v(SHAFT.x, SHEAVE_Y + 0.75, SHAFT.z - SHEAVE_R);
        for s in [-1., 1.] {
            self.b.timber(
                v(hub.x + s * 0.62, SHEAVE_Y - 0.36, hub.z - 1.),
                v(hub.x + s * 0.62, SHEAVE_Y - 0.36, SHAFT.z + 1.4),
                0.34,
                oak(),
            )?;
            for dz in [-0.85, 0.85] {
                self.b.timber(
                    v(hub.x + s * 0.62, SHEAVE_Y - 0.3, hub.z + dz),
                    v(hub.x + s * 0.62, hub.y, hub.z),
                    0.24,
                    oak(),
                )?;
            }
            boss(&mut self.b.brass, hub + Vec3::X * s * 0.62, 0.21, brass())?;
        }
        beam(
            &mut self.b.alloy,
            hub - Vec3::X * 0.8,
            hub + Vec3::X * 0.8,
            0.16,
            iron(),
        )?;
        let wheel = spoked(SHEAVE_R, 0.17)?;
        let spot = facing(self.world(hub), Vec3::ZERO, Vec3::X);
        self.art
            .animate(wheel, spot, Motion::Timed(winding, SHEAVE_R));
        self.winder(hub)
    }

    /// The drum the rope is wound on, with its crank wheel and shed roof.
    fn winder(&mut self, hub: Vec3) -> EngineResult<()> {
        let drum = v(SHAFT.x, 1.45, DRUM_Z);
        let slope = (drum - hub).normalize();
        let across = Vec3::X.cross(slope);
        let off = if across.y > 0. { across } else { -across };
        beam(
            &mut self.b.alloy,
            hub + off * SHEAVE_R,
            drum + off * 0.62,
            0.05,
            rgb(58, 46, 36),
        )?;
        for s in [-1., 1.] {
            let foot = v(drum.x + s * 1.3, 0., drum.z);
            for dz in [-0.8, 0.8] {
                self.b.timber(
                    foot + v(0., -0.1, dz),
                    foot + v(0., 1.75, dz * 0.25),
                    0.27,
                    oak(),
                )?;
            }
            self.b.timber(
                foot + v(0., 0.15, -1.1),
                foot + v(0., 0.15, 1.1),
                0.3,
                oak(),
            )?;
        }
        let mut barrel = Mesh::new();
        let line = [
            (-1.05, 0.72, 0.),
            (-0.95, 0.76, 0.),
            (-0.9, 0.52, 0.),
            (0.9, 0.52, 0.),
            (0.95, 0.76, 0.),
            (1.05, 0.72, 0.),
        ];
        lathe(
            &mut barrel,
            Vec3::ZERO,
            [Vec3::Z, Vec3::X],
            &line,
            22,
            |k| oak().lerp(old_oak(), (k % 3) as f32 * 0.35),
        )?;
        for i in 0..17 {
            hoop(
                &mut barrel,
                Vec3::Z * (i as f32 * 0.1 - 0.8),
                Vec3::X,
                Vec3::Y,
                0.55,
                0.085,
                rgb(92, 74, 56),
            )?;
        }
        dyed_metal(&mut barrel)?;
        let spot = facing(self.world(drum), Vec3::ZERO, Vec3::X);
        self.art.animate(barrel, spot, Motion::Timed(winding, 0.55));
        let mut crank = spoked(1.05, 0.12)?;
        crank.append_translated(
            &Mesh::cylinder(v(0., 0.72, 0.2), Vec3::Z, 0.05, 0.4, 10, oak())?,
            Vec3::ZERO,
        )?;
        let spot = facing(self.world(drum + Vec3::X * 1.62), Vec3::ZERO, Vec3::X);
        self.art.animate(crank, spot, Motion::Timed(winding, 0.55));
        beam(
            &mut self.b.alloy,
            drum - Vec3::X * 1.5,
            drum + Vec3::X * 1.75,
            0.13,
            iron(),
        )?;
        self.solid(
            v(drum.x - 1.5, 0., drum.z - 0.95),
            v(drum.x + 1.75, 2.3, drum.z + 0.95),
        );
        Ok(())
    }

    /// The shaft's collar and the bucket that comes up out of it.
    fn bucket(&mut self) -> EngineResult<()> {
        let half = 1.35;
        for turn in 0..4 {
            let q = Quat::from_rotation_y(turn as f32 * PI * 0.5);
            for k in 0..4 {
                let y = 0.17 + k as f32 * 0.31;
                let r = half + self.b.rng.range([-0.02, 0.02]);
                let long = if (turn + k) % 2 == 0 {
                    r + 0.3
                } else {
                    r + 0.12
                };
                self.b.timber(
                    SHAFT + q * v(-long, y, r),
                    SHAFT + q * v(long, y, r),
                    0.3,
                    oak().lerp(old_oak(), (k % 2) as f32 * 0.7),
                )?;
            }
        }
        self.b.alloy.add_box(
            (SHAFT + Vec3::Y * 0.1).to_array(),
            [half * 2. - 0.1, 0.12, half * 2. - 0.1],
            rgb(4, 4, 6),
        )?;
        self.solid(
            SHAFT - v(half + 0.15, 0., half + 0.15),
            SHAFT + v(half + 0.15, 1.28, half + 0.15),
        );
        let mut m = Mesh::new();
        turned(
            &mut m,
            Vec3::ZERO,
            [
                (0., 0.36, 0.),
                (0.06, 0.42, 0.),
                (0.55, 0.52, 0.),
                (0.9, 0.46, 0.),
                (0.96, 0.47, 0.),
                (0.96, 0.4, 0.),
                (0.72, 0.38, 0.),
            ],
            20,
            iron(),
        )?;
        for y in [0.2, 0.62] {
            hoop(
                &mut m,
                Vec3::Y * y,
                Vec3::X,
                Vec3::Z,
                0.5 - (0.62 - y) * 0.1,
                0.06,
                rgb(112, 84, 62),
            )?;
        }
        for s in [-1., 1.] {
            beam(&mut m, v(s * 0.47, 0.8, 0.), v(0., 1.62, 0.), 0.05, iron())?;
        }
        hoop(
            &mut m,
            Vec3::Y * 1.68,
            Vec3::X,
            Vec3::Y,
            0.08,
            0.035,
            iron(),
        )?;
        dyed_metal(&mut m)?;
        let mut heap = Bench::new(77);
        heap.heap(Vec3::Y * 0.74, 0.36, 0.26, 0.2, &ores())?;
        crate::dungeon::landmarks::pale_stone()?.apply_triplanar(&mut heap.coal)?;
        let foot = self.world(SHAFT);
        self.art.animate(m, foot, Motion::Timed(hoisted, 0.));
        self.art
            .animate(heap.coal, foot, Motion::Timed(hoisted, 0.));
        // The rope: one metre long, stretched to what hangs out.
        let mut rope = Mesh::new();
        beam(&mut rope, -Vec3::Y, Vec3::ZERO, 0.05, rgb(58, 46, 36))?;
        dyed_metal(&mut rope)?;
        let head = self.world(v(SHAFT.x, SHEAVE_Y + 0.75, SHAFT.z));
        self.art.animate(rope, head, Motion::Timed(paid_out, 0.));
        Ok(())
    }

    /// Four stamps on one camshaft, pounding the ore small.
    fn stamps(&mut self) -> EngineResult<()> {
        let mill = v(TRACK_END + 1.85, 0., 171.6);
        self.art.voice(
            "ore_mine",
            self.at.to_matrix().transform_point3(mill + Vec3::Y * 1.5),
        );
        for dz in [-1.75, 1.75] {
            self.b
                .timber(mill + v(0., -0.1, dz), mill + v(0., 5.1, dz), 0.42, oak())?;
            self.b.timber(
                mill + v(-1.7, 0.1, dz),
                mill + v(-0.1, 3.3, dz),
                0.26,
                old_oak(),
            )?;
            self.b.timber(
                mill + v(-1.95, 0.12, dz),
                mill + v(1.2, 0.12, dz),
                0.34,
                oak(),
            )?;
        }
        for (y, x) in [
            (1.95, 0.2),
            (1.95, -0.2),
            (3.9, 0.2),
            (3.9, -0.2),
            (5.05, 0.),
        ] {
            self.b
                .timber(mill + v(x, y, -2.05), mill + v(x, y, 2.05), 0.24, oak())?;
        }
        // The mortar box in which it is pounded, bound with iron.
        self.b
            .oak
            .add_box([mill.x, 0.55, mill.z], [1.15, 1.0, 3.05], old_oak())?;
        for dz in [-1.2, 0., 1.2] {
            self.b
                .alloy
                .add_box([mill.x, 0.56, mill.z + dz], [1.22, 1.06, 0.12], iron())?;
        }
        let ore = ores();
        self.b.heap(mill + v(0., 0.98, 0.), 0.5, 0.12, 0.2, &ore)?;
        self.b
            .heap(mill + v(1.05, 0., 0.6), 0.62, 0.3, 0.13, &ore)?;
        self.solid(mill - v(0.62, 0., 1.95), mill + v(0.62, 5.2, 1.95));
        self.solid(mill + v(-1.95, 0., -1.95), mill + v(-0.62, 2.2, 1.95));
        for i in 0..4 {
            let mut m = Mesh::new();
            beam(&mut m, v(0., 0.5, 0.), v(0., 4.1, 0.), 0.13, iron())?;
            turned(
                &mut m,
                Vec3::ZERO,
                [
                    (0., 0.2, 0.),
                    (0.04, 0.23, 0.),
                    (0.5, 0.23, 0.),
                    (0.56, 0.14, 0.),
                ],
                16,
                rgb(92, 88, 88),
            )?;
            m.add_box([-0.12, 2.62, 0.], [0.34, 0.14, 0.24], iron())?;
            dyed_metal(&mut m)?;
            let spot = self.world(mill + v(0., 1.1, -1.12 + i as f32 * 0.75));
            self.art
                .animate(m, spot, Motion::Timed(stamping, i as f32 / 4.));
        }
        let shaft = mill + v(-0.5, 3.1, 0.);
        let mut cams = Mesh::new();
        lathe(
            &mut cams,
            -Vec3::Z * 2.1,
            [Vec3::Z, Vec3::X],
            &[(0., 0.14, 0.), (4.9, 0.14, 0.)],
            12,
            |_| iron(),
        )?;
        for i in 0..4 {
            for half in [0., PI] {
                let a = half + TAU * 0.5 * (i as f32 / 4.);
                let d = v(a.cos(), a.sin(), 0.);
                beam(
                    &mut cams,
                    v(0., 0., -1.12 + i as f32 * 0.75),
                    d * 0.42 + v(0., 0., -1.12 + i as f32 * 0.75),
                    0.15,
                    rgb(112, 84, 62),
                )?;
            }
        }
        cams.append_translated(&spoked(1.75, 0.2)?, Vec3::Z * 2.7)?;
        dyed_metal(&mut cams)?;
        self.art
            .animate(cams, self.world(shaft), Motion::Timed(driving, 0.));
        for dz in [-1.95, 2.25] {
            self.b.timber(
                v(shaft.x, 0., shaft.z + dz),
                v(shaft.x, shaft.y, shaft.z + dz),
                0.28,
                oak(),
            )?;
            boss(&mut self.b.brass, shaft + Vec3::Z * dz, 0.23, brass())?;
        }
        self.solid(
            v(shaft.x - 1.75, 0., shaft.z + 2.05),
            v(shaft.x + 1.75, 4.9, shaft.z + 2.95),
        );
        let dust = ParticleEmitter::smoke(self.world(mill + v(0.3, 1.1, 0.)).position, 0.5)
            .with_velocity(v(0.15, 0.35, 0.1))
            .with_color(rgba(176, 142, 118, 90))
            .with_secondary_color(rgba(150, 130, 116, 16))
            .with_lifetime(3.5)
            .with_rate(6.);
        self.art.emitter(dust);
        Ok(())
    }

    /// Ore in heaps by its kind, casks, and stone that came down by itself.
    fn floor(&mut self) -> EngineResult<()> {
        self.rock[0].add_box(
            [(BACK - 64.) * 0.5, -0.17, (FROM + TO) * 0.5],
            [-64. - BACK, 0.44, TO - FROM],
            rgb(120, 120, 124),
        )?;
        for (p, r, high, lump, k) in [
            (v(-60.4, 0., 160.4), 1.9, 1.35, 0.42, 0),
            (v(-56.2, 0., 160.9), 1.35, 1., 0.36, 1),
            (v(-57.8, 0., 187.2), 1.6, 1.15, 0.4, 2),
            (v(-66.2, 0., 170.6), 1.2, 0.8, 0.5, 2),
        ] {
            let dyes = [
                vec![rgb(168, 66, 40), rgb(122, 48, 36), rgb(148, 86, 52)],
                vec![rgb(214, 168, 74), rgb(150, 112, 56), rgb(236, 198, 110)],
                vec![rgb(92, 94, 104), rgb(70, 72, 82), rgb(132, 74, 54)],
            ];
            self.b.heap(p, r, high, lump, &dyes[k])?;
            self.solid(
                p - v(r * 0.7, 0., r * 0.7),
                p + v(r * 0.7, high * 0.8, r * 0.7),
            );
        }
        // Loose rock along the foot of the walls.
        for i in 0..70 {
            let rng = &mut self.b.rng;
            let z = rng.range([FROM + 0.6, TO - 0.6]);
            let size = 0.1 + rng.f32().powi(3) * 0.55;
            let x = if i % 3 == 0 {
                rng.range([BACK + 1.2, -55.])
            } else {
                BACK + 1.6 + rng.f32() * 1.7
            };
            if (z - 176.5).abs() < 2.1
                || (z - TRACK_Z).abs() < 1.8
                || (v(x, 0., z) - SHAFT).length() < 3.4
            {
                continue;
            }
            let axes = hewn::axes(rng.range([0., 360.]));
            let half = v(1., 0.7, 0.85) * size;
            hewn::block(
                &mut self.rock[0],
                v(x, size * 0.45, z),
                axes,
                half,
                rgb(225, 225, 225),
                hewn::Dress {
                    chip_m: size * 0.4,
                    worn: 0.9,
                },
                rng,
            )?;
        }
        for (x, z) in [
            (-56.9, 184.4),
            (-56.2, 185.3),
            (-57.4, 185.5),
            (-63.4, 158.7),
        ] {
            let foot = v(x, 0., z);
            turned(
                &mut self.b.oak,
                foot,
                [
                    (0., 0.3, 0.01),
                    (0.25, 0.36, 0.01),
                    (0.5, 0.38, 0.01),
                    (0.75, 0.36, 0.01),
                    (0.98, 0.31, 0.01),
                ],
                24,
                oak(),
            )?;
            for (y, r) in [(0.1, 0.335), (0.34, 0.378), (0.66, 0.378), (0.88, 0.338)] {
                turned(
                    &mut self.b.alloy,
                    foot + Vec3::Y * y,
                    [(-0.025, r, 0.), (0.025, r, 0.)],
                    24,
                    iron(),
                )?;
            }
            self.solid(foot - v(0.33, 0., 0.33), foot + v(0.33, 0.98, 0.33));
        }
        // Picks left where the shift ended.
        for (p, lean) in [
            (v(-59.1, 0., 161.9), 0.5),
            (v(-58.6, 0., 162.1), 0.35),
            (v(-58.9, 0., 185.4), -0.4),
        ] {
            let head = p + v(lean * 0.9, 1.05, -0.35);
            self.b.timber(p, head, 0.045, oak())?;
            beam(
                &mut self.b.alloy,
                head + v(0.05, -0.12, -0.34),
                head + Vec3::Y * 0.02,
                0.05,
                iron(),
            )?;
            beam(
                &mut self.b.alloy,
                head + Vec3::Y * 0.02,
                head + v(-0.05, -0.1, 0.34),
                0.05,
                iron(),
            )?;
        }
        Ok(())
    }

    /// Lanterns along the galleries, and the glow they make together.
    fn light(&mut self) -> EngineResult<()> {
        for (level, &(y, from, to)) in GALLERIES.iter().enumerate() {
            let bays = ((to - from) / 5.2).round() as usize;
            for i in 0..bays {
                let z = from + 0.3 + (i as f32 + 0.5) * (to - from - 0.6) / bays as f32;
                if level == 0 && (z - TRACK_Z).abs() < 1.6 {
                    continue;
                }
                let hook = v(EDGE + 0.02, y - 0.24, z);
                beam(
                    &mut self.b.alloy,
                    hook - Vec3::X * 0.3,
                    hook + Vec3::X * 0.4,
                    0.05,
                    iron(),
                )?;
                let hung = hook + v(0.34, -0.5, 0.);
                if i % 2 == level % 2 {
                    self.b.lantern(self.art, self.at, hung)?;
                } else {
                    self.b.lantern_shape(hung)?;
                }
            }
        }
        for p in [
            v(TRACK_END + 0.05, 5.95, TRACK_Z - 1.12),
            v(SHAFT.x + 2.2, 3.1, SHAFT.z - 2.2),
        ] {
            self.b.lantern(self.art, self.at, p)?;
        }
        let warm = rgb(255, 204, 146);
        for (p, power, reach) in [
            (v(-64., 7.6, 160.5), 30., 22.),
            (v(-64.5, 12., 172.5), 38., 24.),
            (v(-64., 17.4, 185.), 32., 22.),
            (v(-57., 7., 176.5), 26., 20.),
            (v(-69.2, 3.3, 163.), 9., 11.),
            (v(-69.2, 3.3, 180.5), 9., 11.),
        ] {
            let lamp = Lamp::point(self.world(p).position, warm, power, reach).flicker(0.06);
            self.art.fixtures.push((lamp, Exposure::Sheltered));
        }
        Ok(())
    }
}

/// What the carts bring: iron, gold and the grey rock they come in.
fn ores() -> [Color; 5] {
    [
        rgb(150, 62, 40),
        rgb(88, 86, 94),
        rgb(218, 172, 78),
        rgb(116, 52, 40),
        rgb(70, 70, 78),
    ]
}

/// A wheel about Z with a grooved rim and eight spokes.
fn spoked(r: f32, thick: f32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for s in [-1., 1.] {
        hoop(
            &mut m,
            Vec3::Z * s * thick * 0.42,
            Vec3::X,
            Vec3::Y,
            r,
            thick * 0.6,
            iron(),
        )?;
    }
    hoop(
        &mut m,
        Vec3::ZERO,
        Vec3::X,
        Vec3::Y,
        r - thick * 0.45,
        thick * 0.9,
        rgb(112, 84, 62),
    )?;
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let d = v(a.cos(), a.sin(), 0.);
        beam(
            &mut m,
            d * 0.1,
            d * (r - thick * 0.4),
            (thick * 0.6).max(0.07),
            rgb(98, 88, 84),
        )?;
    }
    lathe(
        &mut m,
        -Vec3::Z * thick * 1.1,
        [Vec3::Z, Vec3::X],
        &[
            (0., r * 0.1, 0.),
            (thick * 0.3, r * 0.16, 0.),
            (thick * 1.9, r * 0.16, 0.),
            (thick * 2.2, r * 0.1, 0.),
        ],
        14,
        |_| brass(),
    )?;
    dyed_metal(&mut m)?;
    Ok(m)
}

/// An ore cart on its rails, its front towards +Z, and what lies in it.
fn cart(b: &mut Bench) -> EngineResult<(Mesh, Mesh)> {
    let mut m = Mesh::new();
    let rust = rgb(126, 84, 62);
    // A tub of plates, wider at the rim.
    let ring = |y: f32, x: f32, z: f32| [v(-x, y, -z), v(x, y, -z), v(x, y, z), v(-x, y, z)];
    let (low, high) = (ring(0.42, 0.42, 0.62), ring(1.12, 0.6, 0.86));
    for i in 0..4 {
        let j = (i + 1) % 4;
        for k in 0..4 {
            let t = (k as f32 + 0.5) / 4.;
            beam(
                &mut m,
                low[i].lerp(high[i], t),
                low[j].lerp(high[j], t),
                0.185,
                rust.lerp(iron(), (k % 2) as f32 * 0.4),
            )?;
        }
        beam(&mut m, low[i], high[i] + Vec3::Y * 0.03, 0.11, iron())?;
        beam(
            &mut m,
            high[i] + Vec3::Y * 0.02,
            high[j] + Vec3::Y * 0.02,
            0.1,
            iron(),
        )?;
        for k in 1..5 {
            let p = high[i].lerp(high[j], k as f32 / 5.) - Vec3::Y * 0.12;
            boss(
                &mut m,
                p + v(p.x, 0., p.z).normalize() * 0.09,
                0.028,
                rgb(168, 130, 96),
            )?;
        }
    }
    m.add_box([0., 0.42, 0.], [0.8, 0.1, 1.2], iron())?;
    for s in [-1., 1.] {
        beam(
            &mut m,
            v(s * 0.3, 0.3, -0.92),
            v(s * 0.3, 0.3, 0.92),
            0.12,
            iron(),
        )?;
        for z in [-0.45, 0.45] {
            lathe(
                &mut m,
                v(s * 0.36, 0.19, z),
                [Vec3::X * s, Vec3::Y],
                &[
                    (0., 0.24, 0.),
                    (0.03, 0.24, 0.),
                    (0.035, 0.19, 0.),
                    (0.12, 0.185, 0.),
                    (0.13, 0.08, 0.),
                    (0.17, 0.06, 0.),
                ],
                18,
                |_| rgb(92, 88, 88),
            )?;
        }
    }
    let coal = std::mem::take(&mut b.coal);
    b.heap(Vec3::Y * 0.92, 0.62, 0.34, 0.26, &ores())?;
    let mut load = std::mem::replace(&mut b.coal, coal);
    load.add_box([0., 0.9, 0.], [1.02, 0.16, 1.5], rgb(74, 64, 62))?;
    Ok((m, load))
}

/// How far out of its tunnel a cart is (0 to 1) and how far it is tipped.
fn haul(now: Moment, k: f32) -> (f32, f32, bool) {
    let t = (now.cycle(CART_S) + k).fract();
    let span = |a: f32, b: f32| ease(((t - a) / (b - a)).clamp(0., 1.));
    let out = span(0.02, 0.23) - span(0.31, 0.5);
    let tipped = span(0.235, 0.255) - span(0.285, 0.305);
    (out, tipped, t < 0.25)
}

fn hauling(at: Place, now: Moment, k: f32) -> Place {
    let (out, tipped, _) = haul(now, k);
    let mut next = at;
    next.pitch_degrees += 52. * tipped;
    // It tips over its front wheels.
    let pivot = v(0., 0.2, 0.45);
    let lean = Quat::from_rotation_x((52. * tipped).to_radians());
    let run = v(0., 0., out * (TRACK_END - BACK + 3.2 - 0.25)) + pivot - lean * pivot;
    next.position += at.to_matrix().transform_vector3(run);
    next
}

fn hauled(at: Place, now: Moment, k: f32) -> Place {
    let full = haul(now, k).2;
    hauling(at, now, k).with_scale(if full { 1. } else { 0.001 })
}

/// How high the bucket hangs over the shaft's floor.
fn lift(now: Moment) -> f32 {
    let t = now.cycle(BUCKET_S);
    let span = |a: f32, b: f32| ease(((t - a) / (b - a)).clamp(0., 1.));
    0.14 + 7.6 * (span(0.06, 0.42) - span(0.58, 0.92))
}

fn hoisted(mut at: Place, now: Moment, _: f32) -> Place {
    at.position.y += lift(now);
    at.yaw_degrees += 9. * (now.cycle(6.1) * TAU).sin();
    at
}

fn paid_out(mut at: Place, now: Moment, _: f32) -> Place {
    at.stretch.y = SHEAVE_Y + 0.75 - lift(now) - 1.72;
    at
}

/// Turns as the rope runs over it, `r` from the middle.
fn winding(mut at: Place, now: Moment, r: f32) -> Place {
    at.roll_degrees += (lift(now) / r).to_degrees();
    at
}

const CAMS_S: f64 = 5.2;

fn driving(mut at: Place, now: Moment, _: f32) -> Place {
    at.roll_degrees -= 360. * now.cycle(CAMS_S);
    at
}

/// A cam lifts the stamp and lets it fall, twice a turn.
fn stamping(mut at: Place, now: Moment, k: f32) -> Place {
    let t = (now.cycle(CAMS_S * 0.5) + k).fract();
    at.position.y += if t < 0.8 {
        0.52 * (t / 0.8)
    } else {
        0.52 * (1. - ((t - 0.8) / 0.09).min(1.).powi(2))
    };
    at
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(seconds: f64) -> Moment {
        Moment {
            hours: 0.,
            seconds,
            ..Moment::default()
        }
    }

    #[test]
    fn a_cart_runs_out_tips_and_goes_home_empty() {
        let end = haul(at(CART_S * 0.27), 0.);
        assert_eq!(
            (end.0, end.1, end.2),
            (1., 1., false),
            "tipped at the end of the track"
        );
        assert_eq!(haul(at(CART_S * 0.8), 0.).0, 0., "gone into its tunnel");
        assert!(haul(at(CART_S * 0.15), 0.).2, "loaded on its way out");
        // Two carts share one track: they are never both out of the rock.
        for i in 0..200 {
            let now = at(i as f64 * CART_S / 200.);
            let deep = (EDGE - BACK) / (TRACK_END - BACK);
            assert!(
                haul(now, 0.).0.min(haul(now, 0.5).0) < deep,
                "both out at {now:?}"
            );
        }
    }

    #[test]
    fn the_bucket_stays_on_its_rope_and_the_opening_in_its_wall() {
        for i in 0..40 {
            let now = at(i as f64);
            let bucket = hoisted(Place::default(), now, 0.).position.y + 1.72;
            let rope = SHEAVE_Y + 0.75 - paid_out(Place::default(), now, 0.).stretch.y;
            assert!((bucket - rope).abs() < 1e-3 && rope < SHEAVE_Y);
        }
        for (c, size) in wall_round() {
            let (lo, hi) = (c - size * 0.5, c + size * 0.5);
            let open = v(-66., 8., (FROM + TO) * 0.5);
            assert!(!(open.cmpge(lo).all() && open.cmple(hi).all()));
        }
    }
}
