//! What lies in the small dungeons under the fen: a village the peat has
//! closed over, with house fronts leaning over a wet lane and a chapel up to
//! its eaves in black water; and a sinkhole, with bog oaks in its beds and
//! the island where a troll keeps what the mere brings it.
use super::super::weather;
use super::hewn::{axes, block, stone_of, SAWN};
use super::room::Room;
use super::*;
use solvane_areas::noise::{fbm2, Rng};

const DAUB_TILE_M: f32 = 2.6;
const SLATE_TILE_M: f32 = 3.;

fn oak() -> Color {
    rgb(150, 128, 104)
}
fn bog_oak() -> Color {
    rgb(96, 84, 74)
}
fn peat_root() -> Color {
    rgb(104, 78, 58)
}
fn moss() -> Color {
    rgb(104, 112, 62)
}
/// The lamps of the drowned.
fn witch_green() -> Color {
    rgb(120, 255, 140)
}
fn round(a: f32) -> Vec3 {
    X * a.sin() + Z * a.cos()
}
fn point(m: &mut Mesh, p: Vec3, uv: [f32; 2], color: Color) -> EngineResult<PointId> {
    let id = m.add_point(p)?;
    m.set_point_uv(id, uv)?;
    m.set_point_color(id, color)?;
    Ok(id)
}

/// The parts of a casting that take surfaces of their own.
#[derive(Default)]
struct Parts {
    daub: Mesh,
    slate: Mesh,
}

pub(super) fn build(
    w: &Warren,
    s: &Setting,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<()> {
    let room = Room::of(w, &s.chamber)?;
    let seed = (s.chamber.bytes()).fold(w.file().seed ^ s.form as u64, |a, b| {
        a.wrapping_mul(131).wrapping_add(b as u64)
    });
    let mut rng = Rng::new(seed);
    let mut m = Casting::default();
    let mut parts = Parts::default();
    match s.form {
        Form::PeatRoof => m.peat_roof(&room, 1., &mut rng)?,
        Form::HouseFronts => m.house_fronts(&room, &mut parts, &mut rng)?,
        Form::LaneBridges => m.lane_bridges(&room, &mut rng)?,
        Form::SunkenChapel => m.sunken_chapel(&room, s, &mut parts, &mut rng)?,
        Form::BogOaks => {
            m.peat_roof(&room, 0.4, &mut rng)?;
            m.bog_oaks(&room, &mut rng)?;
        }
        Form::TrollIsle => m.troll_isle(&room, s, &mut rng)?,
        Form::FenEye => m.fen_eye(&room, lamps, &mut rng)?,
        other => return Err(bad(format!("{other:?} is no part of the drowned fen"))),
    }
    weather::wood().apply_scaled(&mut m.enamel, 1.4)?;
    stone_of("sink_mudstone", 3., &mut m.stone)?;
    stone_of("marsh_daub", DAUB_TILE_M, &mut parts.daub)?;
    if parts.daub.face_count() > 0 {
        batches.push((parts.daub.prepare(), vec![room.place()]));
    }
    if parts.slate.face_count() > 0 {
        crate::material_assets::layer(crate::land::textures_dir().join("drowned_slate"), 1.)?
            .apply_uv(&mut parts.slate)?;
        batches.push((parts.slate.prepare(), vec![room.place()]));
    }
    m.publish(vec![room.place()], batches, lamps, solids)
}

/// A wall of a house on the ground at `foot`, looking along `out`.
struct Front {
    foot: Vec3,
    /// Along the street, up (leaning over it), out of the house.
    side: Vec3,
    up: Vec3,
    out: Vec3,
    half: f32,
    storeys: [f32; 2],
}

impl Front {
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.foot + self.side * x + self.up * y + self.out * z
    }
    fn axes(&self) -> [Vec3; 3] {
        [self.side, self.up, self.out]
    }
}

impl Casting {
    fn joist(&mut self, a: Vec3, b: Vec3, size: f32, color: Color) -> EngineResult<()> {
        beam(&mut self.enamel, a, b, size, color)
    }

    /// Roots and rags of moss that hang from the peat, and old piles standing
    /// at the foot of the walls.
    fn peat_roof(&mut self, room: &Room, thick: f32, rng: &mut Rng) -> EngineResult<()> {
        let half = room.size;
        for _ in 0..(half.x * half.z * 0.5 * thick) as usize {
            let at = Vec3::new(
                rng.range([-0.94, 0.94]) * half.x,
                1.6,
                rng.range([-0.94, 0.94]) * half.z,
            );
            let Some(roof) = room.wall(at, Y, half.y * 1.6) else {
                continue;
            };
            let rag = rng.f32() < 0.4;
            let long = (rng.range([0.6, 1.]).powi(2) * 4.6).min((roof.y - 3.1).max(0.4));
            for _ in 0..if rag { 7 } else { 3 } {
                let lean = round(rng.range([0., TAU]));
                let l = long * rng.range([0.4, 1.]) * if rag { 0.55 } else { 1. };
                let r = if rag {
                    rng.range([0.012, 0.03])
                } else {
                    rng.range([0.02, 0.075])
                };
                let top = roof + Y * 0.45 + lean * 0.08;
                let c = if rag { moss() } else { peat_root() };
                let c = forms::dimmed(c, rng.range([0.55, 1.1]));
                root(
                    &mut self.enamel,
                    [
                        (top, r * 1.7),
                        (top - Y * l * 0.35 + lean * l * 0.14, r),
                        (top - Y * l * 0.7 + lean * l * 0.02, r * 0.75),
                        (top - Y * (l + 0.3) + lean * l * 0.16, r * 0.25),
                    ],
                    0.,
                    c,
                )?;
            }
        }
        for i in 0..((half.x + half.z) * 0.5 * thick) as usize {
            let out = round(i as f32 * 2.399 + 0.4);
            let Some(hit) = room.wall(Y * 0.8, out, half.x.max(half.z) * 1.5) else {
                continue;
            };
            let foot = hit - Y * 0.8 - out * rng.range([0.3, 1.]);
            if room.on_a_way(foot, 4.) {
                continue;
            }
            let high = rng.range([1.2, 3.4]);
            let lean = round(rng.range([0., TAU])) * rng.range([0.05, 0.3]);
            let r = rng.range([0.1, 0.19]);
            let c = forms::dimmed(bog_oak(), rng.range([0.7, 1.2]));
            root(
                &mut self.enamel,
                [
                    (foot - Y * 3.4, r * 1.1),
                    (foot + Y * high * 0.5 + lean * 0.5, r),
                    (foot + Y * high + lean, r * 0.8),
                ],
                0.5,
                c,
            )?;
            self.stops.push((
                foot + Y * high * 0.5,
                Vec3::new(r * 1.2, high * 0.5, r * 1.2),
            ));
        }
        Ok(())
    }

