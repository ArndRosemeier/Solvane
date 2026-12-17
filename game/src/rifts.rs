//! Where magic comes from, shown: while a spell is cast, a rift at the
//! caster opens onto a small pocket world of its plane (world_bible/01).
//!
//! `data/planes.json` says which plane each spell draws on and what each
//! plane looks like. Every plane is a named Engine space with no sky and no
//! ground: a glowing dome, floating pieces down one line of sight (a rift
//! shows a cone of about 20 degrees), a flow (a river below or beams
//! between pieces) and motes that live in that space. All of it is built
//! once while the world loads ([`Rifts::build`]): nothing is made while the
//! game plays.
//!
//! The nearest `slots` casts to the camera are drawn. Each slot owns one
//! view-only portal per plane, made at load, so a cast only switches a
//! portal on ([`World::set_portal_enabled`] is cheap) and moves its opening.
//! An opening shows `opacity` of the pocket, so the target behind it stays
//! in sight, and grows with the spell's power.

use crate::fx::{damage_key, delivery, Delivery};
use engine::prelude::*;
use serde::Deserialize;
use solvane_rules::data::Ability;
use solvane_rules::fight::Fight;
use solvane_rules::UnitId;
use std::collections::BTreeMap;
use std::path::Path;

/// `data/planes.json`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlanesTable {
    #[serde(default)]
    pub note: String,
    /// How many rifts are drawn at once (the nearest to the camera).
    pub slots: usize,
    /// How much of the pocket an opening shows (0..1): at its centre, at its edge.
    pub opacity: [f32; 2],
    /// Scale = size[0] + size[1] * spell power.
    pub size: [f32; 2],
    pub open_s: f32,
    pub close_s: f32,
    /// How bright a tear glows from afar, where its pocket is not drawn
    /// (beyond the portal view distance): its plane's sky in the middle,
    /// its rim colour at the edge, times this (linear light).
    pub far_glow: f32,
    #[serde(default)]
    pub abilities: BTreeMap<String, String>,
    #[serde(default)]
    pub summons: BTreeMap<String, String>,
    pub damage: BTreeMap<String, String>,
    pub heal: String,
    pub hex: String,
    pub ward: String,
    pub planes: BTreeMap<String, PlaneLook>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlaneLook {
    pub name: String,
    pub sky: [u8; 3],
    pub stone: StoneKind,
    pub veins: [u8; 3],
    pub pieces: PieceKind,
    pub flow: Flow,
    pub motes: Motes,
    pub rim: [u8; 3],
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StoneKind {
    Dark,
    Pale,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PieceKind {
    Slab,
    Shard,
    Pillar,
    Isle,
    Ring,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Flow {
    pub kind: FlowKind,
    pub rgb: [u8; 3],
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FlowKind {
    River,
    Beams,
    None,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Motes {
    pub rgb: [u8; 3],
    pub rgb2: [u8; 3],
    /// Upward speed (m/s); below 0 they fall.
    pub rise: f32,
    pub rate: f32,
    pub size: f32,
    pub glow: f32,
    /// Sideways drift (m/s), for windy planes.
    #[serde(default)]
    pub wind: f32,
}

impl PlanesTable {
    pub fn load(path: &Path) -> Result<Self, String> {
        let t: Self = crate::data_file::read_json(path)?;
        t.check().map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(t)
    }

    /// Every plane a spell can name exists; the numbers make sense.
    pub fn check(&self) -> Result<(), String> {
        let named = (self.abilities.values())
            .chain(self.summons.values())
            .chain(self.damage.values())
            .chain([&self.heal, &self.hex, &self.ward]);
        for p in named {
            if !self.planes.contains_key(p) {
                return Err(format!("unknown plane {p:?}"));
            }
        }
        if self.slots == 0 || self.slots > 4 {
            return Err(format!("slots {} (1 to 4)", self.slots));
        }
        if !self.opacity.iter().all(|o| (0.05..=1.0).contains(o)) {
            return Err(format!("opacity {:?} (0.05 to 1)", self.opacity));
        }
        if self.size[0] <= 0.0 || self.size[1] < 0.0 || self.open_s <= 0.0 || self.close_s <= 0.0 {
            return Err("size, open_s and close_s must be above 0".into());
        }
        if !(0.0..=20.0).contains(&self.far_glow) {
            return Err(format!("far_glow {} (0 to 20)", self.far_glow));
        }
        Ok(())
    }

    /// The plane an ability draws on, if it is a spell.
    pub fn plane_of(&self, fight: &Fight, user: UnitId, a: &Ability) -> Option<&str> {
        if let Some(p) = self.abilities.get(&a.id) {
            return Some(p.as_str());
        }
        if !a.spell {
            return None;
        }
        let p = match delivery(fight, user, a) {
            Delivery::Summon(kind) => self.summons.get(kind).unwrap_or(&self.ward),
            Delivery::Heal(_) => &self.heal,
            Delivery::Ward => &self.ward,
            other => other.element().and_then(|t| self.damage.get(&damage_key(t))).unwrap_or(&self.hex),
        };
        Some(p.as_str())
    }

    /// The rift's scale for a spell of `power` (data/fx.json's power).
    pub fn scale(&self, power: f32) -> f32 {
        self.size[0] + self.size[1] * power
    }
}

/// Which casts get the slots: the nearest to `eye`, keeping a cast in its
/// slot while it stays among the nearest (no flicker between two rifts).
/// `casts` are (key, where); returns the key in each slot.
pub fn assign_slots<K: Copy + PartialEq>(
    casts: &[(K, Vec3)],
    eye: Vec3,
    current: &[Option<K>],
) -> Vec<Option<K>> {
    let mut by_distance: Vec<&(K, Vec3)> = casts.iter().collect();
    by_distance.sort_by(|a, b| {
        a.1.distance_squared(eye)
            .total_cmp(&b.1.distance_squared(eye))
    });
    let nearest: Vec<K> = by_distance
        .iter()
        .take(current.len())
        .map(|c| c.0)
        .collect();
    let mut out: Vec<Option<K>> = current
        .iter()
        .map(|k| k.filter(|k| nearest.contains(k)))
        .collect();
    for k in nearest {
        if out.contains(&Some(k)) {
            continue;
        }
        if let Some(free) = out.iter_mut().find(|s| s.is_none()) {
            *free = Some(k);
        }
    }
    out
}

/// How open a rift is (0..1): opening over `open_s` from `start`, closing
/// over `close_s` from `end`.
pub fn openness(now: f32, start: f32, end: Option<f32>, open_s: f32, close_s: f32) -> f32 {
    let open = ((now - start) / open_s).clamp(0.0, 1.0);
    let close = end.map_or(1.0, |e| 1.0 - ((now - e) / close_s).clamp(0.0, 1.0));
    let x = open.min(close);
    x * x * (3.0 - 2.0 * x)
}

// ---------------------------------------------------------------------------
// The pocket worlds (Engine side).

/// A dome seen from inside: its glow (the tint) rising from below, slowly
/// churning; stars when the glow is dim.
const DOME: &str = r#"
fn hash3(p: vec3<f32>) -> f32 {
    return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453);
}
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let d = normalize(m.object_pos);
    let churn = sin(d.x * 6.0 + m.time * 0.21) * sin(d.z * 5.0 - m.time * 0.17) * sin(d.y * 7.0 + m.time * 0.13);
    let glow = base.color.rgb;
    let low = smoothstep(0.35, -0.6, d.y);
    var c = mix(glow * 0.3, glow * 2.4, pow(low, 0.7)) * (0.75 + 0.25 * churn);
    let lum = dot(glow, vec3<f32>(0.3, 0.6, 0.1));
    let cell = floor(d * 260.0);
    let star = step(0.997, hash3(cell)) * clamp(1.0 - lum * 4.0, 0.0, 1.0) * 5.0 * (0.6 + 0.4 * sin(m.time * 2.0 + hash3(cell) * 40.0));
    c += vec3<f32>(star);
    o.color = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    o.roughness = 1.0;
    o.metallic = 0.0;
    o.emission = c;
    return o;
}
"#;

/// Stone with glowing cracks that crawl, both in the tint's colour:
/// `params[0].x` how light the stone is, `params[0].w` vein strength.
const STONE: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let p = m.object_pos * 0.9;
    let q = p + vec3<f32>(sin(p.y * 1.7 + p.z * 0.9), sin(p.z * 1.3 + p.x * 1.1), sin(p.x * 1.9 - p.y * 0.7)) * 0.9;
    let w = sin(q.x * 2.3 + q.z * 0.7) * sin(q.z * 1.9 - q.y * 1.3 + 0.7) + 0.6 * sin(q.y * 3.1 + q.x * 1.7 + m.time * 0.25);
    let crack = 1.0 - smoothstep(0.0, 0.05, abs(w));
    let pulse = 0.65 + 0.35 * sin(m.time * 1.7 + p.x + p.z);
    let stone = mix(vec3<f32>(0.05, 0.045, 0.045), base.color.rgb * 0.8 + vec3<f32>(0.15), m.params[0].x);
    o.color = vec4<f32>(stone * (1.0 - crack * 0.8), 1.0);
    o.roughness = 0.85;
    o.metallic = 0.0;
    o.emission = base.color.rgb * crack * pulse * m.params[0].w;
    return o;
}
"#;

/// A glowing river below, flowing along +Z, in the tint's colour.
const RIVER: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let p = m.world_pos.xz * 0.12;
    let flow = sin(p.x * 3.0 + sin(p.y * 1.3)) * sin(p.y * 2.1 - m.time * 0.9)
        + 0.5 * sin((p.x - p.y) * 5.0 + m.time * 1.6);
    let hot = smoothstep(-0.4, 1.1, flow);
    o.color = vec4<f32>(base.color.rgb * 0.05, 1.0);
    o.roughness = mix(0.95, 0.5, hot);
    o.metallic = 0.0;
    o.emission = base.color.rgb * (0.4 + hot * 1.6) * (0.6 + 0.4 * hot) * 2.5;
    return o;
}
"#;

/// A beam between pieces: pulses running along local x, in the tint.
const BEAM: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let x = m.object_pos.x;
    let run = pow(0.5 + 0.5 * sin(x * 1.3 - m.time * 5.0), 6.0);
    let flicker = 0.8 + 0.2 * sin(m.time * 31.0 + x * 7.0);
    o.color = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    o.roughness = 1.0;
    o.emission = base.color.rgb * (0.6 + run * 2.5) * flicker * 3.0;
    return o;
}
"#;

