//! The fire itself on a dungeon's torches, braziers and hearths: flames as a
//! small volume marched in the shader, and a heap of broken coals under them.
//! One material for every fire; its colour is the mesh's own, so it always
//! follows the light the fire gives (`Lights` in the looks file). Nothing here
//! is simulated: a fire nobody sees costs nothing.
use super::{glow, FireLight};
use engine::prelude::*;
use solvane_areas::noise::Rng;

/// One fire to draw: where its foot is, its size and its colour.
pub(super) struct Blaze {
    pub foot: Vec3,
    pub radius_m: f32,
    pub height_m: f32,
    pub color: [u8; 3],
}

impl Blaze {
    /// The flame on a torch's head.
    pub fn torch(head: Vec3, scale: f32, light: &FireLight) -> Self {
        Self {
            foot: head - Vec3::Y * 0.09 * scale,
            radius_m: 0.13 * scale,
            height_m: 0.52 * scale,
            color: light.color,
        }
    }

    /// The fire over a bowl or ring of coals `radius_m` wide.
    pub fn over_coals(coals: Vec3, radius_m: f32, light: &FireLight) -> Self {
        Self {
            foot: coals - Vec3::Y * 0.02,
            radius_m: radius_m * 0.92,
            height_m: 0.35 + radius_m * 1.7,
            color: light.color,
        }
    }

    /// The hull its flames are marched in. The shader reads the fire's size
    /// from the uv, and where it stands from the hull's own origin, so the
    /// hull is placed unturned and unscaled.
    pub fn hull(&self) -> EngineResult<(Mesh, Place)> {
        const SIDES: usize = 8;
        // Wide enough for the tongues to sway inside it.
        let r = self.radius_m * REACH / (std::f32::consts::PI / SIDES as f32).cos();
        let [red, green, blue] = self.color;
        let mut m = Mesh::new();
        let mut ring = |y: f32| -> EngineResult<Vec<PointId>> {
            (0..SIDES)
                .map(|k| {
                    let a = k as f32 / SIDES as f32 * std::f32::consts::TAU;
                    let p = m.add_point((a.sin() * r, y, a.cos() * r))?;
                    m.set_point_color(p, rgb(red, green, blue))?;
                    m.set_point_uv(p, [self.radius_m, self.height_m])?;
                    Ok(p)
                })
                .collect()
        };
        let (foot, head) = (ring(0.0)?, ring(self.height_m)?);
        for k in 0..SIDES {
            let n = (k + 1) % SIDES;
            m.add_quad(foot[k], foot[n], head[n], head[k])?;
        }
        for k in 1..SIDES - 1 {
            m.add_triangle(head[0], head[k], head[k + 1])?;
            m.add_triangle(foot[0], foot[k + 1], foot[k])?;
        }
        Ok((m, Place::new(self.foot.x, self.foot.y, self.foot.z)))
    }
}

/// How far a flame may sway, in its own radii (`REACH` in the shader).
const REACH: f32 = 1.45;

/// A heap of broken coals filling a circle of `radius_m`: near-black lumps
/// round the rim, glowing ones between and under them.
pub(super) fn coals(radius_m: f32, light: &FireLight, seed: u64) -> EngineResult<Mesh> {
    let mut rng = Rng::new(seed ^ 0xc0a1);
    let mut m = Mesh::new();
    let hot = |share: f32| {
        // (Coals burn redder than their flames, and cool to black.)
        let part = |c: u8, k: f32| ((c as f32) * k * share + 9.0 * (1.0 - share)) as u8;
        let [r, g, b] = light.color;
        rgb(part(r, 1.0), part(g, 0.4), part(b, 0.16))
    };
    let lumps = 72;
    for k in 0..lumps {
        // Sunflower spread: even, and never in rings.
        let out = ((k as f32 + 0.5) / lumps as f32).sqrt();
        let a = k as f32 * 2.399_963 + rng.range([-0.2, 0.2]);
        let size = radius_m * rng.range([0.065, 0.13]);
        let heap = (1.0 - out * out) * radius_m * 0.28;
        let at = Vec3::new(
            a.cos() * out * radius_m * 0.9,
            heap + size * rng.range([-0.2, 0.25]),
            a.sin() * out * radius_m * 0.9,
        );
        let share = (1.0 - out * 0.75 - rng.range([0.0, 0.85])).clamp(0.0, 1.0);
        lump(
            &mut m,
            at,
            Vec3::new(1.0, 0.75, 0.9) * size,
            &mut rng,
            hot(share),
        )?;
    }
    // (Rough: near-black coal under its own flame must not shine grey.)
    m.set_surface_material(SurfaceMaterial {
        roughness: 1.0,
        ..glow(2.0)
    });
    Ok(m)
}

