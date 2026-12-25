//! A moon night's flowers: a glade of them round a great one, and small
//! stands of them scattered over the open land. They push up out of the
//! grass at dusk, open while the two moons stand together and shut at dawn.
//! How far they are follows from the clock alone. A petal is one mesh that
//! turns on its foot, so a bud and an open flower are the same thing.
use crate::host::Host;
use crate::sounds::{EventMoment, Sounds};
use engine::mesh::PreparedMesh;
use engine::parallel::Job;
use engine::particles::{ParticleBlend, ParticleShape};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::life::open_walk;
use solvane_areas::noise::Rng;
use solvane_base::ease::smoothstep;
use solvane_base::flat;
use solvane_rules::happenings::{Happening, Kind, MoonNightDef};
use std::f32::consts::TAU;
use std::sync::Arc;

/// The land round the eye is planted in squares of this size, this many
/// each way; a flower is drawn this far off.
const CELL_M: f32 = 38.0;
const CELLS: i32 = 4;
const SEEN_M: f32 = 170.0;
/// The share of squares with a stand in it, and how many flowers one has.
const STANDS: f32 = 0.55;
const STAND: [f32; 2] = [3.0, 9.0];
/// How tall a flower is, metres; the great one is this many times as tall.
const TALL_M: [f32; 2] = [0.5, 0.86];
const GREAT: f32 = 2.1;
const PETALS: usize = 7;
/// A petal of a flower a metre tall.
const PETAL: [f32; 2] = [0.33, 0.125];
/// How far a petal leans in a bud and in an open flower, degrees.
const LEANS: [f32; 2] = [-7.0, 58.0];
const LIGHT: (u8, u8, u8) = (150, 190, 255);

/// The light of a petal: strongest at its foot, in its veins and along its rim.
const PETAL_WGSL: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let up = m.uv.y;
    let across = abs(m.uv.x);
    let heart = exp(-up * 3.2);
    let rays = 0.5 + 0.5 * cos(m.uv.x * 26.0 + sin(up * 9.0) * 0.8);
    let veins = rays * rays * rays * (1.0 - up) * 0.55;
    let rim = smoothstep(0.72, 1.0, max(across, up)) * 0.16;
    let breath = 0.86 + 0.14 * sin(m.time * 0.9 + m.world_pos.x * 1.7 + m.world_pos.z * 1.3);
    o.emission = vec3<f32>(0.30, 0.52, 1.0) * (heart * 1.5 + veins + rim + 0.05) * breath * m.params[0].x;
    o.roughness = 0.42;
    return o;
}
"#;

#[derive(Clone, Copy)]
struct Flower {
    foot: Vec3,
    tall: f32,
    yaw: f32,
    lean: f32,
    /// How far it lags behind the first to open, 0..1.
    late: f32,
}

/// What a worker planted for the eye in one square.
struct Planted {
    cell: [i32; 2],
    flowers: Vec<Flower>,
}

/// The drawn parts: stem and leaves, petals, the heart.
struct Parts {
    stems: LodId,
    petals: LodId,
    hearts: LodId,
    glow: CustomMaterialId,
}

#[derive(Default)]
pub struct Moonflowers {
    parts: Option<Parts>,
    meshes: Option<Job<EngineResult<[PreparedMesh; 3]>>>,
    planting: Option<Job<Planted>>,
    planted: Option<Planted>,
    /// How far they were open when they were last set, and the great one.
    drawn: Option<(f32, f32)>,
    /// The great flower: 1 until its petals are picked.
    great: f32,
    lamp: Option<LampId>,
    motes: Vec<EmitterId>,
    heard: Option<String>,
}

