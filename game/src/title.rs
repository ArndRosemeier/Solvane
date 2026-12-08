//! The title screen: the observatory at the top of an old Way-Spire, at
//! night. A room-sized brass orrery turns round a globe of Solvane with
//! Vespera and the Pale Crown on its rings; the menu is engraved on
//! moon-glass plates set into its outer band, and the real sky (both moons)
//! shows through the open dome. The house cat lives here.
//!
//! Concept and targets: calibration/title (concept from the title screen
//! concepts page, Arnd's pick 2026-12-08: "2 Orrery + shatter", logo A).
//!
//! Engine-side it is ordinary meshes, lamps, particles and one animated
//! cat; the scene is built round the origin in a frame of its own and turned
//! so the dome's opening faces where the moons stand at the chosen hour.

use engine::egui::{pos2, vec2, Align2, Color32, Rect};
use engine::prelude::*;
use std::path::Path;

/// What the title screen decided this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleOut {
    Stay,
    /// Into the world with the newest character.
    Continue,
    /// The character list.
    Characters,
    NewCharacter,
    /// The character list with "Join a friend" open.
    Join,
    Quit,
}

/// One plate of the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Continue,
    Characters,
    New,
    Join,
    Quit,
}

impl Item {
    fn text(self) -> &'static str {
        match self {
            Item::Continue => "Continue",
            Item::Characters => "Characters",
            Item::New => "New Character",
            Item::Join => "Join a Friend",
            Item::Quit => "Quit",
        }
    }
    fn out(self) -> TitleOut {
        match self {
            Item::Continue => TitleOut::Continue,
            Item::Characters => TitleOut::Characters,
            Item::New => TitleOut::NewCharacter,
            Item::Join => TitleOut::Join,
            Item::Quit => TitleOut::Quit,
        }
    }
}

// ------------------------------------------------------------- materials

/// Polished brass with fine engraved ticks round its rings (object frame:
/// rings lie in XZ round the origin). params[0].x: tick count.
const BRASS_WGSL: &str = r#"
fn n1(x: f32) -> f32 { return fract(sin(x * 12.9898) * 43758.5453); }
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let p = m.object_pos;
    let a = atan2(p.z, p.x) / 6.2831853 + 0.5;
    let n = max(m.params[0].x, 1.0);
    let f = fract(a * n);
    let tick = 1.0 - smoothstep(0.0, 0.06, min(f, 1.0 - f));
    let big = 1.0 - smoothstep(0.0, 0.02, min(fract(a * n / 5.0), 1.0 - fract(a * n / 5.0)));
    let grime = 0.85 + 0.15 * n1(floor(a * 97.0) + floor(p.y * 31.0));
    o.color = vec4<f32>(base.color.rgb * grime * (1.0 - 0.45 * max(tick, big)), 1.0);
    o.metallic = 0.95;
    o.roughness = 0.28 + 0.14 * (1.0 - grime) + 0.2 * max(tick, big);
    return o;
}
"#;

/// Cut stone in courses round the room (walls) and big slabs (floor).
const STONE_WGSL: &str = r#"
fn h2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let p = m.world_pos - m.params[0].xyz;
    var uv = p.xz / 2.2;
    if (abs(m.normal.y) < 0.6) {
        let arc = atan2(p.z, p.x) * length(p.xz);
        let row = floor(p.y / 0.62);
        uv = vec2<f32>(arc / 1.3 + 0.5 * (row % 2.0), p.y / 0.62);
    }
    let cell = floor(uv);
    let f = fract(uv);
    let seam = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
    let shade = 0.72 + 0.4 * h2(cell);
    let mortar = mix(0.45, 1.0, smoothstep(0.0, 0.025, seam));
    o.color = vec4<f32>(base.color.rgb * shade * mortar, 1.0);
    o.roughness = 0.6 + 0.25 * h2(cell + 3.0);
    o.metallic = 0.0;
    return o;
}
"#;

/// Frosted moon-glass with fine cracks that hold a little light.
/// params[0].x: glow (0 rest, 1 chosen), params[0].y: seed.
const MOONGLASS_WGSL: &str = r#"
fn hh(p: vec2<f32>) -> vec2<f32> {
    let q = vec2<f32>(dot(p, vec2<f32>(127.1, 311.7)), dot(p, vec2<f32>(269.5, 183.3)));
    return fract(sin(q) * 43758.5453);
}
fn cracks(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    var d1 = 9.0;
    var d2 = 9.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let g = vec2<f32>(f32(x), f32(y));
            let o = hh(i + g);
            let d = length(g + o - f);
            if (d < d1) { d2 = d1; d1 = d; } else if (d < d2) { d2 = d; }
        }
    }
    return 1.0 - smoothstep(0.0, 0.05, d2 - d1);
}
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let uv = m.object_pos.xy * 4.0 + vec2<f32>(m.params[0].y * 7.0, 0.0);
    let c = cracks(uv);
    let glow = m.params[0].x;
    let frost = vec3<f32>(0.70, 0.76, 0.84);
    o.color = vec4<f32>(mix(frost, vec3<f32>(0.92, 0.95, 1.0), c * 0.6), 1.0);
    o.roughness = 0.35;
    o.metallic = 0.0;
    let breathe = 0.85 + 0.15 * sin(m.time * 0.9 + m.params[0].y * 3.0);
    o.emission = vec3<f32>(0.55, 0.68, 0.9) * (0.02 + 0.3 * glow) * breathe
        + vec3<f32>(0.75, 0.85, 1.0) * c * (0.05 + 1.2 * glow);
    return o;
}
"#;

/// A little moon on the orrery: params[0].rgb colour, params[0].w cracks
/// (0 whole .. 1 the Pale Crown's split core, faintly glowing).
const MOON_WGSL: &str = r#"
fn h3(p: vec3<f32>) -> f32 { return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453); }
fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(mix(h3(i), h3(i + vec3<f32>(1.0, 0.0, 0.0)), u.x),
                   mix(h3(i + vec3<f32>(0.0, 1.0, 0.0)), h3(i + vec3<f32>(1.0, 1.0, 0.0)), u.x), u.y),
               mix(mix(h3(i + vec3<f32>(0.0, 0.0, 1.0)), h3(i + vec3<f32>(1.0, 0.0, 1.0)), u.x),
                   mix(h3(i + vec3<f32>(0.0, 1.0, 1.0)), h3(i + vec3<f32>(1.0, 1.0, 1.0)), u.x), u.y), u.z);
}
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let d = normalize(m.object_pos);
    let seas = smoothstep(0.45, 0.6, noise(d * 3.0) * 0.6 + noise(d * 7.0) * 0.4);
    let col = m.params[0].rgb * (1.0 - 0.45 * seas);
    let k = m.params[0].w;
    let crack = 1.0 - smoothstep(0.0, 0.03, abs(noise(d * 4.0 + vec3<f32>(5.0, 0.0, 0.0)) - 0.5));
    o.color = vec4<f32>(col * (1.0 - 0.7 * crack * k), 1.0);
    o.roughness = 0.7;
    o.metallic = 0.0;
    o.emission = m.params[0].rgb * (0.08 + 0.25 * k) + vec3<f32>(0.8, 0.9, 1.0) * crack * k * 1.5;
    return o;
}
"#;

// ------------------------------------------------------------ meshes

/// Adds a face whose front looks along `facing` (order fixed if needed).
fn face(m: &mut Mesh, ids: &[PointId], pts: &[Vec3], facing: Vec3) -> EngineResult<()> {
    let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
    if n.dot(facing) >= 0.0 {
        m.add_face(ids)
    } else {
        let mut r = ids.to_vec();
        r.reverse();
        m.add_face(&r)
    }
}

