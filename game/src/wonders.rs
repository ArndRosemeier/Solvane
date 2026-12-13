//! Wonders: places people want to visit for what they see (Arnd,
//! 2026-12-11). Glow-jellies that light the rock they drift past, living
//! mineral veins with a pulse running through them, wisps over still water,
//! glow-worm roofs, geodes and crystals; each found once, marked on the map,
//! written into the Wonders of Veridia book and worth a little experience.
//!
//! Data: `data/wonders.json` (kinds: look, light, text, xp; places: where).
//! A place in a carved dungeon or delve names its chamber; every part is
//! laid out from the carved rock itself (`Warren::open`), never from the
//! file's nominal sizes, so a re-carve moves the wonders with the walls.
//!
//! Engine does the drawing: `living_lights` (jellies, wisps, glow-worm
//! ceilings that carry lamps) and `minerals` (veins, geodes, crystals).
//! [`prepare`] builds every mesh without a world, on a background thread;
//! [`Wonders::spawn`] hands them to Engine behind the loading screen, and
//! [`Wonders::update`] steps the living lights near the player and reports
//! what was found.

use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::dungeon::{PieceKind, Warren};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WondersFile {
    #[serde(default)]
    pub note: String,
    pub kinds: BTreeMap<String, WonderKind>,
    pub places: Vec<WonderPlace>,
    #[serde(default)]
    built_wisps: Vec<BuiltWisps>,
}

/// A stable, built room already has floors. Distances are local metres.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
struct BuiltWisps {
    id: String,
    dungeon: String,
    name: String,
    plate: String,
    about: String,
    offset_m: [f32; 3],
    reach_m: [f32; 3],
    lead_m: [f32; 3],
    color: [u8; 3],
    count: u32,
    found_m: f32,
    xp: f32,
    seed: u64,
}

/// A kind of wonder: its name, its page in the book, its reward and parts.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WonderKind {
    pub name: String,
    /// The book's page about it.
    pub about: String,
    /// Experience for finding one, once.
    pub xp: f32,
    /// Found within this distance (m) with a clear line to its middle.
    pub found_m: f32,
    pub parts: Vec<Part>,
}

/// One wonder somewhere.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WonderPlace {
    pub id: String,
    pub name: String,
    pub kind: String,
    /// The carved dungeon or delve (data/dungeons id) and its chamber.
    pub dungeon: String,
    pub chamber: String,
    #[serde(default)]
    pub seed: u64,
}

/// What a wonder is made of. `at` is a spot in the chamber's own frame as
/// fractions of its half width and half depth (-1..1, +z the way it faces);
/// `reach` and `area` are fractions of its half extents; heights are
/// metres over the floor there.
#[derive(Deserialize, Clone, Debug)]
#[serde(tag = "part", rename_all = "snake_case", deny_unknown_fields)]
pub enum Part {
    Jellies {
        core: [u8; 3],
        skin: [u8; 3],
        count: u32,
        lamps: u32,
        size_m: f32,
        reach: [f32; 3],
        height_m: f32,
        #[serde(default)]
        at: [f32; 2],
    },
    Wisps {
        color: [u8; 3],
        count: u32,
        lamps: u32,
        size_m: f32,
        reach: [f32; 3],
        height_m: f32,
        #[serde(default)]
        at: [f32; 2],
        /// Where one leads a passer-by.
        #[serde(default)]
        lead_to: Option<[f32; 2]>,
    },
    GlowWorms {
        color: [u8; 3],
        spacing_m: f32,
        area: [f32; 2],
        glow: f32,
    },
    Veins {
        colors: [[u8; 3]; 2],
        count: u32,
        length_m: f32,
        width_m: f32,
        glow: f32,
        height_m: f32,
    },
    Geodes {
        crystal: [u8; 4],
        count: u32,
        size_m: f32,
        /// How far over the floor they lie (fraction of the half extents).
        spread: f32,
        glow: f32,
    },
    Crystals {
        crystal: [u8; 4],
        count: u32,
        points: u32,
        size_m: f32,
        spread: f32,
        glow: f32,
    },
    Motes {
        color: [u8; 3],
        rate: f32,
        spread: [f32; 3],
        height_m: f32,
    },
}

