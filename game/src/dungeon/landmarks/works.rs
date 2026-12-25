//! What the builders of the small dungeons share: a casting is given the
//! place's own stone and hung in the world, and the rooms are asked where
//! their walls, their roofs and their ways are.
use super::super::weather;
use super::forms::dimmed;
use super::hewn::{axes, block, stone_of, SPLIT};
use super::room::Room;
use super::*;
use solvane_areas::noise::{fbm2, Rng};

/// How far apart the samples lie that tell which way a wall faces, m.
const FEEL_M: f32 = 0.35;

pub(super) struct Works<'a> {
    pub w: &'a Warren,
    pub rng: Rng,
    stone: (&'static str, f32),
    batches: &'a mut Batch,
    lamps: &'a mut Vec<Lamp>,
    solids: &'a mut Stops,
    pub art: Art,
    /// Its timber lay in salt and sun until it went pale as bone.
    pub bleached: bool,
}

/// A spot at a wall's foot in the room's own metres, and the way out of it.
#[derive(Clone, Copy)]
pub(super) struct Foot {
    pub at: Vec3,
    /// Level, one metre long, into the room.
    pub out: Vec3,
}

impl Foot {
    /// Where a casting stands there with its back (-z) to the wall.
    pub fn place(self, room: &Room) -> Place {
        let mut p = room.place();
        p.position = p.to_matrix().transform_point3(self.at);
        p.with_yaw_deg(room.place().yaw_degrees + flat::yaw_of(self.out))
    }
}

impl<'a> Works<'a> {
    pub fn new(
        w: &'a Warren,
        set: &'static str,
        tile_m: f32,
        batches: &'a mut Batch,
        lamps: &'a mut Vec<Lamp>,
        solids: &'a mut Stops,
    ) -> Self {
        let rng = Rng::new(w.file().seed);
        Self {
            w,
            rng,
            stone: (set, tile_m),
            batches,
            lamps,
            solids,
            art: Art::default(),
            bleached: false,
        }
    }

    pub fn room(&self, id: &str) -> EngineResult<Room<'a>> {
        Room::of(self.w, id)
    }

    /// Hand a casting over: its stone in the walls' own, `enamel` as old
    /// wood, `bronze` as rusted iron.
    pub fn lay(&mut self, mut m: Casting, places: Vec<Place>) -> EngineResult<()> {
        if places.is_empty() {
            return Ok(());
        }
        stone_of(self.stone.0, self.stone.1, &mut m.stone)?;
        if self.bleached && m.enamel.face_count() > 0 {
            super::finish::old_bone()?.apply_scaled(&mut m.enamel, 1.3)?;
        } else {
            wooden(&mut m.enamel)?;
        }
        if m.bronze.face_count() > 0 {
            weather::metal().apply_scaled(&mut m.bronze, 1.6)?;
        }
        for p in &places {
            let at = p.to_matrix();
            self.art
                .beds
                .extend(m.beds.iter().map(|&(v, r)| (at.transform_point3(v), r)));
        }
        m.publish(places, self.batches, self.lamps, self.solids)
    }

    /// A mesh with a surface of its own that nobody walks into.
    pub fn show(&mut self, mesh: Mesh, places: Vec<Place>) {
        if mesh.face_count() > 0 && !places.is_empty() {
            #[cfg(test)]
            crate::flicker::placed_all(&places);
            self.batches.push((mesh.prepare(), places));
        }
    }

    /// Water over the lip `lip` (in the room's metres) along `dir`, down to
    /// the level of the dungeon's pool `pool`.
    pub fn pour(
        &mut self,
        room: &Room,
        pool: &str,
        [lip, dir]: [Vec3; 2],
        width: f32,
        speed: f32,
    ) -> EngineResult<()> {
        let level = (self.w.file().pools.iter().find(|p| p.id == pool))
            .ok_or_else(|| super::super::bad(format!("no pool {pool} to pour into")))?
            .level;
        let at = room.place().to_matrix();
        let (lip, dir) = (at.transform_point3(lip), at.transform_vector3(dir));
        self.art.falls.push(engine_waterfalls::Waterfall {
            lip,
            direction: Vec2::new(dir.x, dir.z),
            width,
            drop_m: lip.y - level,
            speed,
            seed: self.rng.next_u64() as u32,
        });
        Ok(())
    }

    pub fn light(&mut self, lamp: Lamp) {
        self.lamps.push(lamp);
    }

    /// Spots round a room at its walls' feet, `inset` out of them, where no
    /// way passes within `berth`: `n` looks round from the middle.
    pub fn feet(&self, room: &Room, n: usize, inset: f32, berth: f32) -> Vec<Foot> {
        (0..n)
            .filter_map(|i| {
                let a = TAU * (i as f32 + 0.5) / n as f32;
                let look = Vec3::new(a.sin(), 0., a.cos());
                let foot = foot_along(room, Y * 1.2, look, inset)?;
                // The floor may drop there, into a pool or down a way.
                let side = foot.out.cross(Y);
                let held = [-1.2, 0., 1.2].iter().all(|s| {
                    let p = foot.at + side * *s;
                    room.air(p) <= 0. || room.air(p - Y * 0.6) <= 0.
                });
                (held && !room.on_a_way(foot.at, berth)).then_some(foot)
            })
            .collect()
    }
}