/// The ring of rift light round the opening at the caster, in the tint.
const RIM: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let a = atan2(m.object_pos.y, m.object_pos.x);
    // A soft wave and one travelling highlight follow the edge.
    let sweep = 0.5 + 0.5 * cos(a - m.time * 2.8);
    let crawl = 0.36 + 0.16 * sin(a * 3.0 - m.time * 2.0) + 0.48 * pow(sweep, 8.0);
    o.color = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    o.roughness = 1.0;
    o.emission = base.color.rgb * crawl * 2.6;
    return o;
}
"#;

/// The opening's size at scale 1 (metres) and its tear.
const RIFT_W: f32 = 1.6;
const RIFT_H: f32 = 2.6;
const RIFT_JAG: f32 = 0.0;
const RIFT_SEED: u32 = 7;
/// Where the pocket's door stands in its space.
const DOOR_AT: Vec3 = Vec3::new(0.0, 3.0, 0.0);
/// How far a rift's light reaches (m) and how bright it is when fully open.
const RIFT_LIGHT_M: f32 = 3.8;
const RIFT_LIGHT: f32 = 2.0;
/// Where idle openings wait (shut, out of sight).
const PARKED_Y: f32 = -500.0;

fn colour(c: [u8; 3]) -> Color {
    rgb(c[0], c[1], c[2])
}

fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9e37_79b9) ^ 0x85eb_ca6b;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    (x & 0xffff) as f32 / 65535.0
}