    /// Half-timbered fronts down both long walls, standing where the peat
    /// has swallowed the rooms behind them.
    fn house_fronts(&mut self, room: &Room, parts: &mut Parts, rng: &mut Rng) -> EngineResult<()> {
        for side in BOTH {
            let mut z = -room.size.z + 1.2;
            while z < room.size.z - 4. {
                let half = rng.range([2.7, 3.7]);
                let mid = Vec3::new(0., 1.8, z + half);
                z += half * 2. + rng.range([0.35, 1.3]);
                if z > room.size.z - 0.5 {
                    break;
                }
                let Some(wall) = room.wall(mid, X * side, room.size.x * 1.6) else {
                    continue;
                };
                let foot = Vec3::new(wall.x - side * 0.75, -0.4, mid.z);
                // No house stands in the mouth of a lane.
                if BOTH
                    .iter()
                    .any(|e| room.on_a_way(foot + Y * 0.4 + Z * *e * half * 0.9, 4.1))
                {
                    continue;
                }
                let lean = rng.range([0.02, 0.085]);
                let out = Vec3::new(-side, -lean, rng.range([-0.05, 0.05])).normalize();
                let along = Y.cross(out).normalize();
                let front = Front {
                    foot,
                    side: along,
                    up: out.cross(along),
                    out,
                    half,
                    storeys: [rng.range([2.9, 3.3]), rng.range([2.5, 3.])],
                };
                self.front(&front, parts, rng)?;
            }
        }
        Ok(())
    }

    fn front(&mut self, f: &Front, parts: &mut Parts, rng: &mut Rng) -> EngineResult<()> {
        let dark = |rng: &mut Rng| forms::dimmed(oak(), rng.range([0.6, 1.05]));
        let mut base = 0.;
        for (n, high) in f.storeys.into_iter().enumerate() {
            // The upper floor stands out over the lower one.
            let z = n as f32 * 0.42;
            let shade = rgb(255, 250, 236).lerp(rgb(206, 198, 170), rng.f32());
            block(
                &mut parts.daub,
                f.at(0., base + high * 0.5, z - 0.75),
                f.axes(),
                Vec3::new(f.half, high * 0.5, 0.75),
                shade,
                SAWN,
                rng,
            )?;
            for y in [base + 0.1, base + high - 0.1] {
                self.joist(
                    f.at(-f.half - 0.14, y, z + 0.02),
                    f.at(f.half + 0.14, y, z + 0.02),
                    0.27,
                    dark(rng),
                )?;
            }
            let bays = 3;
            for i in 0..=bays {
                let x = (i as f32 / bays as f32 * 2. - 1.) * (f.half - 0.1);
                self.joist(
                    f.at(x, base + 0.22, z),
                    f.at(x + rng.range([-0.04, 0.04]), base + high - 0.22, z),
                    0.23,
                    dark(rng),
                )?;
            }
            let wide = (f.half - 0.1) * 2. / bays as f32;
            let opening = 1 - n;
            for bay in 0..bays {
                let x = (bay as f32 + 0.5) * wide - (f.half - 0.1);
                if bay == opening && n == 0 {
                    self.door(f, x, base, z, rng)?;
                } else if bay != opening && (n == 1 || rng.f32() < 0.6) {
                    let lit = rng.f32() < 0.55;
                    self.window(
                        f,
                        Vec3::new(x, base + high * 0.56, z),
                        [wide * 0.29, high * 0.22],
                        lit,
                        rng,
                    )?;
                } else {
                    let s = if rng.f32() < 0.5 { 1. } else { -1. };
                    self.joist(
                        f.at(x - s * wide * 0.4, base + 0.25, z - 0.02),
                        f.at(x + s * wide * 0.4, base + high - 0.25, z - 0.02),
                        0.17,
                        dark(rng),
                    )?;
                }
            }
            if n == 0 {
                // Joist ends carry the storey above.
                let joists = (f.half * 2.2) as usize;
                for i in 0..joists {
                    let x = ((i as f32 + 0.5) / joists as f32 * 2. - 1.) * (f.half - 0.25);
                    self.joist(
                        f.at(x, base + high - 0.02, -0.3),
                        f.at(x, base + high - 0.02, 0.62),
                        0.19,
                        dark(rng),
                    )?;
                }
            }
            base += high;
        }
        // The eaves: what is left of a roof under the peat, on its plate and
        // its rafters.
        self.joist(
            f.at(-f.half - 0.2, base + 0.18, 0.28),
            f.at(f.half + 0.2, base + 0.18, 0.28),
            0.4,
            dark(rng),
        )?;
        for i in 0..5 {
            let x = (i as f32 * 0.5 - 1.) * (f.half + 0.1);
            self.joist(
                f.at(x, base + 0.02, 0.86),
                f.at(x, base + 0.96, -0.66),
                0.15,
                dark(rng),
            )?;
        }
        let mut x = -f.half - 0.3;
        while x < f.half + 0.2 {
            let long = rng.range([0.3, 0.55]);
            if rng.f32() < 0.86 {
                let drop = rng.range([-0.12, 0.05]);
                let tip = f.at(
                    x + long * 0.5,
                    base + 0.1 + drop,
                    0.95 + rng.range([-0.2, 0.15]),
                );
                let back = f.at(x + long * 0.5, base + 1.05, -0.6);
                let run = (tip - back).normalize();
                let across = f.side;
                let turned = [across, run.cross(across).normalize(), run];
                block(
                    &mut parts.daub,
                    (tip + back) * 0.5,
                    turned,
                    Vec3::new(long * 0.48, 0.035, tip.distance(back) * 0.5),
                    rgb(112, 96, 76),
                    SAWN,
                    rng,
                )?;
            }
            x += long;
        }
        let high = f.storeys[0] * 0.5;
        let mid = f.at(0., high, -0.6);
        self.stops.push((mid, Vec3::new(0.65, high, f.half)));
        Ok(())
    }

