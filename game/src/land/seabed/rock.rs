//! A single closed skin. Walk along the outside, turn through the far
//! mouth and come back along the inside. The inner floor and the outer
//! shelf are both part of the collision mesh, even at the same (x, z).
use super::*;
use std::f32::consts::TAU;

const SIDES: usize = 24;
const LENGTHS: usize = 9;

fn fluted(x: f32, power: f32) -> f32 {
    x.signum() * x.abs().powf(power)
}

pub(super) fn channel(
    mesh: &mut Mesh,
    blocks: &mut Vec<Place>,
    bed: Place,
    rng: &mut Rng,
    salt: bool,
) -> EngineResult<()> {
    let pose = bed.to_matrix();
    let phase = rng.range([0., TAU]);
    let length = rng.range([4.3, 6.4]);
    let width = rng.range([5.1, 6.3]);
    let bend = rng.range([-0.65, 0.65]);
    let throat = rng.range([2.35, 3.1]);
    let lip = if salt {
        rgb(249, 224, 172)
    } else {
        rgb(113, 136, 120)
    };
    let wall = rgb(106, 129, 137);
    let mut rings = Vec::new();
    for inside in [false, true] {
        for j in 0..LENGTHS {
            let t = (2. * j as f32 / (LENGTHS - 1) as f32 - 1.) * if inside { -1. } else { 1. };
            let mut ring = Vec::new();
            for i in 0..SIDES {
                let a = TAU * i as f32 / SIDES as f32;
                let (s, c) = a.sin_cos();
                let fold = (phase + a * 5. + 2. * t).sin() + 0.5 * (phase - 4. * a + t).cos();
                let variation = rng.range([-0.10, 0.10]);
                let flare = t.powi(4);
                let (x, y, color) = if inside {
                    let x = fluted(c, 0.71) * (throat + 0.6 * flare + fold * 0.19 + variation);
                    let h = 2. + (0.18 * fold + variation) * s.max(0.);
                    let y = 2.52 + fluted(s, 0.72) * h + 0.09 * fold
                        - 0.18 * flare
                        - 0.76 * flare * (-s).max(0.).powi(3);
                    // A bleached sandy heel and thin bands of harder stone
                    // pick up the daylight reaching in from either end.
                    let light = if s < -0.65 {
                        0.85
                    } else {
                        let seam = (y * 5.3 + phase + 2.7 * t).cos().max(0.);
                        0.16 + flare * 0.41 + 0.34 * seam
                    };
                    (x + bend * (1. - t * t), y, wall.lerp(lip, light))
                } else {
                    // A broad shelf, scalloped shoulders and a buried foot.
                    let y = 1.9 + 4.35 * fluted(s, 0.68) + fold * 0.12 + variation;
                    let courses = (y * 3.1 + t + phase).sin();
                    let reach = width + fold * 0.33 + variation + courses * 0.37 - flare * 0.52;
                    let x = fluted(c, 0.59) * reach;
                    let light = (0.46 + 0.30 * s + 0.18 * courses).clamp(0., 1.);
                    (x, y, wall.lerp(lip, light))
                };
                let split = (3. * a + phase).sin() * 0.43 + (a * 7. - phase).sin() * 0.23;
                let overhang = if inside {
                    0.10 + split
                } else {
                    0.45 * s + 0.6 * split
                };
                let z = t * (length + overhang + variation * 1.6);
                let p = pose.transform_point3(Vec3::new(x, y, z));
                let id = mesh.add_point(p)?;
                mesh.set_point_color(id, color.lerp(wall, rng.range([0., 0.22])))?;
                ring.push(id);
            }
            rings.push(ring);
        }
    }
    for j in 0..rings.len() {
        let (a, b) = (&rings[j], &rings[(j + 1) % rings.len()]);
        for i in 0..SIDES {
            let k = (i + 1) % SIDES;
            mesh.add_quad(a[i], a[k], b[k], b[i])?;
        }
    }
    if salt {
        ledges(blocks, bed, rng, 46, [0.55, 1.35], |rng, i| {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let (s, c) = rng.range([-0.32, 1.02]).sin_cos();
            let z = rng.range([-0.92, 0.92]) * length;
            let x = fluted(c, 0.59) * (width - 0.25);
            // The roof stays an open crossing, the mouths an open door.
            (x > 3.9).then(|| {
                let out = Vec3::new(side, 0., rng.range([-0.3, 0.3])).normalize();
                (Vec3::new(side * x, 1.7 + 4.35 * fluted(s, 0.68), z), out)
            })
        });
    }
    // Horizontal seams break through the rounded arch at both mouths.
    // The broken lower lip is high enough for a full-height swimmer.
    for side in [-1., 1.] {
        let span = rng.range([3.62, 4.72]);
        let shift = rng.range([-0.92, 0.92]);
        let seam = side * (length - 1.28);
        let shade = lip.lerp(wall, 0.62);
        reef::turned(
            mesh,
            21,
            &[
                (0.66, 4.71, wall),
                (0.96, 4.98, shade),
                (1., 5.18, lip),
                (0.84, 5.31, shade),
                (0.91, 5.57, wall),
                (1.06, 5.78, lip),
                (0.95, 6.15, shade),
                (0.72, 6.35, lip),
            ],
            |p, a| {
                let crack = (a * 4. + side * phase).cos() + 0.43 * (a * 9. + phase).sin();
                let x = p.x * span * (1. + 0.10 * crack);
                let z = p.z * 3.16 * (1. + 0.15 * crack);
                pose.transform_point3(Vec3::new(
                    x + shift,
                    p.y + crack * 0.095 + 0.058 * x,
                    seam + z,
                ))
            },
        )?;
    }
    if salt {
        lining(blocks, bed, rng, length, |y, z| {
            let t = z / length;
            let s = ((y - 2.52) / 2.).clamp(-0.98, 0.98);
            let half = fluted((1. - fluted(s, 1. / 0.72).powi(2)).max(0.).sqrt(), 0.71);
            (half * (throat + 0.6 * t.powi(4)), bend * (1. - t * t))
        });
    }
    Ok(())
}