/// A hearth on the bare floor: broken stones set round the coals.
pub(super) fn hearth_ring(radius_m: f32, seed: u64) -> EngineResult<Mesh> {
    let mut rng = Rng::new(seed ^ 0x57e4);
    let mut m = Mesh::new();
    let mut a = rng.range([0.0, 0.4]);
    let end = a + std::f32::consts::TAU;
    while a < end - 0.2 {
        let long = rng.range([0.12, 0.2]);
        let step = (long * 1.75) / radius_m;
        let mid = a + step * 0.5;
        let high = rng.range([0.09, 0.15]);
        let shade = rng.range([58.0, 92.0]);
        let sooty = rgb(shade as u8, (shade * 0.94) as u8, (shade * 0.87) as u8);
        let out = radius_m + rng.range([-0.03, 0.05]);
        let at = Vec3::new(mid.cos() * out, high * 0.55, mid.sin() * out);
        lump(
            &mut m,
            at,
            Vec3::new(long, high, long * 0.85),
            &mut rng,
            sooty,
        )?;
        a += step;
    }
    Ok(m)
}

/// A broken piece: a box with every corner knocked out of true, turned at
/// random, each face flat (rock breaks in planes).
fn lump(m: &mut Mesh, at: Vec3, half: Vec3, rng: &mut Rng, color: Color) -> EngineResult<()> {
    let turn = Quat::from_euler(
        engine::glam::EulerRot::YXZ,
        rng.range([0.0, std::f32::consts::TAU]),
        rng.range([-0.35, 0.35]),
        rng.range([-0.35, 0.35]),
    );
    let corner: Vec<Vec3> = (0..8)
        .map(|i| {
            let sign = |bit: i32| if i & bit == 0 { -1.0 } else { 1.0 };
            let c = Vec3::new(sign(1), sign(2), sign(4))
                * half
                * Vec3::new(
                    rng.range([0.55, 1.0]),
                    rng.range([0.6, 1.0]),
                    rng.range([0.55, 1.0]),
                );
            at + turn * c
        })
        .collect();
    // Each side as two flat triangles: a knocked corner bends no face.
    for [a, b, c, d] in [
        [0, 4, 6, 2],
        [1, 3, 7, 5],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 2, 3, 1],
        [4, 5, 7, 6],
    ] {
        for [p, q, r] in [[a, b, c], [a, c, d]] {
            let mut point = |k: usize| -> EngineResult<PointId> {
                let id = m.add_point(corner[k])?;
                m.set_point_color(id, color)?;
                Ok(id)
            };
            let (p, q, r) = (point(p)?, point(q)?, point(r)?);
            m.add_triangle(p, q, r)?;
        }
    }
    Ok(())
}

/// The one material of every dungeon fire.
pub(crate) fn material() -> CustomMaterial {
    CustomMaterial::new("dungeon_fire", FLAMES_WGSL).see_through()
}