/// An inside-out ball: seen from within, as a backdrop.
fn dome(radius: f32, glow: Color) -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    let (rings, segs) = (16u32, 32u32);
    let mut ids = Vec::new();
    for r in 0..=rings {
        let v = r as f32 / rings as f32 * std::f32::consts::PI;
        for s in 0..=segs {
            let u = s as f32 / segs as f32 * std::f32::consts::TAU;
            let id = mesh.add_point((
                radius * v.sin() * u.cos(),
                radius * v.cos(),
                radius * v.sin() * u.sin(),
            ))?;
            mesh.set_point_color(id, glow)?;
            ids.push(id);
        }
    }
    let at = |r: u32, s: u32| ids[(r * (segs + 1) + s) as usize];
    for r in 0..rings {
        for s in 0..segs {
            mesh.add_triangle(at(r, s), at(r + 1, s), at(r, s + 1))?;
            mesh.add_triangle(at(r, s + 1), at(r + 1, s), at(r + 1, s + 1))?;
        }
    }
    Ok(mesh)
}

/// Where a pocket's pieces float: (centre, size). Everything sits in the
/// cone the rift shows: a big focal piece at 26 m, framing pieces near the
/// edges, small ones far off.
fn set_pieces(salt: u32) -> Vec<(Vec3, Vec3)> {
    let mut out = vec![(Vec3::new(0.5, -3.5, 26.0), Vec3::new(13.0, 2.6, 6.0))];
    for i in 0..13u32 {
        let k = i + salt * 100;
        let z = 13.0 + hash(k + 21) * 70.0;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let reach = z * 0.16;
        let x = side * reach * (0.8 + 0.6 * hash(k + 7));
        let y = (hash(k + 13) - 0.55) * reach * 1.6 - 1.0;
        let scale = 0.35 + z * 0.03;
        let size = Vec3::new(
            2.5 + hash(k) * 4.0,
            1.0 + hash(k + 50) * 1.2,
            2.0 + hash(k + 90) * 3.0,
        ) * scale;
        out.push((Vec3::new(x, y, z), size));
    }
    out
}

/// The pocket's meshes carry their plane's colour in their vertices: the
/// shared materials read it as `base.color`.
fn cbox(center: (f32, f32, f32), size: (f32, f32, f32), c: Color) -> EngineResult<Mesh> {
    Shape::box_at(center, size, c)
}

/// One floating piece, made around its centre, in colour `col`.
fn piece(kind: PieceKind, size: Vec3, seed: u32, focal: bool, col: Color) -> EngineResult<Mesh> {
    let bx = |c: (f32, f32, f32), sz: (f32, f32, f32)| cbox(c, sz, col);
    let mut m;
    match kind {
        PieceKind::Slab | PieceKind::Isle => {
            m = bx((0.0, 0.0, 0.0), (size.x, size.y, size.z))?;
            let top = bx(
                (
                    size.x * 0.1 * (hash(seed) - 0.5),
                    size.y * 0.5,
                    size.z * 0.1,
                ),
                (size.x * 0.7, size.y * 0.35, size.z * 0.6),
            )?;
            let under = bx(
                (0.0, -size.y * 0.55, 0.0),
                (size.x * 0.5, size.y * 0.6, size.z * 0.45),
            )?;
            m.append_translated(&top, Vec3::ZERO)?;
            m.append_translated(&under, Vec3::ZERO)?;
            if kind == PieceKind::Isle {
                // Crowns of trees or coral on top.
                let n = if focal { 5 } else { 2 };
                for i in 0..n {
                    let r = size.y * (0.5 + hash(seed + i * 3) * 0.5);
                    let x = (hash(seed + i * 7) - 0.5) * size.x * 0.6;
                    let z = (hash(seed + i * 11) - 0.5) * size.z * 0.5;
                    let trunk = Shape::cylinder(
                        (x, size.y * 0.7 + r * 0.5, z),
                        Vec3::Y,
                        r * 0.12,
                        r * 1.2,
                        6,
                        col,
                    )?;
                    let crown = Shape::ball((x, size.y * 0.7 + r * 1.3, z), r, col)?;
                    m.append_translated(&trunk, Vec3::ZERO)?;
                    m.append_translated(&crown, Vec3::ZERO)?;
                }
            }
        }
        PieceKind::Shard => {
            // Tall thin crystals in a cluster.
            let h = size.x.max(size.z) * 1.1;
            m = bx((0.0, 0.0, 0.0), (size.y * 0.6, h, size.y * 0.6))?;
            for i in 0..3 {
                let s = 0.4 + hash(seed + i) * 0.4;
                let off = (hash(seed + i * 5) - 0.5) * size.x * 0.5;
                let part = bx(
                    (off, -h * 0.2, 0.0),
                    (size.y * 0.4 * s, h * s, size.y * 0.4 * s),
                )?;
                m.append_translated(&part, Vec3::ZERO)?;
            }
        }
        PieceKind::Pillar => {
            // Standing walls and columns on a footing.
            let h = size.x * 1.2;
            m = bx((0.0, -h * 0.5, 0.0), (size.x, size.y * 0.6, size.z))?;
            let cols = if focal { 5 } else { 2 };
            for i in 0..cols {
                let x = (i as f32 + 0.5) / cols as f32 * size.x - size.x * 0.5;
                let hh = h * (0.6 + hash(seed + i) * 0.4);
                let part = bx(
                    (x, -h * 0.5 + hh * 0.5, 0.0),
                    (size.x * 0.12, hh, size.x * 0.12),
                )?;
                m.append_translated(&part, Vec3::ZERO)?;
            }
        }
        PieceKind::Ring => {
            // A ring of blocks (an orrery band, a crown of bones).
            let r = size.x * 0.55;
            let n = 16;
            m = bx((0.0, 0.0, 0.0), (size.y * 0.8, size.y * 0.8, size.y * 0.8))?;
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                let part = bx(
                    (a.cos() * r, a.sin() * r, 0.0),
                    (r * 0.36, r * 0.36, size.y * 0.25),
                )?;
                m.append_translated(&part, Vec3::ZERO)?;
            }
        }
    }
    Ok(m)
}