/// A torus in the XZ plane: radius `big`, tube `small`.
fn torus(big: f32, small: f32, around: u32, tube: u32, color: Color) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut ids = Vec::new();
    let mut pos = Vec::new();
    for i in 0..around {
        let u = i as f32 / around as f32 * std::f32::consts::TAU;
        let c = Vec3::new(u.cos(), 0.0, u.sin()) * big;
        for j in 0..tube {
            let v = j as f32 / tube as f32 * std::f32::consts::TAU;
            let n = Vec3::new(u.cos() * v.cos(), v.sin(), u.sin() * v.cos());
            let p = c + n * small;
            let id = m.add_point(p)?;
            m.set_point_color(id, color)?;
            m.set_point_normal(id, n)?;
            ids.push(id);
            pos.push((p, n));
        }
    }
    let at = |i: u32, j: u32| ((i % around) * tube + (j % tube)) as usize;
    for i in 0..around {
        for j in 0..tube {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let pts: Vec<Vec3> = q.iter().map(|&k| pos[k].0).collect();
            let n = pos[q[0]].1 + pos[q[2]].1;
            face(&mut m, &q.map(|k| ids[k]), &pts, n)?;
        }
    }
    Ok(m)
}

/// Which way a lathe's faces look.
#[derive(Clone, Copy)]
enum Facing {
    Out,
    In,
    Up,
    Down,
}

/// A surface of revolution round Y from a profile of (radius, height)
/// points, its faces turned by `facing`. `keep(angle_deg, y)` leaves out
/// the quads it returns false for (the dome's opening).
fn lathe(
    profile: &[(f32, f32)],
    around: u32,
    color: Color,
    facing: Facing,
    keep: &dyn Fn(f32, f32) -> bool,
) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for i in 0..around {
        let a0 = i as f32 / around as f32 * 360.0;
        let a1 = (i + 1) as f32 / around as f32 * 360.0;
        for w in profile.windows(2) {
            let (r0, y0) = w[0];
            let (r1, y1) = w[1];
            if !keep((a0 + a1) * 0.5, (y0 + y1) * 0.5) {
                continue;
            }
            let p = |r: f32, y: f32, a: f32| {
                let t = a.to_radians();
                Vec3::new(t.sin() * r, y, t.cos() * r)
            };
            let pts = [p(r0, y0, a0), p(r0, y0, a1), p(r1, y1, a1), p(r1, y1, a0)];
            let mid = (pts[0] + pts[2]) * 0.5;
            let radial = Vec3::new(mid.x, 0.0, mid.z).normalize_or_zero();
            let n = match facing {
                Facing::Out => radial,
                Facing::In => -radial,
                Facing::Up => Vec3::Y,
                Facing::Down => -Vec3::Y,
            };
            let mut ids = Vec::with_capacity(4);
            for q in &pts {
                let id = m.add_point(*q)?;
                m.set_point_color(id, color)?;
                ids.push(id);
            }
            face(&mut m, &ids, &pts, n)?;
        }
    }
    Ok(m)
}

/// The menu band: a brass ring standing up, `width` deep and `height` tall
/// at radius `r`, with a lip round its top.
fn band(r: f32, width: f32, height: f32, color: Color) -> EngineResult<Mesh> {
    let (ri, ro) = (r - width, r);
    let all = |_: f32, _: f32| true;
    let mut m = lathe(&[(ro, 0.0), (ro, height)], 144, color, Facing::Out, &all)?;
    for (profile, facing) in [
        (vec![(ro, height), (ri, height)], Facing::Up),
        (
            vec![(ro + 0.03, height - 0.03), (ro + 0.03, height + 0.03)],
            Facing::Out,
        ),
        (
            vec![(ro + 0.03, height + 0.03), (ri - 0.02, height + 0.03)],
            Facing::Up,
        ),
        (
            vec![(ro + 0.03, height - 0.03), (ro, height - 0.03)],
            Facing::Down,
        ),
        (vec![(ri, 0.0), (ri, height + 0.03)], Facing::In),
        (vec![(ri, 0.0), (ro, 0.0)], Facing::Down),
    ] {
        m.append_translated(&lathe(&profile, 144, color, facing, &all)?, Vec3::ZERO)?;
    }
    Ok(m)
}

/// A picture (RGBA8) for a textured mesh.
#[derive(Clone)]
struct Picture {
    w: u32,
    h: u32,
    rgba: Vec<u8>,
}

impl Picture {
    fn load(path: &Path) -> EngineResult<Picture> {
        let (w, h, rgba) = engine::texture::load_rgba8_png(path)?;
        Ok(Picture { w, h, rgba })
    }
}

/// A flat picture `w` x `h` metres, centred, facing +Z; `pointed` drops
/// the bottom to a point (a banner).
fn panel(w: f32, h: f32, pic: &Picture, pointed: f32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let add = |m: &mut Mesh, x: f32, y: f32| -> EngineResult<PointId> {
        let id = m.add_point(Vec3::new(x, y, 0.0))?;
        m.set_point_color(id, Color::WHITE)?;
        m.set_point_uv(id, [x / w + 0.5, 0.5 - y / h])?;
        m.set_point_normal(id, Vec3::Z)?;
        Ok(id)
    };
    let (hw, hh) = (w * 0.5, h * 0.5);
    let a = add(&mut m, -hw, -hh + pointed)?;
    let b = add(&mut m, hw, -hh + pointed)?;
    let c = add(&mut m, hw, hh)?;
    let d = add(&mut m, -hw, hh)?;
    m.add_quad(a, b, c, d)?;
    if pointed > 0.0 {
        let tip = add(&mut m, 0.0, -hh)?;
        m.add_triangle(a, tip, b)?;
    }
    m.set_albedo_rgba(pic.w, pic.h, pic.rgba.clone())?;
    Ok(m)
}

/// A sphere with longitude/latitude UVs and a picture wrapped round it.
fn globe_mesh(r: f32, pic: &Picture) -> EngineResult<Mesh> {
    let (around, down) = (64u32, 32u32);
    let mut m = Mesh::new();
    let mut ids = Vec::new();
    for j in 0..=down {
        let v = j as f32 / down as f32;
        let lat = v * std::f32::consts::PI;
        for i in 0..=around {
            let u = i as f32 / around as f32;
            let lon = u * std::f32::consts::TAU;
            let n = Vec3::new(lat.sin() * lon.cos(), lat.cos(), -lat.sin() * lon.sin());
            let id = m.add_point(n * r)?;
            m.set_point_color(id, Color::WHITE)?;
            m.set_point_normal(id, n)?;
            m.set_point_uv(id, [u, v])?;
            ids.push((id, n));
        }
    }
    let at = |i: u32, j: u32| ids[(j * (around + 1) + i) as usize];
    for j in 0..down {
        for i in 0..around {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let pts: Vec<Vec3> = q.iter().map(|p| p.1 * r).collect();
            let out = (q[0].1 + q[2].1).normalize_or_zero();
            let ids: Vec<PointId> = q.iter().map(|p| p.0).collect();
            if j == 0 {
                face(
                    &mut m,
                    &[ids[0], ids[2], ids[3]],
                    &[pts[0], pts[2], pts[3]],
                    out,
                )?;
            } else if j == down - 1 {
                face(
                    &mut m,
                    &[ids[0], ids[1], ids[2]],
                    &[pts[0], pts[1], pts[2]],
                    out,
                )?;
            } else {
                face(&mut m, &ids, &pts, out)?;
            }
        }
    }
    m.set_albedo_rgba(pic.w, pic.h, pic.rgba.clone())?;
    Ok(m)
}

/// A disc on the floor with a picture laid flat on it (the inlay).
fn inlay(r: f32, pic: &Picture) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let n = 72;
    let add = |m: &mut Mesh, x: f32, z: f32| -> EngineResult<PointId> {
        let id = m.add_point(Vec3::new(x, 0.0, z))?;
        // Darker than the picture: slate and worn brass, not a poster.
        m.set_point_color(id, rgb(120, 118, 118))?;
        m.set_point_uv(id, [x / (2.0 * r) + 0.5, z / (2.0 * r) + 0.5])?;
        m.set_point_normal(id, Vec3::Y)?;
        Ok(id)
    };
    let c = add(&mut m, 0.0, 0.0)?;
    let mut ring = vec![];
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        ring.push((
            add(&mut m, a.cos() * r, a.sin() * r)?,
            Vec3::new(a.cos() * r, 0.0, a.sin() * r),
        ));
    }
    for k in 0..n {
        let (a, pa) = ring[k];
        let (b, pb) = ring[(k + 1) % n];
        face(&mut m, &[c, a, b], &[Vec3::ZERO, pa, pb], Vec3::Y)?;
    }
    m.set_albedo_rgba(pic.w, pic.h, pic.rgba.clone())?;
    Ok(m)
}