    fn door(&mut self, f: &Front, x: f32, y: f32, z: f32, rng: &mut Rng) -> EngineResult<()> {
        for i in 0..5 {
            let px = x + (i as f32 - 2.) * 0.225;
            let c = forms::dimmed(rgb(120, 132, 116), rng.range([0.5, 0.9]));
            block(
                &mut self.enamel,
                f.at(px, y + 1.22, z + 0.05),
                f.axes(),
                Vec3::new(0.108, 1.08, 0.05),
                c,
                SAWN,
                rng,
            )?;
        }
        for h in [0.55, 1.85] {
            self.joist(
                f.at(x - 0.52, y + h, z + 0.13),
                f.at(x + 0.52, y + h + 0.05, z + 0.13),
                0.12,
                oak(),
            )?;
        }
        // A door step, and the lamp that somebody keeps lit.
        block(
            &mut self.stone,
            f.at(x, y + 0.12, z + 0.5),
            f.axes(),
            Vec3::new(0.8, 0.14, 0.42),
            rgb(225, 225, 215),
            SAWN,
            rng,
        )?;
        let hook = f.at(x + 0.86, y + 2.15, z + 0.12);
        let hangs = hook + f.out * 0.5;
        self.joist(hook, hangs + f.out * 0.08, 0.06, iron())?;
        self.lantern(hangs - Y * 0.31)
    }

    /// A small green lamp hanging with its middle at `p`.
    fn lantern(&mut self, p: Vec3) -> EngineResult<()> {
        turned(
            &mut self.bronze,
            p,
            [
                (0.16, 0.15, 0.),
                (0.2, 0.13, 0.),
                (0.3, 0.03, 0.),
                (0.36, 0.015, 0.),
            ],
            6,
            iron(),
        )?;
        turned(
            &mut self.bronze,
            p,
            [(-0.22, 0.1, 0.), (-0.17, 0.13, 0.), (-0.15, 0.13, 0.)],
            6,
            iron(),
        )?;
        turned(
            &mut self.light,
            p,
            [(-0.15, 0.08, 0.), (0., 0.1, 0.), (0.16, 0.08, 0.)],
            6,
            witch_green(),
        )?;
        self.lamps
            .push((p + Y * -0.05, rgb(140, 240, 150), 1.7, 8.5));
        Ok(())
    }

    fn window(
        &mut self,
        f: &Front,
        at: Vec3,
        [hx, hy]: [f32; 2],
        lit: bool,
        rng: &mut Rng,
    ) -> EngineResult<()> {
        let p = |x: f32, y: f32, z: f32| f.at(at.x + x, at.y + y, at.z + z);
        let glass = if lit {
            rgb(74, 196, 92)
        } else {
            rgb(20, 26, 22)
        };
        for i in 0..2 {
            for j in 0..3 {
                let (x, y) = ((i as f32 - 0.5) * hx, (j as f32 - 1.) * hy * 2. / 3.);
                let c = forms::dimmed(glass, rng.range([0.45, 1.]));
                let pane = if lit { &mut self.light } else { &mut self.lens };
                block(
                    pane,
                    p(x, y, 0.03),
                    f.axes(),
                    Vec3::new(hx * 0.46, hy * 0.31, 0.012),
                    c,
                    SAWN,
                    rng,
                )?;
            }
        }
        for s in BOTH {
            self.joist(
                p(s * (hx + 0.05), -hy - 0.12, 0.07),
                p(s * (hx + 0.05), hy + 0.12, 0.07),
                0.13,
                oak(),
            )?;
            self.joist(
                p(-hx - 0.16, s * (hy + 0.05), 0.075),
                p(hx + 0.16, s * (hy + 0.05), 0.075),
                0.15,
                oak(),
            )?;
            // A shutter, not always hanging straight.
            let tip = rng.range([-0.12, 0.12]);
            let turn = [f.side + f.up * tip, f.up - f.side * tip, f.out].map(Vec3::normalize);
            if rng.f32() < 0.7 {
                block(
                    &mut self.enamel,
                    p(s * (hx * 1.55 + 0.16), tip * 0.5, 0.05),
                    turn,
                    Vec3::new(hx * 0.46, hy * 1.02, 0.04),
                    rgb(92, 116, 96),
                    SAWN,
                    rng,
                )?;
            }
        }
        for j in [-1., 1.] {
            self.joist(
                p(-hx, j * hy / 3., 0.05),
                p(hx, j * hy / 3., 0.05),
                0.045,
                bog_oak(),
            )?;
        }
        self.joist(p(0., -hy, 0.055), p(0., hy, 0.055), 0.05, bog_oak())?;
        if lit {
            self.lamps
                .push((p(0., 0., 0.7), rgb(110, 230, 130), 1.1, 6.5));
        }
        Ok(())
    }

