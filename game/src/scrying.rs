//! The scrying chamber behind the character screens: an alcove on the
//! title observatory's wall, where a great round moon-glass mirror in a
//! brass astrolabe frame shows the homeland of the chosen people.
//!
//! Composition from the concept view `calibration/front_end/concept/
//! b_mirror.webp` (Arnd's pick, 2026-12-08): the figure on its dais in the
//! middle, the mirror rising behind it, candles on brass stands either
//! side, the observatory's stone round about.
//!
//! The chamber is built in a frame of its own (the [`Anchor`]): the dais at
//! the origin, the figure facing +Z towards the camera, the mirror behind
//! it at -Z. The homeland pictures (`assets/front/homeland_<people>.webp`,
//! painted with Meta Muse from the world bible's capitals) hang behind a
//! round hole in a stone wall, so they can drift slowly behind it; a glass
//! disc in the hole carries the cracks, the frost at the rim and the mist
//! that rises when the mirror turns to another land.

use crate::title::{
    brass_colour, candle_breath, ease, face, lathe, lit, panel, torus, Facing, Picture, BRASS_WGSL,
    CANDLE, CRACKS_WGSL, FLAME_WGSL, GLOW_GAIN, LAMP_GAIN, OPEN_AZ, STONE_WGSL,
};
use engine::prelude::*;
use std::collections::BTreeMap;
use std::path::Path;

/// Where the dais stands in the title room's own frame (its wall is
/// [`crate::title::ROOM_R`] round the middle; the title's camera looks the
/// other way, so the alcove is never in the title's shot).
pub const DAIS_IN_ROOM: Vec3 = Vec3::new(0.0, 0.0, 7.3);

/// The chamber's frame in the world: a point in the chamber is turned by
/// `yaw` and moved to `origin`.
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    pub origin: Vec3,
    pub yaw: f32,
}

impl Default for Anchor {
    fn default() -> Self {
        Anchor {
            origin: Vec3::ZERO,
            yaw: 0.0,
        }
    }
}

impl Anchor {
    /// The alcove of the title room turned by `turn` degrees: the dais at
    /// [`DAIS_IN_ROOM`], the figure facing the room's middle.
    pub fn in_room(turn: f32) -> Anchor {
        Anchor {
            origin: Quat::from_rotation_y(turn.to_radians()) * DAIS_IN_ROOM,
            yaw: turn + 180.0,
        }
    }

    pub fn p(&self, v: Vec3) -> Vec3 {
        Quat::from_rotation_y(self.yaw.to_radians()) * v + self.origin
    }

    pub fn dir(&self, v: Vec3) -> Vec3 {
        Quat::from_rotation_y(self.yaw.to_radians()) * v
    }

    /// A place at chamber point `v`, turned `yaw` degrees in the chamber.
    pub fn place(&self, v: Vec3, yaw: f32) -> Place {
        let p = self.p(v);
        Place::new(p.x, p.y, p.z).with_yaw_deg(yaw + self.yaw)
    }
}

// The mirror (chamber frame).
/// Front face of the wall the mirror is set in.
const WALL_Z: f32 = -2.0;
/// How deep the hole runs before the picture.
const REVEAL: f32 = 0.34;
const WALL_HALF_W: f32 = 3.0;
const WALL_H: f32 = 5.0;
/// The mirror's middle and radius.
const MIRROR_Y: f32 = 2.08;
const MIRROR_R: f32 = 1.62;
/// The pictures are this wide (square), a margin round the hole to drift in.
const PICTURE_W: f32 = 3.9;
/// Seconds the mist takes to rise; the land changes at its height.
const MIST_UP: f32 = 0.38;
const MIST_DOWN: f32 = 0.7;
/// How bright the land in the mirror is (the room's brightest thing).
const LAND_GLOW: f32 = 1.25;