/// The wall a level look from `from` meets, and the foot of it.
pub(super) fn foot_along(room: &Room, from: Vec3, look: Vec3, inset: f32) -> Option<Foot> {
    let hit = room.wall(from, look, 40.)?;
    let here = hit - look * 0.3;
    let slope = |a: Vec3| room.air(here + a * FEEL_M) - room.air(here - a * FEEL_M);
    let out = Vec3::new(slope(X), 0., slope(Z))
        .try_normalize()
        .unwrap_or(-look);
    Some(Foot {
        at: (hit + out * inset).with_y(0.),
        out,
    })
}

/// How high the roof is over a spot of the room.
pub(super) fn roof_over(room: &Room, x: f32, z: f32) -> f32 {
    let mut y = 1.;
    while room.air(Vec3::new(x, y, z)) > 0. && y < room.size.y + 6. {
        y += 0.1;
    }
    y
}

/// Old wood, in the colours it was given.
pub(super) fn wooden(m: &mut Mesh) -> EngineResult<()> {
    if m.face_count() > 0 {
        weather::wood().apply_scaled(m, 2.2)?;
    }
    Ok(())
}

/// A rope of `r` metres from `a` to `b` that hangs `slack` low in its middle.
pub(super) fn rope(m: &mut Mesh, a: Vec3, b: Vec3, slack: f32, r: f32) -> EngineResult<()> {
    let path: [(Vec3, f32); 7] = std::array::from_fn(|i| {
        let t = i as f32 / 6.;
        (a.lerp(b, t) - Y * slack * 4. * t * (1. - t), r)
    });
    root(m, path, 0.35, rgb(176, 146, 100))
}

/// A sealed or broken-necked jar of baked clay, `h` tall.
pub(super) fn jar(
    m: &mut Mesh,
    foot: Vec3,
    h: f32,
    broken: bool,
    color: Color,
) -> EngineResult<()> {
    let r = h * 0.36;
    let mouth = if broken { r * 0.86 } else { r * 0.52 };
    let neck = if broken { h * 0.72 } else { h * 0.88 };
    turned(
        m,
        foot,
        [
            (-0.03, r * 0.5, 0.),
            (h * 0.06, r * 0.62, 0.),
            (h * 0.3, r * 0.95, 0.),
            (h * 0.52, r, 0.),
            (h * 0.62, r * 0.97, 0.),
            (neck, mouth * 0.84, 0.),
            (neck + h * 0.09, mouth, 0.),
            (neck + h * 0.1, mouth * 0.8, 0.),
            (h * 0.5, mouth * 0.6, 0.),
        ],
        16,
        color,
    )
}

const DRIFT_ROUND: usize = 22;
const DRIFT_RINGS: usize = 7;