    /// Planks laid down the middle of a wet lane, and foot-bridges over it
    /// from one house to the next.
    fn lane_bridges(&mut self, room: &Room, rng: &mut Rng) -> EngineResult<()> {
        // They lie askew over one another: every other one lies higher.
        let (mut z, mut up) = (-room.size.z * 0.93, 0.);
        while z < room.size.z * 0.93 {
            up = 0.012 - up;
            let wide = rng.range([0.12, 0.17]);
            z += wide;
            if rng.f32() < 0.9 {
                let turned = axes(rng.range([-7., 7.]));
                let c = forms::dimmed(oak(), rng.range([0.5, 1.]));
                let mid = Vec3::new(
                    (z * 0.21).sin() * 1.1 + rng.range([-0.14, 0.14]),
                    0.045 + up,
                    z,
                );
                block(
                    &mut self.enamel,
                    mid,
                    turned,
                    Vec3::new(rng.range([0.95, 1.25]), 0.045, wide - 0.018),
                    c,
                    SAWN,
                    rng,
                )?;
            }
            z += wide;
        }
        for at in [-0.46, 0.4] {
            self.foot_bridge(room, at * room.size.z, rng)?;
        }
        Ok(())
    }

    fn foot_bridge(&mut self, room: &Room, z: f32, rng: &mut Rng) -> EngineResult<()> {
        const HIGH: f32 = 4.9;
        let half = room.size.x - 1.6;
        let foot = room.size.x * 0.4;
        let sag = |x: f32| HIGH - 0.35 * (1. - (x / half).powi(2)) + 0.05 * x.sin();
        for s in BOTH {
            for e in BOTH {
                let top = Vec3::new(s * foot, sag(foot) + 1.1, z + e * 0.72);
                let low = Vec3::new(s * (foot + 0.35), -1.2, z + e * 0.95);
                self.joist(low, top, 0.24, bog_oak())?;
                self.stops
                    .push(((low + top) * 0.5, Vec3::new(0.25, HIGH * 0.6, 0.16)));
            }
            self.joist(
                Vec3::new(s * (foot + 0.27), 0.5, z - 0.9),
                Vec3::new(s * (foot + 0.1), 3.9, z + 0.8),
                0.15,
                bog_oak(),
            )?;
            self.joist(
                Vec3::new(s * foot, sag(foot) - 0.22, z - 1.05),
                Vec3::new(s * foot, sag(foot) - 0.22, z + 1.05),
                0.22,
                oak(),
            )?;
        }
        let n = 7;
        for i in 0..n {
            let x = |i: usize| (i as f32 / n as f32 * 2. - 1.) * half;
            for e in BOTH {
                let at = |x: f32, up: f32| Vec3::new(x, sag(x) + up, z + e * 0.6);
                self.joist(at(x(i), -0.1), at(x(i + 1), -0.1), 0.16, oak())?;
                // A rope for a rail, slack between its posts.
                let (a, b) = (at(x(i), 0.95), at(x(i + 1), 0.95));
                root(
                    &mut self.enamel,
                    [(a, 0.03), ((a + b) * 0.5 - Y * 0.16, 0.026), (b, 0.03)],
                    0.,
                    rgb(150, 130, 96),
                )?;
                self.joist(
                    at(x(i + 1).min(half - 0.1), -0.15),
                    at(x(i + 1).min(half - 0.1), 1.),
                    0.09,
                    oak(),
                )?;
            }
        }
        let (mut x, mut up) = (-half, 0.);
        while x < half {
            up = 0.012 - up;
            let wide = rng.range([0.1, 0.15]);
            x += wide;
            if rng.f32() < 0.88 {
                let c = forms::dimmed(oak(), rng.range([0.55, 1.05]));
                let turned = axes(90. + rng.range([-6., 6.]));
                block(
                    &mut self.enamel,
                    Vec3::new(x, sag(x) + up, z),
                    turned,
                    Vec3::new(rng.range([0.72, 0.9]), 0.032, wide - 0.012),
                    c,
                    SAWN,
                    rng,
                )?;
            }
            x += wide;
        }
        let hang = Vec3::new(foot * 0.5, sag(foot * 0.5) - 0.62, z + 0.6);
        self.joist(hang + Y * 0.34, hang + Y * 0.6, 0.025, iron())?;
        self.lantern(hang)
    }