/// The beds of the tunnel's own rock: courses of jointed blocks along both
/// walls and slabs hanging from the roof, so the way through is broken
/// stone and no smooth pipe. `wall` gives the passage's half-width and
/// middle at a height and a length, metres. Nothing stands out further than
/// [`PROUD`], which leaves a swimmer the lane.
fn lining(
    out: &mut Vec<Place>,
    bed: Place,
    rng: &mut Rng,
    length: f32,
    wall: impl Fn(f32, f32) -> (f32, f32),
) {
    for side in [-1., 1.] {
        let mut y = rng.range([0.7, 0.95]);
        while y < 4.1 {
            let tall = rng.range([0.42, 0.72]);
            let mut z = -0.9 * length + rng.range([0., 0.6]);
            while z < 0.9 * length {
                let wide = rng.range([0.42, 0.95]);
                let at = z + wide;
                z += 2. * wide * 0.94;
                // A block fallen out here and there leaves its bed open.
                if rng.chance(0.24) {
                    continue;
                }
                let deep = rng.range([0.42, 0.6]);
                let (half, middle) = wall(y + 0.5 * tall, at);
                let x = middle + side * (half + deep - rng.range([0.06, PROUD]));
                let size = Vec3::new(wide, tall, deep);
                out.push(block(bed, rng, Vec3::new(x, y, at), Vec3::X * -side, size, 4.));
            }
            y += tall * 0.97;
        }
    }
    for i in 0..15 {
        let z = (i as f32 / 7. - 1.) * 0.88 * length + rng.range([-0.3, 0.3]);
        let (_, middle) = wall(2.52, z);
        let at = Vec3::new(middle + rng.range([-1.5, 1.5]), 4.52 - rng.range([0.05, PROUD]), z);
        let wide = rng.range([0.6, 1.15]);
        let size = Vec3::new(wide, 0.6, wide * rng.range([0.6, 0.9]));
        out.push(block(bed, rng, at, Vec3::X, size, 25.));
    }
}

/// How far a block of the [`lining`] may stand into the passage, metres.
const PROUD: f32 = 0.3;

/// One shared [`ledge`] model set at `at`, looking along `face`, in the
/// formation's own metres.
fn block(bed: Place, rng: &mut Rng, at: Vec3, face: Vec3, size: Vec3, askew: f32) -> Place {
    Place {
        position: bed.to_matrix().transform_point3(at),
        yaw_degrees: bed.yaw_degrees + flat::yaw_of(face) + rng.range([-askew, askew]),
        stretch: size / LEDGE_SIZE * bed.stretch,
        tint: rgb(150, 158, 148).lerp(rgb(250, 238, 208), rng.f32()),
        ..Place::default()
    }
}

/// Beds of broken limestone stand out of a formation's outer face, each a
/// flat-topped block with sharp joints: `at` says where a block's back lies
/// and which way the face looks there, in the formation's own metres. The
/// blocks are the stream's shared [`ledge`] models, not part of the skin.
fn ledges(
    out: &mut Vec<Place>,
    bed: Place,
    rng: &mut Rng,
    count: usize,
    half: [f32; 2],
    at: impl Fn(&mut Rng, usize) -> Option<(Vec3, Vec3)>,
) {
    for i in 0..count {
        let Some((back, face)) = at(rng, i) else {
            continue;
        };
        let wide = rng.range(half);
        let size = Vec3::new(wide, wide * rng.range([0.34, 0.62]), wide * rng.range([0.55, 0.85]));
        out.push(block(bed, rng, back, face, size, 9.));
    }
}