impl Moonflowers {
    /// Once a frame.
    pub fn update(
        &mut self,
        world: &mut World,
        host: &Host,
        sounds: &mut Sounds,
        land: &Arc<Continent>,
        clock_s: f64,
        dt: f32,
    ) -> EngineResult<()> {
        let now = host
            .events()
            .now
            .as_ref()
            .filter(|n| n.kind == Kind::MoonNight);
        let Some(now) = now.filter(|n| (n.starts_s..n.ends_s).contains(&clock_s)) else {
            return self.wither(world);
        };
        let def = &host.rules().events.moons;
        let open = def.open(now.starts_s, now.ends_s, clock_s);
        let eye = world.camera().eye();
        if self.heard.as_ref() != Some(&now.id()) {
            self.heard = Some(now.id());
            self.great = 1.0;
            if clock_s - now.starts_s < 5.0 {
                sounds.event(world, EventMoment::MoonsMeet, eye, eye + Vec3::Y * 40.0)?;
            }
        }
        let picked = host.cache_pile(&now.id()).is_none();
        self.great = (self.great + if picked { -dt } else { dt } / 3.0).clamp(0.0, 1.0);
        self.plant(land, now, def, eye)?;
        self.come(world)?;
        self.set(world, open)?;
        self.shine(world, land, now, def, open)
    }

    fn plant(
        &mut self,
        land: &Arc<Continent>,
        now: &Happening,
        def: &MoonNightDef,
        eye: Vec3,
    ) -> EngineResult<()> {
        if let Some(planted) = self.planting.as_ref().and_then(Job::poll) {
            self.planting = None;
            self.planted = Some(planted.map_err(EngineError::InvalidValue)?);
            self.drawn = None;
        }
        let cell = [eye.x, eye.z].map(|v| (v / CELL_M).floor() as i32);
        if self.planting.is_none() && self.planted.as_ref().is_none_or(|p| p.cell != cell) {
            let (land, now, def) = (land.clone(), now.clone(), def.clone());
            self.planting = Some(Job::start("moonflowers", move || {
                planted(&land, &now, &def, cell)
            })?);
        }
        Ok(())
    }

    fn come(&mut self, world: &mut World) -> EngineResult<()> {
        if self.parts.is_some() {
            return Ok(());
        }
        let Some(job) = &self.meshes else {
            self.meshes = Some(Job::start("moonflower", meshes)?);
            return Ok(());
        };
        let Some(made) = job.poll() else {
            return Ok(());
        };
        self.meshes = None;
        let [stem, petal, heart] = made.map_err(EngineError::InvalidValue)??;
        let glow =
            world.add_material(CustomMaterial::new("moonflower", PETAL_WGSL).param(0, [0.0; 4]))?;
        let stems = world.spawn_lod_prepared(vec![(stem, SEEN_M * 0.6)])?;
        let [petals, hearts] = [(petal, SEEN_M), (heart, SEEN_M * 0.5)].map(|(mesh, far)| {
            let set = world.spawn_lod_prepared(vec![(mesh, far)])?;
            for id in world.lod_levels(set)? {
                world.set_custom_material(id, glow)?;
                world.set_casts_shadow(id, false)?;
            }
            Ok::<_, EngineError>(set)
        });
        self.parts = Some(Parts {
            stems,
            petals: petals?,
            hearts: hearts?,
            glow,
        });
        Ok(())
    }

    /// Every flower as far open as the clock says.
    fn set(&mut self, world: &mut World, open: f32) -> EngineResult<()> {
        let (Some(parts), Some(planted)) = (&self.parts, &self.planted) else {
            return Ok(());
        };
        let near = |a: f32, b: f32| (a - b).abs() < 0.008 && (a == b || (0.0 < a && a < 1.0));
        if self
            .drawn
            .is_some_and(|(o, g)| near(o, open) && near(g, self.great))
        {
            return Ok(());
        }
        self.drawn = Some((open, self.great));
        world.set_material_param(parts.glow, 0, [open * 1.5, 0.0, 0.0, 0.0])?;
        let (mut stems, mut petals, mut hearts) = (vec![], vec![], vec![]);
        for (i, f) in planted.flowers.iter().enumerate() {
            // It grows first and opens then, one after the other.
            let at = open * 1.5 - f.late * 0.5;
            let grown = smoothstep(0.0, 0.55, at);
            let wide = smoothstep(0.45, 1.0, at) * if i == 0 { self.great } else { 1.0 };
            if grown <= 0.01 {
                continue;
            }
            let size = f.tall * (0.15 + 0.85 * grown);
            let stem = Place::new(f.foot.x, f.foot.y, f.foot.z)
                .with_yaw_deg(f.yaw)
                .with_pitch_deg(f.lean)
                .with_scale(size);
            stems.push(stem);
            let turn = Quat::from_rotation_y(f.yaw.to_radians())
                * Quat::from_rotation_x(f.lean.to_radians());
            let head = f.foot + turn * HEAD * size;
            let on_head = |yaw: f32, pitch: f32| {
                Place::new(head.x, head.y, head.z)
                    .with_yaw_deg(yaw)
                    .with_pitch_deg(pitch)
                    .with_scale(size)
            };
            hearts.push(on_head(f.yaw, 0.0));
            for k in 0..PETALS {
                // Every other petal lies a little higher, so that they overlap.
                let inner = (k % 2) as f32;
                let lean = LEANS[0] + (LEANS[1] - LEANS[0] - inner * 13.0) * wide;
                let odd = ((k * 7 + i * 3) % 5) as f32 - 2.0;
                petals.push(on_head(
                    f.yaw + k as f32 * 360.0 / PETALS as f32 + odd * 2.0,
                    lean + odd * 2.5 * wide,
                ));
            }
        }
        world.set_lod_places(parts.stems, &stems)?;
        world.set_lod_places(parts.petals, &petals)?;
        world.set_lod_places(parts.hearts, &hearts)
    }