    /// The chapel's roof out of the water, with candles along its ridge, and
    /// its bell where it fell.
    fn sunken_chapel(
        &mut self,
        room: &Room,
        s: &Setting,
        parts: &mut Parts,
        rng: &mut Rng,
    ) -> EngineResult<()> {
        const LONG: f32 = 9.;
        const WIDE: f32 = 5.2;
        const RIDGE: f32 = 5.1;
        const EAVES: f32 = -1.4;
        // The walls go on down to the bed of the mere.
        const FOOT: f32 = -4.;
        let mid = Vec3::new(s.at[0] * room.size.x, 0., s.at[1] * room.size.z);
        let [x, _, z] = axes(s.yaw_deg);
        // It has sunk deeper at one end.
        let along = (x - Y * 0.1).normalize();
        let up = z.cross(along).normalize();
        let at = |a: f32, y: f32, b: f32| mid + along * a + up * y + z * b;
        let sag = |a: f32| -0.32 * (1. - (a / LONG).powi(2)).max(0.) + 0.1 * (a * 1.3).sin();
        for e in BOTH {
            const N: [usize; 2] = [54, 22];
            let mut rows: Vec<Vec<PointId>> = vec![];
            for j in 0..=N[1] {
                let v = j as f32 / N[1] as f32;
                let row = (0..=N[0]).map(|i| {
                    let a = (i as f32 / N[0] as f32 * 2. - 1.) * (LONG + 0.35);
                    let fall = 0.09 * fbm2(77, a * 0.7, v * 3. + e, 3);
                    let y = RIDGE + sag(a) * (1. - v * 0.5) - (RIDGE - EAVES) * v + fall;
                    let c =
                        forms::dimmed(rgb(255, 255, 250), 0.8 + 0.5 * fbm2(5, a * 0.5, v * 4., 3))
                            .lerp(moss(), (v - 0.55).clamp(0., 0.3));
                    point(
                        &mut parts.slate,
                        at(a, y, e * (WIDE * v + 0.02)),
                        [a / SLATE_TILE_M, v * 8.4 / SLATE_TILE_M],
                        c,
                    )
                });
                rows.push(row.collect::<EngineResult<_>>()?);
            }
            for j in 0..N[1] {
                for i in 0..N[0] {
                    // Where the slates and the boards under them have gone.
                    let hole = fbm2(912, i as f32 * 0.14 + e * 7., j as f32 * 0.24, 3);
                    if hole > 0.34 && j > 2 {
                        continue;
                    }
                    let q = [
                        rows[j][i],
                        rows[j][i + 1],
                        rows[j + 1][i + 1],
                        rows[j + 1][i],
                    ];
                    if e > 0. {
                        parts.slate.add_quad(q[3], q[2], q[1], q[0])?;
                    } else {
                        parts.slate.add_quad(q[0], q[1], q[2], q[3])?;
                    }
                }
            }
            // Rafters, seen through the holes and from the gable.
            for i in 0..12 {
                let a = (i as f32 / 11. * 2. - 1.) * (LONG - 0.1);
                self.joist(
                    at(a, RIDGE + sag(a) - 0.13, e * 0.02),
                    at(a, EAVES - 0.1, e * (WIDE - 0.12)),
                    0.17,
                    bog_oak(),
                )?;
            }
        }
        for e in BOTH {
            let high = (EAVES + 0.25 - FOOT) * 0.5;
            block(
                &mut self.stone,
                at(0., FOOT + high, e * (WIDE - 0.5)),
                [along, up, z],
                Vec3::new(LONG - 0.6, high, 0.3),
                rgb(200, 204, 190),
                SAWN,
                rng,
            )?;
        }
        let mut a = -LONG - 0.3;
        while a < LONG + 0.3 {
            let long = rng.range([0.24, 0.34]);
            let lift = RIDGE + sag(a + long) + 0.05;
            block(
                &mut self.stone,
                at(a + long, lift, 0.),
                [along, up, z],
                Vec3::new(long - 0.012, 0.09, 0.2),
                rgb(230, 230, 220),
                SAWN,
                rng,
            )?;
            a += long * 2.;
        }
        self.gables(&at, [LONG, WIDE, RIDGE, EAVES, FOOT], [along, up, z], rng)?;
        for i in 0..11 {
            let a = (i as f32 / 10. * 2. - 1.) * LONG * 0.92 + rng.range([-0.3, 0.3]);
            if rng.f32() < 0.8 {
                self.candle(at(a, RIDGE + sag(a) + 0.12, 0.), i % 3 == 0, rng)?;
            }
        }
        for a in [-0.66, 0., 0.66] {
            let c = at(a * LONG, 1., 0.);
            self.stops
                .push((c, Vec3::new(LONG * 0.36, 1.4, WIDE * 0.62)));
            self.stops
                .push((c + Y * 2.4, Vec3::new(LONG * 0.36, 1., WIDE * 0.28)));
        }
        self.bell(room, at(LONG + 3.4, -RIDGE * 0.02, WIDE * 0.86), rng)
    }

