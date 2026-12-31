//! What the builders of the small dungeons share: a casting is given the
//! place's own stone and hung in the world, and the rooms are asked where
//! their walls, their roofs and their ways are.
use super::super::weather;
use super::forms::dimmed;
use super::hewn::{axes, block, stone_of, SPLIT};
use super::room::Room;
use super::*;
use engine_waterfalls::{Ends, Waterfall};
use solvane_areas::noise::{fbm2, Rng};

/// How far apart the samples lie that tell which way a wall faces, m.
const FEEL_M: f32 = 0.35;

pub(super) struct Works<'a> {
    pub w: &'a Warren,
    pub rng: Rng,
    pub stone: (&'static str, f32),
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

/// Where falling water lands.
pub(super) enum Onto<'a> {
    /// In the dungeon's pool of this id.
    Pool(&'a str),
    /// On something that holds none, so many metres down: a wheel, a ledge.
    Solid(f32),
}

/// Water over a lip, in the metres of its room.
pub(super) struct Stream<'a> {
    pub lip: Vec3,
    /// Level: the way it leaves the lip.
    pub dir: Vec3,
    pub width: f32,
    pub speed: f32,
    /// Whether water runs up to the lip (a trough), or the stream begins in
    /// the air: out of a wheel's buckets, through a gap between planks.
    pub fed: bool,
    pub onto: Onto<'a>,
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
        Self { w, rng, stone: (set, tile_m), batches, lamps, solids, art: Art::default(), bleached: false }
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
            self.art.beds.extend(m.beds.iter().map(|&(v, r)| (at.transform_point3(v), r)));
        }
        m.publish(places, self.batches, self.lamps, self.solids)
    }

    /// [`Self::lay`] for a casting made in the world's metres: it gets its place at `at`.
    pub fn lay_round(&mut self, m: Casting, at: Vec3) -> EngineResult<()> {
        self.lay(m.made_round(at)?, vec![Place::new(at.x, at.y, at.z)])
    }

    /// A mesh with a surface of its own that nobody walks into.
    pub fn show(&mut self, mesh: Mesh, places: Vec<Place>) {
        if mesh.face_count() > 0 && !places.is_empty() {
            #[cfg(test)]
            crate::flicker::placed_all(&places);
            self.batches.push((mesh.prepare(), places));
        }
    }

    /// Let water fall in `room`. The fall comes back in world metres, for
    /// what stands behind its lip to be joined to it.
    pub fn pour(&mut self, room: &Room, stream: Stream) -> EngineResult<Waterfall> {
        let at = room.place().to_matrix();
        let (lip, dir) = (at.transform_point3(stream.lip), at.transform_vector3(stream.dir));
        let (drop_m, pool_below) = match stream.onto {
            Onto::Solid(drop_m) => (drop_m, false),
            Onto::Pool(pool) => {
                let level = (self.w.file().pools.iter().find(|p| p.id == pool))
                    .ok_or_else(|| super::super::bad(format!("no pool {pool} to pour into")))?
                    .level;
                (lip.y - level, true)
            }
        };
        let fall = Waterfall {
            lip,
            direction: Vec2::new(dir.x, dir.z),
            width: stream.width,
            drop_m,
            speed: stream.speed,
            seed: self.rng.next_u64() as u32,
            ends: Ends { pool_above: stream.fed, pool_below },
        };
        self.art.falls.push(fall);
        Ok(fall)
    }

    pub fn light(&mut self, lamp: Lamp) {
        self.lamps.push(lamp);
    }

    /// [`Self::feet`] in the room itself: a look down a doorway meets the wall of the room behind it.
    pub fn feet_in(&self, room: &Room, n: usize, inset: f32, berth: f32) -> Vec<Foot> {
        let mut feet = self.feet(room, n, inset, berth);
        feet.retain(|f| f.at.x.abs() < room.size.x + 1. && f.at.z.abs() < room.size.z + 1.);
        feet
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
    let out = Vec3::new(slope(X), 0., slope(Z)).try_normalize().unwrap_or(-look);
    Some(Foot { at: (hit + out * inset).with_y(0.), out })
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
pub(in crate::dungeon) fn wooden(m: &mut Mesh) -> EngineResult<()> {
    if m.face_count() > 0 {
        weather::wood().apply_scaled(m, 2.2)?;
    }
    Ok(())
}

/// Old wood for posts and whatever else stands upright: `wooden` runs its
/// grain level round them.
pub(in crate::dungeon) fn standing_wood(m: &mut Mesh) -> EngineResult<()> {
    if m.face_count() > 0 {
        weather::standing_wood().apply_scaled(m, 2.2)?;
    }
    Ok(())
}

/// A rope of `r` metres from `a` to `b` that hangs `slack` low in its middle.
pub(in crate::dungeon) fn rope(m: &mut Mesh, a: Vec3, b: Vec3, slack: f32, r: f32) -> EngineResult<()> {
    cord(m, a, b, [slack, r], rgb(176, 146, 100))
}

/// A cord of any stuff, `[slack, r]` as [`rope`] has them.
pub(in crate::dungeon) fn cord(m: &mut Mesh, a: Vec3, b: Vec3, [slack, r]: [f32; 2], color: Color) -> EngineResult<()> {
    let path: [(Vec3, f32); 7] = std::array::from_fn(|i| {
        let t = i as f32 / 6.;
        (a.lerp(b, t) - Y * slack * 4. * t * (1. - t), r)
    });
    root(m, path, 0.35, color)
}

/// A sealed or broken-necked jar of baked clay, `h` tall.
pub(super) fn jar(m: &mut Mesh, foot: Vec3, h: f32, broken: bool, color: Color) -> EngineResult<()> {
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

pub(super) const DRIFT_ROUND: usize = 22;
pub(super) const DRIFT_RINGS: usize = 7;

/// A point of a drift's surface, from its middle (ring 0) out to its rim.
pub(super) fn drift_top(at: Vec3, half: [f32; 2], h: f32, seed: u64, [ring, k]: [usize; 2]) -> Vec3 {
    let r = ring as f32 / DRIFT_RINGS as f32;
    let d = Vec2::from_angle(TAU * k as f32 / DRIFT_ROUND as f32);
    let ragged = 1. + 0.5 * fbm2(seed, d.x * 1.7 + 9., d.y * 1.7, 2);
    let p = Vec3::new(d.x * half[0], 0., d.y * half[1]) * r * ragged;
    let lump = fbm2(seed ^ 3, p.x * 1.1, p.z * 1.1, 3) * 0.45 * (1. - r * r);
    at + p + Y * (h * ((1. - r).powf(1.35) + lump) - 0.06 - 0.12 * r)
}

/// A drift of what lies about, `half` across and along and `h` high at its
/// middle, lumpy, its rim under the floor.
pub(super) fn drift(m: &mut Mesh, at: Vec3, half: [f32; 2], h: f32, seed: u64, tints: [Color; 2]) -> EngineResult<()> {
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
        let next = (0..DRIFT_ROUND).map(|k| point(m, spot(ring, k))).collect::<EngineResult<Vec<_>>>()?;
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
        let h = Vec3::new(a.distance(b) * 0.485, deep * 0.5 + proud, wide * 0.5 + proud);
        block(m, spot(t), [run, up, face], h, tints[i % 2], SPLIT, rng)?;
    }
    Ok(())
}

/// Planks side by side from `a` to `b`, `wide` across, none quite like the
/// next: some short, some gone.
pub(super) fn decking(m: &mut Mesh, a: Vec3, b: Vec3, wide: f32, gone: f32, tint: Color, rng: &mut Rng) -> EngineResult<()> {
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
        add_turned_box(m, c + up * rng.range([-0.015, 0.015]), [x, z.cross(x), z], half, dimmed(tint, rng.range([0.66, 1.05])))?;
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
        hit.map(|p| p.dot(dir)).ok_or_else(|| bad("a doorway needs a wall on both sides"))
    };
    let depths = [deep(-1.)?, deep(1.)?];
    // A way that bends right behind its mouth lets one of them look past the wall.
    let near = depths[0].min(depths[1]);
    let depths = depths.map(|d| if d > near + 1. { near } else { d });
    let axes = [side, Y, -dir];
    let rows = (high / 0.95).round() as usize;
    let tall = high / rows as f32;
    for (k, depth) in BOTH.into_iter().zip(depths) {
        let mut post = Mesh::new();
        for i in 0..rows {
            let long = 0.42 + 0.12 * (i % 2) as f32;
            let c = side * k * (jamb + long - 0.42) + dir * (depth + 0.12) + Y * (y - 0.06 + tall * (i as f32 + 0.5));
            block(&mut post, c, axes, Vec3::new(long, tall * 0.5 - 0.012, 0.5), tints[i % 2], SPLIT, rng)?;
        }
        m.solid(&post);
        m.stone.append_translated(&post, Vec3::ZERO)?;
    }
    let c = dir * (depths[0].min(depths[1]) + 0.1) + Y * (y + high + 0.36);
    block(&mut m.stone, c, axes, Vec3::new(jamb + 0.95, 0.44, 0.58), tints[0], SPLIT, rng)
}

