//! What stands in three small places of the dead and the dug-up: a village
//! crypt that burned, with its shelves of shrouded sleepers and its fallen
//! floor; a barrow of standing stones, half alive with sap and half rotten;
//! and the scholars' dig into a toppled Concord hall.
use super::super::weather;
use super::hewn::{axes, block, stone_of, SAWN, SPLIT};
use super::room::Room;
use super::*;
use solvane_areas::noise::{fbm2, smoothstep, Rng};

fn plaster() -> Color {
    rgb(255, 250, 240)
}
fn char_black() -> Color {
    rgb(58, 50, 46)
}
fn pine() -> Color {
    rgb(206, 172, 128)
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
    // A picture on the wall, or on the faces of standing stones.
    let mut picture = Mesh::new();
    let mut painted = "";
    match s.form {
        Form::Loculi => {
            m.loculi(&room, &mut rng)?;
            stone_of("scorched_plaster", 3., &mut m.stone)?;
            weather::canvas().apply_triplanar(&mut m.cloth)?;
        }
        Form::BurntFloor => {
            m.burnt_floor(&room, s.at, &mut rng)?;
            finish::old_bone()?.apply_triplanar(&mut m.stone)?;
        }
        Form::LampBearers => {
            mural(&mut picture, &room, [9.2, 5.2], 0.7, 1.)?;
            painted = "pyre_keepers";
        }
        Form::StandingStones => {
            painted = "spiral_stone";
            m.standing_stones(&room, &mut picture, &mut rng)?;
            stone_of("granite", 5., &mut m.stone)?;
        }
        Form::SapBasin => {
            painted = "spiral_stone";
            m.sap_basin(&room, s.at, &mut rng)?;
            m.leaning_circle(&room, s.at, &mut picture, &mut rng)?;
            stone_of("granite", 3.6, &mut m.stone)?;
        }
        Form::Shoring => {
            m.shoring(&room, &mut rng)?;
        }
        Form::ToppledColumns => {
            m.toppled_columns(&room, &mut rng)?;
            finish::marble()?.apply_triplanar(&mut m.stone)?;
        }
        Form::SeaGateMosaic => {
            mural(&mut picture, &room, [19., 10.3], 0.9, 1.)?;
            painted = "concord_mosaic";
            m.scaffold(&room, &mut rng)?;
        }
        other => return Err(bad(format!("{other:?} is no part of a grave or a dig"))),
    }
    if matches!(s.form, Form::Shoring | Form::SeaGateMosaic) {
        stone_of("sawn_pine", 1.2, &mut m.enamel)?;
    } else {
        weather::wood().apply_scaled(&mut m.enamel, 1.4)?;
    }
    if picture.face_count() > 0 {
        crate::material_assets::layer(crate::land::textures_dir().join(painted), 1.)?
            .apply_uv(&mut picture)?;
        batches.push((picture.prepare(), vec![room.place()]));
    }
    m.publish(vec![room.place()], batches, lamps, solids)
}

/// A picture `size` m on the wall at the `end` (+1 or -1) of the room's
/// length, its foot `up` over the floor. Its rim runs out into the wall.
fn mural(m: &mut Mesh, room: &Room, size: [f32; 2], up: f32, end: f32) -> EngineResult<()> {
    const N: [usize; 2] = [36, 20];
    let mut hits = vec![];
    for j in 0..=N[1] {
        for i in 0..=N[0] {
            let (u, v) = (i as f32 / N[0] as f32, j as f32 / N[1] as f32);
            let eye = Vec3::new((0.5 - u) * size[0] * end, up + v * size[1], 0.);
            let hit = (room.wall(eye, Z * end, room.size.z * 1.6))
                .ok_or_else(|| bad("a mural needs a wall"))?;
            hits.push((hit, u, v));
        }
    }
    // It was laid flat: it stands on the wall's foremost stones.
    let face = hits
        .iter()
        .map(|(h, ..)| h.z * end)
        .fold(f32::MAX, f32::min);
    let mut ids = vec![];
    for (hit, u, v) in hits {
        let edge = (u.min(1. - u) * size[0]).min(v.min(1. - v) * size[1]);
        let k = smoothstep(0., 0.45, edge);
        let rock = hit.z * end + 0.5;
        let z = rock + (face - 0.06 - 0.03 * fbm2(3, u * 9., v * 5., 2) - rock) * k;
        ids.push(point(
            m,
            Vec3::new(hit.x, hit.y, z * end),
            [u, 1. - v],
            rgb(255, 255, 255),
        )?);
    }
    let wide = N[0] + 1;
    for j in 0..N[1] {
        for i in 0..N[0] {
            let k = j * wide + i;
            m.add_quad(ids[k], ids[k + 1], ids[k + wide + 1], ids[k + wide])?;
        }
    }
    Ok(())
}

/// A stone standing on `foot`, `h` half its size, its face to `out`.
struct Slab {
    foot: Vec3,
    side: Vec3,
    up: Vec3,
    out: Vec3,
    h: Vec3,
}

impl Casting {
    fn plank(&mut self, a: Vec3, b: Vec3, size: f32, color: Color) -> EngineResult<()> {
        beam(&mut self.enamel, a, b, size, color)
    }