    /// Two gable walls of worn stone, a round window in the one that shows.
    fn gables(
        &mut self,
        at: &impl Fn(f32, f32, f32) -> Vec3,
        [long, wide, ridge, eaves, foot]: [f32; 5],
        turned: [Vec3; 3],
        rng: &mut Rng,
    ) -> EngineResult<()> {
        for e in BOTH {
            let mut y = foot;
            while y < ridge - 0.3 {
                let high = rng.range([0.3, 0.42]);
                let reach =
                    (wide * (ridge - 0.35 - y - high * 0.5) / (ridge - eaves)).min(wide - 0.3);
                let mut b = -reach;
                while b < reach - 0.1 {
                    let run = rng.range([0.5, 1.05]).min(reach - b);
                    let mid = b + run * 0.5;
                    let eye = Vec2::new(mid, y + high * 0.5 - ridge * 0.36).length();
                    if eye > 0.95 {
                        let h = Vec3::new(
                            0.3 + rng.range([0., 0.05]),
                            high * 0.5 - 0.008,
                            run * 0.5 - 0.008,
                        );
                        let c = rgb(255, 252, 240).lerp(rgb(190, 196, 176), rng.f32());
                        block(
                            &mut self.stone,
                            at(e * (long - 0.32), y + high * 0.5, mid),
                            turned,
                            h,
                            c,
                            SAWN,
                            rng,
                        )?;
                    }
                    b += run;
                }
                y += high;
            }
            let eye = at(e * (long + 0.02), ridge * 0.36, 0.);
            hoop(
                &mut self.bronze,
                eye,
                turned[1],
                turned[2],
                0.98,
                0.16,
                iron(),
            )?;
            for k in 0..3 {
                let d =
                    turned[1] * (k as f32 * PI / 3.).cos() + turned[2] * (k as f32 * PI / 3.).sin();
                self.joist(eye - d * 0.95, eye + d * 0.95, 0.05, iron())?;
            }
        }
        // Candles burn inside too: the windows show it.
        for e in BOTH {
            for i in 0..49 {
                let (u, v) = ((i % 7) as f32 - 3., (i / 7) as f32 - 3.);
                if u * u + v * v < 9.5 {
                    let glass = [rgb(255, 170, 70), rgb(236, 120, 44), rgb(150, 190, 84)][i % 3];
                    let p = at(e * (long - 0.12), ridge * 0.36 + v * 0.29, u * 0.29);
                    block(
                        &mut self.light,
                        p,
                        turned,
                        Vec3::new(0.012, 0.135, 0.135),
                        forms::dimmed(glass, rng.range([0.2, 0.75])),
                        SAWN,
                        rng,
                    )?;
                }
            }
            self.lamps.push((
                at(e * (long + 1.6), ridge * 0.36, 0.),
                rgb(255, 176, 90),
                1.8,
                9.,
            ));
        }
        self.lamps
            .push((at(long * 0.45, ridge * 0.4, 0.), rgb(255, 170, 84), 2.4, 9.));
        Ok(())
    }

    fn candle(&mut self, p: Vec3, lamp: bool, rng: &mut Rng) -> EngineResult<()> {
        let high = rng.range([0.12, 0.34]);
        turned(
            &mut self.cloth,
            p,
            [
                (-0.06, 0.11, 0.),
                (0.02, 0.08, 0.),
                (0.03, 0.05, 0.),
                (high, 0.043, 0.),
            ],
            8,
            rgb(238, 222, 184),
        )?;
        turned(
            &mut self.light,
            p + Y * (high + 0.01),
            [
                (0., 0.008, 0.),
                (0.04, 0.022, 0.),
                (0.09, 0.012, 0.),
                (0.13, 0.002, 0.),
            ],
            6,
            rgb(255, 176, 74),
        )?;
        if lamp {
            self.lamps
                .push((p + Y * (high + 0.4), rgb(255, 172, 88), 1.9, 9.));
        }
        Ok(())
    }

    /// A bronze bell as tall as a man, half under, tipped on its shoulder.
    fn bell(&mut self, room: &Room, p: Vec3, rng: &mut Rng) -> EngineResult<()> {
        const SIDES: usize = 40;
        let axis = Vec3::new(0.42, 0.86, 0.3).normalize();
        let a = axis.any_orthonormal_vector();
        let b = axis.cross(a);
        let profile = [
            (0., 1.02),
            (0.05, 1.13),
            (0.16, 1.12),
            (0.3, 1.),
            (0.55, 0.86),
            (0.9, 0.75),
            (1.25, 0.69),
            (1.29, 0.72),
            (1.34, 0.69),
            (1.52, 0.65),
            (1.68, 0.52),
            (1.76, 0.32),
            (1.79, 0.02),
        ];
        let green =
            |rng: &mut Rng| rgb(196, 160, 104).lerp(rgb(96, 164, 138), rng.range([0.2, 0.9]));
        let mut under: Vec<PointId> = vec![];
        for (h, r) in profile {
            let ring = (0..SIDES)
                .map(|k| {
                    let t = TAU * k as f32 / SIDES as f32;
                    let q = p + axis * (h - 0.75) + (a * t.cos() + b * t.sin()) * r;
                    point(&mut self.bronze, q, [0., 0.], green(rng))
                })
                .collect::<EngineResult<Vec<_>>>()?;
            if !under.is_empty() {
                for k in 0..SIDES {
                    let l = (k + 1) % SIDES;
                    self.bronze.add_quad(under[k], under[l], ring[l], ring[k])?;
                }
            }
            under = ring;
        }
        let crown = p + axis * 1.;
        hoop(
            &mut self.bronze,
            crown + axis * 0.12,
            axis,
            a,
            0.16,
            0.08,
            rgb(150, 150, 110),
        )?;
        // Its rope runs over the water to a post on the bank.
        let bank = (6..32).find_map(|i| {
            let eye = Vec3::new(p.x + i as f32 * 0.5, 1.4, p.z);
            room.wall(eye, -Y, 4.).filter(|g| g.y > -0.3)
        });
        let Some(bank) = bank.map(|g| g + X * 0.7) else {
            return Err(bad("the bell has no bank to be tied to"));
        };
        let tied = Vec3::new(bank.x, 0.72, bank.z);
        root(
            &mut self.enamel,
            [
                (bank - Y * 1.2, 0.14),
                (bank + Y * 0.4, 0.13),
                (tied + Y * 0.3, 0.11),
            ],
            0.4,
            bog_oak(),
        )?;
        let c = rgb(158, 136, 100);
        let from = crown + axis * 0.2;
        root(
            &mut self.enamel,
            [
                (from, 0.035),
                (from.lerp(tied, 0.35) - Y * 0.42, 0.035),
                (from.lerp(tied, 0.7) - Y * 0.4, 0.035),
                (tied, 0.035),
            ],
            0.,
            c,
        )?;
        self.stops.push((p, Vec3::splat(0.85)));
        self.lamps
            .push((p + Vec3::new(1.4, 1.5, 1.4), rgb(120, 220, 170), 1.3, 6.));
        Ok(())
    }