    /// The glade's light and what rises from it.
    fn shine(
        &mut self,
        world: &mut World,
        land: &Continent,
        now: &Happening,
        def: &MoonNightDef,
        open: f32,
    ) -> EngineResult<()> {
        let (r, g, b) = LIGHT;
        let [x, _, z] = now.at;
        let lamp = |y: f32| {
            Lamp::point(
                Vec3::new(x, y + 1.9, z),
                rgb(r, g, b),
                5.0 * open,
                def.radius_m * 1.7,
            )
            .shadows(false)
        };
        if let Some(id) = self.lamp {
            let at = world.lamp(id).map_or(now.at[1], |l| l.position.y - 1.9);
            return world.set_lamp(id, lamp(at));
        }
        let y = land.drawn_height(x, z);
        self.lamp = Some(world.add_lamp(lamp(y))?);
        for i in 0..3 {
            let [dx, dz] = flat::toward(i as f32 * 120.0);
            let at = Vec3::new(
                x + dx * def.radius_m * 0.45,
                y + 0.5,
                z + dz * def.radius_m * 0.45,
            );
            self.motes
                .push(world.particles_mut().start(motes(at, def.radius_m * 0.5))?);
        }
        Ok(())
    }

    /// Dawn, or no such night: nothing of them is left.
    fn wither(&mut self, world: &mut World) -> EngineResult<()> {
        if let Some(parts) = self.parts.take() {
            for set in [parts.stems, parts.petals, parts.hearts] {
                world.despawn_lod(set);
            }
        }
        if let Some(lamp) = self.lamp.take() {
            world.remove_lamp(lamp);
        }
        for id in self.motes.drain(..) {
            world.particles_mut().stop(id)?;
        }
        (self.planted, self.planting, self.drawn) = (None, None, None);
        Ok(())
    }
}