/// A point of a drift's surface, from its middle (ring 0) out to its rim.
pub(super) fn drift_top(
    at: Vec3,
    half: [f32; 2],
    h: f32,
    seed: u64,
    [ring, k]: [usize; 2],
) -> Vec3 {
    let r = ring as f32 / DRIFT_RINGS as f32;
    let d = Vec2::from_angle(TAU * k as f32 / DRIFT_ROUND as f32);
    let ragged = 1. + 0.5 * fbm2(seed, d.x * 1.7 + 9., d.y * 1.7, 2);
    let p = Vec3::new(d.x * half[0], 0., d.y * half[1]) * r * ragged;
    let lump = fbm2(seed ^ 3, p.x * 1.1, p.z * 1.1, 3) * 0.45 * (1. - r * r);
    at + p + Y * (h * ((1. - r).powf(1.35) + lump) - 0.06 - 0.12 * r)
}

/// A drift of what lies about, `half` across and along and `h` high at its
/// middle, lumpy, its rim under the floor.
pub(super) fn drift(
    m: &mut Mesh,
    at: Vec3,
    half: [f32; 2],
    h: f32,
    seed: u64,
    tints: [Color; 2],
) -> EngineResult<()> {
    let spot = |ring: usize, k: usize| drift_top(at, half, h, seed, [ring, k]);
    let tint = |p: Vec3| {
        let t = (0.5 + fbm2(seed ^ 11, p.x * 0.8, p.z * 0.8, 3)).clamp(0., 1.);
        tints[0].lerp(tints[1], t)
    };
    let point = |m: &mut Mesh, p: Vec3| {
        let id = m.add_point(p)?;
        m.set_point_color(id, tint(p))?;
        Ok::<_, EngineError>(id)
    };
    let top = point(m, spot(0, 0))?;
    let mut inner: Vec<PointId> = vec![];
    for ring in 1..=DRIFT_RINGS {
        let next = (0..DRIFT_ROUND)
            .map(|k| point(m, spot(ring, k)))
            .collect::<EngineResult<Vec<_>>>()?;
        for k in 0..DRIFT_ROUND {
            let l = (k + 1) % DRIFT_ROUND;
            if inner.is_empty() {
                m.add_triangle(top, next[l], next[k])?;
            } else {
                m.add_quad(inner[k], inner[l], next[l], next[k])?;
            }
        }
        inner = next;
    }
    Ok(())
}

/// An arch of cut stones across `half` metres either way of `at` along
/// `along`, from the springing `at` up by `rise`.
pub(super) fn arch(
    m: &mut Mesh,
    at: Vec3,
    along: Vec3,
    [half, rise]: [f32; 2],
    [deep, wide]: [f32; 2],
    tints: [Color; 2],
    rng: &mut Rng,
) -> EngineResult<()> {
    let spot = |t: f32| at - along * half * (PI * t).cos() + Y * rise * (PI * t).sin();
    let n = ((half * 2. + rise) / 0.95).ceil().max(7.) as usize | 1;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let (a, b) = (spot(i as f32 / n as f32), spot((i + 1) as f32 / n as f32));
        let run = (b - a).normalize();
        let face = run.cross(Y).normalize_or(along.cross(Y));
        let up = face.cross(run);
        // Every other stone a little proud, and the keystone most.
        let proud = 0.03 + 0.04 * (i % 2) as f32 + if i == n / 2 { 0.09 } else { 0. };
        let h = Vec3::new(
            a.distance(b) * 0.485,
            deep * 0.5 + proud,
            wide * 0.5 + proud,
        );
        block(m, spot(t), [run, up, face], h, tints[i % 2], SPLIT, rng)?;
    }
    Ok(())
}

/// Planks side by side from `a` to `b`, `wide` across, none quite like the
/// next: some short, some gone.
pub(super) fn decking(
    m: &mut Mesh,
    a: Vec3,
    b: Vec3,
    wide: f32,
    gone: f32,
    tint: Color,
    rng: &mut Rng,
) -> EngineResult<()> {
    let run = b - a;
    let n = (run.length() / 0.34).round().max(1.) as usize;
    let step = run.length() / n as f32;
    let dir = run.normalize();
    let yaw = flat::yaw_of(dir);
    let side = axes(yaw)[0];
    let up = dir.cross(side);
    for i in 0..n {
        if rng.f32() < gone {
            continue;
        }
        let c = a + run * ((i as f32 + 0.5) / n as f32) + side * rng.range([-0.09, 0.09]);
        // Askew by less than half the gap, so that no plank lies in the next.
        let half = Vec3::new(wide * 0.5 * rng.range([0.9, 1.05]), 0.045, step * 0.44);
        let tip = dir * (rng.range([-0.11, 0.11]) * step / wide);
        let x = (side + tip + up * rng.range([-0.02, 0.02])).normalize();
        let z = x.cross(up).normalize();
        add_turned_box(
            m,
            c + up * rng.range([-0.015, 0.015]),
            [x, z.cross(x), z],
            half,
            dimmed(tint, rng.range([0.66, 1.05])),
        )?;
    }
    Ok(())
}