    /// Black trunks three thousand years old, sticking out of the beds the
    /// mere laid over them, and slabs of the beds along the walls.
    fn bog_oaks(&mut self, room: &Room, rng: &mut Rng) -> EngineResult<()> {
        let half = room.size;
        let reach = half.x.max(half.z) * 1.6;
        for i in 0..((half.x + half.z) * 0.42) as usize {
            let out = round(i as f32 * 2.399 + 0.9);
            let up = rng.range([0.3, half.y * 0.66]);
            let Some(wall) = room.wall(Y * up.max(0.6), out, reach) else {
                continue;
            };
            if room.on_a_way(Vec3::new(wall.x, 0., wall.z), 5.) {
                continue;
            }
            let side = Y.cross(out);
            let into = (side * rng.range([-0.9, 0.9]) - out * rng.range([0.5, 1.])).normalize();
            let long = rng.range([1.6, 4.4]);
            let r = rng.range([0.16, 0.42]);
            let tip = wall + into * long + Y * rng.range([-0.5, 0.7]);
            let c = forms::dimmed(bog_oak(), rng.range([0.6, 1.1]));
            root(
                &mut self.enamel,
                [
                    (wall - into * 1.4, r * 1.25),
                    (wall + into * long * 0.4 + Y * 0.12, r),
                    (tip, r * 0.5),
                ],
                0.75,
                c,
            )?;
            for _ in 0..2 {
                let from = wall + into * long * rng.range([0.35, 0.8]);
                let way = (into + round(rng.range([0., TAU])) * 0.8 + Y * rng.range([-0.4, 0.8]))
                    .normalize();
                root(
                    &mut self.enamel,
                    [
                        (from, r * 0.42),
                        (from + way * 0.5, r * 0.3),
                        (from + way * rng.range([0.8, 1.6]) - Y * 0.1, r * 0.08),
                    ],
                    0.5,
                    c,
                )?;
            }
            if wall.y < 2.4 {
                let mid = wall + into * long * 0.5;
                self.stops
                    .push((mid, Vec3::new(r.max(0.3), 0.5, r.max(0.3))));
            }
        }
        for _ in 0..(half.x + half.z) as usize {
            let out = round(rng.range([0., TAU]));
            let up = rng.range([0.6, half.y * 0.8]);
            let Some(wall) = room.wall(Y * up, out, reach) else {
                continue;
            };
            if room.on_a_way(Vec3::new(wall.x, 0., wall.z), 4.6) {
                continue;
            }
            let side = Y.cross(out);
            let h = Vec3::new(
                rng.range([0.7, 1.9]),
                rng.range([0.06, 0.2]),
                rng.range([0.6, 1.]),
            );
            let c = rgb(255, 255, 255).lerp(rgb(200, 214, 222), rng.f32());
            block(
                &mut self.stone,
                wall + out * (h.z - rng.range([0.25, 0.65])),
                [side, Y, side.cross(Y)],
                h,
                c,
                hewn::SPLIT,
                rng,
            )?;
        }
        Ok(())
    }

    /// Where the fen floor gave way: a ragged hole in the roof with roots
    /// hanging round it, and grey daylight falling down the shaft.
    fn fen_eye(&mut self, room: &Room, lamps: &mut Vec<Lamp>, rng: &mut Rng) -> EngineResult<()> {
        const RIM: usize = 22;
        let sky = rgb(206, 224, 226);
        let Some(roof) = room.wall(Y * 2., Y, room.size.y * 2.2) else {
            return Err(bad("the sinkhole has no roof to open"));
        };
        let high = roof - Y * 0.14;
        let mut rim = Vec::with_capacity(RIM);
        for i in 0..RIM {
            let out = round(TAU * i as f32 / RIM as f32);
            let rim_m = rng.range([2.9, 4.4]);
            let id = self.light.add_point(high + out * rim_m)?;
            self.light.set_point_color(id, sky)?;
            rim.push(id);
            let long = rng.range([1.6, 6.4]);
            let r = rng.range([0.05, 0.16]);
            let c = forms::dimmed(peat_root(), rng.range([0.6, 1.1]));
            let top = high + out * (rim_m + 0.1) + Y * 0.5;
            let lean = round(rng.range([0., TAU])) * 0.5;
            root(
                &mut self.enamel,
                [
                    (top, r * 1.6),
                    (top - out * 0.8 - Y * long * 0.4, r),
                    (top - out * 0.7 + lean - Y * long, r * 0.2),
                ],
                0.2,
                c,
            )?;
        }
        for i in 1..RIM - 1 {
            self.light.add_triangle(rim[0], rim[i], rim[i + 1])?;
        }
        let lit = room.place().to_matrix().transform_point3(high - Y * 0.4);
        lamps.push(Lamp::spot(
            lit,
            Vec3::new(0.08, -1., 0.05),
            58.,
            sky,
            620.,
            room.size.y * 2.2,
        ));
        // The whole hole lights the walls too, not only the floor under it.
        self.lamps
            .push((high - Y * 1.2, sky, 26., room.size.y * 2.4));
        Ok(())
    }