/// Polished dark floor stone: big slabs with fine seams, glossy enough to
/// hold the mirror and the candles (screen-space reflections).
const FLOOR_WGSL: &str = r#"
fn fh(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn fnz(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(fh(i), fh(i + vec2<f32>(1.0, 0.0)), u.x), mix(fh(i + vec2<f32>(0.0, 1.0)), fh(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let p = m.object_pos.xz;
    let cell = floor(p / 1.6);
    let f = fract(p / 1.6);
    let seam = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
    let joint = smoothstep(0.0, 0.01, seam);
    let vein = fnz(p * 1.7 + cell * 5.3) * 0.6 + fnz(p * 6.0) * 0.4;
    let shade = 0.75 + 0.4 * fh(cell);
    o.color = vec4<f32>(base.color.rgb * shade * (0.8 + 0.4 * vein) * mix(0.4, 1.0, joint), 1.0);
    // Worn: duller where feet go (round the dais) and in the joints.
    let r = length(p);
    let worn = 1.0 - smoothstep(1.7, 3.2, r);
    o.roughness = mix(0.5, mix(0.1, 0.3, worn) + 0.12 * fnz(p * 3.0), joint);
    o.metallic = 0.0;
    return o;
}
"#;

/// The mirror's glass: nearly clear in the middle, frosted and cracked
/// towards the rim, a cool light in the cracks; mist (params[0].x) rises
/// as a slow swirl when the land changes. params[0].y seed, .z radius.
const GLASS_WGSL: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let q = m.object_pos.xy / m.params[0].z;
    let r = length(q);
    let mist = m.params[0].x;
    let c = max(cracks(q * 3.4 + vec2<f32>(m.params[0].y * 7.0, 1.3)), 0.6 * cracks(q * 7.5 + vec2<f32>(3.1, m.params[0].y)));
    let rim = smoothstep(0.62, 1.0, r);
    let ang = atan2(q.y, q.x);
    let swirl = 0.5 + 0.5 * sin(ang * 3.0 + r * 7.0 - m.time * 0.9);
    let breathe = 0.85 + 0.15 * sin(m.time * 0.7);
    let crack = c * (0.25 + 0.75 * rim);
    let a = clamp(0.03 + 0.4 * crack + 0.32 * rim * rim + mist * (0.78 + 0.2 * swirl), 0.0, 0.97);
    let cool = vec3<f32>(0.62, 0.75, 1.0);
    o.color = vec4<f32>(cool * 0.2, a);
    o.roughness = 0.06;
    o.metallic = 0.0;
    o.emission = cool * (crack * 0.7 * breathe + rim * rim * 0.12 + mist * (0.45 + 0.35 * swirl));
    return o;
}
"#;

/// A homeland picture: it gives light rather than taking it (a window to
/// a lit place). params[0].x: how bright.
const LAND_WGSL: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    o.color = vec4<f32>(base.color.rgb * 0.02, 1.0);
    o.roughness = 1.0;
    o.metallic = 0.0;
    o.emission = base.color.rgb * m.params[0].x;
    return o;
}
"#;

/// The homeland pictures, read before the window opens.
pub struct Homelands {
    root: std::path::PathBuf,
    pictures: BTreeMap<String, (Picture, Color)>,
}

impl Homelands {
    /// `assets/front/homeland_<people>.webp` for each people.
    pub fn load(root: &Path, peoples: &[&str]) -> EngineResult<Homelands> {
        let mut pictures = BTreeMap::new();
        for &p in peoples {
            let pic = Picture::load(&root.join("assets/front").join(format!("homeland_{p}.webp")))?;
            let light = light_of(&pic);
            pictures.insert(p.to_string(), (pic, light));
        }
        Ok(Homelands {
            root: root.to_path_buf(),
            pictures,
        })
    }
}

/// The light a picture throws: its mean colour, brightened to full.
fn light_of(pic: &Picture) -> Color {
    let mut sum = [0f64; 3];
    let n = (pic.w * pic.h) as f64;
    for px in pic.rgba.chunks_exact(4) {
        for c in 0..3 {
            sum[c] += px[c] as f64;
        }
    }
    let mean = sum.map(|s| s / n);
    let top = mean.iter().cloned().fold(1.0, f64::max);
    let k = 255.0 / top;
    // Halfway to white: a tint, not a coloured spotlight.
    let c = mean.map(|m| ((m * k) * 0.6 + 255.0 * 0.4).min(255.0) as u8);
    rgb(c[0], c[1], c[2])
}

struct CandleLight {
    lamp: engine::lamps::LampId,
    flame: EntityId,
    material: CustomMaterialId,
    at: Vec3,
    seed: f32,
}

// The head must block both mirror lights. Otherwise grazing highlights
// shine through the skull onto the inner lips and lashes. Each spot takes
// one shadow view within the existing room budget.
fn mirror_lights(anchor: Anchor, tint: Color, mist: f32) -> [Lamp; 2] {
    [
        Lamp::spot(
            anchor.p(Vec3::new(0.0, MIRROR_Y + 0.4, WALL_Z + 0.25)),
            anchor.dir(Vec3::new(0.0, -0.35, 1.0)),
            50.0,
            tint,
            (30.0 + 14.0 * mist) * GLOW_GAIN,
            9.0,
        )
        .shadows(true),
        Lamp::spot(
            anchor.p(Vec3::new(0.0, MIRROR_Y, WALL_Z + 0.15)),
            anchor.dir(Vec3::new(0.0, -0.75, 1.0)),
            65.0,
            tint,
            (14.0 + 8.0 * mist) * GLOW_GAIN,
            7.0,
        )
        .shadows(true),
    ]
}

#[test]
fn the_figure_occludes_the_mirror_even_while_the_land_changes() {
    for mist in [0.0, 0.5, 1.0] {
        for light in mirror_lights(Anchor::in_room(0.0), Color::WHITE, mist) {
            assert!(light.shadows);
            assert!(matches!(light.shape, engine::lamps::LampShape::Spot { .. }));
        }
    }
}

/// The built chamber.
pub struct Chamber {
    anchor: Anchor,
    entities: Vec<EntityId>,
    lamps: Vec<engine::lamps::LampId>,
    fog: Vec<engine::local_fog::LocalFogId>,
    candles: Vec<CandleLight>,
    /// One picture entity per people, all spawned at start (only one shows).
    lands: BTreeMap<String, EntityId>,
    land_light: BTreeMap<String, Color>,
    land_material: CustomMaterialId,
    glass: CustomMaterialId,
    /// The mirror's light on the figure's back and on the floor before it
    /// (tinted by the land).
    rim: engine::lamps::LampId,
    wash: engine::lamps::LampId,
    motes: Vec<engine::particles::EmitterId>,
    /// The land shown now, and the one the mirror is turning to (since when).
    shown: Option<String>,
    turning: Option<(String, f32)>,
    built_at: f32,
}

/// Where hidden pictures wait (far under the floor).
const HIDDEN: Vec3 = Vec3::new(0.0, -200.0, 0.0);

impl Chamber {
    pub fn build(
        world: &mut World,
        anchor: Anchor,
        homelands: &Homelands,
        now: f32,
    ) -> EngineResult<Chamber> {
        let mut c = Chamber {
            anchor,
            entities: vec![],
            lamps: vec![],
            fog: vec![],
            candles: vec![],
            lands: BTreeMap::new(),
            land_light: BTreeMap::new(),
            land_material: world.add_material(
                CustomMaterial::new("front_land", lit(LAND_WGSL))
                    .param(0, [LAND_GLOW, 0.0, 0.0, 0.0]),
            )?,
            glass: world.add_material(
                CustomMaterial::new("front_glass", lit(&format!("{CRACKS_WGSL}{GLASS_WGSL}")))
                    .param(0, [0.0, 0.37, MIRROR_R, 0.0])
                    .see_through(),
            )?,
            rim: world.add_lamp(Lamp::point(Vec3::ZERO, Color::WHITE, 0.0, 1.0))?,
            wash: world.add_lamp(Lamp::point(Vec3::ZERO, Color::WHITE, 0.0, 1.0))?,
            motes: vec![],
            shown: None,
            turning: None,
            built_at: now,
        };
        c.lamps.push(c.rim);
        c.lamps.push(c.wash);
        // Dust drifting in the mirror's light.
        let mote_at = c.anchor.p(Vec3::new(0.0, MIRROR_Y - 0.2, WALL_Z + 1.0));
        let motes = ParticleEmitter::new(mote_at)
            .with_rate(9.0)
            .with_shape(engine::particles::ParticleShape::Sphere)
            .with_spread(Vec3::new(1.4, 1.2, 0.9))
            .with_velocity(c.anchor.dir(Vec3::new(0.0, 0.02, 0.06)))
            .with_velocity_jitter(Vec3::new(0.05, 0.04, 0.05))
            .with_silhouette(engine::particles::ParticleSilhouette::SoftOrb)
            .with_blend(engine::particles::ParticleBlend::Additive)
            .with_color(Color::rgba(200, 220, 255, 200))
            .with_secondary_color(Color::rgba(255, 230, 190, 140))
            .with_size(0.012)
            .with_size_variation(0.6)
            .with_size_over_life(engine::particles::SizeOverLife::FadeInOut)
            .with_lifetime(6.0)
            .with_drag(0.3)
            .with_emissive_intensity(2.0 * GLOW_GAIN);
        c.motes.push(world.particles_mut().start(motes)?);
        // The stone matches the room's own (its courses run round the room's
        // middle, the world origin).
        let stone = world.add_material(CustomMaterial::new("front_stone", STONE_WGSL).param(
            0,
            [0.0, 0.0, 0.0, (OPEN_AZ + anchor.yaw - 180.0).to_radians()],
        ))?;
        let brass = world.add_material(
            CustomMaterial::new("front_brass", BRASS_WGSL).param(0, [96.0, 0.0, 0.0, 0.0]),
        )?;
        let brass_plain = world.add_material(
            CustomMaterial::new("front_brass_plain", BRASS_WGSL).param(0, [1.0, 0.0, 0.0, 0.0]),
        )?;

        // ---- the wall with its round hole, piers either side, a cornice
        let wall = c.spawn(world, hole_wall()?, Vec3::ZERO, 0.0)?;
        world.set_custom_material(wall, stone)?;
        let mut piers = Mesh::new();
        let sc = rgb(70, 66, 64);
        for x in [-WALL_HALF_W - 0.2, WALL_HALF_W + 0.2] {
            piers.add_box(
                Vec3::new(x, WALL_H * 0.5, WALL_Z - 0.2),
                Vec3::new(0.5, WALL_H, 0.8),
                sc,
            )?;
            // A plinth and a capital on each pier.
            piers.add_box(
                Vec3::new(x, 0.2, WALL_Z - 0.16),
                Vec3::new(0.66, 0.4, 0.92),
                sc,
            )?;
            piers.add_box(
                Vec3::new(x, WALL_H - 0.12, WALL_Z - 0.16),
                Vec3::new(0.66, 0.24, 0.92),
                sc,
            )?;
        }
        piers.add_box(
            Vec3::new(0.0, WALL_H + 0.16, WALL_Z - 0.2),
            Vec3::new(2.0 * WALL_HALF_W + 1.4, 0.32, 1.0),
            sc,
        )?;
        // A sill under the hole.
        piers.add_box(
            Vec3::new(0.0, MIRROR_Y - MIRROR_R - 0.12, WALL_Z + 0.08),
            Vec3::new(2.4, 0.12, 0.24),
            sc,
        )?;
        let piers = c.spawn(world, piers, Vec3::ZERO, 0.0)?;
        world.set_custom_material(piers, stone)?;

        // ---- a polished floor in the alcove, over the room's own
        let floor_mat = world.add_material(CustomMaterial::new("front_floor", FLOOR_WGSL))?;
        let floor = c.spawn(
            world,
            Shape::cylinder(
                (0.0, 0.0, 0.0),
                (0.0, 1.0, 0.0),
                6.5,
                0.02,
                96,
                rgb(30, 32, 38),
            )?,
            Vec3::new(0.0, 0.01, 0.4),
            0.0,
        )?;
        world.set_custom_material(floor, floor_mat)?;
        // Bookcases in the dark either side, beyond the piers.
        let shelf = Picture::load(&homelands.root.join("assets/title/shelf.webp"))?;
        for side in [-1.0f32, 1.0] {
            let x = side * (WALL_HALF_W + 1.75);
            let mut m = panel(2.2, 3.9, &shelf, 0.0)?;
            m.set_surface_material(SurfaceMaterial {
                roughness: 0.8,
                metallic: 0.0,
                ..SurfaceMaterial::default()
            });
            c.spawn(world, m, Vec3::new(x, 2.0, WALL_Z - 0.3), 0.0)?;
            let oak = rgb(46, 30, 20);
            let mut case = Mesh::new();
            case.add_box(Vec3::new(-1.16, 0.0, 0.16), Vec3::new(0.12, 4.1, 0.44), oak)?;
            case.add_box(Vec3::new(1.16, 0.0, 0.16), Vec3::new(0.12, 4.1, 0.44), oak)?;
            case.add_box(Vec3::new(0.0, 2.0, 0.16), Vec3::new(2.44, 0.16, 0.48), oak)?;
            case.add_box(Vec3::new(0.0, -1.98, 0.18), Vec3::new(2.44, 0.12, 0.5), oak)?;
            c.spawn(world, case, Vec3::new(x, 2.0, WALL_Z - 0.3), 0.0)?;
        }

        // ---- the homelands behind the hole, all ready, one shown
        for (people, (pic, light)) in &homelands.pictures {
            let mut m = panel(PICTURE_W, PICTURE_W, pic, 0.0)?;
            m.set_surface_material(SurfaceMaterial {
                roughness: 1.0,
                metallic: 0.0,
                ..SurfaceMaterial::default()
            });
            let id = world.spawn(m);
            world.set_place(id, Place::new(HIDDEN.x, HIDDEN.y, HIDDEN.z))?;
            world.set_custom_material(id, c.land_material)?;
            c.entities.push(id);
            c.lands.insert(people.clone(), id);
            c.land_light.insert(people.clone(), *light);
        }

        // ---- the glass in the hole
        let glass = c.spawn(
            world,
            disc(MIRROR_R + 0.01, rgb(200, 215, 240))?,
            Vec3::new(0.0, MIRROR_Y, WALL_Z - 0.05),
            0.0,
        )?;
        world.set_custom_material(glass, c.glass)?;

        // ---- the brass astrolabe frame: a heavy ring at the hole, a thin
        // outer ring with hour marks, spokes between, a moon at the top.
        let at = Vec3::new(0.0, MIRROR_Y, WALL_Z + 0.04);
        let anc = c.anchor;
        let stand = |p: Vec3| anc.place(p, 0.0).with_pitch_deg(90.0);
        let ring = world.spawn(torus(MIRROR_R + 0.04, 0.085, 120, 14, brass_colour())?);
        world.set_place(ring, stand(at))?;
        world.set_custom_material(ring, brass)?;
        c.entities.push(ring);
        let outer_r = MIRROR_R + 0.42;
        let outer = world.spawn(torus(outer_r, 0.032, 120, 10, brass_colour())?);
        world.set_place(outer, stand(at + Vec3::Z * 0.02))?;
        world.set_custom_material(outer, brass)?;
        c.entities.push(outer);
        let mut bits = Mesh::new();
        for k in 0..24 {
            let a = (k as f32 / 24.0 * 360.0).to_radians();
            let (s, co) = (a.sin(), a.cos());
            let big = k % 2 == 0;
            let len = if big { 0.22 } else { 0.1 };
            let mid = (outer_r - 0.04 - len * 0.5).max(MIRROR_R + 0.13);
            bits.append_translated(
                &Shape::cylinder(
                    (0.0, 0.0, 0.0),
                    (co, s, 0.0),
                    if big { 0.016 } else { 0.01 },
                    len,
                    6,
                    brass_colour(),
                )?,
                Vec3::new(co * mid, s * mid, 0.0),
            )?;
        }
        for k in 0..4 {
            let a = ((k as f32 + 0.5) * 90.0).to_radians();
            let (s, co) = (a.sin(), a.cos());
            let r0 = MIRROR_R + 0.1;
            let r1 = outer_r + 0.12;
            bits.append_translated(
                &Shape::cylinder(
                    (0.0, 0.0, 0.0),
                    (co, s, 0.0),
                    0.024,
                    r1 - r0,
                    8,
                    brass_colour(),
                )?,
                Vec3::new(co * (r0 + r1) * 0.5, s * (r0 + r1) * 0.5, 0.0),
            )?;
            bits.append_translated(
                &Shape::ball((0.0, 0.0, 0.0), 0.05, brass_colour())?,
                Vec3::new(co * r1, s * r1, 0.0),
            )?;
        }
        // The crest: a crescent moon over the frame's top.
        bits.append_translated(
            &Shape::ball((0.0, 0.0, 0.0), 0.16, brass_colour())?,
            Vec3::new(0.0, outer_r + 0.22, 0.0),
        )?;
        let bits = c.spawn(world, bits, at + Vec3::Z * 0.03, 0.0)?;
        world.set_custom_material(bits, brass_plain)?;

        // ---- candles on tall brass stands either side of the mirror
        let flame_mesh = {
            let prof: Vec<(f32, f32)> = (0..=12)
                .map(|j| {
                    let t = j as f32 / 12.0;
                    let r = 0.014 * (std::f32::consts::PI * t.powf(0.62)).sin() * (1.0 - 0.35 * t);
                    (r.max(0.0), t * 0.07)
                })
                .collect();
            lathe(&prof, 20, Color::WHITE, Facing::Out, &|_, _| true)?
        };
        let wax = rgb(226, 208, 170);
        for (k, (x, z, stand_h, h)) in [
            (-2.35f32, -1.45f32, 1.32f32, 0.3f32),
            (2.35, -1.45, 1.32, 0.24),
            (-2.62, -1.7, 0.92, 0.2),
        ]
        .into_iter()
        .enumerate()
        {
            let mut st = lathe(
                &[
                    (0.0, 0.0),
                    (0.2, 0.0),
                    (0.2, 0.04),
                    (0.06, 0.1),
                    (0.035, 0.2),
                    (0.03, stand_h - 0.06),
                    (0.11, stand_h - 0.02),
                    (0.12, stand_h),
                    (0.0, stand_h),
                ],
                20,
                brass_colour(),
                Facing::Out,
                &|_, _| true,
            )?;
            st.append_translated(
                &Shape::ball((0.0, 0.0, 0.0), 0.05, brass_colour())?,
                Vec3::new(0.0, stand_h * 0.55, 0.0),
            )?;
            let st = c.spawn(world, st, Vec3::new(x, 0.0, z), 0.0)?;
            world.set_custom_material(st, brass_plain)?;
            let mut body = lathe(
                &[
                    (0.0, h - 0.004),
                    (0.026, h - 0.008),
                    (0.034, h),
                    (0.036, h - 0.006),
                    (0.035, 0.02),
                    (0.037, 0.0),
                ],
                18,
                wax,
                Facing::Out,
                &|_, _| true,
            )?;
            for d in 0..3 {
                let a = (d as f32 * 137.0 + k as f32 * 50.0).to_radians();
                let len = 0.03 + 0.02 * d as f32;
                body.append_translated(
                    &Shape::cylinder((0.0, -len * 0.5, 0.0), (0.0, 1.0, 0.0), 0.006, len, 6, wax)?,
                    Vec3::new(a.sin() * 0.035, h - 0.002, a.cos() * 0.035),
                )?;
            }
            body.add_box(
                Vec3::new(0.0, h + 0.006, 0.0),
                Vec3::new(0.003, 0.014, 0.003),
                rgb(30, 24, 20),
            )?;
            c.spawn(world, body, Vec3::new(x, stand_h, z), 0.0)?;
            let local = Vec3::new(x, stand_h + h + 0.004, z);
            let material = world.add_material(
                CustomMaterial::new(format!("front_flame_{k}"), lit(FLAME_WGSL))
                    .param(0, [1.0, 0.0, 0.0, 0.0])
                    .see_through(),
            )?;
            let flame = c.spawn(world, flame_mesh.clone(), local, 0.0)?;
            world.set_custom_material(flame, material)?;
            let at = c.anchor.p(local + Vec3::Y * 0.2);
            let lamp = world
                .add_lamp(Lamp::point(at, rgb(255, 164, 90), CANDLE * 0.24, 4.0).shadows(k < 2))?;
            c.lamps.push(lamp);
            c.candles.push(CandleLight {
                lamp,
                flame,
                material,
                at: local,
                seed: k as f32 * 3.31 + 1.7,
            });
        }

        // ---- the figure's light: warm key from the front left, cool fill
        // from the right, a small warm glow from the dais' runes.
        // A lamp needs the room's night compensation as well as the glow
        // gain. Aim at the middle of the height range. Lamp angles are full
        // widths, so leave a soft edge beyond both short and tall faces.
        let a = c.anchor;
        let key = Vec3::new(-2.0, 3.8, 4.0);
        let focus = Vec3::new(0.0, 1.55, 0.0);
        c.lamps.push(
            world.add_lamp(
                Lamp::spot(
                    a.p(key),
                    a.dir((focus - key).normalize()),
                    48.0,
                    Color::rgb(255, 229, 205),
                    9.0 * LAMP_GAIN,
                    8.0,
                )
                .shadows(true),
            )?,
        );
        c.lamps.push(world.add_lamp(Lamp::point(
            a.p(Vec3::new(1.9, 1.85, 2.8)),
            Color::rgb(202, 220, 255),
            2.1 * LAMP_GAIN,
            5.5,
        ))?);
        c.lamps.push(world.add_lamp(Lamp::point(
            a.p(Vec3::new(0.0, 0.5, 0.0)),
            Color::rgb(255, 170, 100),
            0.35 * GLOW_GAIN,
            3.5,
        ))?);
        // Keep the mist low enough to see the boots and stance in Figure view.
        let mist = LocalFog::ground_mist(a.p(Vec3::new(0.0, 0.25, -0.6)), (8.0, 0.58, 8.0))
            .color(Color::rgb(120, 145, 200))
            .density(0.42)
            .patchiness(0.7)
            .patch_size(1.6)
            .wind((0.15, 0.0, 0.05));
        c.fog.push(world.local_fog_mut().spawn(mist)?);
        Ok(c)
    }

    fn spawn(
        &mut self,
        world: &mut World,
        mesh: Mesh,
        at: Vec3,
        yaw: f32,
    ) -> EngineResult<EntityId> {
        let id = world.spawn(mesh);
        world.set_place(id, self.anchor.place(at, yaw))?;
        self.entities.push(id);
        Ok(id)
    }

    /// Every frame: the land drifts, the mirror turns to `people`'s land
    /// (mist up, the land changes, mist down), the candles breathe.
    pub fn frame(&mut self, world: &mut World, now: f32, people: Option<&str>) -> EngineResult<()> {
        if let Some(p) = people.filter(|p| self.lands.contains_key(*p)) {
            let busy = self.turning.as_ref().map(|t| t.0.as_str());
            if busy.unwrap_or(self.shown.as_deref().unwrap_or("")) != p {
                if self.shown.is_none() {
                    self.show(world, p)?;
                } else {
                    self.turning = Some((p.to_string(), now));
                }
            }
        }
        let mut mist = 0.0;
        if let Some((p, since)) = self.turning.clone() {
            let t = now - since;
            if t < MIST_UP {
                mist = ease(t / MIST_UP);
            } else {
                if self.shown.as_deref() != Some(p.as_str()) {
                    self.show(world, &p)?;
                }
                mist = 1.0 - ease((t - MIST_UP) / MIST_DOWN);
                if t > MIST_UP + MIST_DOWN {
                    self.turning = None;
                }
            }
        }
        // The first look: the mirror clears from mist as the room shows.
        mist = f32::max(mist, 1.0 - ease((now - self.built_at - 0.2) / 1.2));
        world.set_material_param(self.glass, 0, [mist, 0.37, MIRROR_R, 0.0])?;
        world.set_material_param(
            self.land_material,
            0,
            [LAND_GLOW * (1.0 - 0.5 * mist), 0.0, 0.0, 0.0],
        )?;
        // The land drifts: a slow wander and a breath in scale.
        if let Some(id) = self.shown.as_ref().and_then(|p| self.lands.get(p)) {
            let dx = 0.11 * (now * 0.043).sin();
            let dy = 0.07 * (now * 0.031 + 1.3).sin();
            let s = 1.0 + 0.03 * (0.5 + 0.5 * (now * 0.052).sin());
            world.set_place(
                *id,
                self.anchor
                    .place(Vec3::new(dx, MIRROR_Y + dy, WALL_Z - REVEAL - 0.02), 0.0)
                    .with_scale(s),
            )?;
        }
        // The rim light: the land's colour from the mirror onto the figure's back.
        // Half the land's colour, half the glass' own cool silver.
        let land = self
            .shown
            .as_ref()
            .and_then(|p| self.land_light.get(p))
            .copied()
            .unwrap_or(Color::rgb(160, 180, 230));
        let cool = Color::rgb(170, 195, 255);
        let tint = Color {
            r: (land.r + cool.r) * 0.5,
            g: (land.g + cool.g) * 0.5,
            b: (land.b + cool.b) * 0.5,
            a: 1.0,
        };
        let [rim, wash] = mirror_lights(self.anchor, tint, mist);
        world.set_lamp(self.rim, rim)?;
        world.set_lamp(self.wash, wash)?;
        for c in &self.candles {
            let breath = candle_breath(now, c.seed);
            let p = self.anchor.p(c.at);
            world.set_lamp(
                c.lamp,
                Lamp::point(
                    self.anchor.p(c.at + Vec3::Y * 0.2),
                    rgb(255, 164, 90),
                    CANDLE * 0.24 * (1.0 + 0.06 * breath),
                    4.0,
                )
                .shadows(world.lamp(c.lamp).is_some_and(|l| l.shadows)),
            )?;
            world.set_place(
                c.flame,
                Place::new(p.x, p.y, p.z)
                    .with_yaw_deg(self.anchor.yaw)
                    .with_pitch_deg(3.0 * candle_breath(now * 0.7, c.seed + 4.0))
                    .with_roll_deg(2.0 * candle_breath(now * 0.6, c.seed + 9.0))
                    .with_stretch(Vec3::new(1.5, 1.6 + 0.12 * breath, 1.5)),
            )?;
            let _ = c.material;
        }
        world.report("front_mirror", self.shown.clone().unwrap_or_default());
        Ok(())
    }

    fn show(&mut self, world: &mut World, people: &str) -> EngineResult<()> {
        if let Some(old) = self.shown.as_ref().and_then(|p| self.lands.get(p)) {
            world.set_place(*old, Place::new(HIDDEN.x, HIDDEN.y, HIDDEN.z))?;
        }
        self.shown = Some(people.to_string());
        Ok(())
    }

    pub fn leave(&mut self, world: &mut World) {
        for e in self.entities.drain(..) {
            world.despawn(e);
        }
        for l in self.lamps.drain(..) {
            world.remove_lamp(l);
        }
        for f in self.fog.drain(..) {
            world.local_fog_mut().remove(f);
        }
        let motes: Vec<_> = self.motes.drain(..).collect();
        world.particles_mut().stop_all(&motes);
        self.candles.clear();
    }
}

/// A flat disc of radius `r` in XY facing +Z.
fn disc(r: f32, color: Color) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let n = 96;
    let c = m.add_point(Vec3::ZERO)?;
    m.set_point_color(c, color)?;
    let mut ring = vec![];
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        let p = Vec3::new(a.cos() * r, a.sin() * r, 0.0);
        let id = m.add_point(p)?;
        m.set_point_color(id, color)?;
        ring.push((id, p));
    }
    for k in 0..n {
        let (a, pa) = ring[k];
        let (b, pb) = ring[(k + 1) % n];
        face(&mut m, &[c, a, b], &[Vec3::ZERO, pa, pb], Vec3::Z)?;
    }
    Ok(m)
}