/// A thin ring round the rift's edge, in the opening's own shape.
fn rim_ring(light: Color) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let pa = Mesh::rift_outline(RIFT_W * 1.01, RIFT_H * 1.005, RIFT_JAG, RIFT_SEED)?;
    let pb = Mesh::rift_outline(RIFT_W * 1.07, RIFT_H * 1.03, RIFT_JAG, RIFT_SEED)?;
    let n = pa.len();
    let mut ids_a = Vec::new();
    let mut ids_b = Vec::new();
    for i in 0..n {
        let a = m.add_point(pa[i] + Vec3::Z * 0.01)?;
        let b = m.add_point(pb[i] + Vec3::Z * 0.01)?;
        m.set_point_color(a, light)?;
        m.set_point_color(b, light)?;
        ids_a.push(a);
        ids_b.push(b);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        m.add_triangle(ids_a[i], ids_a[j], ids_b[i])?;
        m.add_triangle(ids_b[i], ids_a[j], ids_b[j])?;
        m.add_triangle(ids_a[i], ids_b[i], ids_a[j])?;
        m.add_triangle(ids_b[i], ids_b[j], ids_a[j])?;
    }
    Ok(m)
}

/// One plane's pocket world.
struct Pocket {
    id: String,
    /// Pieces that drift: (entity, home, phase, speed).
    drifters: Vec<(EntityId, Vec3, f32, f32)>,
    emitters: Vec<ParticleEmitter>,
    running: Vec<EmitterId>,
    /// Motes that spill out of the rift into the world (placed at the rift).
    spill: ParticleEmitter,
    /// Until when its motes keep going after the last rift onto it shut.
    keep_until: f32,
    rim: Color,
}

impl Pocket {
    /// The tear onto this pocket as drawn past the portal view distance
    /// (looks/portals.json `doorway.view_m`), where the pocket itself is
    /// not drawn: its plane's sky in the middle fading to its rim colour.
    fn from_afar(&self, seen: &Mesh, table: &PlanesTable) -> EngineResult<Mesh> {
        let look = table.planes.get(&self.id).ok_or_else(|| {
            EngineError::InvalidValue(format!("rift pocket {} has no plane", self.id))
        })?;
        let sky = colour(look.sky);
        seen.clone().opening_colour(sky, self.rim, table.far_glow)
    }
}

/// One drawn rift: an opening at the caster per plane (each joined to its
/// own door in that plane's pocket) and a rim.
struct Slot {
    here: Vec<EntityId>,
    doors: Vec<EntityId>,
    portals: Vec<PortalId>,
    rims: Vec<EntityId>,
    /// The rift's light on the caster and the ground, in its plane's colour.
    lamp: LampId,
    core: Option<FxVolumeId>,
    /// Motes spilling out of it.
    spill: Option<EmitterId>,
    /// The plane shown now (index into pockets) and the cast.
    shown: Option<(usize, CastKey)>,
}

type CastKey = (UnitId, u64);

/// A fixed point in the world. The caster can turn and the target can move
/// without dragging the tear (or a departing bolt) along with them.
#[derive(Clone, Copy)]
struct Source {
    at: Vec3,
    reach: f32,
}

impl Source {
    fn reach(height: f32, distance: f32) -> f32 {
        let reach = (height * 0.68).clamp(0.55, 1.35);
        if distance < 0.01 {
            reach
        } else {
            reach.min(distance * 0.55)
        }
    }

    fn ahead(feet: Vec3, facing: Vec3, target: Vec3, height: f32) -> Self {
        let d = (target - feet).with_y(0.0);
        let forward = facing.with_y(0.0).normalize_or(Vec3::Z);
        let reach = Self::reach(height, d.length());
        // Keep the opening between a close opponent and the caster. A
        // self-cast sends its light back from in front of the caster.
        let axis = if d.length_squared() < 0.0001 {
            forward
        } else {
            d.normalize()
        };
        Self {
            at: feet + axis * reach + Vec3::Y * (height * 0.88).clamp(0.65, 2.4),
            reach,
        }
    }

    fn bind(self, play: FxPlay) -> FxPlay {
        FxPlay {
            from: FxEnd::Point(self.at),
            ..play
        }
    }
}

/// Mutate only via Rifts::track and Rifts::finish.
struct Cast {
    ability: String,
    plane: usize,
    scale: f32,
    start: f32,
    duration: f32,
    end: Option<f32>,
    released: bool,
    source: Source,
}

/// A slot's own light and the sideways escape of its existing motes.
/// The lens and launch point stay fixed, even when the light falters.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Light {
    edge: f32,
    pulse: f32,
    leak: f32,
}

impl Cast {
    fn opening(&self, now: f32, open_s: f32, close_s: f32) -> f32 {
        // An instant opens at release, including the very first frame.
        if self.released && self.end == Some(self.start) {
            1.0 - openness(now, self.start, None, close_s, close_s)
        } else {
            openness(
                now,
                self.start,
                self.end,
                open_s.min(self.duration),
                close_s,
            )
        }
    }

    fn light(&self, now: f32, close_s: f32, mana: Option<f32>, serial: u64) -> Light {
        let pulse = self.pulse(now, close_s);
        let strain = (1.0 - mana.unwrap_or(1.0).clamp(0.0, 1.0)).powi(2);
        if strain == 0.0 {
            return Light {
                edge: 1.0,
                pulse,
                leak: 0.0,
            };
        }
        // Two beats drift in and out of phase. Dips at the edge let
        // motes escape from one side, then the other. The release always
        // peaks on cue and an interrupted charge never pulses back up.
        let t = if self.released {
            now
        } else {
            self.end.unwrap_or(now)
        } - self.start;
        let phase = (serial % 127) as f32 * 2.4;
        let sway = (t * 13.0 + phase).sin();
        let dip = strain * (0.5 + 0.5 * (t * 37.0 + 2.0 * sway + phase).sin());
        Light {
            edge: 1.0 - 0.68 * dip,
            pulse: if !self.released {
                pulse * (1.0 - 0.46 * dip)
            } else {
                pulse
            },
            leak: sway * (0.55 * strain + 0.45 * dip),
        }
    }

    /// One swell timed to the cast, followed by a short afterglow inside
    /// the still-open rim. A cancelled spell can only lose light.
    fn pulse(&self, now: f32, close_s: f32) -> f32 {
        let rise = self.duration.min(0.48);
        let charge = |t| openness(t, self.start + self.duration - rise, None, rise, close_s);
        match self.end {
            None => 0.75 * charge(now),
            Some(end) => {
                let peak = if self.released {
                    1.0
                } else {
                    0.75 * charge(end)
                };
                peak * (1.0 - openness(now, end, None, close_s * 0.76, close_s))
            }
        }
    }
}