/// Something loose over a whole floor in low waves, one sheet up to the foot of
/// the walls: ash, filth, meal, snow.
pub(super) struct Loose<'a> {
    /// Its picture and how many metres one takes.
    pub stone: (&'a str, f32),
    pub tints: [Color; 2],
    /// Over the floor: in the middle, at least, at most, m. Below 0 the floor shows.
    pub deep: [f32; 3],
    /// How much the waves add and take, m.
    pub waves: f32,
    /// Where people walk it bare, in shares of the room.
    pub line: &'a [[f32; 2]],
}

impl Loose<'_> {
    /// Lays it in `room`. What comes back says how high it lies at a point there (below 0: not at all).
    pub fn over(self, k: &mut Works, room: &Room) -> EngineResult<impl Fn(Vec3) -> f32> {
        const STEP: f32 = 0.75;
        let line: Vec<Vec3> = self
            .line
            .iter()
            .map(|[x, z]| Vec3::new(x * room.size.x, 0., z * room.size.z))
            .collect();
        let noise = Noise::new(k.rng.next_u64() as u32);
        let fbm = move |x: f32, z: f32, size: f32| noise.fbm2(x / size, z / size, 3, 2., 0.5);
        let ([mid, low, high], swell) = (self.deep, self.waves);
        let wave = fbm.clone();
        let deep = move |p: Vec3| {
            let p = p.with_y(0.);
            let off = (line.windows(2))
                .map(|l| {
                    let run = l[1] - l[0];
                    p.distance(
                        l[0] + run * ((p - l[0]).dot(run) / run.length_squared()).clamp(0., 1.),
                    )
                })
                .fold(9., f32::min);
            let waves = wave(p.x, p.z, 6.) * swell + wave(p.x + 90., p.z, 1.4) * swell * 0.2;
            let bank = engine::ease::smoothstep(0.7, 2.2, off);
            (mid + waves).clamp(low, high) * bank - 0.2 * (1. - bank)
        };
        let mut m = Mesh::new();
        let reach = [room.size.x + 2., room.size.z + 2.];
        let n = reach.map(|r| (2. * r / STEP) as usize);
        let at = |i: usize, j: usize| {
            Vec3::new(i as f32 * STEP - reach[0], 0., j as f32 * STEP - reach[1])
        };
        let mut ids = std::collections::HashMap::new();
        for i in 0..n[0] {
            for j in 0..n[1] {
                let corners = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
                // Only over the room's own floor, and into the foot of its walls.
                if corners
                    .iter()
                    .all(|(a, b)| room.air(at(*a, *b) + Y * 0.7) < 0.05)
                    || corners
                        .iter()
                        .any(|(a, b)| room.air(at(*a, *b) - Y * 0.6) > 0.)
                {
                    continue;
                }
                let mut quad = Vec::with_capacity(4);
                for c in corners {
                    if let Some(id) = ids.get(&c) {
                        quad.push(*id);
                        continue;
                    }
                    let p = at(c.0, c.1);
                    let id = m.add_point(p.with_y(deep(p)))?;
                    let slope = |d: Vec3| (deep(p + d) - deep(p - d)) / 0.6;
                    m.set_point_normal(
                        id,
                        Vec3::new(-slope(X * 0.3), 1., -slope(Z * 0.3)).normalize(),
                    )?;
                    let t = (0.5 + fbm(p.x, p.z + 90., 3.3)).clamp(0., 1.);
                    m.set_point_color(id, self.tints[0].lerp(self.tints[1], t))?;
                    ids.insert(c, id);
                    quad.push(id);
                }
                m.add_quad(quad[0], quad[1], quad[2], quad[3])?;
            }
        }
        stone_of(self.stone.0, self.stone.1, &mut m)?;
        k.show(m, vec![room.place()]);
        Ok(deep)
    }
}