/// Half-width, rise and half-depth of a [`ledge`] at scale 1, metres.
pub(super) const LEDGE_SIZE: Vec3 = Vec3::new(1., 0.48, 0.7);

/// One block of a formation's broken beds.
pub(super) fn ledge(seed: u64) -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    let mut slab = crate::land::fracture::split(&mut Rng::new(seed), Vec3::ZERO, LEDGE_SIZE, Vec3::ZERO);
    slab.wash = crate::land::fracture::Wash::Plain(rgb(255, 255, 255));
    slab.draw(&mut mesh)?;
    mesh.set_surface_material(SurfaceMaterial::STONE.with_seed(seed as f32));
    Ok(mesh)
}

pub(super) const CAP_SHIFT: f32 = 0.44;

/// Low tables have a broken double lip and an undercut on one side.
/// An asymmetric stack keeps a readable top even in shallow water.
pub(super) fn shelf(
    mesh: &mut Mesh,
    blocks: &mut Vec<Place>,
    bed: Place,
    rng: &mut Rng,
    height: f32,
) -> EngineResult<()> {
    let phase = rng.range([0., TAU]);
    let spread = beds(blocks, bed, rng, height);
    table(mesh, bed, phase, spread, height)
}

/// The loose blocks round a table `height` metres tall; gives its half-width.
pub(super) fn beds(blocks: &mut Vec<Place>, bed: Place, rng: &mut Rng, height: f32) -> f32 {
    let turn = rng.range([0., TAU]);
    let spread = rng.range([1.7, 3.25]);
    ledges(blocks, bed, rng, 11, [0.45, 0.95], |rng, i| {
        let a = turn + i as f32 * 2.4;
        let out = Vec3::new(a.cos(), 0., a.sin());
        let up = rng.range([0.02, 0.62]);
        let at = out * spread * rng.range([0.6, 0.78]) * Vec3::new(1., 0., 0.73);
        Some((at + Vec3::new(CAP_SHIFT * up, height * up, 0.), out))
    });
    spread
}

/// How deep a table's foot is sunk (m).
pub(super) const FOOT_M: f32 = 2.6;

/// The table itself, `spread` metres from its middle to its edge.
pub(super) fn table(mesh: &mut Mesh, bed: Place, phase: f32, spread: f32, height: f32) -> EngineResult<()> {
    let pose = bed.to_matrix();
    let shift = CAP_SHIFT * spread / 2.4;
    let dark = rgb(88, 110, 117);
    let mid = rgb(169, 178, 155);
    let pale = rgb(242, 217, 168);
    reef::turned(
        mesh,
        15,
        &[
            (0.89, -FOOT_M, dark),
            (0.85, 0.12, mid),
            (0.97, 0.29, pale),
            (0.94, 0.4, mid),
            (0.61, 0.47, dark),
            (0.68, 0.71, mid),
            (1.04, 0.83, mid),
            (1.01, 0.94, pale),
            (0.68, 1., mid),
        ],
        |p, a| {
            let wave = (3. * a + phase).cos() + (5. * a - phase).sin() * 0.49;
            let r = spread * (1. + wave * 0.13);
            let y = if p.y < 0. {
                p.y
            } else {
                height * (p.y + 0.034 * wave)
            };
            pose.transform_point3(Vec3::new(r * p.x + shift * p.y.max(0.), y, r * p.z * 0.73))
        },
    )
}

/// A seaward run of fallen limestone. Large flakes shelter the plants,
/// with a tail of small broken pieces fading into the sand. Instanced,
/// like the plants, so no additional collision blocks a swimmer.
pub(super) fn talus(seed: u64) -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    let mut rng = Rng::new(seed);
    for i in 0..10 {
        let t = i as f32 / 9.;
        let r = 0.41 * (1. - 0.83 * t) * rng.range([0.71, 1.15]);
        let x = t * 1.54 - 0.48 + rng.range([-0.15, 0.15]);
        let z = rng.range([-0.42, 0.42]);
        let size = Vec3::new(r, r * rng.range([0.68, 1.12]) + 0.18, r * 0.73);
        let mut slab = crate::land::fracture::split(
            &mut rng,
            Vec3::new(x, -0.22, z),
            size,
            Vec3::X * r * 0.21,
        );
        slab.wash = crate::land::fracture::Wash::Plain(rgb(110, 108, 89).lerp(rgb(233, 203, 148), rng.f32()));
        slab.draw(&mut mesh)?;
    }
    mesh.set_surface_material(SurfaceMaterial::STONE.with_seed(seed as f32));
    Ok(mesh)
}
