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

use engine::egui::{pos2, vec2, Align2, Rect};
use engine::prelude::*;
use std::path::Path;
mod population;

#[path = "title_passage.rs"]
mod passage;

/// What the title screen decided this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleOut {
    Stay,
    /// Into the world with the newest character.
    Continue,
    /// The character list.
    Characters,
    NewCharacter,
    /// The Settings screen over the room (the title stays).
    Settings,
    Quit,
}

/// One plate of the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Continue,
    Characters,
    New,
    Settings,
    Quit,
}

impl Item {
    fn text(self) -> &'static str {
        match self {
            Item::Continue => "Continue",
            Item::Characters => "Characters",
            Item::New => "New Character",
            Item::Settings => "Settings",
            Item::Quit => "Quit",
        }
    }
    fn out(self) -> TitleOut {
        match self {
            Item::Continue => TitleOut::Continue,
            Item::Characters => TitleOut::Characters,
            Item::New => TitleOut::NewCharacter,
            Item::Settings => TitleOut::Settings,
            Item::Quit => TitleOut::Quit,
        }
    }
}

// ------------------------------------------------------------- materials

/// Polished brass with fine engraved ticks round its rings (object frame:
/// rings lie in XZ round the origin). params[0].x: tick count.
pub(crate) const BRASS_WGSL: &str = r#"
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
pub(crate) const STONE_WGSL: &str = r#"
fn h2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vn(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(h2(i), h2(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(h2(i + vec2<f32>(0.0, 1.0)), h2(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
fn fbm(p: vec2<f32>) -> f32 {
    var a = 0.5;
    var q = p;
    var s = 0.0;
    for (var i = 0; i < 5; i = i + 1) {
        s = s + a * vn(q);
        q = q * 2.03 + vec2<f32>(17.1, 9.2);
        a = a * 0.5;
    }
    return s;
}
// Old ashlar: blocks of uneven tint with pillowed, chipped edges, deep
// mortar, mottling, lime bloom, grime low down and rain streaks under the
// opening (params[0].w: the opening's bearing, radians).
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let p = m.world_pos - m.params[0].xyz;
    let wall = abs(m.normal.y) < 0.6;
    var uv = p.xz / 2.2;
    var surf = p.xz;
    if (wall) {
        let arc = atan2(p.z, p.x) * length(p.xz);
        let row = floor(p.y / 0.62);
        uv = vec2<f32>(arc / 1.3 + 0.5 * (row % 2.0) + 0.17 * h2(vec2<f32>(row, 4.0)), p.y / 0.62);
        surf = vec2<f32>(arc, p.y);
    }
    let cell = floor(uv);
    let f = fract(uv);
    // Chipped edges: the seam wanders with noise.
    let chip = (fbm(surf * 7.0 + cell * 3.1) - 0.5) * 0.05;
    let ex = min(f.x, 1.0 - f.x) + chip;
    let ey = min(f.y, 1.0 - f.y) * (1.3 / 0.62) * 0.5 + chip;
    let seam = min(ex, ey);
    let mortar = smoothstep(0.004, 0.03, seam);
    // Each block its own tint and wear.
    let tint = mix(vec3<f32>(0.92, 0.88, 0.82), vec3<f32>(1.08, 1.02, 0.94), h2(cell));
    let mottle = fbm(surf * 2.4 + cell * 1.7);
    let fine = fbm(surf * 18.0);
    var c = base.color.rgb * tint * (0.62 + 0.55 * mottle) * (0.85 + 0.3 * fine);
    // Lime bloom: pale patches, more on some blocks.
    let bloom = smoothstep(0.62, 0.8, fbm(surf * 1.1 + 31.0)) * h2(cell + 7.0);
    c = mix(c, vec3<f32>(0.62, 0.6, 0.55), bloom * 0.35);
    // Grime: darker towards the floor and in the mortar.
    let low = 1.0 - smoothstep(0.0, 1.6, p.y);
    c = c * (1.0 - 0.35 * low * (0.6 + 0.4 * mottle));
    // Rain streaks running down from the opening.
    if (wall) {
        let bearing = atan2(p.x, p.z);
        let d = abs(atan2(sin(bearing - m.params[0].w), cos(bearing - m.params[0].w)));
        let near = 1.0 - smoothstep(0.25, 0.5, d);
        let streak = smoothstep(0.55, 0.85, vn(vec2<f32>(surf.x * 9.0, surf.y * 0.25)));
        c = c * (1.0 - 0.4 * near * streak * smoothstep(1.0, 4.0, p.y));
    }
    c = mix(c * 0.35, c, mortar);
    o.color = vec4<f32>(c, 1.0);
    // Pillowed blocks and a rough face catch the candle light.
    if (wall) {
        let n = normalize(m.normal);
        let t = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), n));
        let b = vec3<f32>(0.0, 1.0, 0.0);
        let px = select(1.0, -1.0, f.x > 0.5) * (1.0 - smoothstep(0.0, 0.08, min(f.x, 1.0 - f.x)));
        let py = select(1.0, -1.0, f.y > 0.5) * (1.0 - smoothstep(0.0, 0.12, min(f.y, 1.0 - f.y)));
        let e = 0.02;
        let gx = fbm((surf + vec2<f32>(e, 0.0)) * 6.0) - fbm((surf - vec2<f32>(e, 0.0)) * 6.0);
        let gy = fbm((surf + vec2<f32>(0.0, e)) * 6.0) - fbm((surf - vec2<f32>(0.0, e)) * 6.0);
        o.normal = normalize(n + t * (0.35 * px - 2.5 * gx) + b * (0.35 * py - 2.5 * gy));
    }
    o.roughness = 0.72 + 0.2 * fine;
    o.metallic = 0.0;
    return o;
}
"#;

/// Old oak: grain along X, darker in the pores, the edge and the top worn
/// pale, cup rings and wax spots on the top.
pub(crate) const WOOD_WGSL: &str = r#"
fn wh(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn wn(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(wh(i), wh(i + vec2<f32>(1.0, 0.0)), u.x), mix(wh(i + vec2<f32>(0.0, 1.0)), wh(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let p = m.object_pos;
    let warp = wn(p.xz * vec2<f32>(1.5, 6.0)) * 0.6 + wn(p.xz * vec2<f32>(4.0, 20.0)) * 0.2;
    let grain = 0.5 + 0.5 * sin((p.z + p.y * 0.3) * 160.0 + warp * 9.0);
    let pores = smoothstep(0.75, 1.0, wn(vec2<f32>(p.x * 60.0, p.z * 400.0 + p.y * 300.0)));
    // Broad streaks of lighter and darker wood, then the fine grain.
    let streak = 0.75 + 0.5 * wn(vec2<f32>(p.x * 0.9, p.z * 9.0 + warp * 2.0));
    var c = base.color.rgb * streak * (0.86 + 0.22 * grain) * (1.0 - 0.4 * pores);
    let r = length(p.xz);
    let top = smoothstep(0.88, 0.9, p.y) * step(0.5, m.normal.y);
    // Worn: the rim and the edge rubbed pale and smooth.
    let worn = smoothstep(0.6, 0.78, r) * (0.6 + 0.4 * wn(p.xz * 30.0));
    c = mix(c, c * 1.3 + vec3<f32>(0.015, 0.01, 0.006), worn * 0.5);
    // Cup rings and dark stains on the top.
    let ring1 = 1.0 - smoothstep(0.004, 0.012, abs(length(p.xz - vec2<f32>(0.3, -0.22)) - 0.045));
    let ring2 = 1.0 - smoothstep(0.004, 0.014, abs(length(p.xz - vec2<f32>(-0.42, 0.05)) - 0.05));
    let stain = smoothstep(0.6, 0.85, wn(p.xz * 3.5 + 5.0));
    let grime = wn(p.xz * 1.7 + 11.0);
    c = c * (1.0 - top * (0.55 * max(ring1, ring2 * 0.8) + 0.45 * stain)) * (0.7 + 0.3 * grime);
    // Old wax spots, pale and smooth.
    let wax = smoothstep(0.9, 0.93, wn(p.xz * 11.0 + 2.0)) * smoothstep(0.55, 0.75, wn(p.xz * 2.3 + 7.0)) * top;
    c = mix(c, vec3<f32>(0.42, 0.36, 0.26), wax * 0.8);
    o.color = vec4<f32>(c * 0.75, 1.0);
    o.roughness = mix(0.82, 0.6, max(worn, wax)) - 0.08 * grain;
    o.metallic = 0.0;
    return o;
}
"#;

/// Frosted moon-glass with fine cracks that hold a little light.
/// params[0].x: glow (0 rest, 1 chosen), params[0].y: seed.
pub(crate) const CRACKS_WGSL: &str = r#"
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
"#;

const MOONGLASS_WGSL: &str = r#"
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

/// A menu plate: dark moon-glass with the word engraved in silver. The
/// plate's picture (tools/title/plates.py) is a mask, not a colour: red the
/// letters, green a halo round them, blue the filigree border.
/// params[0]: x glow (0 asleep .. 1 hovered), y seed, z how far the light
/// sweep has run since the hover began.
const PLATE_WGSL: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let mask = base.color.rgb;
    let letter = smoothstep(0.08, 0.55, mask.r);
    let halo = mask.g;
    let rim = smoothstep(0.1, 0.6, mask.b);
    let glow = m.params[0].x;
    let seed = m.params[0].y;
    let c = cracks(m.uv * vec2<f32>(9.0, 2.2) + vec2<f32>(seed * 7.0, 0.0));
    let deep = vec3<f32>(0.035, 0.045, 0.07);
    var col = mix(deep, vec3<f32>(0.30, 0.36, 0.46), c * 0.3);
    col = mix(col, vec3<f32>(0.80, 0.66, 0.40), rim);
    col = mix(col, vec3<f32>(0.93, 0.92, 0.88), letter);
    o.color = vec4<f32>(col, 1.0);
    o.roughness = mix(mix(0.4, 0.35, rim), 0.3, letter);
    o.metallic = max(letter * 0.7, rim);
    // A band of light runs over the word while it is hovered.
    let run = m.params[0].z;
    let x = fract(run * 0.42) * 1.8 - 0.4;
    let sweep = exp(-pow((m.uv.x - x - (1.0 - m.uv.y) * 0.12) * 6.0, 2.0)) * glow;
    let breathe = 0.85 + 0.15 * sin(m.time * 1.1 + seed * 3.0);
    let cool = vec3<f32>(0.55, 0.70, 1.0);
    let gold = vec3<f32>(1.0, 0.80, 0.50);
    let ink = mix(cool, gold, glow);
    o.emission = cool * (0.015 + 0.05 * c) * breathe
        + ink * letter * (0.7 * breathe + 2.6 * glow + 4.0 * sweep)
        + gold * halo * (0.55 * glow + 0.4 * sweep)
        + mix(cool, gold, glow) * rim * (0.10 + 0.9 * glow + 1.5 * sweep);
    return o;
}
"#;

/// A candle flame: a teardrop that glows from a blue foot through gold to a
/// white core, soft at its edge. params[0].x: lit (0..1).
pub(crate) const FLAME_WGSL: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let h = clamp(m.object_pos.y / 0.07, 0.0, 1.0);
    let face = clamp(abs(dot(normalize(m.normal), m.view_dir)), 0.0, 1.0);
    let core = pow(face, 2.0);
    let gold = vec3<f32>(1.0, 0.62, 0.22);
    let white = vec3<f32>(1.0, 0.93, 0.78);
    var c = mix(gold, white, core * (1.0 - h) * 0.9);
    c = mix(vec3<f32>(0.18, 0.28, 0.9), c, smoothstep(0.02, 0.22, h));
    let lit = m.params[0].x;
    let a = clamp(pow(face, 0.7) * (1.0 - h * h * 0.7), 0.0, 1.0) * lit;
    o.color = vec4<f32>(c * 0.1, a);
    o.roughness = 1.0;
    o.metallic = 0.0;
    o.emission = c * (2.0 + 4.0 * core * (1.0 - h)) * lit * a;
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
pub(crate) fn face(m: &mut Mesh, ids: &[PointId], pts: &[Vec3], facing: Vec3) -> EngineResult<()> {
    // Newell's normal: right even when two corners meet (a lathe's centre).
    let mut n = Vec3::ZERO;
    for (i, p) in pts.iter().enumerate() {
        n += p.cross(pts[(i + 1) % pts.len()]);
    }
    if n.dot(facing) >= 0.0 {
        m.add_face(ids)
    } else {
        let mut r = ids.to_vec();
        r.reverse();
        m.add_face(&r)
    }
}

/// A torus in the XZ plane: radius `big`, tube `small`.
pub(crate) fn torus(
    big: f32,
    small: f32,
    around: u32,
    tube: u32,
    color: Color,
) -> EngineResult<Mesh> {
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
pub(crate) enum Facing {
    Out,
    In,
    Up,
    Down,
}

/// A surface of revolution round Y from a profile of (radius, height)
/// points, its faces turned by `facing`. `keep(angle_deg, y)` leaves out
/// the quads it returns false for (the dome's opening).
pub(crate) fn lathe(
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
pub(crate) struct Picture {
    pub(crate) w: u32,
    pub(crate) h: u32,
    pub(crate) rgba: Vec<u8>,
}

impl Picture {
    pub(crate) fn load(path: &Path) -> EngineResult<Picture> {
        let (w, h, rgba) = engine::texture::load_rgba8_png(path)?;
        Ok(Picture { w, h, rgba })
    }
}

/// A flat picture `w` x `h` metres, centred, facing +Z; `pointed` drops
/// the bottom to a point (a banner).
pub(crate) fn panel(w: f32, h: f32, pic: &Picture, pointed: f32) -> EngineResult<Mesh> {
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
    /// The menu plates' masks, by item (tools/title/plates.py).
    plates: Vec<(Item, Picture)>,
    globe: Picture,
    chart: Picture,
    floor: Picture,
    shelf: Picture,
    banner: Picture,
}

// --------------------------------------------------------------- scene

pub(crate) fn brass_colour() -> Color {
    rgb(168, 136, 86)
}
/// The menu band: radius, height of its foot and its height.
const BAND_R: f32 = 3.4;
const BAND_Y: f32 = 1.0;
const BAND_H: f32 = 0.42;
/// Degrees between two plates on the band.
const PLATE_STEP: f32 = 23.0;

/// The band's turn (degrees) that brings plate `focus` of `n` to the front
/// (Arnd, 0.192: the end plates must come all the way round).
fn band_turn(focus: usize, n: usize) -> f32 {
    -(focus as f32 - (n as f32 - 1.0) * 0.5) * PLATE_STEP
}
/// The globe's centre (the orrery's heart).
const HEART: Vec3 = Vec3::new(0.0, 2.45, -1.0);
/// The room: radius, wall height, dome height above the wall.
pub(crate) const ROOM_R: f32 = 10.0;
/// The opening in the dome: half its width round the room (degrees) and
/// the height of its sill.
const OPEN_HALF: f32 = 22.5;
pub(crate) const OPEN_AZ: f32 = 165.0;
/// The telescope's tripod (on the floor) and its tube's aim at rest (yaw,
/// pitch in Place's terms: negative pitch looks up), out of the opening.
const TEL_AT: Vec3 = Vec3::new(4.6, 0.0, 1.8);
const TEL_AIM: (f32, f32) = (164.6, -27.0);
/// The round table with the candles (its centre on the floor).
const TABLE: Vec3 = Vec3::new(-3.0, 0.0, 3.3);
const SILL_Y: f32 = 3.4;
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
    /// Its seat on the band (degrees round the band).
    phi: f32,
    /// How far it stands out of the band (a damped spring, 0 at rest).
    pop: f32,
    pop_vel: f32,
    /// The light sweep's run since the hover began.
    sweep: f32,
    /// The glass behind the word.
    back: EntityId,
}

struct Candle {
    lamp: engine::lamps::LampId,
    /// Where the flame stands (the title's own frame, not yet turned).
    local: Vec3,
    lit_at: f32,
    flame: EntityId,
    material: CustomMaterialId,
    seed: f32,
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
    /// The room lives on behind the front end: no menu, and the camera is
    /// the front end's.
    ambient: bool,
    /// The room's soft fill lights (dimmed behind the front end, whose
    /// alcove is lit by its own candles and mirror), and since when.
    fills: Vec<engine::lamps::LampId>,
    dimmed: Option<(f32, Vec<Lamp>)>,
    entities: Vec<EntityId>,
    lamps: Vec<engine::lamps::LampId>,
    emitters: Vec<engine::particles::EmitterId>,
    band: Option<EntityId>,
    slide: population::Slide,
    band_yaw: f32,
    band_vel: f32,
    plates: Vec<Plate>,
    gimbals: Vec<Gimbal>,
    globe: Option<EntityId>,
    shutters: Vec<(EntityId, f32)>,
    candles: Vec<Candle>,
    cat: Option<Cat>,
    /// The telescope's tube, and since when it pans (clicked).
    telescope: Option<EntityId>,
    tel_pan: Option<f32>,
    /// The globe's turn and the extra spin a click gives it (deg, deg/s).
    globe_yaw: f32,
    globe_spin: f32,
    griffin_model: Option<AnimatedModel>,
    /// The griffin that nests on the dome.
    griffin: Option<Griffin>,
    cat_sits: bool,
    /// The little moons on the orrery's rings (the cat swipes at them).
    moons: Vec<EntityId>,
    cat_model: Option<AnimatedModel>,
    pictures: Pictures,
    hovered: Option<usize>,
    selected: usize,
    /// When the scene first showed (frame time).
    start: Option<f32>,
    /// Frames in a row with everything ready to draw, before the start.
    ready_frames: u32,
    /// Frames held black, waiting.
    waited: u32,
    preloaded: bool,
    /// The intro was skipped (a key or click): everything at its end state.
    skip: bool,
    leaving: Option<Leaving>,
    /// Into the world: the camera turns to the passage and flies in.
    dive: Option<passage::Dive>,
    /// The plates take the pointer and keys (not while the Settings screen is over them).
    listening: bool,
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
    /// A swipe at a passing moon: until when it reaches, and when the next
    /// may come.
    swat_until: f32,
    next_swat: f32,
    /// A glance it chose to take (at where the pointer was, not following
    /// it): until when, the next one, and where it looks.
    glance_until: f32,
    next_glance: f32,
    glance_at: Option<Vec3>,
}

/// The griffin that nests on the dome beside the opening. It sits there,
/// preens and looks down into the room; now and then it rouses, drops off
/// and swoops out past the opening across the moons, and comes back.
struct Griffin {
    id: EntityId,
    /// What it is doing and since when.
    state: Flight,
    since: f32,
    /// When it next flies, and its next perched clip change.
    next_flight: f32,
    next_clip: f32,
    clip: &'static str,
    /// Flights so far (each takes a slightly different line).
    flights: u32,
    /// The flight: its path (points a few cm apart, by distance), how far
    /// along it is and how fast, its smoothed heading, climb and bank, and
    /// when the clip last changed.
    path: Vec<Vec3>,
    along: f32,
    speed: f32,
    yaw: f32,
    pitch: f32,
    roll: f32,
    clip_since: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Flight {
    Perched,
    Rousing,
    Flying,
}

/// Gravity, for the flight's speed from height (m/s²).
const GRAVITY: f32 = 9.81;
/// The flight's speed at the height of the ledge, and its range (m/s).
const CRUISE: f32 = 8.5;
const SLOWEST: f32 = 5.5;
const FASTEST: f32 = 15.0;
/// Metres between the path's samples.
const PATH_STEP: f32 = 0.05;
/// Where the nest is: on a stone ledge that juts into the opening from its
/// right edge (seen from the room, clear of the logo), the griffin facing in.
const NEST_AZ: f32 = OPEN_AZ - OPEN_HALF + 3.0;
const NEST_Y: f32 = 6.9;
const NEST_R: f32 = ROOM_R + 0.1;

/// Where the griffin stands on its ledge.
fn perch() -> Vec3 {
    at_az(NEST_AZ, NEST_R, NEST_Y)
}

/// A little noise from a number (0..1), for choices that should not repeat
/// in step.
fn chance(x: f32) -> f32 {
    ((x * 12.9898).sin() * 43758.547).fract().abs()
}

/// A point on the room's circle at bearing `az` degrees, `r` out, `y` up.
fn at_az(az: f32, r: f32, y: f32) -> Vec3 {
    let a = az.to_radians();
    Vec3::new(a.sin() * r, y, a.cos() * r)
}

/// The heading the griffin keeps on its ledge: along the wall towards the
/// middle of the opening (it looks into the room over its shoulder).
fn perch_yaw() -> f32 {
    let a = NEST_AZ.to_radians();
    let along = Vec3::new(a.cos(), 0.0, -a.sin());
    along.x.atan2(along.z).to_degrees()
}

/// The flight as points (bearing, distance out, height): it drops off the
/// ledge along the wall, sweeps down and out across the opening low in
/// front of the moons, runs out over the land in a wide climbing turn,
/// comes back high on the far side and glides in to land from outside.
fn flight_points(k: u32) -> Vec<Vec3> {
    let w = (k % 3) as f32 - 1.0;
    vec![
        perch(),
        at_az(152.0, ROOM_R + 1.8, NEST_Y - 1.0),
        at_az(160.0 + 2.0 * w, ROOM_R + 7.0, NEST_Y - 2.3 + 0.4 * w),
        at_az(176.0, ROOM_R + 17.0, NEST_Y - 2.1),
        at_az(188.0 + 3.0 * w, ROOM_R + 32.0, NEST_Y + 0.6),
        at_az(172.0, ROOM_R + 48.0, NEST_Y + 4.1 + w),
        at_az(158.0, ROOM_R + 36.0, NEST_Y + 5.1),
        at_az(170.0 - 2.0 * w, ROOM_R + 20.0, NEST_Y + 3.6),
        at_az(162.0, ROOM_R + 9.0, NEST_Y + 1.9),
        at_az(151.0, ROOM_R + 2.5, NEST_Y + 0.8),
        perch(),
    ]
}

/// A centripetal Catmull-Rom curve through `p` (open: the ends are
/// continued straight), sampled evenly by distance every `step` metres.
fn even_path(p: &[Vec3], step: f32) -> Vec<Vec3> {
    let n = p.len();
    let get = |i: isize| -> Vec3 {
        if i < 0 {
            2.0 * p[0] - p[1]
        } else if i as usize >= n {
            2.0 * p[n - 1] - p[n - 2]
        } else {
            p[i as usize]
        }
    };
    let mut dense = Vec::new();
    for i in 0..n - 1 {
        let (p0, p1, p2, p3) = (
            get(i as isize - 1),
            get(i as isize),
            get(i as isize + 1),
            get(i as isize + 2),
        );
        let knot = |a: Vec3, b: Vec3| a.distance(b).max(1e-3).sqrt();
        let t1 = knot(p0, p1);
        let t2 = t1 + knot(p1, p2);
        let t3 = t2 + knot(p2, p3);
        for k in 0..200 {
            let t = t1 + (t2 - t1) * k as f32 / 200.0;
            let a1 = p0 * ((t1 - t) / t1) + p1 * (t / t1);
            let a2 = p1 * ((t2 - t) / (t2 - t1)) + p2 * ((t - t1) / (t2 - t1));
            let a3 = p2 * ((t3 - t) / (t3 - t2)) + p3 * ((t - t2) / (t3 - t2));
            let b1 = a1 * ((t2 - t) / t2) + a2 * (t / t2);
            let b2 = a2 * ((t3 - t) / (t3 - t1)) + a3 * ((t - t1) / (t3 - t1));
            dense.push(b1 * ((t2 - t) / (t2 - t1)) + b2 * ((t - t1) / (t2 - t1)));
        }
    }
    dense.push(p[n - 1]);
    let mut out = vec![dense[0]];
    let mut carry = 0.0;
    for w in dense.windows(2) {
        let mut seg = w[0].distance(w[1]);
        let mut from = w[0];
        while carry + seg >= step {
            let k = (step - carry) / seg;
            from = from.lerp(w[1], k);
            out.push(from);
            seg -= step - carry;
            carry = 0.0;
        }
        carry += seg;
    }
    out.push(p[n - 1]);
    out
}

/// The point `d` metres along an even path.
fn path_at(path: &[Vec3], d: f32) -> Vec3 {
    let f = (d / PATH_STEP).clamp(0.0, (path.len() - 1) as f32);
    let i = (f.floor() as usize).min(path.len() - 2);
    path[i].lerp(path[i + 1], f - i as f32)
}

/// Turn `from` towards `to` (degrees, the short way) at `rate` per second.
fn ease_angle(from: f32, to: f32, rate: f32, dt: f32) -> f32 {
    let d = ((to - from + 540.0) % 360.0) - 180.0;
    from + d * (1.0 - (-rate * dt).exp())
}

fn rot(turn: f32, v: Vec3) -> Vec3 {
    Quat::from_rotation_y(turn.to_radians()) * v
}

pub(crate) fn ease(t: f32) -> f32 {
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
        items.extend([Item::New, Item::Settings, Item::Quit]);
        let moons: Vec<MoonSpec> = light
            .moons
            .iter()
            .map(crate::sky_clock::moon_spec)
            .collect();
        let (hour, day, bearing) = moon_night(&moons);
        let cat_path = root.join("assets/creatures/creature_house_cat.glb");
        let cat_model = crate::character::load_model(&cat_path, cat_path.parent().unwrap_or(root))?;
        let griffin_path = root.join("assets/creatures/creature_adult_griffin.glb");
        let griffin_model =
            crate::character::load_model(&griffin_path, griffin_path.parent().unwrap_or(root))?;
        let pic = |name: &str| Picture::load(&root.join("assets/title").join(name));
        let plate_pic = |item: Item| -> EngineResult<(Item, Picture)> {
            let key = match item {
                Item::Continue => "continue",
                Item::Characters => "characters",
                Item::New => "new",
                Item::Settings => "settings",
                Item::Quit => "quit",
            };
            Ok((item, pic(&format!("plate_{key}.png"))?))
        };
        let pictures = Pictures {
            plates: items
                .iter()
                .map(|&i| plate_pic(i))
                .collect::<EngineResult<_>>()?,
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
            ambient: false,
            fills: vec![],
            dimmed: None,
            entities: vec![],
            lamps: vec![],
            emitters: vec![],
            band: None,
            slide: population::Slide::default(),
            band_yaw: 0.0,
            band_vel: 0.0,
            plates: vec![],
            gimbals: vec![],
            globe: None,
            shutters: vec![],
            candles: vec![],
            cat: None,
            moons: vec![],
            cat_sits: false,
            telescope: None,
            tel_pan: None,
            globe_yaw: 0.0,
            globe_spin: 0.0,
            griffin_model: Some(griffin_model),
            griffin: None,
            cat_model: Some(cat_model),
            hovered: None,
            selected: 0,
            start: None,
            ready_frames: 0,
            waited: 0,
            preloaded: false,
            skip: false,
            leaving: None,
            dive: None,
            listening: true,
            last_pointer: None,
            still_since: 0.0,
            script: vec![],
        })
    }

    /// For verify runs: the cat starts up, sitting (to shoot its swipes).
    pub fn cat_awake(&mut self) {
        self.cat_sits = true;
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
        self.set_sky(world, moons)?;

        let (stone, brass, brass_plain) = self.build_room(world)?;
        let (profile, open_az) = self.build_opening(world, stone, brass)?;
        self.build_opening_depth(world, &profile, open_az, stone)?;
        self.build_dome(world, open_az, brass_plain, brass, &profile, stone)?;

        self.build_orrery(world, brass, brass_plain)?;
        let band_id = self.build_band(world, brass, brass_plain)?;
        self.build_slide(world, brass_plain)?;

        let (table_at, wood) = self.build_table(world)?;
        self.build_atlas(world, table_at)?;
        self.build_ink_pot(world, table_at)?;
        let wax = self.build_astrolabe(world, brass)?;
        self.build_candles(world, brass_plain, wax)?;
        self.build_telescope(world, wood, brass_plain)?;

        self.build_light(world)?;

        self.build_cat(world, band_id)?;
        self.build_griffin(world, stone)?;
        self.built = true;
        Ok(())
    }

    /// The room: its stone, the brass inlay, charts, shelves in oak cases and a banner.
    fn build_room(&mut self, world: &mut World) -> EngineResult<(CustomMaterialId, CustomMaterialId, CustomMaterialId)> {
        // ---- the room
        let stone = world.add_material(
            CustomMaterial::new("title_stone", STONE_WGSL)
                .param(0, [0.0, 0.0, 0.0, (OPEN_AZ + self.turn).to_radians()]),
        )?;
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
        Ok((stone, brass, brass_plain))
    }

    /// The opening in the wall, and the plinth and string course round it.
    fn build_opening(&mut self, world: &mut World, stone: CustomMaterialId, brass: CustomMaterialId) -> EngineResult<(Vec<(f32, f32)>, f32)> {
        // The opening: centred on the scene's -Z turned 16 degrees right,
        // wide enough for both moons, from 3.4 m up over the dome's crown.
        // Its edges fall on the shell's own segments (96 round: 3.75 deg),
        // so the jambs meet them exactly.
        let open_az = OPEN_AZ;
        let keep = move |a: f32, y: f32| {
            let d = ((a - open_az + 540.0) % 360.0 - 180.0).abs();
            !(d < OPEN_HALF && y > SILL_Y) && !passage::in_mouth(a, y)
        };
        // (A ring at the passage's crown, so its mouth cuts the wall there.)
        let mut profile = vec![
            (ROOM_R, 0.0),
            (ROOM_R, SILL_Y),
            (ROOM_R, passage::MOUTH_TOP),
            (ROOM_R, WALL_H),
        ];
        for k in 1..=10 {
            let t = k as f32 / 10.0 * std::f32::consts::FRAC_PI_2;
            profile.push((ROOM_R * t.cos().max(0.02), WALL_H + DOME_H * t.sin()));
        }
        let shell = lathe(&profile, 96, rgb(112, 106, 100), Facing::In, &keep)?;
        let shell = self.spawn(world, shell, Vec3::ZERO, 0.0)?;
        world.set_custom_material(shell, stone)?;
        // A plinth round the foot of the wall and a moulded string course at
        // the sill's height (broken by the opening), so the wall reads in
        // courses rather than as one plain drum.
        self.build_passage(world, stone, brass)?;
        {
            let wall = |a: f32, y: f32| !passage::in_mouth(a, y);
            let open = move |a: f32, y: f32| {
                ((a - open_az + 540.0) % 360.0 - 180.0).abs() > OPEN_HALF
                    && !passage::in_mouth(a, y)
            };
            let c = rgb(128, 120, 110);
            let mut trim = lathe(
                &[(ROOM_R - 0.16, 0.0), (ROOM_R - 0.16, 0.55)],
                96,
                c,
                Facing::In,
                &wall,
            )?;
            for (prof, facing, keep) in [
                (
                    vec![(ROOM_R - 0.16, 0.55), (ROOM_R, 0.62)],
                    Facing::Up,
                    &wall as &dyn Fn(f32, f32) -> bool,
                ),
                (
                    vec![(ROOM_R - 0.2, SILL_Y - 0.18), (ROOM_R - 0.2, SILL_Y)],
                    Facing::In,
                    &open,
                ),
                (
                    vec![(ROOM_R - 0.2, SILL_Y), (ROOM_R, SILL_Y)],
                    Facing::Up,
                    &open,
                ),
                (
                    vec![(ROOM_R, SILL_Y - 0.26), (ROOM_R - 0.2, SILL_Y - 0.18)],
                    Facing::Down,
                    &open,
                ),
            ] {
                trim.append_translated(&lathe(&prof, 96, c, facing, keep)?, Vec3::ZERO)?;
            }
            let trim = self.spawn(world, trim, Vec3::ZERO, 0.0)?;
            world.set_custom_material(trim, stone)?;
        }
        Ok((profile, open_az))
    }

    /// The opening's depth: stone jambs down both sides and a sill at the foot.
    fn build_opening_depth(&mut self, world: &mut World, profile: &Vec<(f32, f32)>, open_az: f32, stone: CustomMaterialId) -> EngineResult<()> {
        // The opening's depth: the shell is 0.9 m thick there, with stone
        // jambs down both sides and a sill at the foot, so the sky reads as
        // seen through a wall, not as a picture on it.
        {
            let thick = 0.9;
            let mut reveal = Mesh::new();
            let stone_c = rgb(104, 98, 92);
            let at = |a: f32, r: f32, y: f32| {
                let t = a.to_radians();
                Vec3::new(t.sin() * r, y, t.cos() * r)
            };
            let cut: Vec<(f32, f32)> = {
                // The profile above the sill, starting exactly at it.
                let mut c = vec![(ROOM_R, SILL_Y)];
                c.extend(profile.iter().copied().filter(|&(_, y)| y > SILL_Y));
                c
            };
            for side in [-1.0f32, 1.0] {
                let a = open_az + side * OPEN_HALF;
                for w in cut.windows(2) {
                    let ((r0, y0), (r1, y1)) = (w[0], w[1]);
                    let (dr, dy) = (r1 - r0, y1 - y0);
                    let len = (dr * dr + dy * dy).sqrt().max(1e-4);
                    let out = (dy / len, -dr / len);
                    let p = [
                        at(a, r0, y0),
                        at(a, r1, y1),
                        at(a, r1 + out.0 * thick, y1 + out.1 * thick),
                        at(a, r0 + out.0 * thick, y0 + out.1 * thick),
                    ];
                    // Facing the middle of the opening.
                    let t = a.to_radians();
                    let tangent = Vec3::new(t.cos(), 0.0, -t.sin()) * -side;
                    let mut ids = Vec::with_capacity(4);
                    for q in &p {
                        let id = reveal.add_point(*q)?;
                        reveal.set_point_color(id, stone_c)?;
                        ids.push(id);
                    }
                    face(&mut reveal, &ids, &p, tangent)?;
                }
            }
            // The sill: a ledge standing out into the room, its top and front.
            let steps = 16;
            for k in 0..steps {
                let a0 = open_az - OPEN_HALF + 2.0 * OPEN_HALF * k as f32 / steps as f32;
                let a1 = open_az - OPEN_HALF + 2.0 * OPEN_HALF * (k + 1) as f32 / steps as f32;
                let (ri, ro, y) = (ROOM_R - 0.32, ROOM_R + thick, SILL_Y);
                for (p, n) in [
                    (
                        [at(a0, ri, y), at(a1, ri, y), at(a1, ro, y), at(a0, ro, y)],
                        Vec3::Y,
                    ),
                    (
                        [
                            at(a0, ri, y - 0.16),
                            at(a1, ri, y - 0.16),
                            at(a1, ri, y),
                            at(a0, ri, y),
                        ],
                        -Vec3::new(
                            ((a0 + a1) * 0.5).to_radians().sin(),
                            0.0,
                            ((a0 + a1) * 0.5).to_radians().cos(),
                        ),
                    ),
                    (
                        [
                            at(a0, ri, y - 0.16),
                            at(a1, ri, y - 0.16),
                            at(a1, ROOM_R, y - 0.16),
                            at(a0, ROOM_R, y - 0.16),
                        ],
                        -Vec3::Y,
                    ),
                ] {
                    let mut ids = Vec::with_capacity(4);
                    for q in &p {
                        let id = reveal.add_point(*q)?;
                        reveal.set_point_color(id, stone_c)?;
                        ids.push(id);
                    }
                    face(&mut reveal, &ids, &p, n)?;
                }
            }
            // A moulded frame round the opening on the room side: a band
            // of stone standing 0.14 m proud of the wall, 0.4 m wide.
            for side in [-1.0f32, 1.0] {
                let a0 = open_az + side * OPEN_HALF;
                let a1 = open_az + side * (OPEN_HALF + 2.8);
                for w in cut.windows(2) {
                    let ((r0, y0), (r1, y1)) = (w[0], w[1]);
                    let (dr, dy) = (r1 - r0, y1 - y0);
                    let len = (dr * dr + dy * dy).sqrt().max(1e-4);
                    let inn = (-dy / len * 0.14, dr / len * 0.14);
                    let face_pts = [
                        at(a0, r0 + inn.0, y0 + inn.1),
                        at(a1, r0 + inn.0, y0 + inn.1),
                        at(a1, r1 + inn.0, y1 + inn.1),
                        at(a0, r1 + inn.0, y1 + inn.1),
                    ];
                    let edge_pts = [
                        at(a0, r0, y0),
                        at(a0, r0 + inn.0, y0 + inn.1),
                        at(a0, r1 + inn.0, y1 + inn.1),
                        at(a0, r1, y1),
                    ];
                    let t = a0.to_radians();
                    let tangent = Vec3::new(t.cos(), 0.0, -t.sin()) * -side;
                    let mid = (face_pts[0] + face_pts[2]) * 0.5;
                    let toward_axis = Vec3::new(-mid.x, WALL_H + 1.0 - mid.y, -mid.z);
                    for (p, n) in [(face_pts, toward_axis), (edge_pts, tangent)] {
                        let mut ids = Vec::with_capacity(4);
                        for q in &p {
                            let id = reveal.add_point(*q)?;
                            reveal.set_point_color(id, rgb(150, 140, 126))?;
                            ids.push(id);
                        }
                        face(&mut reveal, &ids, &p, n)?;
                    }
                }
            }
            let id = self.spawn(world, reveal, Vec3::ZERO, 0.0)?;
            world.set_custom_material(id, stone)?;
        }
        Ok(())
    }

    /// Brass ribs up the dome, the rim where wall meets dome, and the shutters.
    fn build_dome(&mut self, world: &mut World, open_az: f32, brass_plain: CustomMaterialId, brass: CustomMaterialId, profile: &Vec<(f32, f32)>, stone: CustomMaterialId) -> EngineResult<()> {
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
                    y > SILL_Y && d * side >= 0.0 && d.abs() < OPEN_HALF
                },
            )?;
            let id = self.spawn(world, leaf, Vec3::ZERO, 0.0)?;
            world.set_custom_material(id, stone)?;
            self.shutters.push((id, side));
        }
        Ok(())
    }

    /// The orrery: pedestal, globe and meridian, and the gimbal rings.
    fn build_orrery(&mut self, world: &mut World, brass: CustomMaterialId, brass_plain: CustomMaterialId) -> EngineResult<()> {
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
            w.add_material(
                CustomMaterial::new(name, lit(MOON_WGSL)).param(0, [c[0], c[1], c[2], k]),
            )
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
                    self.moons.push(m);
                }
                2 => {
                    let m = world.spawn(Shape::ball((0.0, 0.0, 0.0), 0.15, rgb(210, 220, 235))?);
                    world.attach(m, ring, Place::new(0.0, 0.0, r))?;
                    world.set_custom_material(m, crown)?;
                    self.entities.push(m);
                    self.moons.push(m);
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
        Ok(())
    }

    /// The menu band on eight legs, and the plates set into its outer face.
    fn build_band(&mut self, world: &mut World, brass: CustomMaterialId, brass_plain: CustomMaterialId) -> EngineResult<EntityId> {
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
        // The plates, set into the band's outer face: the word engraved in
        // a pane of moon-glass, a dark glass back and a brass frame.
        let n = self.items.len();
        let back_mat = world.add_material(
            CustomMaterial::new(
                "title_plate_back",
                lit(&format!("{CRACKS_WGSL}{MOONGLASS_WGSL}")),
            )
            .param(0, [0.0, 0.3, 0.0, 0.0]),
        )?;
        for (i, item) in self.items.clone().into_iter().enumerate() {
            let phi = (i as f32 - (n as f32 - 1.0) * 0.5) * PLATE_STEP;
            let mat = world.add_material(
                CustomMaterial::new(
                    format!("title_plate_{i}"),
                    lit(&format!("{CRACKS_WGSL}{PLATE_WGSL}")),
                )
                .param(0, [0.0, i as f32 * 1.37, 0.0, 0.0]),
            )?;
            let pic = &self
                .pictures
                .plates
                .iter()
                .find(|(it, _)| *it == item)
                .expect("a picture for every item")
                .1;
            let plate = world.spawn(panel(PLATE_W, PLATE_H, pic, 0.0)?);
            world.attach(plate, band_id, plate_seat(phi, 0.0))?;
            world.set_custom_material(plate, mat)?;
            let mut glass = Mesh::new();
            glass.add_box(
                Vec3::new(0.0, 0.0, -0.016),
                Vec3::new(PLATE_W, PLATE_H, 0.028),
                rgb(40, 46, 60),
            )?;
            let back = world.spawn(glass);
            world.attach(back, plate, Place::new(0.0, 0.0, 0.0))?;
            world.set_custom_material(back, back_mat)?;
            // A brass frame round it, with a little bevel.
            let mut fr = Mesh::new();
            let (fw, fh, bar) = (PLATE_W + 0.08, PLATE_H + 0.08, 0.04);
            for (c, size) in [
                (
                    Vec3::new(0.0, fh * 0.5 - bar * 0.5, -0.008),
                    Vec3::new(fw, bar, 0.05),
                ),
                (
                    Vec3::new(0.0, -fh * 0.5 + bar * 0.5, -0.008),
                    Vec3::new(fw, bar, 0.05),
                ),
                (
                    Vec3::new(fw * 0.5 - bar * 0.5, 0.0, -0.008),
                    Vec3::new(bar, fh, 0.05),
                ),
                (
                    Vec3::new(-fw * 0.5 + bar * 0.5, 0.0, -0.008),
                    Vec3::new(bar, fh, 0.05),
                ),
            ] {
                fr.add_box(c, size, brass_colour())?;
            }
            // Finials: small brass studs at the corners.
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                fr.add_box(
                    Vec3::new(
                        x * (fw * 0.5 - bar * 0.5),
                        y * (fh * 0.5 - bar * 0.5),
                        0.022,
                    ),
                    Vec3::splat(0.05),
                    brass_colour(),
                )?;
            }
            let frame = world.spawn(fr);
            world.attach(frame, plate, Place::new(0.0, 0.0, 0.0))?;
            world.set_custom_material(frame, brass_plain)?;
            self.entities.extend([plate, back, frame]);
            self.plates.push(Plate {
                item,
                entity: plate,
                frame,
                material: mat,
                glow: 0.0,
                rect: None,
                facing: 0.0,
                gone: false,
                phi,
                pop: 0.0,
                pop_vel: 0.0,
                sweep: 0.0,
                back,
            });
        }
        Ok(band_id)
    }

    /// The old round table on its turned pedestal.
    fn build_table(&mut self, world: &mut World) -> EngineResult<(Vec3, Color)> {
        // ---- the round table, candles, telescope
        // An old round table on a turned pedestal: worn edge, cup rings,
        // wax spots (WOOD_WGSL). On it an open star atlas, an ink pot with a
        // quill, the astrolabe and three candles.
        let wood = rgb(64, 40, 24);
        let table_at = Vec3::new(TABLE.x, 0.0, TABLE.z);
        let wood_mat = world.add_material(CustomMaterial::new("title_wood", WOOD_WGSL))?;
        {
            let all = |_: f32, _: f32| true;
            let r = 0.78;
            let mut t = lathe(
                &[(r - 0.02, 0.9), (r, 0.885), (r, 0.855), (r - 0.03, 0.84)],
                64,
                wood,
                Facing::Out,
                &all,
            )?;
            t.append_translated(
                &lathe(&[(0.0, 0.9), (r - 0.02, 0.9)], 64, wood, Facing::Up, &all)?,
                Vec3::ZERO,
            )?;
            t.append_translated(
                &lathe(
                    &[(0.0, 0.84), (r - 0.03, 0.84)],
                    64,
                    wood,
                    Facing::Down,
                    &all,
                )?,
                Vec3::ZERO,
            )?;
            // The pedestal: a turned column with a collar and a bulb.
            let col: Vec<(f32, f32)> = vec![
                (0.06, 0.84),
                (0.09, 0.8),
                (0.07, 0.74),
                (0.06, 0.6),
                (0.1, 0.45),
                (0.11, 0.38),
                (0.07, 0.28),
                (0.09, 0.2),
                (0.12, 0.14),
            ];
            t.append_translated(&lathe(&col, 24, wood, Facing::Out, &all)?, Vec3::ZERO)?;
            // Three curved feet: a tapered strip swept out and down from
            // the pedestal's foot, ending in a small pad.
            for k in 0..3 {
                let a = (k as f32 * 120.0 + 20.0).to_radians();
                let d = Vec3::new(a.sin(), 0.0, a.cos());
                let side = Vec3::Y.cross(d);
                let steps = 10;
                let mut rings = vec![];
                for j in 0..=steps {
                    let s = j as f32 / steps as f32;
                    let out = 0.06 + 0.36 * s;
                    let y = 0.2 * (1.0 - s).powf(1.8) + 0.015 + 0.02 * (1.0 - s);
                    let half_w = 0.04 - 0.015 * s;
                    let half_h = 0.035 - 0.018 * s;
                    let c = d * out + Vec3::Y * y;
                    rings.push([
                        c - side * half_w + Vec3::Y * half_h,
                        c + side * half_w + Vec3::Y * half_h,
                        c + side * half_w - Vec3::Y * half_h,
                        c - side * half_w - Vec3::Y * half_h,
                    ]);
                }
                let mut foot = Mesh::new();
                for w in rings.windows(2) {
                    let mid = (w[0][0] + w[0][2] + w[1][0] + w[1][2]) * 0.25;
                    for e in 0..4 {
                        let q = [w[0][e], w[0][(e + 1) % 4], w[1][(e + 1) % 4], w[1][e]];
                        let centre = (q[0] + q[1] + q[2] + q[3]) * 0.25;
                        let mut ids = vec![];
                        for p in &q {
                            let id = foot.add_point(*p)?;
                            foot.set_point_color(id, wood)?;
                            ids.push(id);
                        }
                        face(&mut foot, &ids, &q, centre - mid)?;
                    }
                }
                let end = rings[steps];
                let mut ids = vec![];
                for p in &end {
                    let id = foot.add_point(*p)?;
                    foot.set_point_color(id, wood)?;
                    ids.push(id);
                }
                face(&mut foot, &ids, &end, d)?;
                t.append_translated(&foot, Vec3::ZERO)?;
            }
            let id = self.spawn(world, t, table_at, 0.0)?;
            world.set_custom_material(id, wood_mat)?;
        }
        Ok((table_at, wood))
    }

    /// The star atlas, open on the table.
    fn build_atlas(&mut self, world: &mut World, table_at: Vec3) -> EngineResult<()> {
        // The atlas, open: a leather cover and two pages of the star chart,
        // the pages bowed up a little at the spine.
        {
            let at = table_at + Vec3::new(0.02, 0.9, 0.12);
            let mut cover = Mesh::new();
            cover.add_box(
                Vec3::new(0.0, 0.006, 0.0),
                Vec3::new(0.62, 0.012, 0.42),
                rgb(86, 30, 24),
            )?;
            self.spawn(world, cover, at, 12.0)?;
            for side in [-1.0f32, 1.0] {
                let page = self.spawn(
                    world,
                    panel(0.29, 0.39, &self.pictures.chart, 0.0)?,
                    at,
                    0.0,
                )?;
                let c = self.at(at + rot(12.0, Vec3::new(side * 0.15, 0.03, 0.0)));
                world.set_place(
                    page,
                    Place::new(c.x, c.y, c.z)
                        .with_yaw_deg(12.0 + self.turn)
                        .with_pitch_deg(-90.0)
                        .with_roll_deg(side * 6.0),
                )?;
            }
        }
        Ok(())
    }

    /// The ink pot and its quill.
    fn build_ink_pot(&mut self, world: &mut World, table_at: Vec3) -> EngineResult<()> {
        // The ink pot and its quill.
        {
            let at = table_at + Vec3::new(0.38, 0.9, 0.3);
            let all = |_: f32, _: f32| true;
            let glass = rgb(24, 30, 40);
            let mut pot = lathe(
                &[
                    (0.04, 0.0),
                    (0.042, 0.04),
                    (0.03, 0.06),
                    (0.018, 0.07),
                    (0.02, 0.08),
                ],
                20,
                glass,
                Facing::Out,
                &all,
            )?;
            pot.append_translated(
                &lathe(
                    &[(0.0, 0.075), (0.018, 0.075)],
                    12,
                    rgb(8, 8, 12),
                    Facing::Up,
                    &all,
                )?,
                Vec3::ZERO,
            )?;
            self.spawn(world, pot, at, 0.0)?;
            // The quill: a shaft leaning out of the pot, a vane down one side.
            let lean = Vec3::new(-0.35, 1.0, 0.25).normalize();
            let mut quill = Shape::cylinder(lean * 0.16, lean, 0.003, 0.32, 6, rgb(200, 190, 170))?;
            let side = lean.cross(Vec3::Y).normalize();
            let mut vane = Mesh::new();
            let mut pts = vec![];
            for j in 0..=8 {
                let t = j as f32 / 8.0;
                let along = lean * (0.1 + t * 0.21);
                let w = 0.03 * (std::f32::consts::PI * t).sin().max(0.0).powf(0.7);
                pts.push((along, along + side * w + lean * 0.015));
            }
            for w in pts.windows(2) {
                let q = [w[0].0, w[1].0, w[1].1, w[0].1];
                let mut ids = vec![];
                let mut back = vec![];
                for p in &q {
                    let id = vane.add_point(*p)?;
                    vane.set_point_color(id, rgb(236, 230, 216))?;
                    ids.push(id);
                    let id2 = vane.add_point(*p)?;
                    vane.set_point_color(id2, rgb(236, 230, 216))?;
                    back.push(id2);
                }
                let n = side.cross(lean);
                face(&mut vane, &ids, &q, n)?;
                face(&mut vane, &back, &q, -n)?;
            }
            quill.append_translated(&vane, Vec3::ZERO)?;
            self.spawn(world, quill, at + Vec3::Y * 0.02, 0.0)?;
        }
        Ok(())
    }

    /// The astrolabe on its turned brass stand.
    fn build_astrolabe(&mut self, world: &mut World, brass: CustomMaterialId) -> EngineResult<Color> {
        // The astrolabe's stand: a turned brass foot and a short post.
        {
            let all = |_: f32, _: f32| true;
            let mut stand = lathe(
                &[
                    (0.08, 0.9),
                    (0.08, 0.915),
                    (0.05, 0.925),
                    (0.012, 0.93),
                    (0.012, 0.95),
                ],
                24,
                brass_colour(),
                Facing::Out,
                &all,
            )?;
            stand.append_translated(
                &lathe(
                    &[(0.0, 0.925), (0.05, 0.925)],
                    24,
                    brass_colour(),
                    Facing::Up,
                    &all,
                )?,
                Vec3::ZERO,
            )?;
            let id = self.spawn(world, stand, TABLE + Vec3::new(-0.45, 0.0, -0.3), 0.0)?;
            world.set_custom_material(id, brass)?;
        }
        let astro = self.spawn(
            world,
            torus(0.22, 0.015, 48, 6, brass_colour())?,
            TABLE + Vec3::new(-0.45, 1.17, -0.3),
            0.0,
        )?;
        let q = self.at(TABLE + Vec3::new(-0.45, 1.17, -0.3));
        world.set_place(
            astro,
            Place::new(q.x, q.y, q.z)
                .with_yaw_deg(30.0 + self.turn)
                .with_roll_deg(80.0),
        )?;
        world.set_custom_material(astro, brass)?;
        let wax = rgb(226, 208, 170);
        Ok(wax)
    }

    /// The candles on the table, with their flames and light.
    fn build_candles(&mut self, world: &mut World, brass_plain: CustomMaterialId, wax: Color) -> EngineResult<()> {
        let flame_mesh = {
            // A teardrop, 7 cm tall: round at the foot, drawn to a point.
            let prof: Vec<(f32, f32)> = (0..=12)
                .map(|j| {
                    let t = j as f32 / 12.0;
                    let r = 0.014 * (std::f32::consts::PI * t.powf(0.62)).sin() * (1.0 - 0.35 * t);
                    (r.max(0.0), t * 0.07)
                })
                .collect();
            lathe(&prof, 20, Color::WHITE, Facing::Out, &|_, _| true)?
        };
        for (k, (x, z, h)) in [
            (TABLE.x - 0.5f32, TABLE.z + 0.38f32, 0.28f32),
            (TABLE.x + 0.42, TABLE.z - 0.38, 0.2),
            (TABLE.x + 0.58, TABLE.z - 0.08, 0.34),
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
            // The candle: wax with a melted rim and a run of drips, a wick.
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
            self.spawn(world, body, Vec3::new(x, base_y, z), 0.0)?;
            let local = Vec3::new(x, base_y + h + 0.004, z);
            let material = world.add_material(
                CustomMaterial::new(format!("title_flame_{k}"), lit(FLAME_WGSL))
                    .param(0, [0.0; 4])
                    .see_through(),
            )?;
            let flame = self.spawn(world, flame_mesh.clone(), local, 0.0)?;
            world.set_custom_material(flame, material)?;
            // The light stands a little above the wick, still (a moving
            // light makes the shadows swim); only its strength breathes.
            let lamp = world.add_lamp(Lamp::point(
                self.at(local + Vec3::Y * 0.2),
                rgb(255, 164, 90),
                0.0,
                9.0,
            ))?;
            self.lamps.push(lamp);
            self.candles.push(Candle {
                lamp,
                local,
                lit_at: 0.6 + 0.45 * k as f32,
                flame,
                material,
                seed: k as f32 * 2.17 + 0.5,
            });
        }
        Ok(())
    }

    /// The telescope on its tripod, aimed out of the opening.
    fn build_telescope(&mut self, world: &mut World, wood: Color, brass_plain: CustomMaterialId) -> EngineResult<()> {
        // The telescope on its tripod, aimed out of the opening.
        let tel_at = TEL_AT;
        for k in 0..3 {
            let a = (k as f32 * 120.0).to_radians();
            let foot = Vec3::new(a.sin() * 0.55, 0.0, a.cos() * 0.55);
            let top = Vec3::new(0.0, 1.5, 0.0);
            let mid = (foot + top) * 0.5;
            let dir = top - foot;
            let leg = Shape::cylinder(mid, dir, 0.03, dir.length(), 8, wood)?;
            self.spawn(world, leg, tel_at, 0.0)?;
        }
        // The tube is built along +Z round its mount and turned there, so it
        // can pan across the sky when clicked.
        let mut tube = Shape::cylinder(
            (0.0, 0.0, 0.4),
            (0.0, 0.0, 1.0),
            0.11,
            1.6,
            20,
            brass_colour(),
        )?;
        tube.append_translated(
            &Shape::cylinder(
                (0.0, 0.0, 0.0),
                (0.0, 0.0, 1.0),
                0.13,
                0.22,
                20,
                brass_colour(),
            )?,
            Vec3::new(0.0, 0.0, 1.12),
        )?;
        tube.append_translated(
            &Shape::cylinder(
                (0.0, 0.0, 0.0),
                (0.0, 0.0, 1.0),
                0.04,
                0.18,
                12,
                brass_colour(),
            )?,
            Vec3::new(0.0, 0.0, -0.48),
        )?;
        let tube = world.spawn(tube);
        self.entities.push(tube);
        world.set_custom_material(tube, brass_plain)?;
        self.telescope = Some(tube);
        Ok(())
    }

    /// Light: moonlight through the opening and a dim cool fill.
    fn build_light(&mut self, world: &mut World) -> EngineResult<()> {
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
        self.fills.push(world.add_lamp(Lamp::point(
            self.at(Vec3::new(0.0, 6.0, 2.0)),
            rgb(120, 140, 200),
            1.6 * LAMP_GAIN,
            24.0,
        ))?);
        self.fills.push(world.add_lamp(Lamp::point(
            self.at(Vec3::new(-5.5, 3.5, 2.0)),
            rgb(255, 170, 110),
            1.4 * LAMP_GAIN,
            14.0,
        ))?);
        self.fills.push(world.add_lamp(Lamp::point(
            self.at(Vec3::new(6.0, 3.0, -2.0)),
            rgb(255, 170, 110),
            0.9 * LAMP_GAIN,
            12.0,
        ))?);
        self.fills.push(world.add_lamp(Lamp::point(
            self.at(Vec3::new(-2.0, 5.5, -7.0)),
            rgb(150, 165, 210),
            1.2 * LAMP_GAIN,
            14.0,
        ))?);
        Ok(())
    }

    /// The cat, asleep on the band to the right of the plates.
    fn build_cat(&mut self, world: &mut World, band_id: EntityId) -> EngineResult<()> {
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
            let first = if self.cat_sits { "Sit" } else { "Sleep" };
            world.play_animation(id, first)?;
            self.entities.push(id);
            self.cat = Some(Cat {
                id,
                clip: first,
                since: 0.0,
                hold: 14.0,
                swat_until: 0.0,
                next_swat: 0.0,
                glance_until: 0.0,
                next_glance: 4.0,
                glance_at: None,
            });
        }
        Ok(())
    }

    /// The griffin on its nest above the opening, and the moonlight on its ledge.
    fn build_griffin(&mut self, world: &mut World, stone: CustomMaterialId) -> EngineResult<()> {
        // ---- the griffin on its nest above the opening
        if let Some(model) = self.griffin_model.take() {
            let id = world.spawn_animated(model, Place::new(0.0, 0.0, 0.0))?;
            world.play_animation(id, "Idle")?;
            self.entities.push(id);
            // The ledge: a rough stone slab jutting into the opening.
            let ledge = self.spawn(
                world,
                {
                    // A slab on two stepped corbels.
                    let c = rgb(104, 98, 92);
                    let mut m = Shape::box_at((0.0, -0.12, 0.0), (1.5, 0.24, 1.8), c)?;
                    m.append_translated(
                        &Shape::box_at((0.0, 0.0, 0.0), (1.1, 0.3, 1.1), c)?,
                        Vec3::new(0.0, -0.39, 0.25),
                    )?;
                    m.append_translated(
                        &Shape::box_at((0.0, 0.0, 0.0), (0.7, 0.35, 0.6), c)?,
                        Vec3::new(0.0, -0.7, 0.45),
                    )?;
                    m
                },
                at_az(NEST_AZ - 1.0, ROOM_R + 0.2, NEST_Y),
                NEST_AZ - 1.0,
            )?;
            world.set_custom_material(ledge, stone)?;
            // The nest: a rough ring of sticks on the ledge behind it.
            let mut nest = Mesh::new();
            for k in 0..26 {
                let a = k as f32 * 0.83;
                let len = 0.7 + 0.5 * chance(k as f32);
                let r = 0.5 + 0.15 * chance(k as f32 + 9.0);
                let c = Vec3::new(
                    a.cos() * r,
                    0.08 + 0.1 * chance(k as f32 + 3.0),
                    a.sin() * r,
                );
                let along = Vec3::new(-a.sin(), 0.15 * (chance(k as f32 + 5.0) - 0.5), a.cos());
                let stick = Shape::cylinder(Vec3::ZERO, along, 0.025, len, 5, rgb(70, 52, 36))?;
                nest.append_translated(&stick, c)?;
            }
            let behind = at_az(NEST_AZ - 1.0, ROOM_R + 0.55, NEST_Y);
            self.spawn(world, nest, behind, 0.0)?;
            // Moonlight on the ledge, so the griffin is more than a
            // shape against the sky when it sits.
            let glow = at_az(NEST_AZ, ROOM_R - 2.0, NEST_Y + 1.5);
            self.lamps.push(world.add_lamp(Lamp::point(
                self.at(glow),
                rgb(150, 170, 230),
                1.6 * LAMP_GAIN,
                6.0,
            ))?);
            let start = if self.cat_sits { 4.5 } else { 22.0 };
            self.griffin = Some(Griffin {
                id,
                state: Flight::Perched,
                since: 0.0,
                next_flight: start,
                next_clip: 6.0,
                clip: "Idle",
                flights: 0,
                path: vec![],
                along: 0.0,
                speed: 0.0,
                yaw: perch_yaw(),
                pitch: 0.0,
                roll: 0.0,
                clip_since: 0.0,
            });
            world.set_animation_blend(id, 0.45)?;
        }
        Ok(())
    }

    /// The night sky and the grade, as seen through the observatory's opening.
    fn set_sky(&mut self, world: &mut World, moons: Vec<MoonSpec>) -> EngineResult<()> {
        let mut sky = PhysicalSky::at_hour(self.hour);
        sky.day = self.day;
        sky.weather = SkyWeather {
            cover: 0.3,
            density: 0.5,
            ..SkyWeather::CLEAR
        };
        world.set_physical_sky(Some(sky));
        world.set_atmosphere(None)?;
        // A few drifting cumulus, moonlit, give the sky depth and a slow
        // motion behind the opening.
        world.set_volumetric_clouds(Some(VolumetricClouds::cumulus().wind(1.5, 0.6)))?;
        // The Crown's ribbon of debris left out here: seen this close
        // through a long lens its stones read as snowflakes.
        let moons = moons
            .into_iter()
            .map(|mut m| {
                m.debris = 0.0;
                m
            })
            .collect();
        world.set_moons(moons)?;
        world.set_eye_adaptation(None);
        world.set_camera_lens(50.0, 0.05);
        world.set_light_shafts(9.0)?;
        // The land's night grade (the sky through the dome is the game's
        // own night), a little more colour for the candlelit room.
        let g = &self.grade;
        world.set_color_grade(ColorGrade {
            exposure: g.exposure - SKY_DIM_STOPS,
            contrast: g.contrast,
            saturation: (g.saturation + 0.3).min(1.0),
            temperature: g.temperature * 0.5,
            tint: 0.0,
            shadows: Vec3::from_array(g.shadows),
            highlights: Vec3::from_array(g.highlights),
            vignette: g.vignette.max(0.3),
            colors: ColorMix::NEUTRAL,
        })?;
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
        for l in self.lamps.drain(..).chain(self.fills.drain(..)) {
            world.remove_lamp(l);
        }
        self.dimmed = None;
        let ids: Vec<_> = self.emitters.drain(..).collect();
        world.particles_mut().stop_all(&ids);
        self.candles.clear();
        self.moons.clear();
        self.telescope = None;
        self.griffin = None;
        self.plates.clear();
        self.slide = population::Slide::default();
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

    /// The room's turn about Y (degrees): a thing at `local` in the room
    /// stands at `local` turned by this.
    pub fn room_turn(&self) -> f32 {
        self.turn
    }

    fn ensure_built(
        &mut self,
        world: &mut World,
        light: &crate::look::LightFile,
    ) -> EngineResult<()> {
        if !self.built {
            let moons = light
                .moons
                .iter()
                .map(crate::sky_clock::moon_spec)
                .collect();
            self.build(world, moons)?;
        }
        Ok(())
    }

    /// The room behind the front end: candles, cat and griffin go on, the
    /// menu and the title's camera do not (the front end has the camera).
    pub fn ambient(
        &mut self,
        world: &mut World,
        frame: &Frame,
        light: &crate::look::LightFile,
    ) -> EngineResult<()> {
        self.ensure_built(world, light)?;
        self.ambient = true;
        let now = frame.time;
        if self.start.is_none() {
            self.skip = true;
            self.start = Some(now);
        }
        // The fills fade to a sixth over two seconds.
        if self.dimmed.is_none() {
            let full = self
                .fills
                .iter()
                .filter_map(|&l| world.lamp(l).copied())
                .collect();
            self.dimmed = Some((now, full));
        }
        if let Some((since, full)) = &self.dimmed {
            let k = 1.0 - 0.85 * ease((now - since) / 2.0);
            for (&id, lamp) in self.fills.iter().zip(full) {
                let mut l = *lamp;
                l.intensity = lamp.intensity * k;
                world.set_lamp(id, l)?;
            }
        }
        let age = self.age(now);
        self.animate(world, now, age, frame.dt.min(0.1))?;
        self.cat(world, now)?;
        let flying = self.griffin_fly(world, now, frame.dt.min(0.1))?;
        self.cat_eyes(world, frame, now, flying)?;
        Ok(())
    }

    /// Whether the plates take the pointer and keys (`false` while the
    /// Settings screen is open over the room).
    pub fn set_listening(&mut self, on: bool) {
        self.listening = on;
    }

    pub fn frame(
        &mut self,
        world: &mut World,
        frame: &Frame,
        light: &crate::look::LightFile,
    ) -> EngineResult<TitleOut> {
        self.ensure_built(world, light)?;
        let now = frame.time;
        if self.start.is_none() {
            // Black until the whole room can show at once: every custom
            // material compiled (they compile on worker threads, and a thing
            // wearing one is not drawn until then) and the pictures read,
            // for two frames in a row. Then the opening starts.
            let ui = frame.ui.skin(&self.skin, now).design_height(900.0);
            if !self.preloaded {
                ui.preload(&[LOGO, FLASH, BLACK])?;
                self.preloaded = true;
            }
            let size = ui.size();
            ui.picture(Rect::from_min_size(pos2(0.0, 0.0), size), BLACK, 1.0);
            drop(ui);
            self.ready_frames = if world.materials_ready() {
                self.ready_frames + 1
            } else {
                0
            };
            world.report("title_waiting_frames", self.waited);
            self.waited += 1;
            if self.ready_frames < 2 {
                return Ok(TitleOut::Stay);
            }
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
        let flying = self.griffin_fly(world, now, dt)?;
        self.cat_eyes(world, frame, now, flying)?;
        world.report("title_age", age);
        world.report(
            "title_sky",
            format!("hour {:.1} day {}", self.hour, self.day),
        );
        world.report("title_items", self.items.len());
        world.report("title_hovered", self.hovered.map_or(-1, |h| h as i64));
        if let Some(p) = self.plates.get(self.selected) {
            world.report("title_selected", p.item.text());
        }
        Ok(out)
    }

    fn animate(&mut self, world: &mut World, now: f32, age: f32, dt: f32) -> EngineResult<()> {
        // Candles light one after another; each flame breathes slowly and
        // leans a little, and its light follows the flame's size only.
        let candles: Vec<(
            engine::lamps::LampId,
            Vec3,
            f32,
            EntityId,
            CustomMaterialId,
            f32,
        )> = self
            .candles
            .iter()
            .map(|c| (c.lamp, c.local, c.lit_at, c.flame, c.material, c.seed))
            .collect();
        for (index, (lamp_id, local, lit_at, flame, material, seed)) in
            candles.into_iter().enumerate()
        {
            let k = ease((age - lit_at) / 0.6);
            let breath = candle_breath(now, seed);
            let at = self.at(local);
            world.set_lamp(
                lamp_id,
                Lamp::point(
                    at + Vec3::Y * 0.2,
                    rgb(255, 164, 90),
                    CANDLE * k * (1.0 + 0.06 * breath),
                    9.0,
                )
                // Behind the editor these two table candles outrank the
                // mirror wash. Leave the four slots to the moon, key and
                // both mirror spots while the camera faces the portrait.
                .shadows(!self.ambient && index < 2),
            )?;
            let sway = candle_breath(now * 0.7, seed + 4.0);
            world.set_place(
                flame,
                Place::new(at.x, at.y, at.z)
                    .with_yaw_deg(self.turn)
                    .with_pitch_deg(3.0 * sway)
                    .with_roll_deg(2.0 * candle_breath(now * 0.6, seed + 9.0))
                    .with_stretch(Vec3::new(
                        1.0 - 0.04 * breath,
                        (0.3 + 0.7 * k) * (1.0 + 0.1 * breath),
                        1.0 - 0.04 * breath,
                    )),
            )?;
            world.set_material_param(material, 0, [k, 0.0, 0.0, 0.0])?;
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
        // The globe turns slowly; a click sets it spinning, and it slows.
        self.globe_spin *= (-1.1 * dt).exp();
        self.globe_yaw += (4.0 + self.globe_spin) * dt;
        if let Some(globe) = self.globe {
            world.set_place(
                globe,
                Place::new(center.x, center.y, center.z)
                    .with_yaw_deg(self.turn + self.globe_yaw)
                    .with_roll_deg(-12.0),
            )?;
        }
        // The telescope: aimed out of the opening; a click pans it across
        // the sky and back in five seconds.
        if let Some(tube) = self.telescope {
            let (yaw, pitch) = TEL_AIM;
            let (mut dy, mut dp) = (0.0, 0.0);
            if let Some(since) = self.tel_pan {
                let t = (now - since) / 5.0;
                if t >= 1.0 {
                    self.tel_pan = None;
                } else {
                    let env = (std::f32::consts::PI * t).sin();
                    dy = 24.0 * (std::f32::consts::TAU * t).sin() * env;
                    dp = -7.0 * env;
                }
            }
            let at = self.at(TEL_AT + Vec3::Y * 1.55);
            world.set_place(
                tube,
                Place::new(at.x, at.y, at.z)
                    .with_yaw_deg(yaw + dy + self.turn)
                    .with_pitch_deg(pitch + dp),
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
        // SOLVANE_TITLE_CAM="ex,ey,ez,lx,ly,lz": a still camera for close
        // shots of the room's details (calibration only).
        if let Some(v) = std::env::var("SOLVANE_TITLE_CAM").ok().and_then(|s| {
            let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            (v.len() == 6).then_some(v)
        }) {
            eye = Vec3::new(v[0], v[1], v[2]);
            look = Vec3::new(v[3], v[4], v[5]);
        }
        let d = (look - eye).normalize();
        let yaw = d.x.atan2(d.z).to_degrees() + self.turn;
        let pitch = d.y.asin().to_degrees();
        if !self.ambient {
            world.look_first_person(self.at(eye), yaw, pitch);
        }
        // The plates: the chosen one lights up, glides a little out of the
        // band, and a light runs over its word.
        let words = ease((age - 3.6) / 1.4);
        let mut sparkle = None;
        for (i, p) in self.plates.iter_mut().enumerate() {
            if p.gone {
                continue;
            }
            let focus = Some(i) == self.hovered || (self.hovered.is_none() && i == self.selected);
            let want = if focus { 1.0 } else { 0.0 } * words;
            if want > 0.5 && p.glow < 0.15 {
                p.sweep = 0.0;
                sparkle = Some(p.entity);
            }
            p.glow += (want - p.glow) * (dt * 7.0).min(1.0);
            p.sweep += dt;
            let target = if focus { 0.09 } else { 0.0 } * words;
            // Critically damped: it glides out and back, no bounce or wobble.
            glide(&mut p.pop, &mut p.pop_vel, target, 160.0, dt);
            world.set_place(
                p.entity,
                plate_seat(p.phi, p.pop).with_scale(1.0 + p.pop * 0.6),
            )?;
            world.set_material_param(
                p.material,
                0,
                [p.glow.max(0.0), i as f32 * 1.37, p.sweep, 0.0],
            )?;
        }
        if let Some(plate) = sparkle {
            let t = world.world_transform(plate)?;
            let at = t.w_axis.truncate() + t.z_axis.truncate().normalize_or_zero() * 0.05;
            let out = t.z_axis.truncate().normalize_or_zero();
            let motes = ParticleEmitter::new(at)
                .with_mode(engine::particles::ParticleMode::Burst)
                .with_burst_count(22)
                .with_shape(engine::particles::ParticleShape::Sphere)
                .with_spread(Vec3::new(0.55, 0.12, 0.02))
                .with_velocity(out * 0.25 + Vec3::Y * 0.12)
                .with_velocity_jitter(Vec3::new(0.18, 0.15, 0.18))
                .with_silhouette(engine::particles::ParticleSilhouette::SoftOrb)
                .with_blend(engine::particles::ParticleBlend::Additive)
                .with_color(Color::rgba(255, 226, 160, 230))
                .with_secondary_color(Color::rgba(190, 210, 255, 160))
                .with_size(0.016)
                .with_size_variation(0.6)
                .with_size_over_life(engine::particles::SizeOverLife::FadeInOut)
                .with_lifetime(1.3)
                .with_drag(0.8)
                .with_emissive_intensity(3.5 * GLOW_GAIN);
            world.particles_mut().burst(motes)?;
        }
        // The band swings the hovered (or picked) plate to the front, on a
        // spring with a little overshoot.
        let target = band_turn(self.hovered.unwrap_or(self.selected), self.plates.len());
        glide(&mut self.band_yaw, &mut self.band_vel, target, 30.0, dt);
        if let Some(b) = self.band {
            let p = self.at(Vec3::new(HEART.x, BAND_Y, HEART.z));
            world.set_place(
                b,
                Place::new(p.x, p.y, p.z).with_yaw_deg(self.turn + self.band_yaw),
            )?;
        }
        Ok(())
    }

    fn wordmark(&self, frame: &Frame, now: f32, age: f32, gone: f32) {
        let mut ui = frame.ui.skin(&self.skin, now).design_height(900.0);
        let size = ui.size();
        ui.vignette(0.8);
        // The logo engraves itself in between 3 and 4.6 s.
        let logo = ease((age - 3.0) / 1.6) * (1.0 - gone);
        if logo > 0.0 {
            let w = (size.x * 0.46).min(760.0);
            let h = w * 501.0 / 1457.0;
            let grow = 1.0 + 0.04 * (1.0 - logo);
            let c = pos2(size.x * 0.3, 128.0);
            let r = Rect::from_center_size(c, vec2(w, h) * grow);
            ui.picture(r, LOGO, logo);

            // Set the brass capitals in proportion to the wordmark. Keep the
            // type size steady while the logo settles to avoid re-rasterizing it.
            let scale = (w / 450.0).clamp(1.0, 1.65);
            ui = ui.design_height(size.y / scale);
            ui.label_faded(
                pos2(c.x / scale, r.bottom() / scale + 12.0),
                Align2::CENTER_CENTER,
                "A L P H A",
                "banner",
                logo,
            );
        }
    }

    fn menu(
        &mut self,
        world: &mut World,
        frame: &Frame,
        now: f32,
        age: f32,
    ) -> EngineResult<TitleOut> {
        let gone = self
            .leaving
            .as_ref()
            .map_or(0.0, |l| ease((now - l.since) / 0.5));
        let words = ease((age - 3.6) / 1.4) * (1.0 - gone);
        let on_slide = self.slide_input(world, frame, words, age)?;
        self.wordmark(frame, now, age, gone);
        let ui = frame.ui.skin(&self.skin, now).design_height(900.0);
        let size = ui.size();
        // Where each plate stands on screen, to hit-test the pointer (the
        // words themselves are engraved in the glass).
        let pointer = ui.pointer().filter(|_| !on_slide);
        // The band turns the hovered plate to the front, so plates slide
        // under a still pointer: the hover (and a click) stays with the plate
        // that was pointed at until the pointer moves again.
        let moved = pointer != self.last_pointer;
        if pointer != self.last_pointer {
            self.last_pointer = pointer;
            self.still_since = now;
        }
        let mut hovered = None;
        let cam = world.camera().eye();
        for (i, p) in self.plates.iter_mut().enumerate() {
            p.rect = None;
            if p.gone {
                continue;
            }
            let t = world.world_transform(p.entity)?;
            let at = t.w_axis.truncate();
            let normal = t.z_axis.truncate().normalize_or_zero();
            p.facing = normal.dot((cam - at).normalize_or_zero()).clamp(0.0, 1.0);
            if p.facing < 0.45 || words < 0.5 {
                continue;
            }
            let mut rect: Option<Rect> = None;
            for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                let corner = t.transform_point3(Vec3::new(x * PLATE_W, y * PLATE_H, 0.0));
                let Some(s) = world.screen_point(corner, size.x, size.y) else {
                    continue;
                };
                let q = pos2(s.x, s.y);
                rect = Some(rect.map_or(Rect::from_min_max(q, q), |r| {
                    r.union(Rect::from_min_max(q, q))
                }));
            }
            let Some(hit) = rect.map(|r| r.expand(6.0)) else {
                continue;
            };
            p.rect = Some(hit);
            if self.leaving.is_none() && self.listening && pointer.is_some_and(|q| hit.contains(q))
            {
                hovered = Some(i);
            }
        }
        // A new plate takes the hover once the band has come round to the
        // last one, so a pointer held at the side steps along one plate at
        // a time instead of spinning the band.
        let settled = (band_turn(self.hovered.unwrap_or(self.selected), self.plates.len())
            - self.band_yaw)
            .abs()
            < 4.0;
        if self.leaving.is_none() && ((moved && settled) || !self.listening) {
            self.hovered = hovered;
            if let Some(h) = hovered {
                self.selected = h;
            }
        }
        // Keys: left/right (or up/down) pick, Enter chooses.
        let mut chosen = None;
        let input = &frame.input;
        let n = self.plates.len();
        if self.leaving.is_none() && self.listening && age >= INTRO_S && n > 0 && !self.slide.dragging {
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
            let click = !on_slide && input.mouse_clicked(MouseButton::Left);
            let clicked = click && self.hovered.is_some();
            if click && self.hovered.is_none() {
                if let Some(q) = pointer {
                    let hit = |world: &World, id: Option<EntityId>, r: f32| -> bool {
                        let Some(t) = id.and_then(|i| world.world_transform(i).ok()) else {
                            return false;
                        };
                        let c = t.w_axis.truncate();
                        let (Some(a), Some(b)) = (
                            world.screen_point(c, size.x, size.y),
                            world.screen_point(c + Vec3::Y * r, size.x, size.y),
                        ) else {
                            return false;
                        };
                        let rad = (a - b).length().max(30.0);
                        (vec2(q.x, q.y) - vec2(a.x, a.y)).length() < rad
                    };
                    if hit(world, self.globe, 0.72) {
                        self.globe_spin += 420.0;
                        world.report("title_globe_spun", now);
                    } else if self.tel_pan.is_none() && hit(world, self.telescope, 0.5) {
                        self.tel_pan = Some(now);
                        world.report("title_telescope_panned", now);
                    }
                }
            }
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
            ui.picture(r, FLASH, flash * 0.3);
        }
        ui.label(
            pos2(size.x - 16.0, 884.0),
            Align2::RIGHT_BOTTOM,
            &format!("Solvane Alpha {}", crate_version()),
            "quiet",
        );
        drop(ui);
        // Settings opens over the room: no way out.
        if chosen == Some(Item::Settings) {
            return Ok(TitleOut::Settings);
        }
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
                    .with_emissive_intensity(4.0 * GLOW_GAIN);
                world.particles_mut().burst(shards)?;
                world.despawn(p.frame);
                world.despawn(p.back);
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
    /// While the cat is up it follows the pointer with its head, and now
    /// and then, sitting, swipes a front paw at a little moon swinging past.
    /// The griffin: perched life on its ledge, and now and then a flight
    /// out past the opening and back. Its speed comes from its height (it
    /// dives fast and climbs slow), it banks into its turns as hard as the
    /// turn needs, beats its wings only to climb or to keep its speed, and
    /// flares to land. Returns where it is while it flies.
    fn griffin_fly(&mut self, world: &mut World, now: f32, dt: f32) -> EngineResult<Option<Vec3>> {
        let turn = self.turn;
        let Some(g) = &mut self.griffin else {
            return Ok(None);
        };
        let rest = rot(turn, perch());
        let rest_yaw = perch_yaw() + turn;
        let mut flying_at = None;
        let set_clip = |world: &mut World,
                        g: &mut Griffin,
                        clip: &'static str,
                        speed: f32|
         -> EngineResult<()> {
            if clip != g.clip {
                g.clip = clip;
                g.clip_since = now;
                world.play_animation(g.id, clip)?;
            }
            world.set_animation_speed(g.id, speed)
        };
        match g.state {
            Flight::Perched | Flight::Rousing => {
                // Just landed facing the way it came: it steps round on
                // the ledge to its usual heading.
                let off = (((rest_yaw - g.yaw + 540.0) % 360.0) - 180.0).abs();
                g.yaw = ease_angle(g.yaw, rest_yaw, 1.4, dt);
                g.pitch *= (-4.0 * dt).exp();
                g.roll *= (-4.0 * dt).exp();
                world.set_place(
                    g.id,
                    Place::new(rest.x, rest.y, rest.z)
                        .with_yaw_deg(g.yaw)
                        .with_pitch_deg(g.pitch)
                        .with_roll_deg(g.roll),
                )?;
                if g.state == Flight::Rousing {
                    if now - g.since >= 1.3 {
                        g.state = Flight::Flying;
                        g.since = now;
                        g.path = even_path(
                            &flight_points(g.flights)
                                .iter()
                                .map(|&p| rot(turn, p))
                                .collect::<Vec<_>>(),
                            PATH_STEP,
                        );
                        g.along = 0.0;
                        g.speed = 1.5;
                        set_clip(world, g, "Fly", 1.35)?;
                    }
                } else if now >= g.next_flight {
                    g.state = Flight::Rousing;
                    g.since = now;
                    g.clip = "Rouse";
                    world.set_animation_speed(g.id, 1.0)?;
                    world.play_animation_once(g.id, "Rouse")?;
                    world.report("title_griffin_flight", g.flights + 1);
                } else if off > 12.0 {
                    set_clip(world, g, "Walk", 0.6)?;
                    g.next_clip = now + 0.5;
                } else if now >= g.next_clip || g.clip == "Walk" {
                    // Mostly still, looking down into the room; a preen
                    // now and then.
                    let preen = g.clip == "Idle" && chance(now) < 0.45;
                    let clip = if preen { "Preen" } else { "Idle" };
                    g.next_clip = now
                        + if preen {
                            8.0
                        } else {
                            7.0 + 8.0 * chance(now + 1.0)
                        };
                    set_clip(world, g, clip, 1.0)?;
                }
            }
            Flight::Flying => {
                let total = (g.path.len() - 1) as f32 * PATH_STEP;
                let left = total - g.along;
                if left <= 0.05 {
                    g.state = Flight::Perched;
                    g.flights += 1;
                    g.next_flight = now + 28.0 + 24.0 * chance(now);
                    g.next_clip = now + 6.0;
                    set_clip(world, g, "Idle", 1.0)?;
                    world.set_place(
                        g.id,
                        Place::new(rest.x, rest.y, rest.z)
                            .with_yaw_deg(g.yaw)
                            .with_pitch_deg(g.pitch)
                            .with_roll_deg(g.roll),
                    )?;
                } else {
                    let here = path_at(&g.path, g.along);
                    // Speed from height: what it gains diving it spends
                    // climbing; slowest off the ledge and into the landing.
                    let energy = CRUISE * CRUISE + 2.0 * GRAVITY * 0.55 * (rest.y - here.y);
                    let mut want = energy.max(0.0).sqrt().clamp(SLOWEST, FASTEST);
                    let flown = now - g.since;
                    want *= 0.35 + 0.65 * (flown / 1.4).clamp(0.0, 1.0);
                    let landing = (left / 11.0).clamp(0.0, 1.0);
                    want = want * (0.2 + 0.8 * landing * landing.sqrt()).max(0.0);
                    g.speed += (want - g.speed) * (1.0 - (-1.6 * dt).exp());
                    g.along = (g.along + g.speed.max(0.8) * dt).min(total);
                    let ahead = path_at(&g.path, g.along + 1.0);
                    let back = path_at(&g.path, (g.along - 1.0).max(0.0));
                    let dir = (ahead - back).normalize_or_zero();
                    // The turn: how hard the path bends here, as a sideways
                    // pull, and the bank that balances it.
                    let a_dir = (path_at(&g.path, g.along + 3.0) - here).normalize_or_zero();
                    let b_dir =
                        (here - path_at(&g.path, (g.along - 3.0).max(0.0))).normalize_or_zero();
                    let curve = (a_dir - b_dir) / 3.0;
                    let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
                    let right = Vec3::new(-flat.z, 0.0, flat.x);
                    let pull = curve.dot(right) * g.speed * g.speed;
                    let bank = (pull / GRAVITY).atan().to_degrees().clamp(-55.0, 55.0);
                    let climb = dir.y.clamp(-1.0, 1.0).asin().to_degrees();
                    let flare = 1.0 - landing;
                    let want_yaw = if flat.length() > 0.1 {
                        flat.x.atan2(flat.z).to_degrees()
                    } else {
                        g.yaw
                    };
                    g.yaw = ease_angle(g.yaw, want_yaw, 3.5, dt);
                    let want_pitch = -climb * 0.7 - 28.0 * flare * flare;
                    g.pitch += (want_pitch - g.pitch) * (1.0 - (-3.0 * dt).exp());
                    g.roll += (bank * (1.0 - flare) - g.roll) * (1.0 - (-2.5 * dt).exp());
                    world.set_place(
                        g.id,
                        Place::new(here.x, here.y, here.z)
                            .with_yaw_deg(g.yaw)
                            .with_pitch_deg(g.pitch)
                            .with_roll_deg(g.roll),
                    )?;
                    // Wings: beat off the ledge, to climb or when slow;
                    // sweep back in a dive; held out to glide; flare in.
                    let rising = dir.y > 0.07;
                    let held = now - g.clip_since > 0.7;
                    let (clip, rate) = if left < 9.0 {
                        ("Flare", 1.0)
                    } else if flown < 1.6 {
                        ("Fly", 1.35)
                    } else if rising || g.speed < SLOWEST + 0.5 {
                        ("Fly", 0.85 + 0.6 * dir.y.max(0.0))
                    } else if dir.y < -0.28 {
                        ("Dive", 1.0)
                    } else {
                        ("Glide", 1.0)
                    };
                    if clip == g.clip || held || clip == "Flare" {
                        set_clip(world, g, clip, rate)?;
                    }
                    flying_at = Some(here + Vec3::Y * 0.8);
                }
            }
        }
        Ok(flying_at)
    }

    /// The cat does as it likes. Most of the time it ignores the pointer;
    /// now and then it turns its head, slowly, to where the pointer was, or
    /// watches the griffin go by, and it swipes at a passing moon only when
    /// it feels like it.
    fn cat_eyes(
        &mut self,
        world: &mut World,
        frame: &Frame,
        now: f32,
        griffin: Option<Vec3>,
    ) -> EngineResult<()> {
        let pointer_moved = now - self.still_since < 2.0 && self.last_pointer.is_some();
        let Some(c) = &mut self.cat else {
            return Ok(());
        };
        let awake = matches!(c.clip, "Sit" | "Groom" | "Loaf" | "Stretch" | "Startle");
        let head = world.world_transform(c.id)?.w_axis.truncate() + Vec3::Y * 0.3;
        // The nearest little moon, and whether it is close enough to swipe at.
        let moon = self
            .moons
            .iter()
            .filter_map(|&m| world.world_transform(m).ok())
            .map(|t| t.w_axis.truncate())
            .min_by(|a, b| a.distance(head).total_cmp(&b.distance(head)));
        if c.clip == "Sit" && now >= c.next_swat && now - c.since > 1.5 {
            if let Some(m) = moon.filter(|m| m.distance(head) < 1.7) {
                // Only some passing moons are worth the effort.
                c.next_swat = now + 2.0;
                if chance(now) < 0.3 {
                    c.swat_until = now + 0.5;
                    c.next_swat = now + 14.0 + 16.0 * chance(now + 2.0);
                    let reach = head - Vec3::Y * 0.12 + (m - head).normalize_or_zero() * 0.24;
                    world.set_hand_ik(
                        c.id,
                        Hand::Right,
                        Some(HandIk::to_point(reach).response(9.0)),
                    )?;
                    world.report("title_cat_swat", now);
                }
            }
        }
        let swatting = now < c.swat_until;
        if !swatting && c.swat_until > 0.0 {
            world.set_hand_ik(c.id, Hand::Right, None)?;
            c.swat_until = 0.0;
        }
        // A glance of its own choosing: at where the pointer is when it
        // decides to look (it does not follow it), rarely and briefly.
        if awake && now >= c.next_glance {
            c.next_glance = now + 6.0 + 10.0 * chance(now + 3.0);
            if pointer_moved && chance(now + 4.0) < 0.4 {
                let (o, d) = world.cursor_ray(frame);
                c.glance_at = Some(o + d * o.distance(head));
                c.glance_until = now + 1.2 + 1.5 * chance(now + 5.0);
            }
        }
        if now >= c.glance_until {
            c.glance_at = None;
        }
        // The griffin going by is worth watching, unless it is asleep.
        let watch = griffin.filter(|_| awake);
        let (target, response) = if swatting {
            (moon, 8.0)
        } else if let Some(g) = watch {
            (Some(g), 2.5)
        } else if awake {
            (c.glance_at, 1.4)
        } else {
            (None, 1.0)
        };
        world.set_look_at(
            c.id,
            target.map(|t| LookAt::at(t).limits(60.0, 35.0).response(response)),
        )?;
        Ok(())
    }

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
pub(crate) const LAMP_GAIN: f32 = 10.0 * GLOW_GAIN;
/// The title's night is held SKY_DIM_STOPS darker than the land's night
/// grade, so the sky through the opening is deep, not pale; whatever gives
/// light in the room (lamps, glowing materials, sparks) is that much
/// stronger, so the room looks as it would under the land's grade.
const SKY_DIM_STOPS: f32 = 2.2;
pub(crate) const GLOW_GAIN: f32 = 4.595; // 2^SKY_DIM_STOPS

/// A material's WGSL with its emission raised by GLOW_GAIN.
pub(crate) fn lit(code: &str) -> String {
    let end = "    return o;\n}";
    assert!(code.contains(end), "a title material ends with `return o;`");
    format!(
        "const GLOW_GAIN: f32 = {GLOW_GAIN};\n{}",
        code.replace(
            end,
            "    o.emission = o.emission * GLOW_GAIN;\n    return o;\n}"
        )
    )
}
pub(crate) const CANDLE: f32 = 2.2 * LAMP_GAIN;

/// Seconds of the opening (candles, shutters, logo, words).
const INTRO_S: f32 = 5.2;
/// A candle's slow breath, about -1..1: a flame on still air swells and
/// shrinks a little, once or twice a second, never a strobe.
pub(crate) fn candle_breath(t: f32, seed: f32) -> f32 {
    0.6 * (t * 4.1 + seed).sin()
        + 0.3 * (t * 7.3 + seed * 1.7).sin()
        + 0.1 * (t * 12.9 + seed * 2.9).sin()
}

const LOGO: &str = "img/title/logo.png";
const FLASH: &str = "img/title/flash.png";
const BLACK: &str = "img/title/black.png";

/// A menu plate's face, metres.
const PLATE_W: f32 = 1.22;
const PLATE_H: f32 = 0.3;

/// Exact critically damped spring step. An Euler step at 100 ms could
/// launch the selected plate out of the room on a slow frame.
fn glide(value: &mut f32, velocity: &mut f32, target: f32, stiffness: f32, dt: f32) {
    let w = stiffness.sqrt();
    let offset = *value - target;
    let k = *velocity + w * offset;
    let decay = (-w * dt).exp();
    *value = target + (offset + k * dt) * decay;
    *velocity = (*velocity - w * k * dt) * decay;
}

/// Where a plate sits on the band, `pop` metres out of it.
fn plate_seat(phi: f32, pop: f32) -> Place {
    let t = phi.to_radians();
    let r = BAND_R + 0.035 + pop;
    Place::new(t.sin() * r, BAND_H * 0.5, t.cos() * r).with_yaw_deg(phi)
}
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
    /// Every plate, the ends too, turns to the front (0.190 with the
    /// Settings plate: Continue and Quit could not be reached; 0.191 only
    /// brought them near).
    #[test]
    fn selected_plate_stays_attached_at_ten_frames_per_second() {
        let (mut value, mut velocity) = (0., 0.);
        for _ in 0..60 {
            glide(&mut value, &mut velocity, 0.09, 160., 0.1);
            assert!((0.0..=0.09001).contains(&value));
        }
        assert!((value - 0.09).abs() < 0.0001);
    }

    #[test]
    fn every_plate_comes_to_the_front() {
        use super::{band_turn, PLATE_STEP};
        for n in 1..=8 {
            for focus in 0..n {
                let off = (focus as f32 - (n as f32 - 1.0) * 0.5) * PLATE_STEP;
                let ends_at = off + band_turn(focus, n);
                assert!(
                    ends_at.abs() <= 1e-3,
                    "{n} plates, plate {focus} ends at {ends_at}"
                );
            }
        }
    }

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