/// A frame of cut stone round a way out of the room: `dir` leads out by it,
/// `y` is its sill, `[wide, high]` its bore.
pub(super) fn doorway(
    m: &mut Casting,
    room: &Room,
    dir: Vec3,
    y: f32,
    [wide, high]: [f32; 2],
    tints: [Color; 2],
    rng: &mut Rng,
) -> EngineResult<()> {
    let side = dir.cross(Y);
    let jamb = wide * 0.5 + 0.35;
    let deep = |k: f32| {
        let from = side * k * (jamb + 0.5) + Y * (y + 1.6);
        let hit = room.wall(from, dir, 40.);
        hit.map(|p| p.dot(dir))
            .ok_or_else(|| bad("a doorway needs a wall on both sides"))
    };
    let depths = [deep(-1.)?, deep(1.)?];
    let axes = [side, Y, -dir];
    let rows = (high / 0.95).round() as usize;
    let tall = high / rows as f32;
    for (k, depth) in BOTH.into_iter().zip(depths) {
        let mut post = Mesh::new();
        for i in 0..rows {
            let long = 0.42 + 0.12 * (i % 2) as f32;
            let c = side * k * (jamb + long - 0.42)
                + dir * (depth + 0.12)
                + Y * (y - 0.06 + tall * (i as f32 + 0.5));
            block(
                &mut post,
                c,
                axes,
                Vec3::new(long, tall * 0.5 - 0.012, 0.5),
                tints[i % 2],
                SPLIT,
                rng,
            )?;
        }
        m.solid(&post);
        m.stone.append_translated(&post, Vec3::ZERO)?;
    }
    let c = dir * (depths[0].min(depths[1]) + 0.1) + Y * (y + high + 0.36);
    block(
        &mut m.stone,
        c,
        axes,
        Vec3::new(jamb + 0.95, 0.44, 0.58),
        tints[0],
        SPLIT,
        rng,
    )
}

/// A sheet of water that leaves `lip` along `dir` and falls `drop` metres.
pub(super) fn falling(
    m: &mut Mesh,
    lip: Vec3,
    dir: Vec3,
    wide: f32,
    reach: f32,
    drop: f32,
) -> EngineResult<()> {
    const DOWN: usize = 12;
    const ACROSS: usize = 6;
    let side = dir.cross(Y);
    let at = |i: usize, j: usize| {
        let (u, t) = (i as f32 / ACROSS as f32 * 2. - 1., j as f32 / DOWN as f32);
        // It narrows as it falls and bulges in its middle.
        let across = side * u * wide * 0.5 * (1. - 0.18 * t);
        lip + across + dir * (reach * t + 0.12 * (1. - u * u)) - Y * drop * t * t
    };
    for turn in [false, true] {
        let mut ids = vec![];
        for j in 0..=DOWN {
            for i in 0..=ACROSS {
                let p = at(i, j);
                let id = m.add_point(p)?;
                m.set_point_uv(id, [i as f32 / ACROSS as f32 * wide, p.y - lip.y + drop])?;
                ids.push(id);
            }
        }
        for j in 0..DOWN {
            for i in 0..ACROSS {
                let k = j * (ACROSS + 1) + i;
                let [a, b, c, d] = [ids[k], ids[k + 1], ids[k + ACROSS + 2], ids[k + ACROSS + 1]];
                if turn {
                    m.add_quad(d, c, b, a)?;
                } else {
                    m.add_quad(a, b, c, d)?;
                }
            }
        }
    }
    Ok(())
}