const FLAMES_WGSL: &str = r#"
fn fire_hash(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}
fn fire_noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2<f32>(0.0, 1.0);
    return mix(mix(mix(fire_hash(i), fire_hash(i + e.yxx), u.x),
                   mix(fire_hash(i + e.xyx), fire_hash(i + e.yyx), u.x), u.y),
               mix(mix(fire_hash(i + e.xxy), fire_hash(i + e.yxy), u.x),
                   mix(fire_hash(i + e.xyy), fire_hash(i + e.yyy), u.x), u.y), u.z);
}
// How deep inside the flames a point is (below 0: outside). q in fire radii,
// h its height as a share of the fire's.
fn fire_depth(q: vec3<f32>, h: f32, t: f32, seed: vec3<f32>) -> f32 {
    let sway = vec2<f32>(fire_noise(vec3<f32>(h * 1.6 - t * 1.7, seed.x, 3.0)),
                         fire_noise(vec3<f32>(h * 1.6 - t * 1.5, seed.z, 9.0))) - 0.5;
    let p = q.xz + sway * 1.3 * h;
    // Tongues: noise that climbs, stretched along the flame.
    let up = vec3<f32>(p.x * 1.5, q.y * 0.75 - t * 2.9, p.y * 1.5) + seed;
    let n = fire_noise(up) * 0.5 + fire_noise(up * 2.3 + 17.0) * 0.32
        + fire_noise(up * 5.1 + 5.0) * 0.18;
    let wide = (0.62 + 0.38 * smoothstep(0.0, 0.16, h)) * pow(max(1.0 - h, 0.0), 0.7);
    return wide - length(p) - (n - 0.34) * (0.7 + 2.0 * h);
}
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let radius = m.uv.x;
    let tall = m.uv.y / radius;
    let hue = base.color.rgb;
    let ray = -m.view_dir;
    let seed = fract((m.world_pos - m.object_pos) * vec3<f32>(0.37, 0.53, 0.71)) * 40.0;
    // From where the ray meets the hull to where it leaves it.
    let start = m.object_pos / radius;
    let flat_len = max(dot(ray.xz, ray.xz), 1.0e-4);
    let b = dot(start.xz, ray.xz);
    let c = dot(start.xz, start.xz) - 1.45 * 1.45;
    let out_side = (-b + sqrt(max(b * b - flat_len * c, 0.0))) / flat_len;
    let out_cap = select((-start.y) / min(ray.y, -1.0e-4), (tall - start.y) / max(ray.y, 1.0e-4), ray.y > 0.0);
    let far = clamp(min(out_side, out_cap), 0.0, 6.0);
    let steps = 14;
    let dt = far / f32(steps);
    var light = vec3<f32>(0.0);
    var clear = 1.0;
    // A warm fire goes from red tongues to a yellow heart, a cold one pales.
    let cold = smoothstep(0.0, 0.25, hue.b - hue.r);
    let core = mix(hue, mix(vec3<f32>(1.0, 0.72, 0.3), vec3<f32>(0.9, 0.97, 1.0), cold), 0.6);
    let edge = hue * mix(vec3<f32>(1.0, 0.45, 0.12), vec3<f32>(0.6), cold);
    for (var i = 0; i < steps; i++) {
        let q = start + ray * dt * (f32(i) + 0.5);
        let h = clamp(q.y / tall, 0.0, 1.0);
        let d = fire_depth(q, h, m.time, seed);
        if d > 0.0 {
            // Thin at its skin, so the edge of a tongue is a veil and no cut.
            let hot = clamp(d * 1.9, 0.0, 1.0) * (1.0 - 0.45 * h);
            let a = 1.0 - exp(-(0.5 * smoothstep(0.0, 0.1, d) + 3.0 * hot) * dt * 1.6);
            light += clear * a * mix(edge * 1.4, core * 3.4, hot * hot);
            clear *= 1.0 - a;
        }
    }
    let alpha = 1.0 - clear;
    o.color = vec4<f32>(vec3<f32>(0.0), alpha * 0.55);
    o.roughness = 1.0;
    o.metallic = 0.0;
    o.emission = light;
    return o;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    const LIGHT: FireLight = FireLight {
        color: [255, 160, 80],
        strength: 1.0,
        reach_m: 5.0,
    };

    #[test]
    fn coals_and_hearths_are_closed_heaps_that_fit_their_bowl() {
        for seed in 0..4 {
            for m in [coals(0.3, &LIGHT, seed), hearth_ring(0.6, seed)] {
                let m = m.unwrap();
                let (lo, hi) = m.bounds().unwrap();
                assert!(lo.y > -0.2 && hi.y < 0.4, "{lo} {hi}");
                assert!(hi.x - lo.x > 0.4 && hi.x - lo.x < 1.7, "{lo} {hi}");
            }
        }
    }

    #[test]
    fn a_fires_hull_carries_its_size_and_stands_at_its_foot() {
        let b = Blaze::torch(Vec3::new(4.0, 2.0, 1.0), 1.0, &LIGHT);
        let (hull, place) = b.hull().unwrap();
        assert!(place.position.y < 2.0);
        let (lo, hi) = hull.bounds().unwrap();
        assert!(lo.y.abs() < 1e-4 && (hi.y - b.height_m).abs() < 1e-4);
        assert!(hi.x >= b.radius_m * REACH);
    }
}