/// The wall the mirror is set in: a flat face at `WALL_Z` with a round
/// hole, its reveal running back `REVEAL` to the picture.
fn hole_wall() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let col = rgb(70, 66, 64);
    let (x0, x1, y0, y1) = (-WALL_HALF_W, WALL_HALF_W, 0.0, WALL_H);
    let cy = MIRROR_Y;
    // Angles: an even ring plus the four corners, so the outline keeps them.
    let corner = |x: f32, y: f32| (y - cy).atan2(x).rem_euclid(std::f32::consts::TAU);
    let mut angles: Vec<f32> = (0..128)
        .map(|k| k as f32 / 128.0 * std::f32::consts::TAU)
        .collect();
    angles.extend([
        corner(x1, y1),
        corner(x0, y1),
        corner(x0, y0),
        corner(x1, y0),
    ]);
    angles.sort_by(|a, b| a.total_cmp(b));
    let on_rect = |a: f32| {
        let (dx, dy) = (a.cos(), a.sin());
        let tx = if dx > 1e-6 {
            x1 / dx
        } else if dx < -1e-6 {
            x0 / dx
        } else {
            f32::MAX
        };
        let ty = if dy > 1e-6 {
            (y1 - cy) / dy
        } else if dy < -1e-6 {
            (y0 - cy) / dy
        } else {
            f32::MAX
        };
        let t = tx.min(ty);
        Vec3::new(dx * t, cy + dy * t, WALL_Z)
    };
    let pts: Vec<(Vec3, Vec3)> = angles
        .iter()
        .map(|&a| {
            (
                Vec3::new(a.cos() * MIRROR_R, cy + a.sin() * MIRROR_R, WALL_Z),
                on_rect(a),
            )
        })
        .collect();
    let add = |m: &mut Mesh, p: Vec3, n: Vec3| -> EngineResult<PointId> {
        let id = m.add_point(p)?;
        m.set_point_color(id, col)?;
        m.set_point_normal(id, n)?;
        Ok(id)
    };
    let n = pts.len();
    for k in 0..n {
        let (i0, o0) = pts[k];
        let (i1, o1) = pts[(k + 1) % n];
        let q = [i0, i1, o1, o0];
        let mut ids = vec![];
        for p in q {
            ids.push(add(&mut m, p, Vec3::Z)?);
        }
        face(&mut m, &ids, &q, Vec3::Z)?;
        // The reveal: a band from the face back to the picture, facing in.
        let b = Vec3::Z * -REVEAL;
        let q = [i0, i1, i1 + b, i0 + b];
        let mid = (i0 + i1) * 0.5;
        let inward = (Vec3::new(0.0, cy, mid.z) - mid).normalize_or_zero();
        let mut ids = vec![];
        for p in q {
            ids.push(add(&mut m, p, inward)?);
        }
        face(&mut m, &ids, &q, inward)?;
    }
    Ok(m)
}