/// The room's painted things, read before the window opens.
struct Pictures {
    globe: Picture,
    chart: Picture,
    floor: Picture,
    shelf: Picture,
    banner: Picture,
}

// --------------------------------------------------------------- scene

fn brass_colour() -> Color {
    rgb(168, 136, 86)
}
/// The menu band: radius, height of its foot and its height.
const BAND_R: f32 = 3.4;
const BAND_Y: f32 = 1.0;
const BAND_H: f32 = 0.42;
/// Degrees between two plates on the band.
const PLATE_STEP: f32 = 23.0;
/// The globe's centre (the orrery's heart).
const HEART: Vec3 = Vec3::new(0.0, 2.45, -1.0);
/// The room: radius, wall height, dome height above the wall.
const ROOM_R: f32 = 10.0;
const WALL_H: f32 = 8.0;
const DOME_H: f32 = 7.0;
/// Where the camera rests, and what it looks at (scene frame).
const EYE: Vec3 = Vec3::new(0.0, 2.25, 6.7);
const LOOK: Vec3 = Vec3::new(0.35, 1.95, -1.0);

/// One gimbal ring of the orrery: pivot (tilt) and the ring that spins in it.
struct Gimbal {
    pivot: EntityId,
    ring: EntityId,
    tilt: f32,
    precess: f32,
    spin: f32,
    speed: f32,
}

struct Plate {
    item: Item,
    entity: EntityId,
    frame: EntityId,
    material: CustomMaterialId,
    glow: f32,
    /// Where its label stood on the last frame (design units), to hit-test.
    rect: Option<Rect>,
    /// How much it faces the camera (0..1).
    facing: f32,
    /// Shattered (Continue): its glass is gone.
    gone: bool,
}

struct Candle {
    lamp: engine::lamps::LampId,
    at: Vec3,
    lit_at: f32,
    flame: Option<engine::particles::EmitterId>,
}

/// The way out once a plate was chosen: what, and since when.
struct Leaving {
    item: Item,
    since: f32,
}

pub struct Title {
    skin: UiSkin,
    items: Vec<Item>,
    /// The scene's turn about Y (degrees): its -Z faces the moons' side.
    turn: f32,
    hour: f32,
    day: f32,
    /// The colour grade of a Veridian night (`data/looks/light.json`).
    grade: crate::look::Grade,
    built: bool,
    entities: Vec<EntityId>,
    lamps: Vec<engine::lamps::LampId>,
    emitters: Vec<engine::particles::EmitterId>,
    band: Option<EntityId>,
    band_yaw: f32,
    band_vel: f32,
    plates: Vec<Plate>,
    gimbals: Vec<Gimbal>,
    globe: Option<EntityId>,
    shutters: Vec<(EntityId, f32)>,
    candles: Vec<Candle>,
    cat: Option<Cat>,
    cat_model: Option<AnimatedModel>,
    pictures: Pictures,
    hovered: Option<usize>,
    selected: usize,
    /// When the scene first showed (frame time).
    start: Option<f32>,
    /// The intro was skipped (a key or click): everything at its end state.
    skip: bool,
    leaving: Option<Leaving>,
    last_pointer: Option<engine::egui::Pos2>,
    still_since: f32,
    /// A scripted title screen (verify runs): at each age, step to the next
    /// plate (None) or choose the plate that answers with this.
    script: Vec<(f32, Option<TitleOut>)>,
}

/// The cat on the band: which clip and since when.
struct Cat {
    id: EntityId,
    clip: &'static str,
    since: f32,
    /// Seconds the current clip runs before the next.
    hold: f32,
}