impl WondersFile {
    pub fn load(data: &Path) -> Result<WondersFile, String> {
        let p = data.join("wonders.json");
        let f: WondersFile = crate::data_file::read_json(&p)?;
        let mut ids = BTreeSet::new();
        for pl in &f.places {
            if !f.kinds.contains_key(&pl.kind) {
                return Err(format!("wonders.json: {} has no kind {:?}", pl.id, pl.kind));
            }
            if !ids.insert(&pl.id) {
                return Err(format!("wonders.json: {} twice", pl.id));
            }
        }
        for pl in &f.built_wisps {
            if !ids.insert(&pl.id)
                || !f.kinds.contains_key(&pl.plate)
                || pl.count == 0
                || pl.found_m <= 0.
                || pl.xp < 0.
                || pl.reach_m.iter().any(|r| *r <= 0.)
            {
                return Err(format!("invalid built Wonder {}", pl.id));
            }
        }
        Ok(f)
    }
}

fn col(c: [u8; 3]) -> Color {
    rgb(c[0], c[1], c[2])
}

fn col4(c: [u8; 4]) -> Color {
    rgba(c[0], c[1], c[2], c[3])
}

/// A chamber's middle, half extents and yaw.
struct Room {
    mid: Vec3,
    half: Vec3,
    yaw_deg: f32,
}

impl Room {
    fn find(w: &Warren, chamber: &str) -> Result<Room, String> {
        let d = (w.file().pieces.iter())
            .find(|d| d.id == chamber)
            .ok_or_else(|| format!("wonders: {} has no piece {chamber:?}", w.id()))?;
        let PieceKind::Chamber {
            at, size, yaw_deg, ..
        } = &d.kind
        else {
            return Err(format!("wonders: {}/{chamber} is not a chamber", w.id()));
        };
        Ok(Room {
            mid: Vec3::from_array(*at),
            half: Vec3::from_array(*size),
            yaw_deg: *yaw_deg,
        })
    }

    /// A spot of the chamber's frame (fractions) on the map.
    fn map(&self, at: [f32; 2]) -> Vec3 {
        let (s, c) = self.yaw_deg.to_radians().sin_cos();
        let l = [at[0] * self.half.x, at[1] * self.half.z];
        self.mid + Vec3::new(l[0] * c + l[1] * s, 0.0, -l[0] * s + l[1] * c)
    }

    /// The floor under a spot, or the chamber's own floor guess.
    fn floor(&self, w: &Warren, p: Vec3) -> f32 {
        w.floor_below([p.x, self.mid.y + 2.0, p.z], 6.0)
            .unwrap_or(self.mid.y)
    }
}

/// Open air in a warren: inside the carve by `margin`, over its water.
pub fn air_in(w: &Warren, p: Vec3, margin: f32) -> bool {
    if w.open(p.to_array()) < margin {
        return false;
    }
    match w.water_level(p.x, p.z) {
        Some(l) => p.y > l + 0.3,
        None => true,
    }
}

/// The rock nearest `p`, with its normal out into the air, from the carved
/// field: a few steps down its slope.
pub fn rock_near(w: &Warren, p: Vec3) -> Option<(Vec3, Vec3)> {
    let f = |q: Vec3| w.open(q.to_array());
    let grad = |q: Vec3| {
        let h = 0.12;
        Vec3::new(
            f(q + Vec3::X * h) - f(q - Vec3::X * h),
            f(q + Vec3::Y * h) - f(q - Vec3::Y * h),
            f(q + Vec3::Z * h) - f(q - Vec3::Z * h),
        )
        .normalize_or_zero()
    };
    let mut q = p;
    for _ in 0..6 {
        let d = f(q);
        if d < -50.0 {
            return None;
        }
        let n = grad(q);
        if n == Vec3::ZERO {
            return None;
        }
        q -= n * d;
        if d.abs() < 0.03 {
            break;
        }
    }
    if f(q).abs() > 0.15 || q.distance(p) > 2.5 {
        return None;
    }
    let n = grad(q);
    (n != Vec3::ZERO).then_some((q + n * 0.02, n))
}

/// Walks from `from` along `dir` through the air until the rock.
fn wall_along(w: &Warren, from: Vec3, dir: Vec3, max: f32) -> Option<Vec3> {
    let mut t = 0.0;
    while t < max {
        let p = from + dir * t;
        if w.open(p.to_array()) < 0.0 {
            return Some(p);
        }
        t += 0.2;
    }
    None
}

/// A wonder's place found and ready: where it is, what it is called.
#[derive(Clone, Debug)]
pub struct Site {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub kind_name: String,
    pub about: String,
    pub xp: f32,
    pub dungeon: String,
    /// Its middle, a man's height over the floor.
    pub centre: Vec3,
    pub found_m: f32,
}