    /// The ribs of the boats that did not come home, with the bones of what
    /// was in them; a causeway of logs leads here.
    fn troll_isle(&mut self, room: &Room, s: &Setting, rng: &mut Rng) -> EngineResult<()> {
        let isle = Vec3::new(s.at[0] * room.size.x, 0., s.at[1] * room.size.z);
        for (at, yaw, long) in [
            (Vec3::new(-5.6, 0., -4.4), 28., 7.6),
            (Vec3::new(5.2, 0., -5.2), -36., 6.2),
            (Vec3::new(-6.4, 0., 3.6), 98., 5.4),
        ] {
            self.boat_ribs(isle + at, yaw, long, rng)?;
        }
        // Logs with the bark gone, lashed side by side.
        let mut z = room.size.z * 0.97;
        let near = isle.z + 6.6;
        while z > near {
            let r = rng.range([0.13, 0.2]);
            z -= r;
            let half = rng.range([1.5, 1.95]);
            let y = 0.05 - r * 0.6;
            let skew = rng.range([-0.12, 0.12]);
            let c = forms::dimmed(bog_oak(), rng.range([0.8, 1.5]));
            root(
                &mut self.enamel,
                [
                    (Vec3::new(isle.x - half, y, z - skew), r),
                    (Vec3::new(isle.x, y + 0.02, z), r * 1.05),
                    (Vec3::new(isle.x + half, y, z + skew), r * 0.9),
                ],
                0.35,
                c,
            )?;
            z -= r;
        }
        for e in BOTH {
            let mut z = room.size.z * 0.9;
            while z > near {
                let foot = Vec3::new(isle.x + e * 1.9, -1.2, z);
                let high = rng.range([1.9, 2.6]);
                root(
                    &mut self.enamel,
                    [
                        (foot, 0.17),
                        (foot + Y * high * 0.6, 0.15),
                        (foot + Y * high + X * e * rng.range([0., 0.2]), 0.11),
                    ],
                    0.5,
                    bog_oak(),
                )?;
                self.stops
                    .push((foot + Y * high * 0.5, Vec3::new(0.18, high * 0.5, 0.18)));
                z -= rng.range([3.4, 4.6]);
            }
        }
        Ok(())
    }

    fn boat_ribs(&mut self, mid: Vec3, yaw: f32, long: f32, rng: &mut Rng) -> EngineResult<()> {
        let [side, _, ahead] = axes(yaw);
        let list = rng.range([-0.3, 0.3]);
        let up = (Y + side * list).normalize();
        let side = up.cross(ahead).normalize();
        let half = long * 0.5;
        let beam_m = long * 0.19;
        let keel = |t: f32| mid + ahead * t * half + up * (1.5 * t.abs().powi(3) - 0.08);
        root(
            &mut self.enamel,
            [-1.12f32, -0.75, -0.4, 0., 0.4, 0.75, 1.12].map(|t| (keel(t), 0.12)),
            0.4,
            bog_oak(),
        )?;
        for i in 0..11 {
            let t = i as f32 / 10. * 1.8 - 0.9;
            let wide = beam_m * (1. - t * t).sqrt();
            for e in BOTH {
                let broken = if rng.f32() < 0.35 {
                    rng.range([0.35, 0.7])
                } else {
                    1.
                };
                let at =
                    |u: f32| keel(t) + side * e * wide * (u * PI * 0.5).sin() + up * 1.25 * u * u;
                let c = forms::dimmed(bog_oak(), rng.range([0.7, 1.3]));
                root(
                    &mut self.enamel,
                    [
                        (at(0.), 0.085),
                        (at(broken * 0.4), 0.08),
                        (at(broken * 0.75), 0.065),
                        (at(broken), 0.045),
                    ],
                    0.2,
                    c,
                )?;
            }
        }
        for e in BOTH {
            for (u, from, to) in [(0.35, -0.8, 0.5), (0.62, -0.4, 0.85)] {
                let at = |t: f32| {
                    keel(t)
                        + side * e * (beam_m * (1. - t * t).sqrt() * (u * PI * 0.5).sin() + 0.09)
                        + up * 1.25 * u * u
                };
                for k in 0..4 {
                    let t = |k: usize| from + (to - from) * k as f32 / 4.;
                    let (a, b) = (at(t(k)), at(t(k + 1)));
                    let run = (b - a).normalize();
                    let face = run.cross(up).normalize();
                    block(
                        &mut self.enamel,
                        (a + b) * 0.5,
                        [run, face.cross(run), face],
                        Vec3::new(a.distance(b) * 0.5, 0.13, 0.03),
                        oak(),
                        SAWN,
                        rng,
                    )?;
                }
            }
        }
        self.stops
            .push((mid + Y * 0.5, Vec3::new(beam_m * 0.8, 0.6, beam_m * 0.8)));
        for t in [-0.55, 0.55] {
            self.stops
                .push((keel(t) + Y * 0.4, Vec3::new(0.7, 0.6, 0.7)));
        }
        Ok(())
    }
}