fn rot(turn: f32, v: Vec3) -> Vec3 {
    Quat::from_rotation_y(turn.to_radians()) * v
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Title {
    /// The title screen; `has_saves` decides whether Continue and
    /// Characters are offered.
    pub fn new(
        root: &Path,
        light: &crate::look::LightFile,
        has_saves: bool,
    ) -> EngineResult<Title> {
        let skin = UiSkin::load(root.join("ui/skin.json"))?;
        let mut items = vec![];
        if has_saves {
            items.extend([Item::Continue, Item::Characters]);
        }
        items.extend([Item::New, Item::Join, Item::Quit]);
        let moons: Vec<MoonSpec> = light
            .moons
            .iter()
            .map(crate::sky_clock::moon_spec)
            .collect();
        let (hour, day, bearing) = moon_night(&moons);
        let cat_path = root.join("assets/creatures/creature_house_cat.glb");
        let cat_model = AnimatedModel::load_with(
            &cat_path,
            cat_path.parent().unwrap_or(root),
            &EngineLimits::default(),
        )?;
        let pic = |name: &str| Picture::load(&root.join("assets/title").join(name));
        let pictures = Pictures {
            globe: pic("globe.webp")?,
            chart: pic("chart.webp")?,
            floor: pic("floor.webp")?,
            shelf: pic("shelf.webp")?,
            banner: pic("banner.webp")?,
        };
        Ok(Title {
            pictures,
            skin,
            items,
            // The moons stand a little right of the view's middle.
            turn: -(bearing - 16.0),
            hour,
            day,
            grade: light
                .regions
                .values()
                .next()
                .map(|r| r.grade.at_night(1.0))
                .ok_or_else(|| {
                    EngineError::InvalidValue("data/looks/light.json has no region".into())
                })?,
            built: false,
            entities: vec![],
            lamps: vec![],
            emitters: vec![],
            band: None,
            band_yaw: 0.0,
            band_vel: 0.0,
            plates: vec![],
            gimbals: vec![],
            globe: None,
            shutters: vec![],
            candles: vec![],
            cat: None,
            cat_model: Some(cat_model),
            hovered: None,
            selected: 0,
            start: None,
            skip: false,
            leaving: None,
            last_pointer: None,
            still_since: 0.0,
            script: vec![],
        })
    }

    /// A scripted title screen for verify runs.
    pub fn script(&mut self, steps: Vec<(f32, Option<TitleOut>)>) {
        self.script = steps;
    }

    fn at(&self, local: Vec3) -> Vec3 {
        rot(self.turn, local)
    }

    fn spawn(
        &mut self,
        world: &mut World,
        mesh: Mesh,
        local: Vec3,
        yaw: f32,
    ) -> EngineResult<EntityId> {
        let id = world.spawn(mesh);
        let p = self.at(local);
        world.set_place(id, Place::new(p.x, p.y, p.z).with_yaw_deg(yaw + self.turn))?;
        self.entities.push(id);
        Ok(id)
    }

    fn build(&mut self, world: &mut World, moons: Vec<MoonSpec>) -> EngineResult<()> {
        let mut sky = PhysicalSky::at_hour(self.hour);
        sky.day = self.day;
        sky.weather = SkyWeather {
            cover: 0.18,
            density: 0.5,
            ..SkyWeather::CLEAR
        };
        world.set_physical_sky(Some(sky));
        world.set_atmosphere(None)?;
        world.set_volumetric_clouds(None)?;
        world.set_moons(moons)?;
        world.set_eye_adaptation(None);
        world.set_camera_lens(50.0, 0.05);
        world.set_light_shafts(9.0)?;
        // The land's night grade (the sky through the dome is the game's
        // own night), a little more colour for the candlelit room.
        let g = &self.grade;
        world.set_color_grade(ColorGrade {
            exposure: g.exposure,
            contrast: g.contrast,
            saturation: (g.saturation + 0.3).min(1.0),
            temperature: g.temperature * 0.5,
            tint: 0.0,
            shadows: Vec3::from_array(g.shadows),
            highlights: Vec3::from_array(g.highlights),
            vignette: g.vignette.max(0.3),
        })?;

        // ---- the room
        let stone = world
            .add_material(CustomMaterial::new("title_stone", STONE_WGSL).param(0, [0.0; 4]))?;
        let brass = world.add_material(
            CustomMaterial::new("title_brass", BRASS_WGSL).param(0, [72.0, 0.0, 0.0, 0.0]),
        )?;
        let brass_plain = world.add_material(
            CustomMaterial::new("title_brass_plain", BRASS_WGSL).param(0, [1.0, 0.0, 0.0, 0.0]),
        )?;
        let floor = self.spawn(
            world,
            Shape::cylinder(
                (0.0, -0.05, 0.0),
                (0.0, 1.0, 0.0),
                ROOM_R + 0.3,
                0.1,
                96,
                rgb(64, 64, 70),
            )?,
            Vec3::ZERO,
            0.0,
        )?;
        world.set_custom_material(floor, stone)?;
        // The brass inlay under the orrery, the charts, shelves and a banner
        // on the walls (left and back; the opening is to the right).
        let mut floor_inlay = inlay(4.6, &self.pictures.floor)?;
        floor_inlay.set_surface_material(SurfaceMaterial {
            roughness: 0.4,
            metallic: 0.0,
            ..SurfaceMaterial::default()
        });
        self.spawn(world, floor_inlay, Vec3::new(HEART.x, 0.006, HEART.z), 0.0)?;
        let on_wall = |a: f32, y: f32| {
            let t = a.to_radians();
            Vec3::new(t.sin() * (ROOM_R - 0.14), y, t.cos() * (ROOM_R - 0.14))
        };
        let things: Vec<(f32, f32, Mesh)> = vec![
            (226.0, 3.6, panel(2.0, 2.65, &self.pictures.chart, 0.0)?),
            (204.0, 3.9, panel(1.3, 1.75, &self.pictures.chart, 0.0)?),
            (247.0, 2.0, panel(2.2, 3.9, &self.pictures.shelf, 0.0)?),
            (265.0, 2.0, panel(2.2, 3.9, &self.pictures.shelf, 0.0)?),
            (122.0, 2.0, panel(2.2, 3.9, &self.pictures.shelf, 0.0)?),
            (192.0, 5.9, panel(1.0, 2.85, &self.pictures.banner, 0.45)?),
            (283.0, 5.9, panel(1.0, 2.85, &self.pictures.banner, 0.45)?),
        ];
        for (a, y, mut mesh) in things {
            mesh.set_surface_material(SurfaceMaterial {
                roughness: 0.8,
                metallic: 0.0,
                ..SurfaceMaterial::default()
            });
            self.spawn(world, mesh, on_wall(a, y), a + 180.0)?;
        }
        // The shelves stand in dark oak cases (sides, top, a plinth).
        for a in [247.0f32, 265.0, 122.0] {
            let oak = rgb(46, 30, 20);
            let mut case = Mesh::new();
            case.add_box(Vec3::new(-1.16, 0.0, 0.16), Vec3::new(0.12, 4.1, 0.44), oak)?;
            case.add_box(Vec3::new(1.16, 0.0, 0.16), Vec3::new(0.12, 4.1, 0.44), oak)?;
            case.add_box(Vec3::new(0.0, 2.0, 0.16), Vec3::new(2.44, 0.16, 0.48), oak)?;
            case.add_box(Vec3::new(0.0, -1.98, 0.18), Vec3::new(2.44, 0.12, 0.5), oak)?;
            let mut at = on_wall(a, 2.0);
            at.y = 2.0;
            self.spawn(world, case, at, a + 180.0)?;
        }
        // The opening: centred on the scene's -Z turned 16 degrees right,
        // wide enough for both moons, from 3.4 m up over the dome's crown.
        let open_az = 180.0 - 16.0;
        let keep = move |a: f32, y: f32| {
            let d = ((a - open_az + 540.0) % 360.0 - 180.0).abs();
            !(d < 24.0 && y > 3.4)
        };
        let mut profile = vec![(ROOM_R, 0.0), (ROOM_R, WALL_H * 0.5), (ROOM_R, WALL_H)];
        for k in 1..=10 {
            let t = k as f32 / 10.0 * std::f32::consts::FRAC_PI_2;
            profile.push((ROOM_R * t.cos().max(0.02), WALL_H + DOME_H * t.sin()));
        }
        let shell = lathe(&profile, 96, rgb(112, 106, 100), Facing::In, &keep)?;
        let shell = self.spawn(world, shell, Vec3::ZERO, 0.0)?;
        world.set_custom_material(shell, stone)?;
        // Brass ribs up the dome, and a rim where the wall meets it.
        for k in 0..16 {
            let a = k as f32 * 22.5;
            let d = ((a - open_az + 540.0) % 360.0 - 180.0).abs();
            if d < 26.0 {
                continue;
            }
            let mut rib = Mesh::new();
            for j in 0..10 {
                let t0 = j as f32 / 10.0 * std::f32::consts::FRAC_PI_2;
                let t1 = (j + 1) as f32 / 10.0 * std::f32::consts::FRAC_PI_2;
                let at = |t: f32, x: f32| {
                    Vec3::new(
                        x,
                        WALL_H + (DOME_H - 0.1) * t.sin(),
                        (ROOM_R - 0.1) * t.cos(),
                    )
                };
                let pts = [at(t0, -0.08), at(t0, 0.08), at(t1, 0.08), at(t1, -0.08)];
                let mut ids = Vec::with_capacity(4);
                for q in &pts {
                    let id = rib.add_point(*q)?;
                    rib.set_point_color(id, brass_colour())?;
                    ids.push(id);
                }
                let inward = Vec3::new(0.0, WALL_H, 0.0) - (pts[0] + pts[2]) * 0.5;
                face(&mut rib, &ids, &pts, inward)?;
            }
            let id = self.spawn(world, rib, Vec3::ZERO, a)?;
            world.set_custom_material(id, brass_plain)?;
        }
        // The rim where wall meets dome, broken by the opening.
        let rim_keep = move |a: f32, _: f32| ((a - open_az + 540.0) % 360.0 - 180.0).abs() > 25.0;
        let (r0, r1, y0, y1) = (ROOM_R - 0.22, ROOM_R, WALL_H - 0.12, WALL_H + 0.12);
        let mut rim = lathe(
            &[(r0, y0), (r0, y1)],
            96,
            brass_colour(),
            Facing::In,
            &rim_keep,
        )?;
        rim.append_translated(
            &lathe(
                &[(r0, y1), (r1, y1)],
                96,
                brass_colour(),
                Facing::Up,
                &rim_keep,
            )?,
            Vec3::ZERO,
        )?;
        rim.append_translated(
            &lathe(
                &[(r0, y0), (r1, y0)],
                96,
                brass_colour(),
                Facing::Down,
                &rim_keep,
            )?,
            Vec3::ZERO,
        )?;
        let rim = self.spawn(world, rim, Vec3::ZERO, 0.0)?;
        world.set_custom_material(rim, brass)?;

        // The shutters: two curved stone leaves over the opening that roll
        // aside when the screen opens.
        for side in [-1.0f32, 1.0] {
            let leaf = lathe(
                &profile,
                96,
                rgb(104, 98, 92),
                Facing::In,
                &move |a: f32, y: f32| {
                    let d = (a - open_az + 540.0) % 360.0 - 180.0;
                    y > 3.4 && d * side >= 0.0 && d.abs() < 24.5
                },
            )?;
            let id = self.spawn(world, leaf, Vec3::ZERO, 0.0)?;
            world.set_custom_material(id, stone)?;
            self.shutters.push((id, side));
        }

        // ---- the orrery
        // Pedestal and foot.
        let foot = self.spawn(
            world,
            Shape::cylinder(
                (0.0, 0.08, 0.0),
                (0.0, 1.0, 0.0),
                1.2,
                0.16,
                48,
                brass_colour(),
            )?,
            Vec3::new(HEART.x, 0.0, HEART.z),
            0.0,
        )?;
        world.set_custom_material(foot, brass)?;
        let column = self.spawn(
            world,
            Shape::cylinder(
                (0.0, 0.85, 0.0),
                (0.0, 1.0, 0.0),
                0.16,
                1.5,
                24,
                brass_colour(),
            )?,
            Vec3::new(HEART.x, 0.0, HEART.z),
            0.0,
        )?;
        world.set_custom_material(column, brass_plain)?;
        // Globe and its meridian.
        let mut gm = globe_mesh(0.72, &self.pictures.globe)?;
        gm.set_surface_material(SurfaceMaterial {
            roughness: 0.42,
            metallic: 0.0,
            ..SurfaceMaterial::default()
        });
        let globe = self.spawn(world, gm, HEART, 0.0)?;
        self.globe = Some(globe);
        let meridian = self.spawn(
            world,
            torus(0.86, 0.035, 72, 8, brass_colour())?,
            HEART,
            0.0,
        )?;
        let p = self.at(HEART);
        world.set_place(
            meridian,
            Place::new(p.x, p.y, p.z)
                .with_yaw_deg(self.turn + 70.0)
                .with_roll_deg(90.0),
        )?;
        world.set_custom_material(meridian, brass)?;
        // Gimbal rings, each carrying something.
        let moon_mat = |w: &mut World, name: &str, c: [f32; 3], k: f32| {
            w.add_material(CustomMaterial::new(name, MOON_WGSL).param(0, [c[0], c[1], c[2], k]))
        };
        let vespera = moon_mat(world, "title_vespera", [0.86, 0.74, 0.5], 0.0)?;
        let crown = moon_mat(world, "title_crown", [0.82, 0.86, 0.92], 1.0)?;
        for (i, (r, tilt, precess, speed)) in [
            (1.45f32, 24.0f32, 20.0f32, 9.0f32),
            (1.85, -38.0, 110.0, -6.0),
            (2.25, 12.0, -40.0, 4.0),
        ]
        .into_iter()
        .enumerate()
        {
            let pivot = world.spawn_pivot(
                Place::new(p.x, p.y, p.z)
                    .with_yaw_deg(precess + self.turn)
                    .with_pitch_deg(tilt),
            );
            let ring = world.spawn(torus(r, 0.04 + 0.01 * i as f32, 120, 8, brass_colour())?);
            world.attach(ring, pivot, Place::new(0.0, 0.0, 0.0))?;
            world.set_custom_material(ring, brass)?;
            self.entities.push(ring);
            match i {
                1 => {
                    let m = world.spawn(Shape::ball((0.0, 0.0, 0.0), 0.2, rgb(220, 190, 130))?);
                    world.attach(m, ring, Place::new(r, 0.0, 0.0))?;
                    world.set_custom_material(m, vespera)?;
                    self.entities.push(m);
                }
                2 => {
                    let m = world.spawn(Shape::ball((0.0, 0.0, 0.0), 0.15, rgb(210, 220, 235))?);
                    world.attach(m, ring, Place::new(0.0, 0.0, r))?;
                    world.set_custom_material(m, crown)?;
                    self.entities.push(m);
                    // Its debris: beads trailing along the ring.
                    let mut beads = Mesh::new();
                    for k in 1..26 {
                        let a = (k as f32 * 2.6).to_radians();
                        let s = 0.025 + 0.02 * ((k * 7 % 5) as f32 / 5.0);
                        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                        for sign in [1.0f32, -1.0] {
                            let c =
                                Vec3::new((a * sign).sin() * r, 0.03 * side, (a * sign).cos() * r);
                            beads.append_translated(
                                &Shape::ball((0.0, 0.0, 0.0), s, rgb(220, 228, 240))?,
                                c,
                            )?;
                        }
                    }
                    let b = world.spawn(beads);
                    world.attach(b, ring, Place::new(0.0, 0.0, 0.0))?;
                    world.set_custom_material(b, crown)?;
                    self.entities.push(b);
                }
                _ => {}
            }
            self.gimbals.push(Gimbal {
                pivot,
                ring,
                tilt,
                precess,
                spin: i as f32 * 70.0,
                speed,
            });
        }
        // The menu band on eight legs.
        let band_mesh = band(BAND_R, 0.3, BAND_H, brass_colour())?;
        let band_id = self.spawn(world, band_mesh, Vec3::new(HEART.x, BAND_Y, HEART.z), 0.0)?;
        world.set_custom_material(band_id, brass)?;
        self.band = Some(band_id);
        for k in 0..8 {
            let a = (k as f32 * 45.0 + 22.5).to_radians();
            let at = Vec3::new(
                HEART.x + a.sin() * (BAND_R - 0.15),
                0.0,
                HEART.z + a.cos() * (BAND_R - 0.15),
            );
            let leg = self.spawn(
                world,
                Shape::cylinder(
                    (0.0, BAND_Y * 0.5, 0.0),
                    (0.0, 1.0, 0.0),
                    0.06,
                    BAND_Y,
                    12,
                    brass_colour(),
                )?,
                at,
                0.0,
            )?;
            world.set_custom_material(leg, brass_plain)?;
        }
        // The plates, set into the band's outer face.
        let n = self.items.len();
        for (i, item) in self.items.clone().into_iter().enumerate() {
            let phi = (i as f32 - (n as f32 - 1.0) * 0.5) * PLATE_STEP;
            let mat = world.add_material(
                CustomMaterial::new(format!("title_plate_{i}"), MOONGLASS_WGSL)
                    .param(0, [0.0, i as f32 * 1.37, 0.0, 0.0]),
            )?;
            let mut m = Mesh::new();
            m.add_box(Vec3::ZERO, Vec3::new(1.22, 0.3, 0.03), rgb(200, 210, 225))?;
            let plate = world.spawn(m);
            let t = phi.to_radians();
            world.attach(
                plate,
                band_id,
                Place::new(
                    t.sin() * (BAND_R + 0.02),
                    BAND_H * 0.5,
                    t.cos() * (BAND_R + 0.02),
                )
                .with_yaw_deg(phi),
            )?;
            world.set_custom_material(plate, mat)?;
            // A brass frame round it.
            let mut fr = Mesh::new();
            fr.add_box(
                Vec3::new(0.0, 0.17, -0.01),
                Vec3::new(1.3, 0.04, 0.05),
                brass_colour(),
            )?;
            fr.add_box(
                Vec3::new(0.0, -0.17, -0.01),
                Vec3::new(1.3, 0.04, 0.05),
                brass_colour(),
            )?;
            fr.add_box(
                Vec3::new(0.63, 0.0, -0.01),
                Vec3::new(0.04, 0.38, 0.05),
                brass_colour(),
            )?;
            fr.add_box(
                Vec3::new(-0.63, 0.0, -0.01),
                Vec3::new(0.04, 0.38, 0.05),
                brass_colour(),
            )?;
            let frame = world.spawn(fr);
            world.attach(frame, plate, Place::new(0.0, 0.0, 0.0))?;
            world.set_custom_material(frame, brass_plain)?;
            self.entities.extend([plate, frame]);
            self.plates.push(Plate {
                item,
                entity: plate,
                frame,
                material: mat,
                glow: 0.0,
                rect: None,
                facing: 0.0,
                gone: false,
            });
        }

        // ---- the desk, candles, telescope
        let wood = rgb(58, 38, 24);
        let mut desk = Mesh::new();
        desk.add_box(Vec3::new(0.0, 0.86, 0.0), Vec3::new(2.4, 0.08, 1.1), wood)?;
        for (x, z) in [(-1.1, -0.48), (1.1, -0.48), (-1.1, 0.48), (1.1, 0.48)] {
            desk.add_box(Vec3::new(x, 0.43, z), Vec3::new(0.09, 0.86, 0.09), wood)?;
        }
        // Books and a star atlas.
        desk.add_box(
            Vec3::new(-0.6, 0.93, 0.1),
            Vec3::new(0.5, 0.06, 0.36),
            rgb(90, 30, 26),
        )?;
        desk.add_box(
            Vec3::new(-0.6, 0.99, 0.1),
            Vec3::new(0.46, 0.06, 0.34),
            rgb(30, 46, 70),
        )?;
        desk.add_box(
            Vec3::new(0.3, 0.905, 0.05),
            Vec3::new(0.7, 0.01, 0.5),
            rgb(196, 176, 132),
        )?;
        self.spawn(world, desk, Vec3::new(-3.0, 0.0, 4.0), 18.0)?;
        let astro = self.spawn(
            world,
            torus(0.22, 0.015, 48, 6, brass_colour())?,
            Vec3::new(-3.55, 1.16, 3.75),
            0.0,
        )?;
        let q = self.at(Vec3::new(-3.55, 1.16, 3.75));
        world.set_place(
            astro,
            Place::new(q.x, q.y, q.z)
                .with_yaw_deg(30.0 + self.turn)
                .with_roll_deg(80.0),
        )?;
        world.set_custom_material(astro, brass)?;
        let cream = rgb(196, 178, 146);
        for (k, (x, z, h)) in [
            (-3.9f32, 4.25f32, 0.28f32),
            (-2.2, 3.6, 0.2),
            (-2.0, 3.95, 0.34),
            (3.9, 5.2, 0.3),
        ]
        .into_iter()
        .enumerate()
        {
            let base_y = if k == 3 { 1.05 } else { 0.9 };
            if k == 3 {
                // A tall stand by the telescope.
                let stand = self.spawn(
                    world,
                    Shape::cylinder(
                        (0.0, 0.52, 0.0),
                        (0.0, 1.0, 0.0),
                        0.05,
                        1.05,
                        12,
                        brass_colour(),
                    )?,
                    Vec3::new(x, 0.0, z),
                    0.0,
                )?;
                world.set_custom_material(stand, brass_plain)?;
            }
            self.spawn(
                world,
                Shape::cylinder((0.0, h * 0.5, 0.0), (0.0, 1.0, 0.0), 0.035, h, 12, cream)?,
                Vec3::new(x, base_y, z),
                0.0,
            )?;
            let at = self.at(Vec3::new(x, base_y + h + 0.05, z));
            let lamp = world.add_lamp(
                Lamp::point(at, rgb(255, 160, 80), 0.0, 9.0)
                    .flicker(0.3)
                    .shadows(k < 2),
            )?;
            self.lamps.push(lamp);
            self.candles.push(Candle {
                lamp,
                at,
                lit_at: 0.6 + 0.45 * k as f32,
                flame: None,
            });
        }
        // The telescope on its tripod, aimed out of the opening.
        let tel_at = Vec3::new(4.6, 0.0, 1.8);
        for k in 0..3 {
            let a = (k as f32 * 120.0).to_radians();
            let foot = Vec3::new(a.sin() * 0.55, 0.0, a.cos() * 0.55);
            let top = Vec3::new(0.0, 1.5, 0.0);
            let mid = (foot + top) * 0.5;
            let dir = top - foot;
            let leg = Shape::cylinder(mid, dir, 0.03, dir.length(), 8, wood)?;
            self.spawn(world, leg, tel_at, 0.0)?;
        }
        let aim = Vec3::new((-16.0f32).to_radians().sin() * -1.0, 0.55, -1.0).normalize();
        let tube = Shape::cylinder(
            Vec3::new(0.0, 1.55, 0.0) + aim * 0.4,
            aim,
            0.11,
            1.6,
            20,
            brass_colour(),
        )?;
        let tube = self.spawn(world, tube, tel_at, 0.0)?;
        world.set_custom_material(tube, brass_plain)?;

        // ---- light: moonlight through the opening, a dim cool fill
        let beam_from = self.at(Vec3::new(3.0, 12.0, -9.0));
        let beam_dir = self.at(HEART - Vec3::new(3.0, 12.0, -9.0)).normalize();
        self.lamps.push(
            world.add_lamp(
                Lamp::spot(
                    beam_from,
                    beam_dir,
                    26.0,
                    rgb(170, 195, 255),
                    26.0 * LAMP_GAIN,
                    30.0,
                )
                .shadows(true),
            )?,
        );
        self.lamps.push(world.add_lamp(Lamp::point(
            self.at(Vec3::new(0.0, 6.0, 2.0)),
            rgb(120, 140, 200),
            1.6 * LAMP_GAIN,
            24.0,
        ))?);
        self.lamps.push(world.add_lamp(Lamp::point(
            self.at(Vec3::new(-5.5, 3.5, 2.0)),
            rgb(255, 170, 110),
            1.4 * LAMP_GAIN,
            14.0,
        ))?);
        self.lamps.push(world.add_lamp(Lamp::point(
            self.at(Vec3::new(6.0, 3.0, -2.0)),
            rgb(255, 170, 110),
            0.9 * LAMP_GAIN,
            12.0,
        ))?);
        self.lamps.push(world.add_lamp(Lamp::point(
            self.at(Vec3::new(-2.0, 5.5, -7.0)),
            rgb(150, 165, 210),
            1.2 * LAMP_GAIN,
            14.0,
        ))?);
        // Star-Ash motes drifting in the moonbeam.
        let motes = ParticleEmitter::new(self.at(HEART + Vec3::new(0.6, 1.4, 0.5)))
            .with_mode(engine::particles::ParticleMode::Continuous)
            .with_rate(10.0)
            .with_shape(engine::particles::ParticleShape::Sphere)
            .with_spread(Vec3::new(2.6, 2.0, 2.6))
            .with_velocity(Vec3::new(0.02, -0.05, 0.0))
            .with_velocity_jitter(Vec3::splat(0.03))
            .with_silhouette(engine::particles::ParticleSilhouette::SoftOrb)
            .with_blend(engine::particles::ParticleBlend::Additive)
            .with_color(Color::rgba(200, 215, 255, 200))
            .with_size(0.018)
            .with_size_variation(0.5)
            .with_size_over_life(engine::particles::SizeOverLife::FadeInOut)
            .with_lifetime(9.0)
            .with_turbulence(0.15)
            .with_emissive_intensity(2.5);
        self.emitters.push(world.particles_mut().start(motes)?);

        // ---- the cat, asleep on the band to the right of the plates
        if let Some(model) = self.cat_model.take() {
            let phi = 0.45 * PLATE_STEP;
            let t = phi.to_radians();
            let id = world.spawn_animated(model, Place::new(0.0, 0.0, 0.0))?;
            let r = BAND_R - 0.15;
            world.attach(
                id,
                band_id,
                Place::new(t.sin() * r, BAND_H + 0.03, t.cos() * r).with_yaw_deg(phi - 90.0),
            )?;
            world.set_place(
                id,
                Place::new(t.sin() * r, BAND_H + 0.03, t.cos() * r)
                    .with_yaw_deg(phi - 90.0)
                    .with_scale(1.2),
            )?;
            world.play_animation(id, "Sleep")?;
            self.entities.push(id);
            self.cat = Some(Cat {
                id,
                clip: "Sleep",
                since: 0.0,
                hold: 14.0,
            });
        }
        self.built = true;
        Ok(())
    }

    /// The title screen's scene goes; the world is the front end's again.
    pub fn leave(&mut self, world: &mut World) {
        for e in self.entities.drain(..) {
            world.despawn(e);
        }
        for g in self.gimbals.drain(..) {
            world.despawn(g.ring);
            world.despawn(g.pivot);
        }
        for l in self.lamps.drain(..) {
            world.remove_lamp(l);
        }
        let ids: Vec<_> = self
            .emitters
            .drain(..)
            .chain(self.candles.iter_mut().filter_map(|c| c.flame.take()))
            .collect();
        world.particles_mut().stop_all(&ids);
        self.candles.clear();
        self.plates.clear();
        self.shutters.clear();
        let _ = world.set_moons(vec![]);
        let _ = world.set_light_shafts(0.0);
        let _ = world.set_color_grade(ColorGrade::default());
        self.built = false;
    }

    /// Seconds since the screen showed, the intro skipped to its end.
    fn age(&self, now: f32) -> f32 {
        let a = now - self.start.unwrap_or(now);
        if self.skip {
            a.max(INTRO_S)
        } else {
            a
        }
    }

    pub fn frame(
        &mut self,
        world: &mut World,
        frame: &Frame,
        light: &crate::look::LightFile,
    ) -> EngineResult<TitleOut> {
        if !self.built {
            let moons = light
                .moons
                .iter()
                .map(crate::sky_clock::moon_spec)
                .collect();
            self.build(world, moons)?;
        }
        let now = frame.time;
        if self.start.is_none() {
            self.start = Some(now);
        }
        let any_key = frame.ui.ctx().input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, engine::egui::Event::Key { pressed: true, .. }))
        });
        if (any_key || frame.input.mouse_clicked(MouseButton::Left)) && self.age(now) < INTRO_S {
            self.skip = true;
        }
        let age = self.age(now);
        let dt = frame.dt.min(0.1);
        self.animate(world, now, age, dt)?;
        let out = self.menu(world, frame, now, age)?;
        self.cat(world, now)?;
        world.report("title_age", age);
        world.report(
            "title_sky",
            format!("hour {:.1} day {}", self.hour, self.day),
        );
        world.report("title_items", self.items.len());
        world.report("title_hovered", self.hovered.map_or(-1, |h| h as i64));
        Ok(out)
    }

    fn animate(&mut self, world: &mut World, now: f32, age: f32, dt: f32) -> EngineResult<()> {
        // Candles light one after another.
        for c in &mut self.candles {
            let k = ((age - c.lit_at) / 0.5).clamp(0.0, 1.0);
            let lamp = Lamp::point(c.at, rgb(255, 160, 80), CANDLE * k, 9.0)
                .flicker(0.3)
                .shadows(true);
            world.set_lamp(c.lamp, lamp)?;
            if k > 0.0 && c.flame.is_none() {
                let flame = ParticleEmitter::flames(c.at - Vec3::Y * 0.03, 0.05);
                c.flame = Some(world.particles_mut().start(flame)?);
            }
        }
        // The shutters roll aside between 1.6 and 4 s.
        let open = ease((age - 1.6) / 2.4);
        for &(id, side) in &self.shutters {
            world.set_place(
                id,
                Place::new(0.0, 0.0, 0.0).with_yaw_deg(self.turn + side * 52.0 * open),
            )?;
        }
        // The rings turn; leaving for a new character they swing open.
        let bloom = match &self.leaving {
            Some(l) if l.item == Item::New => ease((now - l.since) / 1.2),
            _ => 0.0,
        };
        let center = self.at(HEART);
        for (i, g) in self.gimbals.iter_mut().enumerate() {
            g.spin += g.speed * dt * (1.0 + 2.0 * bloom);
            let tilt = g.tilt + bloom * (70.0 - g.tilt + i as f32 * 25.0);
            world.set_place(
                g.pivot,
                Place::new(center.x, center.y, center.z)
                    .with_yaw_deg(g.precess + self.turn + now * 1.5)
                    .with_pitch_deg(tilt),
            )?;
            world.set_place(g.ring, Place::new(0.0, 0.0, 0.0).with_yaw_deg(g.spin))?;
        }
        if let Some(globe) = self.globe {
            world.set_place(
                globe,
                Place::new(center.x, center.y, center.z)
                    .with_yaw_deg(self.turn + now * 4.0)
                    .with_roll_deg(-12.0),
            )?;
        }
        // The camera: in from the dark at the start, a slow breath at rest,
        // towards the globe when leaving.
        let intro = 1.0 - ease(age / 5.0);
        let drift = Vec3::new((now * 0.21).sin() * 0.12, (now * 0.17).sin() * 0.05, 0.0);
        let mut eye = EYE + Vec3::new(0.0, 0.5, 2.2) * intro + drift;
        let mut look = LOOK;
        if let Some(l) = &self.leaving {
            let k = ease((now - l.since) / LEAVE_S);
            let dive = match l.item {
                Item::New => 0.82,
                Item::Continue => 0.25,
                _ => 0.4,
            };
            eye = eye.lerp(HEART + Vec3::new(0.0, 0.1, 1.1), k * dive);
            look = look.lerp(HEART, k);
        }
        let d = (look - eye).normalize();
        let yaw = d.x.atan2(d.z).to_degrees() + self.turn;
        let pitch = d.y.asin().to_degrees();
        world.look_first_person(self.at(eye), yaw, pitch);
        // The plates glow towards their state.
        for (i, p) in self.plates.iter_mut().enumerate() {
            let want = if Some(i) == self.hovered {
                1.0
            } else if i == self.selected {
                0.35
            } else {
                0.0
            };
            p.glow += (want - p.glow) * (dt * 8.0).min(1.0);
            world.set_material_param(p.material, 0, [p.glow, i as f32 * 1.37, 0.0, 0.0])?;
        }
        // The band swings the hovered plate halfway to the front, on a spring
        // with a little overshoot.
        let n = self.plates.len() as f32;
        let focus = self.hovered.unwrap_or(self.selected) as f32;
        let target = -0.5 * (focus - (n - 1.0) * 0.5) * PLATE_STEP;
        self.band_vel += (target - self.band_yaw) * 30.0 * dt - self.band_vel * 7.0 * dt;
        self.band_yaw += self.band_vel * dt;
        if let Some(b) = self.band {
            let p = self.at(Vec3::new(HEART.x, BAND_Y, HEART.z));
            world.set_place(
                b,
                Place::new(p.x, p.y, p.z).with_yaw_deg(self.turn + self.band_yaw),
            )?;
        }
        Ok(())
    }

    fn menu(
        &mut self,
        world: &mut World,
        frame: &Frame,
        now: f32,
        age: f32,
    ) -> EngineResult<TitleOut> {
        let ui = frame.ui.skin(&self.skin, now).design_height(900.0);
        let size = ui.size();
        ui.vignette(0.8);
        // The logo engraves itself in between 3 and 4.6 s.
        let gone = self
            .leaving
            .as_ref()
            .map_or(0.0, |l| ease((now - l.since) / 0.5));
        let logo = ease((age - 3.0) / 1.6) * (1.0 - gone);
        if logo > 0.0 {
            let w = (size.x * 0.46).min(760.0);
            let h = w * 501.0 / 1457.0;
            let grow = 1.0 + 0.04 * (1.0 - logo);
            let c = pos2(size.x * 0.3, 128.0);
            let r = Rect::from_center_size(c, vec2(w, h) * grow);
            ui.picture(r, "img/title/logo.png", logo);
        }
        // The plates' words, where the plates stand on screen.
        let words = ease((age - 4.0) / 1.0) * (1.0 - gone);
        let pointer = ui.pointer();
        if pointer != self.last_pointer {
            self.last_pointer = pointer;
            self.still_since = now;
        }
        let mut hovered = None;
        for (i, p) in self.plates.iter_mut().enumerate() {
            p.rect = None;
            if p.gone {
                continue;
            }
            let t = world.world_transform(p.entity)?;
            let at = t.w_axis.truncate();
            let normal = t.z_axis.truncate().normalize_or_zero();
            let cam = world.camera().eye();
            p.facing = normal.dot((cam - at).normalize_or_zero()).clamp(0.0, 1.0);
            p.rect = None;
            let Some(s) = world.screen_point(at, size.x, size.y) else {
                continue;
            };
            let alpha = words * ease((p.facing - 0.35) / 0.4);
            if alpha <= 0.01 {
                continue;
            }
            let colour = if p.glow > 0.5 {
                Color32::from_rgb(255, 244, 220)
            } else {
                Color32::from_rgb(236, 226, 204)
            };
            let [r, g, b, _] = colour.to_array();
            let rect = ui.label_colored(
                pos2(s.x, s.y),
                Align2::CENTER_CENTER,
                p.item.text(),
                "heading",
                Color32::from_rgba_unmultiplied(r, g, b, (alpha * 255.0) as u8),
            );
            let hit = rect.expand2(vec2(26.0, 14.0));
            p.rect = Some(hit);
            if self.leaving.is_none() && alpha > 0.5 && pointer.is_some_and(|q| hit.contains(q)) {
                hovered = Some(i);
            }
        }
        if self.leaving.is_none() {
            self.hovered = hovered;
            if let Some(h) = hovered {
                self.selected = h;
            }
        }
        // Keys: left/right (or up/down) pick, Enter chooses.
        let mut chosen = None;
        let input = &frame.input;
        let n = self.plates.len();
        if self.leaving.is_none() && age >= INTRO_S && n > 0 {
            if input.pressed(Key::Right) || input.pressed(Key::Down) {
                self.selected = (self.selected + 1) % n;
                self.hovered = None;
            }
            if input.pressed(Key::Left) || input.pressed(Key::Up) {
                self.selected = (self.selected + n - 1) % n;
                self.hovered = None;
            }
            let mut enter = frame
                .ui
                .ctx()
                .input(|i| i.key_pressed(engine::egui::Key::Enter));
            if let Some(&(at, step)) = self.script.first() {
                if age >= at {
                    self.script.remove(0);
                    match step {
                        None => self.selected = (self.selected + 1) % n,
                        Some(out) => {
                            if let Some(i) = self.plates.iter().position(|p| p.item.out() == out) {
                                self.selected = i;
                                enter = true;
                            }
                        }
                    }
                }
            }
            let clicked = input.mouse_clicked(MouseButton::Left) && hovered.is_some();
            if enter || clicked {
                chosen = Some(self.plates[self.selected].item);
            }
        }
        // The fade in from black, and out when leaving.
        let black = 1.0 - ease(age / 2.2);
        let mut fade = black;
        let mut flash = 0.0;
        if let Some(l) = &self.leaving {
            let k = (now - l.since) / LEAVE_S;
            fade = fade.max(ease((k - 0.55) / 0.45));
            if l.item == Item::Continue {
                flash = (1.0 - ((k - 0.04) * 12.0).abs()).clamp(0.0, 1.0);
            }
        }
        if fade > 0.0 {
            ui.dim(fade);
        }
        if flash > 0.0 {
            let r = Rect::from_min_size(pos2(0.0, 0.0), size);
            ui.picture(r, "img/title/flash.png", flash * 0.3);
        }
        ui.label(
            pos2(size.x - 16.0, 884.0),
            Align2::RIGHT_BOTTOM,
            &format!("Solvane {}", crate_version()),
            "quiet",
        );
        drop(ui);
        if let Some(item) = chosen {
            self.leave_by(world, item, now)?;
        }
        if let Some(l) = &self.leaving {
            if now - l.since >= LEAVE_S {
                return Ok(l.item.out());
            }
        }
        Ok(TitleOut::Stay)
    }

    /// A plate was chosen: the way out starts (Continue shatters its glass).
    fn leave_by(&mut self, world: &mut World, item: Item, now: f32) -> EngineResult<()> {
        self.leaving = Some(Leaving { item, since: now });
        if item == Item::Continue {
            if let Some(p) = self.plates.iter_mut().find(|p| p.item == item) {
                let t = world.world_transform(p.entity)?;
                let at = t.w_axis.truncate();
                let toward = (world.camera().eye() - at).normalize_or_zero();
                let shards = ParticleEmitter::new(at)
                    .with_mode(engine::particles::ParticleMode::Burst)
                    .with_burst_count(260)
                    .with_shape(engine::particles::ParticleShape::Sphere)
                    .with_spread(Vec3::new(0.45, 0.14, 0.05))
                    .with_velocity(toward * 5.5 + Vec3::Y * 0.8)
                    .with_velocity_jitter(Vec3::new(2.4, 1.6, 2.4))
                    .with_silhouette(engine::particles::ParticleSilhouette::Shard)
                    .with_blend(engine::particles::ParticleBlend::Additive)
                    .with_color(Color::rgba(225, 235, 255, 255))
                    .with_secondary_color(Color::rgba(150, 175, 230, 160))
                    .with_size(0.05)
                    .with_size_variation(0.7)
                    .with_size_over_life(engine::particles::SizeOverLife::Shrink)
                    .with_lifetime(1.6)
                    .with_drag(0.6)
                    .with_spin(8.0)
                    .with_emissive_intensity(4.0);
                world.particles_mut().burst(shards)?;
                world.despawn(p.frame);
                world.despawn(p.entity);
                p.gone = true;
            }
        }
        if let Some(c) = &mut self.cat {
            // Startled by the clatter, then it watches.
            world.play_animation_once(c.id, "Startle")?;
            c.clip = "Startle";
            c.since = now;
            c.hold = 1.2;
        }
        Ok(())
    }

    /// The cat's day on the band: asleep, then up to groom and look about,
    /// back to sleep. A still cursor for a while wakes it to sit and watch.
    fn cat(&mut self, world: &mut World, now: f32) -> EngineResult<()> {
        let still = now - self.still_since;
        let Some(c) = &mut self.cat else {
            return Ok(());
        };
        let up_watch = still > 9.0 && matches!(c.clip, "Sleep" | "Loaf");
        if now - c.since < c.hold && !up_watch {
            return Ok(());
        }
        let (next, hold): (&'static str, f32) = match c.clip {
            "Sleep" if up_watch => ("WakeUp", 1.4),
            "Sleep" => ("WakeUp", 1.4),
            "WakeUp" => ("Stretch", 2.2),
            "Stretch" => ("Sit", 6.0),
            "Startle" => ("Sit", 8.0),
            "Sit" => ("Groom", 7.0),
            "Groom" => ("Loaf", 12.0),
            "Loaf" if up_watch => ("Sit", 10.0),
            "Loaf" => ("CurlUp", 1.6),
            "CurlUp" => ("Sleep", 18.0),
            _ => ("Sleep", 18.0),
        };
        let once = matches!(next, "WakeUp" | "Stretch" | "CurlUp" | "Startle");
        if once {
            world.play_animation_once(c.id, next)?;
        } else {
            world.play_animation(c.id, next)?;
        }
        c.clip = next;
        c.since = now;
        c.hold = hold;
        world.report("title_cat", next);
        Ok(())
    }
}