/// The flowers round `cell`: the glade's first, the great one at their
/// head, then the stands of the land around.
fn planted(land: &Continent, now: &Happening, def: &MoonNightDef, cell: [i32; 2]) -> Planted {
    let on = |x: f32, z: f32| Vec3::new(x, land.drawn_height(x, z) - 0.02, z);
    let flower = |rng: &mut Rng, foot: Vec3| Flower {
        foot,
        tall: rng.range(TALL_M),
        yaw: rng.range([0.0, 360.0]),
        lean: rng.range([2.0, 16.0]),
        late: rng.f32(),
    };
    let mut rng = Rng::new(now.seed() ^ 0x3003);
    let [x, _, z] = now.at;
    let great = Flower {
        tall: TALL_M[1] * GREAT,
        lean: 3.0,
        late: 1.0,
        ..flower(&mut rng, on(x, z))
    };
    let mut flowers = vec![great];
    // In twos and threes, thinner towards the edge.
    while flowers.len() < def.flowers as usize {
        let far = 1.1 + (def.radius_m - 1.1) * rng.f32().powf(0.8);
        let [dx, dz] = flat::toward(rng.range([0.0, 360.0])).map(|v| v * far);
        for _ in 0..1 + (rng.f32() * 3.0) as usize {
            let foot = on(
                x + dx + rng.range([-0.45, 0.45]),
                z + dz + rng.range([-0.45, 0.45]),
            );
            flowers.push(flower(&mut rng, foot));
        }
    }
    for i in -CELLS..=CELLS {
        for k in -CELLS..=CELLS {
            let own = [cell[0] + i, cell[1] + k];
            let of = (own[0] as u32 as u64) << 32 | own[1] as u32 as u64;
            let mut rng = Rng::new(now.seed() ^ of.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mid = own.map(|c| (c as f32 + 0.15 + 0.7 * rng.f32()) * CELL_M);
            let count = rng.range(STAND) as usize;
            let grows = rng.f32() < STANDS
                && flat::dist(mid, now.at) > def.radius_m * 2.0
                && open_walk(land, mid, None)
                && land
                    .road_at(mid[0], mid[1])
                    .is_none_or(|r| r.distance > r.width_m + 1.5)
                && land.rock_at(mid[0], mid[1]).is_none();
            for _ in 0..if grows { count } else { 0 } {
                let far = 2.2 * rng.f32().sqrt();
                let [dx, dz] = flat::toward(rng.range([0.0, 360.0])).map(|v| v * far);
                flowers.push(flower(&mut rng, on(mid[0] + dx, mid[1] + dz)));
            }
        }
    }
    Planted { cell, flowers }
}

/// Where the flower sits on a stem a metre long.
const HEAD: Vec3 = Vec3::new(0.0, 0.92, 0.1);

/// Stem with leaves, one petal and the heart, of a flower a metre tall.
fn meshes() -> EngineResult<[PreparedMesh; 3]> {
    Ok([stem()?.prepare(), petal()?.prepare(), heart()?.prepare()])
}

/// A strip seen from both sides: rows of points from its foot to its tip.
fn sheet(
    m: &mut Mesh,
    rows: &[Vec<(Vec3, [f32; 2])>],
    shade: impl Fn([f32; 2]) -> Color,
) -> EngineResult<()> {
    for back in [false, true] {
        let mut ids = vec![];
        for row in rows {
            let mut line = vec![];
            for &(p, uv) in row {
                let id = m.add_point(p)?;
                m.set_point_color(id, shade(uv))?;
                m.set_point_uv(id, uv)?;
                line.push(id);
            }
            ids.push(line);
        }
        for pair in ids.windows(2) {
            for k in 0..pair[0].len() - 1 {
                let (a, b, c, d) = (pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k]);
                if back {
                    m.add_quad(d, c, b, a)?;
                } else {
                    m.add_quad(a, b, c, d)?;
                }
            }
        }
    }
    Ok(())
}

/// One petal, upright on its foot and hollow towards the heart: broad above
/// the middle, with a wavy, notched rim.
fn petal() -> EngineResult<Mesh> {
    const ROWS: usize = 9;
    const HALF: i32 = 4;
    let [long, half] = PETAL;
    let rows: Vec<Vec<_>> = (0..=ROWS)
        .map(|r| {
            let t = r as f32 / ROWS as f32;
            let wide =
                half * (0.16 + 0.84 * (t * 1.35).min(1.0).powf(0.75)) * (1.0 - t.powi(5) * 0.72);
            (-HALF..=HALF)
                .map(|k| {
                    let u = k as f32 / HALF as f32;
                    let notch = t * t * (0.05 * (1.0 - u * u) - 0.035 * (u * 7.0).cos().abs());
                    let y = long * (t + notch - 0.13 * t * u * u);
                    // It curls in at the sides and out at the tip.
                    let z = half
                        * (0.75 * (t * 2.4).sin().max(-0.2) - 0.55 * u * u * (1.0 - 0.5 * t))
                        + 0.05 * t.powi(4);
                    let wave = 0.012 * t * (u * 5.0 + t * 6.0).sin();
                    (Vec3::new(u * wide, y, z * 0.7 + wave), [u, t])
                })
                .collect()
        })
        .collect();
    let mut m = Mesh::new();
    sheet(&mut m, &rows, |[u, t]| {
        let pale = rgb(214, 226, 250).lerp(rgb(138, 164, 226), (1.0 - t).powi(2));
        pale.lerp(rgb(164, 170, 214), u.abs().powi(3) * 0.5)
    })?;
    Ok(m)
}