/// The rifts: the planes, the slots and the casts under way.
pub struct Rifts {
    pub table: PlanesTable,
    pockets: Vec<Pocket>,
    slots: Vec<Slot>,
    casts: BTreeMap<CastKey, Cast>,
    next: u64,
    /// Rifts opened (for verify reports).
    pub opened: u32,
    /// Frames a rift stood open in view.
    pub open_frames: u32,
    built: bool,
}

impl Rifts {
    pub fn load(path: &Path) -> Result<Self, String> {
        Ok(Self {
            table: PlanesTable::load(path)?,
            pockets: Vec::new(),
            slots: Vec::new(),
            casts: BTreeMap::new(),
            next: 0,
            opened: 0,
            open_frames: 0,
            built: false,
        })
    }

    /// Builds every pocket world, the openings and the portals. Call once,
    /// behind the loading screen.
    pub fn build(&mut self, world: &mut World) -> EngineResult<()> {
        if self.built {
            return Ok(());
        }
        self.built = true;
        let dome_mat = world.add_material(CustomMaterial::new("plane_dome", DOME))?;
        let dark = world.add_material(
            CustomMaterial::new("plane_stone_dark", STONE).param(0, [0.0, 0.0, 0.0, 2.4]),
        )?;
        let pale = world.add_material(
            CustomMaterial::new("plane_stone_pale", STONE).param(0, [0.85, 0.0, 0.0, 1.4]),
        )?;
        let river = world.add_material(CustomMaterial::new("plane_river", RIVER))?;
        let beam = world.add_material(CustomMaterial::new("plane_beam", BEAM))?;
        let rim_mat = world.add_material(CustomMaterial::new("rift_rim", RIM))?;

        for (n, (id, look)) in self.table.planes.iter().enumerate() {
            let space = world.space(format!("plane_{id}"))?;
            let d = world.place_in(
                space,
                dome(140.0, colour(look.sky))?,
                Place::new(0.0, 0.0, 0.0),
            )?;
            world.set_custom_material(d, dome_mat)?;
            world.set_casts_shadow(d, false)?;
            if look.flow.kind == FlowKind::River {
                let r = world.place_in(
                    space,
                    cbox((0.0, 0.0, 0.0), (260.0, 0.5, 260.0), colour(look.flow.rgb))?,
                    Place::new(0.0, -14.0, 60.0),
                )?;
                world.set_custom_material(r, river)?;
            }
            let stone = match look.stone {
                StoneKind::Dark => dark,
                StoneKind::Pale => pale,
            };
            let veins = colour(look.veins);
            let mut drifters = Vec::new();
            let mut anchors = Vec::new();
            for (i, (at, size)) in set_pieces(n as u32 + 1).into_iter().enumerate() {
                let i = i as u32;
                let mesh = piece(look.pieces, size, i + n as u32 * 50, i == 0, veins)?;
                let e = world.place_in(space, mesh, Place::new(at.x, at.y, at.z))?;
                world.set_custom_material(e, stone)?;
                drifters.push((
                    e,
                    at,
                    hash(i + 3 + n as u32 * 31) * std::f32::consts::TAU,
                    0.25 + hash(i + 5 + n as u32 * 31) * 0.5,
                ));
                anchors.push(at);
            }
            if look.flow.kind == FlowKind::Beams {
                for i in 0..anchors.len() - 1 {
                    let (a, b) = (anchors[i], anchors[i + 1]);
                    if a.distance(b) > 30.0 {
                        continue;
                    }
                    let mid = (a + b) * 0.5;
                    let dir = b - a;
                    let yaw = dir.x.atan2(dir.z).to_degrees() - 90.0;
                    let pitch = (dir.y / dir.length()).asin().to_degrees();
                    let e = world.place_in(
                        space,
                        cbox(
                            (0.0, 0.0, 0.0),
                            (dir.length(), 0.12, 0.12),
                            colour(look.flow.rgb),
                        )?,
                        Place::new(mid.x, mid.y, mid.z)
                            .with_yaw_deg(yaw)
                            .with_roll_deg(pitch),
                    )?;
                    world.set_custom_material(e, beam)?;
                    world.set_casts_shadow(e, false)?;
                }
            }
            let m = &look.motes;
            let falls = m.rise < 0.0;
            let mote = |at: Vec3, spread: Vec3, rate: f32, size: f32| {
                ParticleEmitter::new(at)
                    .with_spread(spread)
                    .with_shape(ParticleShape::Sphere)
                    .with_rate(rate)
                    .with_lifetime(7.0)
                    .with_size(size)
                    .with_velocity(Vec3::new(m.wind, m.rise, 0.0))
                    .with_color(colour(m.rgb))
                    .with_secondary_color(colour(m.rgb2))
                    .with_emissive_intensity(m.glow)
                    .with_turbulence(0.6)
                    .in_space(space)
            };
            let start_y = if falls { 10.0 } else { -8.0 };
            let wind_back = -m.wind * 3.0;
            let emitters = vec![
                mote(
                    Vec3::new(wind_back, start_y, 30.0),
                    Vec3::new(9.0, 4.0, 22.0),
                    m.rate,
                    m.size,
                ),
                mote(
                    Vec3::new(wind_back * 0.3, 2.0, 9.0),
                    Vec3::new(8.0, 4.0, 5.0),
                    m.rate * 0.35,
                    m.size * 0.6,
                ),
            ];
            for e in &emitters {
                e.validate()?;
            }
            let spill = ParticleEmitter::new(Vec3::ZERO)
                .with_spread(Vec3::new(0.24, 0.46, 0.14))
                .with_shape(ParticleShape::Sphere)
                .with_rate(10.0)
                .with_lifetime(0.84)
                .with_size(m.size * 0.21)
                .with_velocity(Vec3::new(0.0, 0.5 + m.rise.max(0.0) * 0.2, 0.0))
                .with_velocity_jitter(Vec3::new(0.8, 0.4, 0.8))
                .with_color(colour(m.rgb))
                .with_secondary_color(colour(m.rgb2))
                .with_emissive_intensity(m.glow)
                .with_turbulence(0.8)
                .validate()?;
            self.pockets.push(Pocket {
                id: id.clone(),
                drifters,
                emitters,
                spill,
                running: Vec::new(),
                keep_until: 0.0,
                rim: colour(look.rim),
            });
        }

        let opening = Mesh::rift_opening(RIFT_W, RIFT_H, RIFT_JAG, RIFT_SEED)?;
        let [centre, edge] = self.table.opacity;
        let seen = opening.clone().opening_opacity_centre(centre, edge)?;
        for _ in 0..self.table.slots {
            let (mut here, mut doors, mut portals, mut rims) =
                (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for p in &self.pockets {
                let rim = world.place(
                    rim_ring(p.rim)?,
                    Place::new(0.0, PARKED_Y, 0.0).with_scale(0.001),
                )?;
                world.set_custom_material(rim, rim_mat)?;
                world.set_casts_shadow(rim, false)?;
                rims.push(rim);
                let space = world.space(format!("plane_{}", p.id))?;
                let h = world.place(
                    p.from_afar(&seen, &self.table)?,
                    Place::new(0.0, PARKED_Y, 0.0).with_scale(0.001),
                )?;
                let d = world.place_in(
                    space,
                    opening.clone(),
                    Place::new(DOOR_AT.x, DOOR_AT.y, DOOR_AT.z).with_scale(0.001),
                )?;
                let portal = world.create_portal(h, d, PortalSettings::VIEW_ONLY)?;
                world.set_portal_enabled(portal, false)?;
                here.push(h);
                doors.push(d);
                portals.push(portal);
            }
            let lamp = world.add_lamp(Lamp::point(
                Vec3::new(0.0, PARKED_Y, 0.0),
                Color::WHITE,
                0.0,
                RIFT_LIGHT_M,
            ))?;
            self.slots.push(Slot {
                here,
                doors,
                portals,
                rims,
                lamp,
                core: None,
                spill: None,
                shown: None,
            });
        }
        Ok(())
    }

    /// Instant casts have no CastStarted. Both the stage and the flash
    /// itself must agree which of them launch from an opening.
    fn instant_plane(&self, fight: &Fight, unit: UnitId, a: &Ability) -> Option<&str> {
        if a.cast > 0.0 || !a.spell {
            return None;
        }
        fight.unit(unit).mana_fraction_for_flow()?;
        self.table.plane_of(fight, unit, a)
    }

    /// Bind the whole cast timeline to the same point as its opening.
    /// This also works for a cast outside the visible portal budget.
    #[must_use]
    pub fn open(
        &mut self,
        world: &World,
        fight: &Fight,
        unit: UnitId,
        a: &Ability,
        now: f32,
        play: FxPlay,
    ) -> FxPlay {
        let instant = play.cast_time == 0.0;
        let plane = if instant {
            self.instant_plane(fight, unit, a)
        } else {
            self.table.plane_of(fight, unit, a)
        };
        let Some(plane) = plane else {
            return play;
        };
        let (FxEnd::Entity(from), FxEnd::Entity(to)) = (play.from, play.to) else {
            return play;
        };
        let Some(plane) = self.pockets.iter().position(|p| p.id == plane) else {
            return play;
        };
        let (Ok(caster), Ok(target)) = (world.world_transform(from), world.world_transform(to))
        else {
            return play;
        };
        let source = Source::ahead(
            caster.w_axis.truncate(),
            caster.z_axis.truncate(),
            target.w_axis.truncate(),
            play.height,
        );
        self.track(
            unit,
            Cast {
                ability: a.id.clone(),
                plane,
                scale: self.table.scale(play.power),
                start: now,
                duration: play.cast_time.max(0.001),
                end: instant.then_some(now),
                released: instant,
                source,
            },
        );
        source.bind(play)
    }

    fn track(&mut self, unit: UnitId, cast: Cast) {
        self.finish(unit, None, cast.start, false);
        // A flash must never steal two slots or overlay the next cast.
        // Retiring a lens leaves the previous bolt's fixed origin alone.
        self.casts
            .retain(|(u, _), old| *u != unit || (!cast.released && old.end != Some(old.start)));
        self.next += 1;
        self.casts.insert((unit, self.next), cast);
        self.opened += 1;
    }

    /// The stage receives the distance between actors. Remove the part of
    /// the flight already covered by the opening, including on short casts.
    pub fn flight_distance(
        &self,
        fight: &Fight,
        unit: UnitId,
        ability: &Ability,
        distance: f32,
        height: Option<f32>,
    ) -> f32 {
        let source = self
            .casts
            .iter()
            .find(|((u, _), c)| *u == unit && c.ability == ability.id && c.end.is_none());
        let reach = if let Some((_, cast)) = source {
            cast.source.reach
        } else if let Some(h) =
            height.filter(|_| self.instant_plane(fight, unit, ability).is_some())
        {
            // Used is staged just before it opens the instant's rift.
            Source::reach(h, distance)
        } else {
            0.0
        };
        (distance - reach).max(0.0)
    }

    pub fn finish(&mut self, unit: UnitId, ability: Option<&str>, now: f32, released: bool) {
        for (k, c) in self.casts.iter_mut() {
            if k.0 == unit && c.end.is_none() && ability.is_none_or(|a| a == c.ability) {
                c.end = Some(now);
                c.released = released;
            }
        }
    }

    /// The opening faces the camera, but its centre never depends on it.
    pub fn update(&mut self, world: &mut World, now: f32, fight: &Fight) -> EngineResult<()> {
        if !self.built {
            return Ok(());
        }
        let (open_s, close_s) = (self.table.open_s, self.table.close_s);
        self.casts
            .retain(|_, c| c.end.is_none_or(|e| now - e < close_s));
        let eye = world.camera().eye();
        let current: Vec<Option<CastKey>> =
            self.slots.iter().map(|s| s.shown.map(|x| x.1)).collect();
        let keys: Vec<(CastKey, Vec3)> = self
            .casts
            .iter()
            .map(|(key, c)| (*key, c.source.at))
            .collect();
        let wanted = assign_slots(&keys, eye, &current);
        let mut any_open = false;
        for (slot, want) in self.slots.iter_mut().zip(wanted) {
            let next = want.and_then(|k| self.casts.get(&k).map(|c| (c.plane, k)));
            if slot.shown.map(|s| s.0) != next.map(|s| s.0)
                || slot.shown.is_none() != next.is_none()
            {
                if let Some((p, _)) = slot.shown {
                    world.set_portal_enabled(slot.portals[p], false)?;
                    let parked = Place::new(0.0, PARKED_Y, 0.0).with_scale(0.001);
                    world.set_place(slot.here[p], parked)?;
                    world.set_place(slot.rims[p], parked)?;
                    if let Some(id) = slot.spill.take() {
                        world.particles_mut().stop(id)?;
                    }
                    if let Some(id) = slot.core.take() {
                        world.fx_volumes_mut().remove(id);
                    }
                    let dark = Lamp::point(
                        Vec3::new(0.0, PARKED_Y, 0.0),
                        Color::WHITE,
                        0.0,
                        RIFT_LIGHT_M,
                    );
                    world.set_lamp(slot.lamp, dark)?;
                }
                if let Some((p, _)) = next {
                    world.set_portal_enabled(slot.portals[p], true)?;
                }
            }
            slot.shown = next;
            let Some((p, k)) = slot.shown else {
                continue;
            };
            let cast = &self.casts[&k];
            let at = cast.source.at;
            let open = cast.opening(now, open_s, close_s);
            let s = (cast.scale * open).max(0.001);
            let mana = fight
                .units()
                .get(k.0)
                .and_then(|u| u.mana_fraction_for_flow());
            let Light { edge, pulse, leak } = cast.light(now, close_s, mana, k.1);
            let to_eye = eye - at;
            let face = to_eye.x.atan2(to_eye.z).to_degrees();
            let place = Place::new(at.x, at.y, at.z)
                .with_yaw_deg(face)
                .with_scale(s);
            world.set_place(slot.here[p], place)?;
            // Per-instance tint leaves other slots on this plane alone.
            world.set_place(
                slot.rims[p],
                place.with_tint(Color::rgb01(edge, edge, edge)?),
            )?;
            // Its light and its motes, out in the world.
            let glow = self.pockets[p].rim;
            // An elongated glow fits the inside of the lens. One per
            // visible slot, independent even if two casts share a plane.
            if pulse > 0.001 {
                let mut core = FxVolume::glow(at, s * 0.58, glow);
                core.half_length = s * 0.35;
                core.opacity = pulse;
                core.heat = 4.5;
                core.erosion = 0.28;
                if let Some(v) = slot.core.and_then(|id| world.fx_volumes_mut().get_mut(id)) {
                    *v = core;
                } else {
                    slot.core = Some(world.fx_volumes_mut().spawn(core)?);
                }
            } else if let Some(id) = slot.core.take() {
                world.fx_volumes_mut().remove(id);
            }
            world.set_lamp(
                slot.lamp,
                Lamp::point(
                    at,
                    glow,
                    RIFT_LIGHT * (s / 1.2).min(1.0) * (1.0 + pulse),
                    RIFT_LIGHT_M,
                ),
            )?;
            let side = Vec3::new(to_eye.z, 0.0, -to_eye.x).normalize_or(Vec3::X);
            let spill = at + side * (leak * s * RIFT_W * 0.58);
            match slot.spill {
                Some(id) => world.particles_mut().set_emitter_position(id, spill)?,
                None => {
                    let e = self.pockets[p].spill.at(spill);
                    slot.spill = Some(world.particles_mut().start(e)?);
                }
            }
            world.set_place(
                slot.doors[p],
                Place::new(DOOR_AT.x, DOOR_AT.y, DOOR_AT.z).with_scale(s),
            )?;
            let pocket = &mut self.pockets[p];
            pocket.keep_until = now + 8.0;
            if pocket.running.is_empty() {
                for e in &pocket.emitters {
                    pocket.running.push(world.particles_mut().start(*e)?);
                }
            }
            any_open |= s > 0.5;
        }
        if any_open {
            self.open_frames += 1;
        }
        // Pockets in view live: pieces drift; motes stop a while after.
        for pocket in &mut self.pockets {
            if pocket.running.is_empty() {
                continue;
            }
            if now > pocket.keep_until {
                for id in pocket.running.drain(..) {
                    world.particles_mut().stop(id)?;
                }
                continue;
            }
            for &(id, at, phase, speed) in &pocket.drifters {
                let bob = (now * speed + phase).sin() * 0.8;
                let turn = (now * speed * 6.0 + phase * 57.0) % 360.0;
                world.set_place(id, Place::new(at.x, at.y + bob, at.z).with_yaw_deg(turn))?;
            }
        }
        Ok(())
    }

    /// Rifts open now (drawn or not).
    pub fn casting(&self) -> usize {
        self.casts.values().filter(|c| c.end.is_none()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> PlanesTable {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        PlanesTable::load(&root.join("../data/planes.json")).unwrap()
    }

    #[test]
    fn rift_origin_is_shared_by_the_lens_and_spell() {
        let feet = Vec3::new(8.0, 3.0, -4.0);
        let target = feet + Vec3::X * 8.0;
        let source = Source::ahead(feet, Vec3::Z, target, 1.8);
        let play = source.bind(FxPlay::points(feet, target).cast_time(1.0));
        assert_eq!(play.from, FxEnd::Point(source.at));
        assert_eq!(play.to, FxEnd::Point(target));
        assert_eq!(play.cast_time, 1.0);
        assert!(source.at.x > feet.x + 1.0 && source.at.y > feet.y);
        assert_eq!(source.at.z, feet.z);
        let near = Source::ahead(feet, Vec3::Z, feet + Vec3::X * 0.4, 1.8);
        assert!((0.0..0.4).contains(&near.reach));
        let own = Source::ahead(feet, -Vec3::Z, feet, 1.8);
        assert!(own.at.z < feet.z && own.at.x == feet.x);

        // Only this module can construct a Source. The event dispatcher
        // must pass the bound play on without substituting a body or point.
        let fx = include_str!("fx.rs");
        let cast = fx
            .split_once("FightEvent::CastStarted {")
            .unwrap()
            .1
            .split_once("FightEvent::CastStopped {")
            .unwrap()
            .0;
        assert!(cast.contains("FightEvent::Used {"));
        assert_eq!(cast.matches("self.play(").count(), 1);
        assert!(cast.contains("if seconds > 0.0"));
        assert!(cast.contains("play = rifts.open("));
        assert!(cast.contains("self.play(world, &name, play)"));
        assert!(!cast.contains("play.from") && !cast.contains("FxEnd::"));
    }

    #[test]
    fn only_a_release_peaks_and_the_core_dies_before_the_rim() {
        let mut cast = Cast {
            ability: "test".into(),
            plane: 0,
            scale: 1.0,
            start: 5.0,
            duration: 1.0,
            end: None,
            released: false,
            source: Source::ahead(Vec3::ZERO, Vec3::Z, Vec3::X, 1.8),
        };
        let close = 0.35;
        assert_eq!(cast.pulse(5.5, close), 0.0);
        let rising = cast.pulse(5.8, close);
        assert!(rising > 0.0 && rising < cast.pulse(5.95, close));
        cast.end = Some(5.8);
        assert_eq!(cast.pulse(5.8, close), rising);
        assert!(cast.pulse(5.9, close) < rising);
        cast.end = Some(6.0);
        cast.released = true;
        assert_eq!(cast.pulse(6.0, close), 1.0);
        assert!(cast.pulse(6.1, close) > cast.pulse(6.2, close));
        assert_eq!(cast.pulse(6.3, close), 0.0);
        assert!(openness(6.3, cast.start, cast.end, 0.5, close) > 0.0);
    }

    #[test]
    fn wizard_rift_rapid_releases_leave_room_for_another_caster() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mut rifts = Rifts::load(&root.join("../data/planes.json")).unwrap();
        let flash = |start| Cast {
            ability: "test".into(),
            plane: 0,
            scale: 1.0,
            start,
            duration: 0.001,
            end: Some(start),
            released: true,
            source: Source::ahead(Vec3::ZERO, Vec3::Z, Vec3::X, 1.8),
        };
        rifts.track(2, flash(1.0));
        for time in [1.0, 1.05, 1.10] {
            rifts.track(1, flash(time));
            assert_eq!(rifts.casting(), 0);
            assert_eq!(rifts.casts.len(), 2);
            assert_eq!(rifts.casts[&(2, 1)].start, 1.0);
            assert_eq!(rifts.casts[&(1, rifts.next)].start, time);
        }
    }

    #[test]
    fn wizard_rift_strain_is_local_and_never_steals_the_release() {
        let mut cast = Cast {
            ability: "test".into(),
            plane: 0,
            scale: 1.0,
            start: 5.0,
            duration: 1.0,
            end: None,
            released: false,
            source: Source::ahead(Vec3::ZERO, Vec3::Z, Vec3::X, 1.8),
        };
        let mut deepest = 1.0_f32;
        let mut brightest = 0.0_f32;
        let mut leak = 0.0_f32;
        for i in 0..30 {
            let time = 5.5 + i as f32 / 60.0;
            let full = cast.light(time, 0.35, Some(1.0), 1);
            let half = cast.light(time, 0.35, Some(0.5), 1);
            let low = cast.light(time, 0.35, Some(0.0), 1);
            assert_eq!(full, cast.light(time, 0.35, None, 1));
            assert_eq!(full.edge, 1.0);
            assert_eq!(full.pulse, cast.pulse(time, 0.35));
            assert_eq!(full.leak, 0.0);
            assert!(low.edge <= half.edge && half.edge <= full.edge);
            assert!(low.pulse <= half.pulse && half.pulse <= full.pulse);
            deepest = deepest.min(low.edge);
            brightest = brightest.max(low.edge);
            leak = leak.max(low.leak.abs());
        }
        assert!(deepest > 0.3 && brightest - deepest > 0.45 && leak > 0.6);
        let before = cast.light(5.9, 0.35, Some(0.1), 1).pulse;
        cast.end = Some(5.9);
        assert_eq!(before, cast.light(5.9, 0.35, Some(0.1), 1).pulse);
        assert!(cast.light(5.95, 0.35, Some(0.1), 1).pulse < before);

        cast.end = Some(cast.start);
        cast.released = true;
        cast.duration = 0.001;
        let flash = cast.light(cast.start, 0.35, Some(0.0), 2);
        assert_eq!(flash.pulse, 1.0);
        assert_eq!(cast.opening(cast.start, 0.5, 0.35), 1.0);
        assert!(cast.opening(5.1, 0.5, 0.35) > 0.5);
        assert_eq!(cast.opening(5.4, 0.5, 0.35), 0.0);
    }

    #[test]
    fn every_damage_type_of_a_spell_has_a_plane() {
        let t = table();
        for d in [
            "fire",
            "cold",
            "lightning",
            "nature",
            "poison",
            "shadow",
            "psychic",
            "disease",
            "spirit",
            "radiant",
            "arcane",
            "astral",
        ] {
            assert!(t.damage.contains_key(d), "no plane for {d}");
        }
    }

    #[test]
    fn rifts_grow_with_power() {
        let t = table();
        assert!(t.scale(4.0) > t.scale(1.0));
        assert!(t.scale(1.0) > 0.5 && t.scale(4.0) < 2.0);
    }

    #[test]
    fn the_nearest_casts_take_the_slots_and_keep_them() {
        let eye = Vec3::ZERO;
        let casts = [(1, Vec3::X * 5.0), (2, Vec3::X * 2.0), (3, Vec3::X * 9.0)];
        let s = assign_slots(&casts, eye, &[None, None]);
        assert_eq!(s, vec![Some(2), Some(1)]);
        // Cast 1 stays in its slot when a nearer one comes.
        let casts = [(1, Vec3::X * 5.0), (2, Vec3::X * 2.0), (4, Vec3::X * 1.0)];
        let s2 = assign_slots(&casts, eye, &s);
        assert_eq!(s2, vec![Some(2), Some(4)]);
    }

    #[test]
    fn a_rift_opens_and_closes() {
        assert_eq!(openness(0.0, 0.0, None, 0.5, 0.3), 0.0);
        assert_eq!(openness(1.0, 0.0, None, 0.5, 0.3), 1.0);
        assert_eq!(openness(2.0, 0.0, Some(1.5), 0.5, 0.3), 0.0);
    }
}