    /// Bays of shelves down both long walls, a sleeper in a shroud on most
    /// of them, with ribs of plastered stone between the bays.
    fn loculi(&mut self, room: &Room, rng: &mut Rng) -> EngineResult<()> {
        const BAY: f32 = 2.9;
        let bays = (room.size.z * 2. / BAY) as usize;
        for side in BOTH {
            for i in 0..bays {
                let z = (i as f32 + 0.5) * BAY - bays as f32 * BAY * 0.5;
                let eye = Vec3::new(0., 1.4, z);
                let Some(wall) = room.wall(eye, X * side, room.size.x * 1.6) else {
                    continue;
                };
                let foot = Vec3::new(wall.x, 0., z);
                if BOTH
                    .iter()
                    .any(|e| room.on_a_way(foot + Z * *e * 1.2 - X * side, 4.))
                    || room.air(foot - X * side * 1.4 + Y * 3.2) < 0.3
                {
                    continue;
                }
                self.shelf_bay(foot, side, BAY, rng)?;
            }
        }
        Ok(())
    }

    fn shelf_bay(&mut self, foot: Vec3, side: f32, long: f32, rng: &mut Rng) -> EngineResult<()> {
        const DEEP: f32 = 0.62;
        let front = foot - X * side * (DEEP * 2. - 0.25);
        let mid = front + X * side * DEEP;
        let lime = |rng: &mut Rng| plaster().lerp(rgb(196, 184, 170), rng.f32());
        for e in BOTH {
            let c = lime(rng);
            block(
                &mut self.stone,
                mid + Z * e * (long * 0.5 - 0.17) + Y * 1.62,
                [X, Y, Z],
                Vec3::new(DEEP + 0.07, 1.62, 0.17),
                c,
                SAWN,
                rng,
            )?;
        }
        let c = lime(rng);
        block(
            &mut self.stone,
            mid + Y * 3.32,
            [X, Y, Z],
            Vec3::new(DEEP + 0.12, 0.16, long * 0.5 - 0.01),
            c,
            SAWN,
            rng,
        )?;
        for (n, y) in [0.42, 1.42, 2.42].into_iter().enumerate() {
            let whole = rng.f32() < 0.88 || n == 0;
            let c = lime(rng);
            if whole {
                block(
                    &mut self.stone,
                    mid + Y * (y - 0.075),
                    [X, Y, Z],
                    Vec3::new(DEEP, 0.075, long * 0.5 - 0.35),
                    c,
                    SAWN,
                    rng,
                )?;
            } else {
                let turned = [X, (Y + Z * 0.5).normalize(), (Z - Y * 0.5).normalize()];
                block(
                    &mut self.stone,
                    mid + Y * (y - 0.4),
                    turned,
                    Vec3::new(DEEP * 0.9, 0.07, long * 0.3),
                    c,
                    SPLIT,
                    rng,
                )?;
                continue;
            }
            if rng.f32() < 0.8 {
                self.sleeper(mid + Y * y, long - 1., rng)?;
            } else {
                for _ in 0..4 {
                    let at = mid
                        + Y * (y + 0.13)
                        + Z * rng.range([-0.8, 0.8])
                        + X * rng.range([-0.3, 0.3]);
                    boss(
                        &mut self.cloth,
                        at,
                        rng.range([0.11, 0.15]),
                        rgb(214, 196, 164),
                    )?;
                }
            }
        }
        self.stops
            .push((mid + Y * 1.7, Vec3::new(DEEP, 1.7, long * 0.5)));
        Ok(())
    }

    /// Somebody wound in linen, lying along z with cords round them.
    fn sleeper(&mut self, bed: Vec3, long: f32, rng: &mut Rng) -> EngineResult<()> {
        const N: [usize; 2] = [26, 14];
        let head = if rng.f32() < 0.5 { 1. } else { -1. };
        let c = rgb(236, 226, 204).lerp(rgb(150, 134, 112), rng.f32() * 0.8);
        let seed = (rng.f32() * 1e6) as u64;
        // Feet, knees, hips, chest, shoulders, neck, head.
        let profile = [
            (0., 0.05),
            (0.04, 0.13),
            (0.1, 0.12),
            (0.3, 0.15),
            (0.5, 0.2),
            (0.7, 0.23),
            (0.8, 0.24),
            (0.86, 0.13),
            (0.93, 0.15),
            (0.985, 0.1),
            (1., 0.02),
        ];
        let wide = |t: f32| {
            let k = profile
                .windows(2)
                .find(|w| t <= w[1].0)
                .unwrap_or(&profile[9..11]);
            k[0].1 + (k[1].1 - k[0].1) * smoothstep(0., 1., (t - k[0].0) / (k[1].0 - k[0].0))
        };
        let mut under: Vec<PointId> = vec![];
        for j in 0..=N[0] {
            let t = j as f32 / N[0] as f32;
            let r = wide(t) * (1. - 0.12 * ((t * 40.).sin() > 0.86) as u8 as f32);
            let ring = (0..N[1])
                .map(|k| {
                    let a = TAU * k as f32 / N[1] as f32;
                    let fold = 1. + 0.16 * fbm2(seed, a.cos() * 2. + t * 9., a.sin() * 2., 3);
                    let y = (a.sin() * r * 0.82 * fold + r * 0.62).max(0.004);
                    let p = bed + Vec3::new(a.cos() * r * 1.2 * fold, y, (t - 0.5) * long * head);
                    point(
                        &mut self.cloth,
                        p,
                        [0., 0.],
                        forms::dimmed(c, 0.86 + 0.3 * fbm2(seed ^ 4, t * 8., a, 2)),
                    )
                })
                .collect::<EngineResult<Vec<_>>>()?;
            if !under.is_empty() {
                for k in 0..N[1] {
                    let l = (k + 1) % N[1];
                    let q = [under[k], under[l], ring[l], ring[k]];
                    if head > 0. {
                        self.cloth.add_quad(q[0], q[1], q[2], q[3])?;
                    } else {
                        self.cloth.add_quad(q[3], q[2], q[1], q[0])?;
                    }
                }
            }
            under = ring;
        }
        Ok(())
    }