/// The night grade darkens everything by about two stops; the room's lamps
/// are that much brighter so the candlelit room reads.
const LAMP_GAIN: f32 = 10.0;
const CANDLE: f32 = 3.0 * LAMP_GAIN;

/// Seconds of the opening (candles, shutters, logo, words).
const INTRO_S: f32 = 5.2;
/// Seconds of the way out after a plate was chosen.
const LEAVE_S: f32 = 1.6;

fn crate_version() -> &'static str {
    include_str!("../../VERSION").trim()
}

/// A night when both moons stand low over the same side of the sky, so the
/// dome's opening can show them together: (hour, day, bearing between them).
pub fn moon_night(moons: &[MoonSpec]) -> (f32, f32, f32) {
    let mut best = (f32::MAX, 22.0, 0.0, 180.0);
    for day in 0..28 {
        for h in 0..40 {
            let hour = 20.0 + h as f32 * 0.2;
            let mut sky = PhysicalSky::at_hour(hour % 24.0);
            sky.day = day as f32 + if hour >= 24.0 { 1.0 } else { 0.0 };
            let views = sky.moon_views(moons);
            if views.len() < 2 {
                continue;
            }
            let el = |i: usize| views[i].moon.dir.y.asin().to_degrees();
            let bearing = |i: usize| {
                let d = views[i].moon.dir;
                d.x.atan2(-d.z).to_degrees().rem_euclid(360.0)
            };
            let gap = ((bearing(0) - bearing(1) + 540.0) % 360.0 - 180.0).abs();
            // Low but clear of the band: 9 to 20 degrees up, close together,
            // the Crown a little higher.
            let score = (el(0) - 13.0).abs()
                + (el(1) - 17.0).abs()
                + gap * 0.6
                + if el(0) < 7.0 || el(1) < 7.0 {
                    100.0
                } else {
                    0.0
                };
            if score < best.0 {
                let mid = bearing(1) + ((bearing(0) - bearing(1) + 540.0) % 360.0 - 180.0) * 0.5;
                best = (score, hour % 24.0, sky.day, mid);
            }
        }
    }
    (best.1, best.2, best.3)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The night the title screen picks shows both moons up in the sky,
    /// close enough together for the dome's opening.
    #[test]
    fn the_title_night_shows_both_moons() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let light = crate::look::LightFile::load(&root.join("../data/looks/light.json")).unwrap();
        let moons: Vec<MoonSpec> = light
            .moons
            .iter()
            .map(crate::sky_clock::moon_spec)
            .collect();
        let (hour, day, _) = moon_night(&moons);
        let mut sky = PhysicalSky::at_hour(hour);
        sky.day = day;
        let views = sky.moon_views(&moons);
        assert_eq!(views.len(), 2);
        for v in &views {
            let el = v.moon.dir.y.asin().to_degrees();
            assert!((7.0..30.0).contains(&el), "moon at {el:.0} degrees");
        }
        let b = |i: usize| views[i].moon.dir.x.atan2(-views[i].moon.dir.z).to_degrees();
        let gap = ((b(0) - b(1) + 540.0) % 360.0 - 180.0).abs();
        assert!(gap < 30.0, "moons {gap:.0} degrees apart");
    }
}