/// Everything built for the wonders, with no world yet (Send).
pub struct PreparedWonders {
    sites: Vec<Site>,
    built: BTreeMap<String, crate::host::BuiltCover>,
    swarms: Vec<PreparedSwarm>,
    ceilings: Vec<PreparedCeiling>,
    /// Meshes and where they stand; with a vein pulse look when a vein.
    meshes: Vec<(Mesh, Vec<Place>, Option<VeinLook>)>,
    lamps: Vec<Lamp>,
    motes: Vec<ParticleEmitter>,
}

impl PreparedWonders {
    /// Register the actual walls used for combat. A light on the other side
    /// of a wall must not grant a discovery.
    pub fn with_built_site(
        mut self,
        file: &WondersFile,
        site: &crate::dungeon::keep::SiteRules,
    ) -> Result<Self, String> {
        let (origin, cover) = site.wonder_frame();
        let id = crate::dungeon::keep::SITE;
        for w in &file.built_wisps {
            if w.dungeon != id {
                return Err(format!("unknown built dungeon {}", w.dungeon));
            }
            let centre = origin + Vec3::from_array(w.offset_m);
            let swarm = Swarm::new(Drifter::Wisp, centre)
                .look(LivingLook::wisp(col(w.color)))
                .reach(Vec3::from_array(w.reach_m))
                .count(w.count)
                .lamps(w.count.min(2))
                .seed(w.seed)
                .lead_to(Some(origin + Vec3::from_array(w.lead_m)));
            self.swarms
                .push(swarm.prepare().map_err(|e| e.to_string())?);
            self.sites.push(Site {
                id: w.id.clone(),
                name: w.name.clone(),
                kind: w.plate.clone(),
                kind_name: "Stable wisps".into(),
                about: w.about.clone(),
                xp: w.xp,
                dungeon: w.dungeon.clone(),
                centre,
                found_m: w.found_m,
            });
        }
        self.built.insert(id.into(), cover);
        Ok(self)
    }
}