    /// The chapel's floor, fallen in: black joists across each other round a
    /// heap of old bones, and ash over everything.
    fn burnt_floor(&mut self, room: &Room, at: [f32; 2], rng: &mut Rng) -> EngineResult<()> {
        let mid = Vec3::new(at[0] * room.size.x, 0., at[1] * room.size.z);
        const HIGH: f32 = 1.9;
        const REACH: f32 = 3.6;
        let lies = |p: Vec3| HIGH * (1. - (p - mid).length() / REACH).max(0.).powf(1.2);
        self.ash_heap(mid, REACH + 0.5, &|p| lies(p) - 0.03, rng)?;
        for _ in 0..620 {
            let p = mid + round(rng.range([0., TAU])) * REACH * rng.f32().sqrt();
            let y = lies(p) + rng.range([-0.1, 0.]);
            let c = rgb(255, 250, 238).lerp(rgb(150, 138, 126), rng.f32());
            if rng.f32() < 0.2 {
                let r = rng.range([0.12, 0.17]);
                boss(&mut self.stone, p + Y * (y + 0.04), r, c)?;
                let face = round(rng.range([0., TAU]));
                for e in BOTH {
                    let eye = p + Y * (y + 0.05) + face * r * 0.9 + Y.cross(face) * e * r * 0.36;
                    boss(&mut self.lens, eye, r * 0.24, rgb(12, 10, 9))?;
                }
            } else {
                let way = (round(rng.range([0., TAU])) + Y * rng.range([-0.35, 0.35])).normalize();
                let l = rng.range([0.16, 0.36]);
                let r = rng.range([0.018, 0.034]);
                let q = p + Y * (y + 0.05);
                root(
                    &mut self.stone,
                    [
                        (q - way * l, r * 1.9),
                        (q - way * l * 0.75, r),
                        (q + way * l * 0.75, r),
                        (q + way * l, r * 1.8),
                    ],
                    0.,
                    c,
                )?;
            }
        }
        for (y, r) in [(0.4, 2.6), (1.1, 1.4)] {
            self.stops
                .push((mid + Y * y, Vec3::new(r * 0.75, 0.4, r * 0.75)));
        }
        let Some(roof) = room.wall(mid + Y * 2.5, Y, room.size.y * 1.4) else {
            return Err(bad("a burned floor needs a roof it fell from"));
        };
        for i in 0..15 {
            let a = i as f32 * 2.399;
            let foot = mid + round(a) * rng.range([3.2, 5.6]);
            if room.air(foot + Y * 0.6) < 0.3 || room.on_a_way(foot, 2.6) {
                continue;
            }
            let leans = i % 3 != 0;
            let top = if leans {
                mid + round(a + PI + rng.range([-0.7, 0.7])) * rng.range([0.6, 3.])
                    + Y * rng.range([2.6, roof.y * 0.75])
            } else {
                foot + round(a + 1.4) * rng.range([2.2, 4.]) + Y * 0.35
            };
            self.burnt_joist(foot - Y * 0.5, top, rng.range([0.16, 0.27]), rng)?;
        }
        // What still hangs round the hole.
        for i in 0..16 {
            let a = TAU * i as f32 / 16. + rng.range([-0.1, 0.1]);
            let rim = mid + round(a) * rng.range([2.6, 3.4]) + Y * 3.;
            let Some(hit) = room.wall(rim, Y, room.size.y * 1.4) else {
                continue;
            };
            let tip = hit - round(a) * rng.range([0.8, 2.2]) - Y * rng.range([0.2, 1.5]);
            self.burnt_joist(
                hit + round(a) * 0.8 + Y * 0.5,
                tip,
                rng.range([0.14, 0.24]),
                rng,
            )?;
        }
        Ok(())
    }