fn stem() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    // The stem bows towards +Z and is thickest under the flower.
    let at = |t: f32| Vec3::new(0.0, HEAD.y * t, HEAD.z * t * t);
    let rings: Vec<Vec<_>> = (0..=6)
        .map(|r| {
            let t = r as f32 / 6.0;
            let thick = 0.011 + 0.011 * t.powi(8) + 0.004 * (1.0 - t);
            (0..=5)
                .map(|k| {
                    let a = -(k as f32) / 5.0 * TAU;
                    (
                        at(t) + Vec3::new(a.cos(), 0.0, a.sin()) * thick,
                        [k as f32 / 5.0, t],
                    )
                })
                .collect()
        })
        .collect();
    sheet(&mut m, &rings, |[_, t]| {
        rgb(62, 92, 62).lerp(rgb(150, 172, 178), t * t)
    })?;
    // Long leaves from the foot, arching over and folded along the middle.
    for i in 0..6 {
        let yaw = i as f32 * 1.13 + 0.4;
        let (out, long) = (
            Vec3::new(yaw.sin(), 0.0, yaw.cos()),
            0.5 + 0.13 * ((i * 5) % 4) as f32,
        );
        let side = Vec3::new(out.z, 0.0, -out.x);
        let rows: Vec<Vec<_>> = (0..=7)
            .map(|r| {
                let t = r as f32 / 7.0;
                let mid = out * long * (0.12 * t + 0.62 * t * t)
                    + Vec3::Y * long * (1.25 * t - 0.95 * t * t);
                let wide = 0.03 * (t * 3.6 + 0.35).sin().max(0.02) * (1.0 - t).powf(0.35);
                [-1.0f32, 0.0, 1.0]
                    .map(|u| (mid + side * wide * u + Vec3::Y * 0.012 * u.abs(), [u, t]))
                    .to_vec()
            })
            .collect();
        sheet(&mut m, &rows, |[u, t]| {
            rgb(38, 66, 40)
                .lerp(rgb(104, 136, 92), t)
                .lerp(rgb(132, 156, 122), (1.0 - u.abs()) * 0.4)
        })?;
    }
    Ok(m)
}

/// Threads with beads on them, in the middle of the flower.
fn heart() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let out = 0.012 + 0.018 * (i as f32 / 9.0);
        let foot = Vec3::new(a.sin(), 0.0, a.cos()) * out;
        let tip = foot * 2.2 + Vec3::Y * (0.15 - 0.004 * i as f32);
        let side = Vec3::new(foot.z, 0.0, -foot.x).normalize() * 0.0028;
        let row = |p: Vec3, t: f32| vec![(p - side, [0.0, t]), (p + side, [0.0, t])];
        sheet(&mut m, &[row(foot, 0.5), row(tip, 0.3)], |_| {
            rgb(220, 230, 255)
        })?;
        m.append_translated(&bead(tip)?, Vec3::ZERO)?;
    }
    Ok(m)
}

fn bead(at: Vec3) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let r = 0.011;
    let rings: Vec<Vec<_>> = (0..=4)
        .map(|j| {
            let v = j as f32 / 4.0 * TAU * 0.5;
            (0..=5)
                .map(|k| {
                    let a = -(k as f32) / 5.0 * TAU;
                    let p = Vec3::new(a.cos() * v.sin(), -v.cos() * 1.5, a.sin() * v.sin()) * r;
                    // Its whole surface shines like the foot of a petal.
                    (at + p, [0.0, 0.0])
                })
                .collect()
        })
        .collect();
    sheet(&mut m, &rings, |_| rgb(236, 240, 255))?;
    Ok(m)
}

/// Pollen that drifts up from the glade.
fn motes(at: Vec3, wide: f32) -> ParticleEmitter {
    let (r, g, b) = LIGHT;
    ParticleEmitter::new(at)
        .with_shape(ParticleShape::Sphere)
        .with_blend(ParticleBlend::Additive)
        .with_velocity(Vec3::new(0.05, 0.28, 0.03))
        .with_spread(Vec3::new(wide, 0.25, wide))
        .with_color(rgb(r, g, b))
        .with_secondary_color(rgb(210, 224, 255))
        .with_size(0.022)
        .with_size_variation(0.6)
        .with_emissive_intensity(3.0)
        .with_turbulence(0.5)
        .with_lifetime(8.0)
        .with_rate(5.0)
}