fn rng(seed: u64) -> impl FnMut() -> f32 {
    let mut s = seed ^ 0x2545_F491_4F6C_DD1D;
    move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Builds every wonder of the file in the given warrens (no world: run it
/// on a background thread). An error names the place and what is wrong.
pub fn prepare(file: &WondersFile, warrens: &[Arc<Warren>]) -> Result<PreparedWonders, String> {
    let mut out = PreparedWonders {
        sites: vec![],
        built: BTreeMap::new(),
        swarms: vec![],
        ceilings: vec![],
        meshes: vec![],
        lamps: vec![],
        motes: vec![],
    };
    for pl in &file.places {
        let Some(w) = warrens.iter().find(|w| w.id() == pl.dungeon) else {
            return Err(format!(
                "wonders: {} is in unknown dungeon {:?}",
                pl.id, pl.dungeon
            ));
        };
        let kind = &file.kinds[&pl.kind];
        let room = Room::find(w, &pl.chamber)?;
        let mid = room.map([0.0, 0.0]);
        // Over a pool, its water is the floor one sees from.
        let floor = room
            .floor(w, mid)
            .max(w.water_level(mid.x, mid.z).unwrap_or(f32::MIN));
        out.sites.push(Site {
            id: pl.id.clone(),
            name: pl.name.clone(),
            kind: pl.kind.clone(),
            kind_name: kind.name.clone(),
            about: kind.about.clone(),
            xp: kind.xp,
            dungeon: pl.dungeon.clone(),
            centre: Vec3::new(mid.x, floor + 1.6, mid.z),
            found_m: kind.found_m,
        });
        let mut r = rng(pl.seed.wrapping_add(1));
        for (k, part) in kind.parts.iter().enumerate() {
            let seed = pl.seed.wrapping_mul(31).wrapping_add(k as u64);
            let err = |e: EngineError| format!("wonders: {} part {k}: {e}", pl.id);
            match part {
                Part::Jellies {
                    core,
                    skin,
                    count,
                    lamps,
                    size_m,
                    reach,
                    height_m,
                    at,
                } => {
                    let p = room.map(*at);
                    let home = Vec3::new(p.x, room.floor(w, p) + height_m, p.z);
                    let look = LivingLook {
                        size_m: *size_m,
                        ..LivingLook::jelly(col(*core), col(*skin))
                    };
                    let s = Swarm::new(Drifter::Jelly, home)
                        .look(look)
                        .reach(Vec3::from_array(*reach) * room.half)
                        .count(*count)
                        .lamps(*lamps)
                        .seed(seed);
                    out.swarms.push(s.prepare().map_err(err)?);
                }
                Part::Wisps {
                    color,
                    count,
                    lamps,
                    size_m,
                    reach,
                    height_m,
                    at,
                    lead_to,
                } => {
                    let p = room.map(*at);
                    // Over water: the water's level is the floor.
                    let base = w.water_level(p.x, p.z).unwrap_or_else(|| room.floor(w, p));
                    let home = Vec3::new(p.x, base + height_m, p.z);
                    let lead = lead_to.map(|l| {
                        let q = room.map(l);
                        let b = w.water_level(q.x, q.z).unwrap_or_else(|| room.floor(w, q));
                        Vec3::new(q.x, b + 1.0, q.z)
                    });
                    let look = LivingLook {
                        size_m: *size_m,
                        ..LivingLook::wisp(col(*color))
                    };
                    let s = Swarm::new(Drifter::Wisp, home)
                        .look(look)
                        .reach(Vec3::from_array(*reach) * room.half)
                        .count(*count)
                        .lamps(*lamps)
                        .seed(seed)
                        .lead_to(lead);
                    out.swarms.push(s.prepare().map_err(err)?);
                }
                Part::GlowWorms {
                    color,
                    spacing_m,
                    area,
                    glow,
                } => {
                    // A grid over the chamber; up from the floor to the roof.
                    let mut points = vec![];
                    let n = [
                        (room.half.x * area[0] / spacing_m).ceil() as i32,
                        (room.half.z * area[1] / spacing_m).ceil() as i32,
                    ];
                    for i in -n[0]..=n[0] {
                        for j in -n[1]..=n[1] {
                            let fx = (i as f32 + r() - 0.5) / n[0].max(1) as f32 * area[0];
                            let fz = (j as f32 + r() - 0.5) / n[1].max(1) as f32 * area[1];
                            // Drifts: thin out where a slow wave is low.
                            if (fx * 5.0 + seed as f32).sin() * (fz * 4.0).cos() < -0.35 {
                                continue;
                            }
                            let p = room.map([fx, fz]);
                            let Some(f) = w.floor_below([p.x, room.mid.y + 2.0, p.z], 6.0) else {
                                continue;
                            };
                            if let Some(top) =
                                wall_along(w, Vec3::new(p.x, f + 1.0, p.z), Vec3::Y, 30.0)
                            {
                                if let Some((q, n)) = rock_near(w, top) {
                                    if n.y < -0.4 {
                                        points.push(q);
                                    }
                                }
                            }
                        }
                    }
                    if points.is_empty() {
                        return Err(format!(
                            "wonders: {}: no roof found for the glow-worms",
                            pl.id
                        ));
                    }
                    let c = GlowCeiling {
                        color: col(*color),
                        glow: *glow,
                        seed,
                        ..GlowCeiling::new(points)
                    };
                    out.ceilings.push(c.prepare().map_err(err)?);
                }
                Part::Veins {
                    colors,
                    count,
                    length_m,
                    width_m,
                    glow,
                    height_m,
                } => {
                    let look = VeinLook {
                        colors: [col(colors[0]), col(colors[1])],
                        width_m: *width_m,
                        length_m: *length_m,
                        glow: *glow,
                        ..VeinLook::default()
                    };
                    let mut grown = 0;
                    for v in 0..*count * 3 {
                        if grown == *count {
                            break;
                        }
                        let a = (v as f32 / *count as f32 + r() * 0.3) * std::f32::consts::TAU;
                        let from = Vec3::new(mid.x, floor + height_m, mid.z);
                        let dir = Vec3::new(a.cos(), 0.0, a.sin());
                        let Some(hit) = wall_along(w, from, dir, 30.0) else {
                            continue;
                        };
                        let surface = |p: Vec3| rock_near(w, p);
                        let up = Vec3::new(r() - 0.5, 1.0, r() - 0.5);
                        if let Ok(m) = grow_veins(hit, up, &look, seed + v as u64, &surface) {
                            out.meshes
                                .push((m, vec![Place::new(0.0, 0.0, 0.0)], Some(look)));
                            grown += 1;
                        }
                    }
                    if grown == 0 {
                        return Err(format!("wonders: {}: no wall for the veins", pl.id));
                    }
                }
                Part::Geodes {
                    crystal,
                    count,
                    size_m,
                    spread,
                    glow,
                } => {
                    let look = CrystalLook {
                        crystal: col4(*crystal),
                        size_m: *size_m,
                        glow: *glow,
                        ..CrystalLook::default()
                    };
                    let g = geode(&look, seed).map_err(err)?;
                    let places = floor_spots(w, &room, *count, *spread, &mut r)
                        .into_iter()
                        .map(|(p, s)| {
                            Place::new(p.x, p.y + 0.18 * s * size_m, p.z)
                                .with_pitch_deg(15.0 + 25.0 * r())
                                .with_yaw_deg(360.0 * r())
                                .with_scale(s)
                        })
                        .collect::<Vec<_>>();
                    if let Some(p) = places.first() {
                        out.lamps.push(
                            Lamp::point(p.position + Vec3::Y * 0.6, look.crystal, 0.5, 3.5)
                                .shadows(false),
                        );
                    }
                    out.meshes.push((g.rind, places.clone(), None));
                    out.meshes.push((g.crystals, places, None));
                }
                Part::Crystals {
                    crystal,
                    count,
                    points,
                    size_m,
                    spread,
                    glow,
                } => {
                    let look = CrystalLook {
                        crystal: col4(*crystal),
                        size_m: *size_m,
                        glow: *glow,
                        ..CrystalLook::default()
                    };
                    let m = crystal_cluster(&look, *points, seed).map_err(err)?;
                    let places = floor_spots(w, &room, *count, *spread, &mut r)
                        .into_iter()
                        .map(|(p, s)| {
                            out.lamps.push(
                                Lamp::point(p + Vec3::Y * size_m, look.crystal, 0.6, 4.5)
                                    .shadows(false),
                            );
                            Place::new(p.x, p.y, p.z)
                                .with_yaw_deg(360.0 * r())
                                .with_scale(s)
                        })
                        .collect();
                    out.meshes.push((m, places, None));
                }
                Part::Motes {
                    color,
                    rate,
                    spread,
                    height_m,
                } => {
                    let at = Vec3::new(mid.x, floor + height_m, mid.z);
                    let e = ParticleEmitter::new(at)
                        .with_seed(seed as u32)
                        .with_rate(*rate)
                        .with_lifetime(6.0)
                        .with_shape(ParticleShape::Sphere)
                        .with_spread(Vec3::from_array(*spread) * room.half)
                        .with_velocity(Vec3::new(0.0, 0.08, 0.0))
                        .with_velocity_jitter(Vec3::splat(0.05))
                        .with_drag(0.5)
                        .with_size(0.02)
                        .with_size_variation(0.5)
                        .with_size_over_life(SizeOverLife::FadeInOut)
                        .with_silhouette(ParticleSilhouette::SoftOrb)
                        .with_blend(ParticleBlend::Additive)
                        .with_color(col(*color))
                        .with_secondary_color(rgb(255, 255, 255))
                        .with_emissive_intensity(2.5)
                        .validate()
                        .map_err(err)?;
                    out.motes.push(e);
                }
            }
        }
    }
    Ok(out)
}

/// Spots on the floor near the walls (things lie where nobody walks):
/// (point, size factor).
fn floor_spots(
    w: &Warren,
    room: &Room,
    count: u32,
    spread: f32,
    r: &mut impl FnMut() -> f32,
) -> Vec<(Vec3, f32)> {
    let mut out = vec![];
    for _ in 0..count * 8 {
        if out.len() as u32 == count {
            break;
        }
        let a = r() * std::f32::consts::TAU;
        let f = [a.cos() * spread, a.sin() * spread];
        let p = room.map(f);
        let Some(y) = w.floor_below([p.x, room.mid.y + 2.0, p.z], 6.0) else {
            continue;
        };
        let q = Vec3::new(p.x, y, p.z);
        // Room for it: air a little over the floor all round.
        if !air_in(w, q + Vec3::Y * 0.5, 0.3) {
            continue;
        }
        out.push((q, 0.6 + 0.6 * r()));
    }
    out
}

/// The wonders in the world.
pub struct Wonders {
    pub sites: Vec<Site>,
    built: BTreeMap<String, crate::host::BuiltCover>,
    lights: LivingLights,
    warrens: Vec<Arc<Warren>>,
}

impl Wonders {
    /// Hands the prepared wonders to Engine (behind the loading screen).
    pub fn spawn(
        world: &mut World,
        prepared: PreparedWonders,
        warrens: Vec<Arc<Warren>>,
    ) -> EngineResult<Wonders> {
        let mut lights = LivingLights::new();
        for s in prepared.swarms {
            lights.add(world, s)?;
        }
        for c in prepared.ceilings {
            lights.add_ceiling(world, c)?;
        }
        let mut pulses: Vec<(VeinLook, CustomMaterialId)> = vec![];
        for (mesh, places, vein) in prepared.meshes {
            if let Some(look) = vein {
                let mat = match pulses.iter().find(|(l, _)| *l == look) {
                    Some((_, m)) => *m,
                    None => {
                        let m = world.add_material(vein_material(&look))?;
                        pulses.push((look, m));
                        m
                    }
                };
                let e = world.spawn(mesh);
                world.set_casts_shadow(e, false)?;
                world.set_custom_material(e, mat)?;
            } else if !places.is_empty() {
                world.spawn_lod_at(vec![LodLevel::new(mesh, 60.0)], &places)?;
            }
        }
        for l in prepared.lamps {
            world.add_lamp(l)?;
        }
        for m in prepared.motes {
            world.particles_mut().start(m)?;
        }
        Ok(Wonders {
            sites: prepared.sites,
            built: prepared.built,
            lights,
            warrens,
        })
    }

    pub fn stats(&self) -> LivingStats {
        self.lights.stats()
    }

    /// Steps the living lights near `focus` (the camera's player) with
    /// `movers` (every player's feet).
    pub fn update(
        &mut self,
        world: &mut World,
        focus: Vec3,
        movers: &[Vec3],
        dt: f32,
    ) -> EngineResult<()> {
        let warrens = &self.warrens;
        let air = |p: Vec3| {
            self.built.values().any(|b| b.air_at(p, 0.35))
                || warrens.iter().any(|w| air_in(w, p, 0.35))
        };
        self.lights.update(world, &air, focus, movers, dt)
    }

    /// The wonders a player at `eye` sees now and has not found (`known`):
    /// near enough and a clear line through the air.
    pub fn in_sight<'a>(&'a self, eye: Vec3, known: &BTreeSet<String>) -> Vec<&'a Site> {
        self.sites
            .iter()
            .filter(|s| !known.contains(&s.id) && s.centre.distance(eye) <= s.found_m)
            .filter(|s| {
                if let Some(cover) = self.built.get(&s.dungeon) {
                    return !cover.blocks(eye, s.centre);
                }
                self.warrens
                    .iter()
                    .find(|w| w.id() == s.dungeon)
                    .is_some_and(|w| w.clear_line(eye.to_array(), s.centre.to_array()))
            })
            .collect()
    }

    /// The map's places for the wonders (charted when found).
    pub fn map_places(&self) -> Vec<crate::world_map::MapPlace> {
        self.sites
            .iter()
            .map(|s| crate::world_map::MapPlace {
                id: s.id.clone(),
                name: s.name.clone(),
                kind: "wonder".into(),
                size: None,
                at: [s.centre.x, s.centre.z],
                // Found only by seeing it: never by passing within the
                // chart's place reach (the map marks it once found).
                footprint_m: -1000.0,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every wonder of the file is laid out in the real dungeons: parts
    /// find their walls, floors and roofs, and the living lights start in
    /// open air.
    #[test]
    #[ignore = "slow: 1003 ms here, over the 100 ms fast-test limit"]
    fn wonders_lay_out_in_their_dungeons() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let file = WondersFile::load(&data).unwrap();
        let warrens: Vec<Arc<Warren>> = Warren::load_all(&data.join("dungeons"))
            .unwrap()
            .into_iter()
            .map(Arc::new)
            .collect();
        let p = prepare(&file, &warrens).unwrap();
        assert_eq!(p.sites.len(), file.places.len());
        for s in &p.sites {
            let w = warrens.iter().find(|w| w.id() == s.dungeon).unwrap();
            assert!(air_in(w, s.centre, 0.2), "{} centre in rock", s.id);
        }
        assert!(!p.swarms.is_empty() && !p.ceilings.is_empty());
        assert!(p.meshes.iter().any(|m| m.2.is_some()), "no veins grew");
        for s in &p.swarms {
            let sw = s.swarm();
            let w = &warrens[0];
            assert!(
                air_in(w, sw.home, 0.3),
                "swarm home {:?} not in air",
                sw.home
            );
        }
    }

    #[test]
    fn wonders_file_reads() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let f = WondersFile::load(&data).unwrap();
        assert!(!f.places.is_empty());
    }
}