    /// What the bones lie in: ash and crumbled plaster, `high` metres deep.
    fn ash_heap(
        &mut self,
        mid: Vec3,
        reach: f32,
        high: &dyn Fn(Vec3) -> f32,
        rng: &mut Rng,
    ) -> EngineResult<()> {
        const RINGS: usize = 14;
        const SIDES: usize = 40;
        let mut inner: Vec<PointId> = vec![];
        for ring in 0..=RINGS {
            let r = reach * ring as f32 / RINGS as f32;
            let row = (0..SIDES)
                .map(|k| {
                    let p = mid + round(TAU * k as f32 / SIDES as f32) * r;
                    let rough = if ring == 0 {
                        0.
                    } else {
                        0.09 * fbm2(31, p.x * 1.9, p.z * 1.9, 3)
                    };
                    let y = if ring == RINGS { -0.3 } else { high(p) + rough };
                    let id = self.stone.add_point(p + Y * y)?;
                    self.stone.set_point_color(
                        id,
                        forms::dimmed(rgb(186, 180, 172), rng.range([0.8, 1.05])),
                    )?;
                    Ok(id)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            for k in 0..if ring == 0 { 0 } else { SIDES } {
                let l = (k + 1) % SIDES;
                if ring == 1 {
                    self.stone.add_triangle(inner[0], row[k], row[l])?;
                } else {
                    self.stone.add_quad(inner[k], row[k], row[l], inner[l])?;
                }
            }
            inner = row;
        }
        Ok(())
    }

    /// A charred timber, thinner where it burned through, an ember or two
    /// still in it.
    fn burnt_joist(&mut self, a: Vec3, b: Vec3, size: f32, rng: &mut Rng) -> EngineResult<()> {
        let run = b - a;
        let parts = (run.length() / 0.55).ceil().max(2.) as usize;
        let along = run.normalize();
        let side = along.any_orthonormal_vector();
        for i in 0..parts {
            let t = |i: usize| i as f32 / parts as f32;
            let burnt = 1. - 0.6 * t(i + 1).powi(3) - rng.range([0., 0.16]);
            let c = forms::dimmed(char_black(), rng.range([0.5, 1.5]));
            let turned = [side, along.cross(side), along];
            let half = run.length() / parts as f32 * 0.5;
            let mid = a + run * (t(i) + t(i + 1)) * 0.5 + side * rng.range([-0.012, 0.012]);
            block(
                &mut self.enamel,
                mid,
                turned,
                Vec3::new(
                    size * 0.5 * burnt,
                    size * 0.5 * burnt * rng.range([0.85, 1.]),
                    half + 0.004,
                ),
                c,
                SPLIT,
                rng,
            )?;
        }
        if rng.f32() < 0.3 {
            boss(
                &mut self.light,
                b - along * 0.02,
                size * 0.13,
                rgb(255, 84, 24),
            )?;
        }
        Ok(())
    }

    /// Tall slabs shoulder to shoulder round the wall, capstones from one to
    /// the next, dry stones between them. Sap climbs the left of the room,
    /// rot has the right.
    fn standing_stones(
        &mut self,
        room: &Room,
        picture: &mut Mesh,
        rng: &mut Rng,
    ) -> EngineResult<()> {
        let around = TAU * (room.size.x + room.size.z) * 0.5;
        let n = (around / 3.3) as usize;
        let reach = room.size.x.max(room.size.z) * 1.6;
        let mut last: Option<(usize, Vec3)> = None;
        for i in 0..n {
            let a = TAU * i as f32 / n as f32;
            let out = round(a);
            let Some(wall) = room.wall(Y * 1.4, out, reach) else {
                continue;
            };
            let foot = Vec3::new(wall.x, 0., wall.z) - out * 0.35;
            if room.on_a_way(foot, 4.3) {
                continue;
            }
            let Some(roof) = room.wall(foot - out * 0.7 + Y * 1.4, Y, room.size.y * 1.5) else {
                continue;
            };
            let high = (roof.y * 0.9).min(rng.range([3.6, 5.2]));
            let lean = rng.range([-0.02, 0.1]);
            let up = (Y - out * lean + Y.cross(out) * rng.range([-0.05, 0.05])).normalize();
            let side = Y.cross(out);
            let inward = up.cross(side).normalize();
            let slab = Slab {
                foot,
                side: up.cross(inward).normalize(),
                up,
                out: inward,
                h: Vec3::new(rng.range([0.85, 1.25]), high * 0.5, rng.range([0.32, 0.46])),
            };
            self.orthostat(&slab, picture, rng)?;
            let head = foot + up * high;
            if let Some((before, from)) = last {
                if before + 1 == i {
                    self.capstone(from, head, rng)?;
                }
            }
            last = Some((i, head));
            let living = foot.x < 0.;
            if rng.f32() < 0.75 {
                self.climber(&slab, living, rng)?;
            }
        }
        Ok(())
    }

    /// One slab, broken along its edges, with its carving on the face.
    fn orthostat(&mut self, s: &Slab, picture: &mut Mesh, rng: &mut Rng) -> EngineResult<()> {
        let mid = s.foot + s.up * (s.h.y - 0.3);
        let grey = rgb(255, 255, 250).lerp(rgb(206, 212, 192), rng.f32());
        block(
            &mut self.stone,
            mid,
            [s.side, s.up, s.out],
            s.h + Y * 0.3,
            grey,
            SPLIT,
            rng,
        )?;
        self.stops
            .push((mid, Vec3::new(s.h.x * 0.9, s.h.y, s.h.x * 0.9)));
        if rng.f32() < 0.62 {
            const N: [usize; 2] = [6, 10];
            let (hx, hy) = (s.h.x * 0.74, (s.h.x * 0.74 * 16. / 9.).min(s.h.y * 0.8));
            let up_m = s.h.y.max(hy + 0.35);
            let flip = if rng.f32() < 0.5 { 1. } else { -1. };
            let mut ids = vec![];
            for j in 0..=N[1] {
                for i in 0..=N[0] {
                    let (u, v) = (i as f32 / N[0] as f32, j as f32 / N[1] as f32);
                    let edge = (u.min(1. - u) * 2. * hx).min(v.min(1. - v) * 2. * hy);
                    let stands = -0.05 + 0.075 * smoothstep(0., 0.16, edge);
                    // `side` runs to the right for one who faces the stone.
                    let p = s.foot
                        + s.side * (u - 0.5) * 2. * hx
                        + s.up * (up_m + (v - 0.5) * 2. * hy)
                        + s.out * (s.h.z + stands);
                    let u = if flip > 0. { u } else { 1. - u };
                    ids.push(point(picture, p, [u, 1. - v], grey)?);
                }
            }
            let wide = N[0] + 1;
            for j in 0..N[1] {
                for i in 0..N[0] {
                    let k = j * wide + i;
                    picture.add_quad(ids[k], ids[k + 1], ids[k + wide + 1], ids[k + wide])?;
                }
            }
        }
        Ok(())
    }

    fn capstone(&mut self, a: Vec3, b: Vec3, rng: &mut Rng) -> EngineResult<()> {
        let run = b - a;
        let along = run.normalize();
        let face = along.cross(Y).normalize();
        let h = Vec3::new(
            run.length() * 0.5 + rng.range([0.1, 0.5]),
            rng.range([0.24, 0.36]),
            rng.range([0.6, 0.85]),
        );
        let c = rgb(245, 248, 236);
        block(
            &mut self.stone,
            (a + b) * 0.5 + Y * h.y * 0.75,
            [along, face.cross(along), face],
            h,
            c,
            SPLIT,
            rng,
        )
    }

    /// A root up a slab's edge: veined with burning sap, or black and dead.
    fn climber(&mut self, s: &Slab, living: bool, rng: &mut Rng) -> EngineResult<()> {
        let edge = if rng.f32() < 0.5 { 1. } else { -1. };
        let c = if living {
            rgb(140, 118, 84)
        } else {
            rgb(44, 40, 44)
        };
        for k in 0..4 {
            let off = rng.range([0.75, 1.1]);
            let wander = |t: f32, rng: &mut Rng| {
                s.foot
                    + s.side
                        * edge
                        * s.h.x
                        * (off - 0.35 * t * k as f32 * 0.3 + rng.range([-0.12, 0.12]))
                    + s.up * t * s.h.y * 2.
                    + s.out * (s.h.z + 0.04 + rng.range([0., 0.12]))
            };
            let r = rng.range([0.05, 0.13]);
            let splay = s.foot
                + s.out * rng.range([0.8, 1.7])
                + s.side * edge * rng.range([0.4, 1.6])
                + Y * 0.02;
            let top = rng.range([0.6, 0.98]);
            let path = [
                (splay, r * 0.5),
                (wander(0.06, rng), r * 1.3),
                (wander(0.3 * top, rng), r),
                (wander(0.6 * top, rng), r * 0.8),
                (wander(top, rng), r * 0.35),
            ];
            root(&mut self.enamel, path, if living { 0.6 } else { 0.2 }, c)?;
            if living && k < 2 {
                // The sap runs in a split along its outer side.
                let lit =
                    path.map(|(p, q)| (p + s.out * q * 0.78 + Y * 0.01, (q * 0.36).max(0.012)));
                root(&mut self.light, lit, 0., rgb(255, 164, 38))?;
            }
        }
        if living {
            self.lamps.push((
                s.foot + s.up * s.h.y + s.out * (s.h.z + 0.9),
                rgb(255, 168, 64),
                1.6,
                7.,
            ));
        }
        Ok(())
    }

    /// Stones twice as tall as those at the wall, leaning in over the basin.
    fn leaning_circle(
        &mut self,
        room: &Room,
        at: [f32; 2],
        picture: &mut Mesh,
        rng: &mut Rng,
    ) -> EngineResult<()> {
        const STONES: usize = 11;
        let mid = Vec3::new(at[0] * room.size.x, 0., at[1] * room.size.z);
        for i in 0..STONES {
            let out = round(TAU * (i as f32 + 0.5 + rng.range([-0.12, 0.12])) / STONES as f32);
            let foot = mid + out * room.size.x.min(room.size.z) * rng.range([0.69, 0.74]);
            if room.on_a_way(foot, 4.8) || room.air(foot + Y * 1.4) < 1.2 {
                continue;
            }
            let Some(roof) = room.wall(foot + Y * 1.4, Y, room.size.y * 1.5) else {
                continue;
            };
            let high = (roof.y * 0.85).min(rng.range([6.4, 8.8]));
            let up = (Y - out * rng.range([0.1, 0.24]) + Y.cross(out) * rng.range([-0.08, 0.08]))
                .normalize();
            let inward = up.cross(Y.cross(out)).normalize();
            let h = Vec3::new(rng.range([1.15, 1.6]), high * 0.5, rng.range([0.45, 0.65]));
            let slab = Slab {
                foot,
                side: up.cross(inward).normalize(),
                up,
                out: inward,
                h,
            };
            self.orthostat(&slab, picture, rng)?;
            for _ in 0..2 {
                self.climber(&slab, foot.x < mid.x, rng)?;
            }
        }
        Ok(())
    }

    /// The basin in the middle, three steps of worn stone round black water,
    /// with antlers laid about it.
    fn sap_basin(&mut self, room: &Room, at: [f32; 2], rng: &mut Rng) -> EngineResult<()> {
        let mid = Vec3::new(at[0] * room.size.x, 0., at[1] * room.size.z);
        for (n, (r, y, wide)) in [(3.5, 0.07, 0.75), (2.7, 0.24, 0.6), (2.0, 0.45, 0.42)]
            .into_iter()
            .enumerate()
        {
            let stones = (r * 5.) as usize;
            for i in 0..stones {
                let out = round(TAU * (i as f32 + n as f32 * 0.4) / stones as f32);
                let h = Vec3::new(PI * r / stones as f32 - 0.012, y * 0.5 + 0.16, wide * 0.5);
                let c = rgb(255, 255, 248).lerp(rgb(190, 204, 168), rng.f32());
                let p = mid + out * r + Y * (y * 0.5 - 0.16 + rng.range([-0.02, 0.02]));
                block(&mut self.stone, p, [Y.cross(out), Y, out], h, c, SPLIT, rng)?;
            }
        }
        turned(
            &mut self.lens,
            mid,
            [
                (0.02, 1.86, 0.),
                (0.33, 1.84, 0.),
                (0.34, 1.7, 0.),
                (0.34, 0.01, 0.),
            ],
            40,
            rgb(8, 12, 9),
        )?;
        self.stops.push((mid + Y * 0.3, Vec3::new(1.9, 0.3, 1.9)));
        for i in 0..7 {
            let out = round(i as f32 * 2.399);
            self.antler(mid + out * rng.range([3.9, 4.9]), rng)?;
        }
        self.lamps
            .push((mid + Y * 1.8, rgb(238, 224, 150), 1.6, 9.));
        Ok(())
    }

    fn antler(&mut self, p: Vec3, rng: &mut Rng) -> EngineResult<()> {
        let way = round(rng.range([0., TAU]));
        let side = Y.cross(way);
        let bone = rgb(214, 190, 150);
        for e in BOTH {
            let at = |t: f32| {
                p + way * (t * 0.95)
                    + side * e * (0.1 + 0.55 * (t * 2.2).sin())
                    + Y * (0.07 + 0.75 * t * t)
            };
            root(
                &mut self.enamel,
                [
                    (at(0.), 0.05),
                    (at(0.35), 0.042),
                    (at(0.7), 0.034),
                    (at(1.), 0.012),
                ],
                0.,
                bone,
            )?;
            for t in [0.3, 0.52, 0.74] {
                let from = at(t);
                root(
                    &mut self.enamel,
                    [
                        (from, 0.03),
                        (from + Y * 0.16 + side * e * 0.12, 0.022),
                        (from + Y * 0.36 + side * e * 0.1 + way * 0.06, 0.008),
                    ],
                    0.,
                    bone,
                )?;
            }
        }
        Ok(())
    }

    /// Planks held back the earth: posts, boards and rakers down the walls,
    /// string from peg to peg with a paper tag on every find.
    fn shoring(&mut self, room: &Room, rng: &mut Rng) -> EngineResult<()> {
        const STEP: f32 = 2.6;
        for side in BOTH {
            let n = (room.size.z * 2. / STEP) as usize;
            let mut last: Option<Vec3> = None;
            for i in 0..=n {
                let z = i as f32 * STEP - n as f32 * STEP * 0.5;
                let wall = room.wall(
                    Vec3::new(0., 1.2, z.clamp(-room.size.z + 0.6, room.size.z - 0.6)),
                    X * side,
                    room.size.x * 1.6,
                );
                let foot = wall
                    .map(|w| Vec3::new(w.x - side * 0.55, 0., w.z))
                    .filter(|f| !room.on_a_way(*f, 4.));
                let Some(foot) = foot else {
                    last = None;
                    continue;
                };
                let high = rng.range([3., 3.9]);
                let c = forms::dimmed(pine(), rng.range([0.75, 1.]));
                self.plank(foot - Y * 0.6, foot + Y * high + X * side * 0.08, 0.2, c)?;
                self.stops
                    .push((foot + Y * high * 0.5, Vec3::new(0.25, high * 0.5, 0.25)));
                if i % 2 == 0 {
                    self.plank(
                        foot + Y * high * 0.62 - X * side * 0.06,
                        foot - X * side * 1.35 - Y * 0.1,
                        0.13,
                        c,
                    )?;
                }
                if let Some(from) = last {
                    // Two bays share a post: their boards lie at two depths.
                    self.boards([from, foot], side, 0.12 + 0.024 * (i % 2) as f32, rng)?;
                }
                last = Some(foot);
            }
        }
        let half = room.size;
        if half.z > half.x * 2. {
            self.duckboards(half.z, rng)?;
        }
        for i in 0..3 {
            let z = (i as f32 - 1.) * half.z * 0.55 + rng.range([-0.6, 0.6]);
            let high = rng.range([3.3, 4.2]);
            let ends = BOTH.map(|e| room.wall(Vec3::new(0., high, z), X * e, half.x * 1.6));
            if let [Some(a), Some(b)] = ends {
                self.tagged_string(a, b, rng)?;
            }
        }
        Ok(())
    }

    /// A plank way down the middle of the mud, on sleepers.
    fn duckboards(&mut self, half: f32, rng: &mut Rng) -> EngineResult<()> {
        // They lie askew over one another: every other one lies higher.
        let (mut z, mut up) = (-half * 0.96, 0.);
        while z < half * 0.96 {
            up = 0.014 - up;
            let wide = rng.range([0.09, 0.14]);
            z += wide;
            if rng.f32() < 0.93 {
                let mid = Vec3::new(
                    (z * 0.17).sin() * 0.7 + rng.range([-0.08, 0.08]),
                    0.048 + up + rng.range([-0.004, 0.004]),
                    z,
                );
                let c = forms::dimmed(pine(), rng.range([0.42, 0.8]));
                block(
                    &mut self.enamel,
                    mid,
                    axes(rng.range([-5., 5.])),
                    Vec3::new(rng.range([0.8, 1.]), 0.045, wide - 0.014),
                    c,
                    SAWN,
                    rng,
                )?;
            }
            z += wide;
        }
        Ok(())
    }

    fn boards(
        &mut self,
        [a, b]: [Vec3; 2],
        side: f32,
        deep: f32,
        rng: &mut Rng,
    ) -> EngineResult<()> {
        let run = b - a;
        let along = run.normalize();
        let face = Y.cross(along);
        let mut y = 0.;
        for _ in 0..rng.range([5., 9.]) as usize {
            let high = rng.range([0.1, 0.15]);
            y += high;
            if rng.f32() < 0.9 {
                let c = forms::dimmed(pine(), rng.range([0.55, 1.]));
                let mid = (a + b) * 0.5 + Y * y + X * side * (deep + rng.range([0., 0.016]));
                block(
                    &mut self.enamel,
                    mid,
                    [face, Y, along],
                    Vec3::new(
                        0.025,
                        high - 0.008,
                        run.length() * 0.5 + rng.range([0., 0.12]),
                    ),
                    c,
                    SAWN,
                    rng,
                )?;
            }
            y += high;
        }
        Ok(())
    }

    fn tagged_string(&mut self, a: Vec3, b: Vec3, rng: &mut Rng) -> EngineResult<()> {
        let at = |t: f32| a.lerp(b, t) - Y * (0.5 * (t * PI).sin());
        root(
            &mut self.enamel,
            [0f32, 0.25, 0.5, 0.75, 1.].map(|t| (at(t), 0.012)),
            0.,
            rgb(255, 120, 60),
        )?;
        for i in 1..7 {
            let p = at((i as f32 + rng.range([-0.3, 0.3])) / 7.);
            let [x, _, z] = axes(rng.range([-60., 60.]));
            block(
                &mut self.enamel,
                p - Y * 0.27,
                [x, Y, z],
                Vec3::new(0.09, 0.14, 0.006),
                rgb(255, 246, 220),
                SAWN,
                rng,
            )?;
            root(
                &mut self.enamel,
                [(p, 0.006), (p - Y * 0.07, 0.006), (p - Y * 0.14, 0.006)],
                0.,
                rgb(220, 200, 160),
            )?;
        }
        Ok(())
    }

    /// Fluted columns that fell when the sea wall did, half still in the
    /// earth of the walls, and their drums and capitals about the floor.
    fn toppled_columns(&mut self, room: &Room, rng: &mut Rng) -> EngineResult<()> {
        let reach = room.size.x.max(room.size.z) * 1.6;
        let n = ((room.size.x + room.size.z) * 0.45) as usize;
        for i in 0..n {
            let out = round(i as f32 * 2.399 + 0.7);
            let up = rng.range([1.2, room.size.y * 0.42]);
            let Some(wall) = room.wall(Y * up, out, reach) else {
                continue;
            };
            let r = rng.range([0.7, 1.15]);
            let side = Y.cross(out);
            let way = (-out + side * rng.range([-0.7, 0.7])).normalize();
            // From high in the wall down to the floor it broke on.
            let long = rng.range([0.45, 1.]) * room.size.x.min(room.size.z);
            let tip = (wall + way * long).with_y(r * rng.range([0.3, 0.8]));
            let way = (tip - wall).normalize();
            if [0.3, 0.65, 1.]
                .iter()
                .any(|t| room.on_a_way(wall.lerp(tip, *t) * Vec3::new(1., 0., 1.), r + 2.7))
            {
                continue;
            }
            self.shaft(wall - way * 1.9, tip, r, rng)?;
        }
        for i in 0..n * 2 {
            let out = round(i as f32 * 1.618 + 0.3);
            let Some(wall) = room.wall(Y * 0.8, out, reach) else {
                continue;
            };
            let p = Vec3::new(wall.x, 0., wall.z) - out * rng.range([1.4, 4.4]);
            if room.on_a_way(p, 3.4) {
                continue;
            }
            let [x, y, z] = axes(rng.range([0., 360.]));
            let h = Vec3::new(
                rng.range([0.2, 0.55]),
                rng.range([0.14, 0.34]),
                rng.range([0.2, 0.5]),
            );
            block(
                &mut self.stone,
                p + Y * h.y * 0.5,
                [(x + y * 0.25).normalize(), (y - x * 0.25).normalize(), z],
                h,
                rgb(255, 250, 240),
                SPLIT,
                rng,
            )?;
        }
        Ok(())
    }

    /// A length of fluted column from `a` to `b`, broken off at `b`.
    fn shaft(&mut self, a: Vec3, b: Vec3, r: f32, rng: &mut Rng) -> EngineResult<()> {
        const SIDES: usize = 60;
        let along = (b - a).normalize();
        let u = along.any_orthonormal_vector();
        let v = along.cross(u);
        let long = a.distance(b);
        let steps = (long / 0.45).ceil() as usize;
        let seed = (rng.f32() * 1e6) as u64;
        let mut under: Vec<PointId> = vec![];
        for j in 0..=steps {
            let t = j as f32 / steps as f32;
            // A joint between the drums.
            let joint = if (t * long / 1.5).fract() < 0.06 {
                0.97
            } else {
                1.
            };
            let ring = (0..SIDES)
                .map(|k| {
                    let angle = TAU * k as f32 / SIDES as f32;
                    let flute = 0.055 * (0.5 - 0.5 * (angle * 20.).cos()).sqrt();
                    let chip = (fbm2(seed, angle.cos() * 2.5 + t * long, angle.sin() * 2.5, 3)
                        - 0.28)
                        .max(0.)
                        * 0.4;
                    let q = r * joint * (1. - flute - chip);
                    let ragged = if j == steps {
                        0.28 * fbm2(seed ^ 8, angle.cos() * 2., angle.sin() * 2., 3)
                    } else {
                        0.
                    };
                    let c = rgb(255, 252, 244).lerp(rgb(206, 190, 164), (chip * 6.).min(1.));
                    point(
                        &mut self.stone,
                        a + along * (t * long + ragged) + (u * angle.cos() + v * angle.sin()) * q,
                        [0., 0.],
                        c,
                    )
                })
                .collect::<EngineResult<Vec<_>>>()?;
            if !under.is_empty() {
                for k in 0..SIDES {
                    let l = (k + 1) % SIDES;
                    self.stone.add_quad(under[k], under[l], ring[l], ring[k])?;
                }
            }
            under = ring;
        }
        let end = point(
            &mut self.stone,
            b - along * 0.12,
            [0., 0.],
            rgb(230, 216, 192),
        )?;
        for k in 0..SIDES {
            self.stone
                .add_triangle(under[k], under[(k + 1) % SIDES], end)?;
        }
        let n = (long / (r * 1.4)).ceil() as usize;
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
            self.stops.push((p, Vec3::splat(r * 0.72)));
        }
        Ok(())
    }

    /// The scholars' poles and planks before the mosaic, off its middle.
    fn scaffold(&mut self, room: &Room, rng: &mut Rng) -> EngineResult<()> {
        for side in BOTH {
            let x = side * 10.9;
            let Some(wall) = room.wall(Vec3::new(x, 2., 0.), Z, room.size.z * 1.6) else {
                continue;
            };
            let at = |i: f32, y: f32, d: f32| Vec3::new(x + i * 1.1, y, wall.z - 0.5 - d);
            for i in BOTH {
                for d in [0., 1.5] {
                    self.plank(
                        at(i, -0.4, d),
                        at(i + rng.range([-0.03, 0.03]), 6.6, d),
                        0.13,
                        pine(),
                    )?;
                }
                self.stops.push((at(i, 2., 0.75), Vec3::new(0.12, 2., 0.8)));
            }
            for y in [2.5, 4.9] {
                for d in [0., 1.5] {
                    self.plank(at(-1.3, y, d), at(1.3, y, d), 0.11, pine())?;
                }
                for k in 0..7 {
                    let c = forms::dimmed(pine(), rng.range([0.6, 1.]));
                    block(
                        &mut self.enamel,
                        at(0., y + 0.09, k as f32 * 0.25),
                        [X, Y, Z],
                        Vec3::new(1.32 + rng.range([0., 0.12]), 0.03, 0.115),
                        c,
                        SAWN,
                        rng,
                    )?;
                }
            }
            for e in BOTH {
                self.plank(
                    at(e * 0.24 - 0.2, 0., 2.25),
                    at(e * 0.24 - 0.2, 3.3, 1.62),
                    0.08,
                    pine(),
                )?;
            }
            for k in 0..9 {
                let t = k as f32 / 9.;
                self.plank(
                    at(-0.46, 0.3 + t * 2.9, 2.2 - t * 0.56),
                    at(0.06, 0.3 + t * 2.9, 2.2 - t * 0.56),
                    0.05,
                    pine(),
                )?;
            }
            self.lamps
                .push((at(-side * 2.4, 4.4, 2.6), rgb(150, 200, 255), 3.4, 13.));
        }
        Ok(())
    }
}
