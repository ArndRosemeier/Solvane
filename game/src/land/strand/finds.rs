//! The finds of a tide line, each built round the point where it lies, with
//! its length along x. What touches the ground goes a little under it.
use super::super::textures_dir;
use engine::prelude::*;
use solvane_areas::noise::Rng;
use std::{f32::consts::TAU, sync::OnceLock};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;

/// A hulk's keel and half its width, m.
pub(super) const KEEL: f32 = 7.4;
pub(super) const BEAM: f32 = 1.75;

type Layer = OnceLock<Result<TextureLayer, String>>;

fn layer(cell: &'static Layer, set: &str, tile_m: f32) -> EngineResult<&'static TextureLayer> {
    cell.get_or_init(|| {
        crate::material_assets::layer(textures_dir().join(set), tile_m).map_err(|e| e.to_string())
    })
    .as_ref()
    .map_err(|e| EngineError::InvalidValue(format!("strand texture {set}: {e}")))
}

/// Wood without its bark, cracked and flaking, the grain along it. (The set
/// was made for old bones; bleached wood is the same to the eye.)
fn wooden(m: &mut Mesh) -> EngineResult<()> {
    static BLEACHED: Layer = OnceLock::new();
    m.set_surface_material(SurfaceMaterial::WOOD.with_variation(47., 2.));
    layer(&BLEACHED, "old_bone", 0.9)?.apply_uv(m)
}

fn dot(m: &mut Mesh, p: Vec3, dye: Color, uv: [f32; 2]) -> EngineResult<PointId> {
    let id = m.add_point(p)?;
    m.set_point_color(id, dye)?;
    m.set_point_uv(id, uv)?;
    Ok(id)
}

fn shade(c: Color, k: f32) -> Color {
    c.lerp(rgb(0, 0, 0), (1. - k).clamp(0., 1.))
        .lerp(rgb(255, 255, 255), (k - 1.).clamp(0., 1.))
}

/// A limb of wood through `path` (middle and radius), `sides` round, its
/// radius broken by `flute` (angle, metres along). Both ends are splintered.
fn limb(
    m: &mut Mesh,
    path: &[(Vec3, f32)],
    sides: usize,
    dye: impl Fn(f32, f32) -> Color,
    flute: impl Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let n = path.len();
    let axis =
        |i: usize| (path[(i + 1).min(n - 1)].0 - path[i.saturating_sub(1)].0).normalize_or(X);
    let mut side = axis(0).any_orthonormal_vector();
    let (mut gone, mut last) = (0., Vec::new());
    for (i, &(mid, r)) in path.iter().enumerate() {
        if i > 0 {
            gone += mid.distance(path[i - 1].0);
        }
        let along = axis(i);
        side = (side - along * side.dot(along)).normalize_or(along.any_orthonormal_vector());
        let up = along.cross(side);
        let mut ring = Vec::with_capacity(sides + 1);
        for k in 0..=sides {
            let a = TAU * (k % sides) as f32 / sides as f32;
            let out = side * a.cos() + up * a.sin();
            let broken = flute(a, gone);
            // Splinters: the ends run out at different lengths.
            let end = if i == 0 {
                -1.
            } else if i + 1 == n {
                1.
            } else {
                0.
            };
            let p = mid + out * r * broken + along * end * r * 1.6 * (broken - 0.75);
            ring.push(dot(
                m,
                p,
                dye(a, gone),
                [r * TAU * k as f32 / sides as f32, gone],
            )?);
        }
        if i > 0 {
            for k in 0..sides {
                m.add_quad(last[k], last[k + 1], ring[k + 1], ring[k])?;
            }
        }
        if i == 0 || i + 1 == n {
            let heart = dot(
                m,
                mid - along * if i == 0 { -0.4 * r } else { 0.4 * r },
                shade(dye(0., gone), 0.55),
                [0., gone],
            )?;
            for k in 0..sides {
                if i == 0 {
                    m.add_triangle(heart, ring[k + 1], ring[k])?;
                } else {
                    m.add_triangle(heart, ring[k], ring[k + 1])?;
                }
            }
        }
        last = ring;
    }
    Ok(())
}

/// Wood that lay in salt and sun: silver, darker in its cracks.
fn silver(rng: &mut Rng) -> impl Fn(f32, f32) -> Color {
    let base = rgb(255, 246, 230).lerp(rgb(206, 188, 164), rng.range([0., 1.]));
    let turn = rng.range([0., TAU]);
    move |a, along| {
        let streak =
            ((a * 3. + turn).sin() * 0.6 + (a * 7. - turn + along * 0.8).sin() * 0.4) * 0.5 + 0.5;
        shade(base, 0.7 + 0.36 * streak)
    }
}

/// Weed as the tide drops it: ribbons lying over each other along a low
/// heap, with their air bladders. Far off only the heap is left.
pub(super) fn weed(k: u64, near: bool) -> EngineResult<Mesh> {
    let mut rng = Rng::new(0x3EED + k);
    let mut m = Mesh::new();
    let dyes = [
        rgb(128, 96, 62),
        rgb(156, 120, 76),
        rgb(98, 80, 58),
        rgb(164, 104, 72),
        rgb(116, 108, 68),
        rgb(206, 178, 134),
    ];
    let phase = rng.range([0., TAU]);
    // How high the heap stands: ragged along its length, nothing at its rim.
    let heap = move |x: f32, z: f32| {
        let off = 0.1 * (x * 4.1 + phase).sin();
        let wide = 0.3 + 0.13 * (x * 5.7 + phase * 2.).sin();
        let body = 1. - (x / 0.86).powi(2) - ((z - off) / wide).powi(2);
        // Close by the ribbons lie over its hollows. Far off the heap is all
        // there is: whole in the middle, torn all round.
        let torn = if near {
            0.6 + 0.75 * (x * 9. + z * 13. + phase).sin()
        } else {
            0.8 + 0.25 * (x * 9. + z * 13. + phase).sin()
        };
        let rim = if near {
            0.
        } else {
            0.34 * (x * 23. + phase).sin() * (z * 19. - x * 7. + phase).cos()
        };
        0.062 * (body + rim).max(-0.7) * torn
    };
    let (nx, nz) = (18, 9);
    let mut ids = vec![];
    for j in 0..=nz {
        for i in 0..=nx {
            let (x, z) = (
                (i as f32 / nx as f32 - 0.5) * 1.9,
                (j as f32 / nz as f32 - 0.5) * 1.06,
            );
            let dye = shade(
                dyes[(i * 7 + j * 3 + k as usize) % 4],
                if near {
                    0.6
                } else {
                    [1.1, 0.8, 0.95][(i * 5 + j * 11) % 3]
                },
            );
            ids.push(dot(
                &mut m,
                Vec3::new(x, heap(x, z) - 0.012, z),
                dye,
                [x, z],
            )?);
        }
    }
    for j in 0..nz {
        for i in 0..nx {
            let q = j * (nx + 1) + i;
            m.add_quad(ids[q], ids[q + nx + 1], ids[q + nx + 2], ids[q + 1])?;
        }
    }
    for i in 0..if near { 86 } else { 26 } {
        let (x, z) = (
            rng.range([-0.85, 0.85]),
            rng.range([-0.24, 0.24]) + 0.22 * rng.range([-1., 1.]),
        );
        let dye = shade(
            dyes[if i % 9 == 0 { 5 } else { i % 5 }],
            rng.range([0.75, 1.1]),
        );
        ribbon(
            &mut m,
            &mut rng,
            Vec2::new(x, z),
            dye,
            if near { 1. } else { 2.1 },
            &heap,
        )?;
    }
    weed_cloth(&mut m)?;
    Ok(m)
}

/// The leathery surface of weed out of the water.
pub(crate) fn weed_cloth(m: &mut Mesh) -> EngineResult<()> {
    static BLADE: Layer = OnceLock::new();
    layer(&BLADE, "kelp_blade", 0.34)?.apply_triplanar(m)?;
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.74,
        ..SurfaceMaterial::DEFAULT.with_variation(23., 6.)
    });
    Ok(())
}

/// A blade that hangs: a strip along `path`, seen from both sides, blunt at
/// its end and a little frilled.
pub(crate) fn blade(
    m: &mut Mesh,
    path: &[Vec3],
    wide: f32,
    side: Vec3,
    dye: Color,
) -> EngineResult<()> {
    let last = path.len() - 1;
    for turned in [1., -1.] {
        let mut old: Option<[PointId; 2]> = None;
        for (i, &p) in path.iter().enumerate() {
            let t = i as f32 / last as f32;
            let half = side
                * turned
                * wide
                * (1. - 0.6 * t.powi(3))
                * (0.85 + 0.3 * (t * 9. + p.x * 31.).sin());
            let tone = shade(dye, 1.05 - 0.3 * t);
            let row = [
                dot(m, p - half, tone, [0.; 2])?,
                dot(m, p + half, tone, [0.; 2])?,
            ];
            if let Some(o) = old {
                m.add_quad(o[0], row[0], row[1], o[1])?;
            }
            old = Some(row);
        }
    }
    Ok(())
}

/// One blade: a shallow roof in section, wandering, folded over the others.
fn ribbon(
    m: &mut Mesh,
    rng: &mut Rng,
    root: Vec2,
    dye: Color,
    broad: f32,
    heap: &impl Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    const STEPS: usize = 5;
    let long = rng.range([0.18, 0.5]);
    let wide = rng.range([0.014, 0.042]) * broad;
    let mut a = rng.range([-1.1, 1.1]) + if rng.chance(0.5) { TAU * 0.5 } else { 0. };
    let bend = rng.range([-0.55, 0.55]);
    let lift = rng.range([0.004, 0.022]);
    let wave = rng.range([0., TAU]);
    let mut p = root;
    let mut last: Option<[PointId; 3]> = None;
    for i in 0..=STEPS {
        let t = i as f32 / STEPS as f32;
        let dir = Vec2::from_angle(a);
        let side = dir.perp();
        // Broad and frilled, blunt at the tip.
        let taper = wide * (1. - 0.5 * t.powi(3)) * (0.8 + 0.3 * (t * 17. + wave).sin());
        let y = heap(p.x, p.y).max(0.)
            + lift * (0.5 + 0.8 * (t * 7. + wave).sin().abs()) * (1. - 0.6 * t);
        let at = |s: f32, drop: f32| Vec3::new(p.x + side.x * s, y - drop, p.y + side.y * s);
        let row = [
            dot(m, at(taper, 0.3 * taper + 0.003), shade(dye, 0.8), [0.; 2])?,
            dot(m, at(0., 0.), dye, [0.; 2])?,
            dot(m, at(-taper, 0.3 * taper + 0.003), shade(dye, 0.9), [0.; 2])?,
        ];
        if let Some(old) = last {
            // Wound to face the sky.
            m.add_quad(old[0], row[0], row[1], old[1])?;
            m.add_quad(old[1], row[1], row[2], old[2])?;
        }
        if i > 0 && rng.chance(0.16) {
            pebble(
                m,
                at(0., -0.004),
                Vec3::new(0.016, 0.011, 0.011),
                a,
                5,
                shade(dye, 1.12),
            )?;
        }
        last = Some(row);
        p += dir * long / STEPS as f32;
        a += bend + rng.range([-0.3, 0.3]);
    }
    Ok(())
}

/// A stone worn round by the sea, lying on its flat side: `half` its size.
fn pebble(
    m: &mut Mesh,
    at: Vec3,
    half: Vec3,
    turn: f32,
    sides: usize,
    dye: Color,
) -> EngineResult<()> {
    let q = Quat::from_rotation_y(turn);
    let ring = |m: &mut Mesh, y: f32, r: f32, k: f32| -> EngineResult<Vec<PointId>> {
        (0..sides)
            .map(|i| {
                let a = TAU * i as f32 / sides as f32;
                let odd = 1. + 0.12 * (a * 2. + turn * 5.).sin();
                let p = at + q * (Vec3::new(a.cos() * r * odd, y, -a.sin() * r * odd) * half);
                dot(m, p, shade(dye, k), [0.; 2])
            })
            .collect()
    };
    let low = ring(m, -0.25, 0.93, 0.75)?;
    let high = ring(m, 0.62, 0.72, 1.)?;
    let top = dot(m, at + Y * half.y, shade(dye, 1.06), [0.; 2])?;
    for i in 0..sides {
        let j = (i + 1) % sides;
        m.add_quad(low[i], low[j], high[j], high[i])?;
        m.add_triangle(high[i], high[j], top)?;
    }
    Ok(())
}

/// A scallop or a cockle, hollow side down: ribs from the hinge to the rim.
fn scallop(
    m: &mut Mesh,
    at: Vec3,
    turn: f32,
    size: f32,
    dye: Color,
    tilt: f32,
) -> EngineResult<()> {
    const RIBS: usize = 8;
    let q = Quat::from_rotation_y(turn) * Quat::from_rotation_x(tilt);
    let hinge = dot(
        m,
        at + q * Vec3::new(0., 0.16, -0.46) * size,
        shade(dye, 0.78),
        [0.; 2],
    )?;
    let mut rows = vec![];
    for (reach, y, tone) in [(0.5, 0.34, 1.04), (0.88, 0.2, 0.88), (1.02, -0.06, 1.1)] {
        let mut row = vec![];
        for i in 0..=RIBS {
            let a = (i as f32 / RIBS as f32 - 0.5) * 2.5;
            let ridge = if i % 2 == 0 { 1. } else { 0.9 };
            let p = Vec3::new(
                a.sin() * reach * 0.62,
                y * ridge * (1. - 0.25 * a.abs()),
                a.cos() * reach - 0.46,
            );
            row.push(dot(
                m,
                at + q * p * size,
                shade(dye, tone * ridge),
                [0.; 2],
            )?);
        }
        rows.push(row);
    }
    for i in 0..RIBS {
        m.add_triangle(hinge, rows[0][i], rows[0][i + 1])?;
        for r in 0..2 {
            m.add_quad(
                rows[r][i],
                rows[r + 1][i],
                rows[r + 1][i + 1],
                rows[r][i + 1],
            )?;
        }
    }
    Ok(())
}

/// A whelk lying on its side.
fn whelk(m: &mut Mesh, at: Vec3, turn: f32, size: f32, dye: Color) -> EngineResult<()> {
    let q = Quat::from_rotation_y(turn);
    let turns = [
        (0.5, 0.1),
        (0.3, 0.32),
        (0.16, 0.24),
        (0.02, 0.32),
        (-0.1, 0.17),
        (-0.24, 0.2),
        (-0.36, 0.09),
        (-0.52, 0.02),
    ];
    let path = turns.map(|(x, r)| {
        (
            at + q * Vec3::new(x, 0.2, 0.04 * (x * 30.).sin()) * size,
            r * size,
        )
    });
    limb(
        m,
        &path,
        7,
        |a, along| shade(dye, 0.86 + 0.2 * (a * 2. + along * 90.).sin().abs()),
        |_, _| 1.,
    )
}

fn shell_dye(k: u64) -> Color {
    [
        rgb(240, 232, 214),
        rgb(232, 206, 182),
        rgb(222, 178, 150),
        rgb(204, 150, 132),
        rgb(214, 196, 158),
        rgb(74, 80, 104),
    ][(k % 6) as usize]
}

/// A handful of shells and a few pebbles, within a step of each other.
pub(super) fn shells(k: u64) -> EngineResult<Mesh> {
    let mut rng = Rng::new(0x5E11 + k);
    let mut m = Mesh::new();
    for i in 0..24 {
        // Closer together in the middle.
        let out = 0.95 * rng.range([0.03, 1.]) * rng.range([0.4, 1.]);
        let a = rng.range([0., TAU]);
        let at = Vec3::new(out * a.cos(), 0., out * a.sin());
        let (turn, size) = (rng.range([0., TAU]), rng.range([0.032, 0.066]));
        let dye = shade(shell_dye(rng.next_u64()), rng.range([0.88, 1.06]));
        match i % 6 {
            0 | 1 | 3 => scallop(&mut m, at, turn, size, dye, rng.range([-0.3, 0.3]))?,
            2 => whelk(&mut m, at, turn, size * 1.25, dye)?,
            _ => {
                let r = rng.range([0.016, 0.042]);
                pebble(
                    &mut m,
                    at,
                    Vec3::new(r * 1.3, r * 0.6, r),
                    turn,
                    7,
                    stone(&mut rng),
                )?;
            }
        }
    }
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.5,
        ..SurfaceMaterial::DEFAULT.with_variation(61., 16.)
    });
    Ok(m)
}

fn stone(rng: &mut Rng) -> Color {
    let dyes = [
        rgb(136, 132, 124),
        rgb(98, 98, 100),
        rgb(162, 144, 118),
        rgb(122, 98, 82),
        rgb(188, 180, 166),
        rgb(84, 92, 92),
    ];
    shade(dyes[(rng.next_u64() % 6) as usize], rng.range([0.8, 1.05]))
}

/// A patch of shingle: flat stones, the big ones first, the small between.
pub(super) fn shingle(k: u64) -> EngineResult<Mesh> {
    let mut rng = Rng::new(0x5706 + k);
    let mut m = Mesh::new();
    for i in 0..46 {
        let big = 1. - i as f32 / 46.;
        let r = 0.017 + 0.043 * big * big * rng.range([0.6, 1.]);
        let (out, a) = (rng.range([0., 1.]).sqrt(), rng.range([0., TAU]));
        let at = Vec3::new(0.85 * out * a.cos(), 0., 0.6 * out * a.sin());
        let half = Vec3::new(r * rng.range([1.1, 1.6]), r * rng.range([0.4, 0.7]), r);
        let dye = stone(&mut rng);
        pebble(&mut m, at, half, rng.range([0., TAU]), 7, dye)?;
    }
    m.smooth_normals(48.);
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.7,
        ..SurfaceMaterial::STONE.with_seed(83.)
    });
    Ok(m)
}

/// A bent stick from `from`, lying on the sand, thinner to its tip.
fn twig(
    m: &mut Mesh,
    rng: &mut Rng,
    from: Vec3,
    turn: f32,
    long: f32,
    r: f32,
    sides: usize,
) -> EngineResult<()> {
    let dir = Vec3::new(turn.cos(), 0., turn.sin());
    let side = Vec3::new(-dir.z, 0., dir.x);
    let (bend, kink) = (rng.range([-0.16, 0.16]), rng.range([-0.05, 0.05]));
    let path: [(Vec3, f32); 5] = std::array::from_fn(|i| {
        let t = i as f32 / 4.;
        let sway = side * long * (bend * t * t + kink * (t * 9.).sin());
        (
            from + dir * long * t + sway + Y * r * (0.4 + 0.9 * (t * 3.1).sin()),
            r * (1. - 0.55 * t),
        )
    });
    let dye = silver(rng);
    limb(m, &path, sides, dye, |a, _| 1. + 0.14 * (a * 3.).sin())
}

/// Sticks and a branch, washed bare.
pub(super) fn sticks(k: u64) -> EngineResult<Mesh> {
    let mut rng = Rng::new(0x571C + k);
    let mut m = Mesh::new();
    for i in 0..6 {
        let from = Vec3::new(
            rng.range([-0.7, 0.2]),
            0.01 * i as f32,
            rng.range([-0.4, 0.4]),
        );
        let (turn, long, r) = (
            rng.range([-0.8, 0.8]),
            rng.range([0.3, 1.1]),
            rng.range([0.009, 0.026]),
        );
        twig(&mut m, &mut rng, from, turn, long, r, 5)?;
        if r > 0.017 {
            let fork = from + Vec3::new(turn.cos(), 0.02, turn.sin()) * long * 0.45;
            let way = turn + rng.range([0.5, 0.9]) * if i % 2 == 0 { 1. } else { -1. };
            twig(&mut m, &mut rng, fork, way, long * 0.45, r * 0.6, 5)?;
        }
    }
    wooden(&mut m)?;
    Ok(m)
}

/// A trunk the sea stripped and the sun bleached: root stubs at one end,
/// broken limbs, deep cracks along the grain.
pub(super) fn driftwood(k: u64) -> EngineResult<Mesh> {
    let mut rng = Rng::new(0xD21F + k * 7);
    let mut m = Mesh::new();
    let long = [3.4, 2.3, 4.1, 2.8][k as usize % 4];
    let r = [0.19, 0.15, 0.23, 0.17][k as usize % 4];
    let (bend, twist) = (rng.range([-0.3, 0.3]), rng.range([0.15, 0.5]));
    let phase = rng.range([0., TAU]);
    let mid = |t: f32| {
        Vec3::new(
            (t - 0.5) * long,
            r * (0.72 + 0.35 * (t * 5. + phase).sin()),
            bend * (t * 3.).sin(),
        )
    };
    const RINGS: usize = 11;
    let path: Vec<_> = (0..RINGS)
        .map(|i| {
            let t = i as f32 / (RINGS - 1) as f32;
            let root = 0.75 * (1. - t * 5.).max(0.).powi(2);
            (
                mid(t),
                r * (1. + root - 0.42 * t + 0.06 * (t * 23. + phase).sin()),
            )
        })
        .collect();
    let cracked = move |a: f32, along: f32| {
        let a = a + along * twist;
        let crack = (a * 4. + phase).sin().max(0.).powi(6);
        1. + 0.09 * (a * 2.).sin() + 0.06 * (a * 7. + along * 2.).sin() - 0.24 * crack
    };
    let bleached = silver(&mut rng);
    let dye = |a: f32, along: f32| {
        let crack = ((a + along * twist) * 4. + phase).sin().max(0.).powi(6);
        shade(bleached(a, along), 1. - 0.42 * crack)
    };
    limb(&mut m, &path, 16, dye, cracked)?;
    // Root stubs splay from the butt.
    for i in 0..6 {
        let a = TAU * i as f32 / 6. + rng.range([-0.3, 0.3]);
        let out = Vec3::new(-0.45, a.sin(), a.cos()).normalize();
        let reach = r * rng.range([1.5, 3.1]);
        let butt = mid(0.03);
        let bow = Y * rng.range([-0.04, 0.07]);
        let path = [
            (butt + out * r * 0.5, r * 0.52),
            (butt + out * (r * 0.5 + reach * 0.5) + bow, r * 0.33),
            (butt + out * (r * 0.5 + reach) + bow * 0.4, r * 0.12),
        ];
        let grey = silver(&mut rng);
        limb(&mut m, &path, 7, grey, |a, along| {
            1. + 0.15 * (a * 3. + along * 4.).sin()
        })?;
    }
    // Limbs snapped short.
    for (t, side) in [(0.42, 1.), (0.63, -1.), (0.8, 1.)] {
        let stub = rng.range([0.25, 0.85]);
        let out = Vec3::new(0.7, rng.range([0.15, 0.7]), side * 0.8).normalize();
        let from = mid(t);
        let thick = r * rng.range([0.28, 0.44]);
        let sag = -Y * 0.08 * stub;
        let path = [
            (from, thick * 1.25),
            (from + out * stub * 0.5, thick),
            (from + out * stub + sag, thick * 0.62),
        ];
        let grey = silver(&mut rng);
        limb(&mut m, &path, 8, grey, |a, along| {
            1. + 0.12 * (a * 3. + along * 5.).sin()
        })?;
    }
    wooden(&mut m)?;
    Ok(m)
}

/// A plank or a beam from `a` to `b`, its ends broken off unevenly. `flat`
/// is the way its broad side faces.
fn board(
    m: &mut Mesh,
    a: Vec3,
    b: Vec3,
    flat: Vec3,
    size: [f32; 2],
    rng: &mut Rng,
    dye: Color,
) -> EngineResult<()> {
    let along = (b - a).normalize();
    let up = (flat - along * flat.dot(along)).normalize();
    let side = up.cross(along);
    let [w, h] = size.map(|s| s * 0.5);
    let corners = [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)];
    let far = a.distance(b);
    let ends: [[f32; 5]; 2] =
        std::array::from_fn(|_| std::array::from_fn(|_| rng.range([-0.06, 0.05])));
    let at = |end: usize, c: usize| {
        let (s, t) = corners[c % 4];
        let spot = if end == 0 { a } else { b };
        spot + side * w * s + up * h * t + along * ends[end][c % 4] * (w * 6.).min(1.)
    };
    for c in 0..4 {
        let wide = if c % 2 == 0 { w } else { h } * 2.;
        let tone = shade(dye, [1., 0.82, 0.6, 0.86][c]);
        let ids = [(0, c), (0, c + 1), (1, c + 1), (1, c)];
        let uv = [[0., 0.], [wide, 0.], [wide, far], [0., far]];
        let off = c as f32 * 0.31 + a.z;
        let q: Vec<_> = ids
            .iter()
            .zip(uv)
            .map(|(&(e, c), uv)| dot(m, at(e, c), tone, [uv[0] + off, uv[1]]))
            .collect::<EngineResult<_>>()?;
        m.add_quad(q[0], q[1], q[2], q[3])?;
    }
    for end in 0..2 {
        let q: Vec<_> = (0..4)
            .map(|c| {
                dot(
                    m,
                    at(end, c),
                    shade(dye, 0.7),
                    [corners[c].0 * w, corners[c].1 * h],
                )
            })
            .collect::<EngineResult<_>>()?;
        if end == 0 {
            m.add_quad(q[3], q[2], q[1], q[0])?;
        } else {
            m.add_quad(q[0], q[1], q[2], q[3])?;
        }
    }
    Ok(())
}

fn rust(rng: &mut Rng) -> Color {
    shade(rgb(122, 62, 34), rng.range([0.75, 1.15]))
}

/// The head of a bolt or a trenail, standing proud of the wood.
fn bolt(m: &mut Mesh, at: Vec3, up: Vec3, r: f32, dye: Color) -> EngineResult<()> {
    let a = up.any_orthonormal_vector();
    let b = up.cross(a);
    let rim = |m: &mut Mesh, h: f32, r: f32| -> EngineResult<Vec<PointId>> {
        (0..6)
            .map(|i| {
                let (s, c) = (TAU * i as f32 / 6.).sin_cos();
                dot(m, at + (a * c + b * s) * r + up * h, dye, [0.; 2])
            })
            .collect()
    };
    let low = rim(m, -0.01, r)?;
    let high = rim(m, r * 0.6, r * 0.8)?;
    let top = dot(m, at + up * r * 0.75, shade(dye, 1.1), [0.; 2])?;
    for i in 0..6 {
        let j = (i + 1) % 6;
        m.add_quad(low[i], low[j], high[j], high[i])?;
        m.add_triangle(high[i], high[j], top)?;
    }
    Ok(())
}

fn old_oak(rng: &mut Rng) -> Color {
    rgb(204, 178, 146).lerp(rgb(146, 120, 94), rng.range([0., 1.]))
}

/// Ship's timber: two or three broken planks with their bolts still in.
pub(super) fn timber(k: u64) -> EngineResult<Mesh> {
    let mut rng = Rng::new(0x71B5 + k * 3);
    let mut m = Mesh::new();
    for i in 0..2 + k as usize % 2 {
        let turn = rng.range([-0.35, 0.35]) + i as f32 * 0.5;
        let dir = Vec3::new(turn.cos(), rng.range([-0.03, 0.06]), turn.sin());
        let long = rng.range([0.8, 2.1]);
        let mid = Vec3::new(
            rng.range([-0.3, 0.3]),
            0.035 + 0.075 * i as f32,
            0.3 * i as f32 - 0.2,
        );
        let flat = Vec3::new(0., 1., rng.range([-0.16, 0.16])).normalize();
        let thick = rng.range([0.06, 0.085]);
        let (a, b) = (mid - dir * long * 0.5, mid + dir * long * 0.5);
        let dye = old_oak(&mut rng);
        board(
            &mut m,
            a,
            b,
            flat,
            [rng.range([0.2, 0.3]), thick],
            &mut rng,
            dye,
        )?;
        for t in [0.12, 0.17, 0.84] {
            let side = dir.cross(flat) * rng.range([-0.07, 0.07]);
            let red = rust(&mut rng);
            bolt(
                &mut m,
                a.lerp(b, t) + flat * thick * 0.5 + side,
                flat,
                0.019,
                red,
            )?;
        }
    }
    wooden(&mut m)?;
    Ok(m)
}

/// An old hull, sunk to its bilges: keel, ribs leaning out and broken off at
/// all heights, a few strakes that still hold, and the stem.
pub(super) fn hulk(k: u64) -> EngineResult<Mesh> {
    let mut rng = Rng::new(0x4B1 + k);
    let mut m = Mesh::new();
    let half = KEEL * 0.5;
    // Half the hull's width at x, and one point of its side at height h.
    let wide = |x: f32| BEAM * (1. - (x / (half * 1.08)).abs().powf(2.4)).max(0.12);
    let skin = |x: f32, h: f32, side: f32| {
        // Round in the bilge, upright and a little tumbled home above.
        let t = ((h + 0.45) / 1.75).clamp(0., 1.2);
        let flare = 0.2 + 0.95 * (t * 1.75).min(1.75).sin();
        Vec3::new(x, h, side * wide(x) * flare)
    };
    let keel = old_oak(&mut rng);
    board(
        &mut m,
        Vec3::new(-half, 0.02, 0.),
        Vec3::new(half, 0.1, 0.),
        Y,
        [0.24, 0.26],
        &mut rng,
        keel,
    )?;
    const FRAMES: usize = 11;
    for i in 0..FRAMES {
        let x = (i as f32 / (FRAMES - 1) as f32 - 0.5) * (KEEL - 0.9);
        for side in [-1., 1.] {
            if rng.chance(0.08) {
                continue;
            }
            // The weather side lost more.
            let top = rng.range(if side > 0. { [0.8, 1.75] } else { [0.3, 1.2] });
            let lean = rng.range([-0.05, 0.05]);
            let dye = old_oak(&mut rng);
            let path: [(Vec3, f32); 7] = std::array::from_fn(|j| {
                let h = -0.42 + (top + 0.42) * j as f32 / 6.;
                (skin(x + lean * h, h, side), 0.112 - 0.007 * j as f32)
            });
            limb(
                &mut m,
                &path,
                6,
                |a, h| shade(dye, 0.75 + 0.25 * (a * 2. + h * 3.).sin().abs()),
                |a, h| 1.05 + 0.12 * (a * 2.).cos() + 0.05 * (h * 11. + a).sin(),
            )?;
        }
    }
    // Strakes still bolted on, outside the ribs.
    for (h, from, to, side) in [
        (0.16, -2.9, 1.4, 1.),
        (0.42, -1.6, 2.6, 1.),
        (0.68, -0.6, 1.9, 1.),
        (0.2, -0.4, 2.7, -1.),
    ] {
        let dye = old_oak(&mut rng);
        let mut x: f32 = from;
        while x < to {
            let next = (x + 0.62).min(to);
            let out = |x: f32| skin(x, h, side) + Vec3::Z * side * 0.115;
            let flat = Vec3::new(0., -0.25, side).normalize();
            board(
                &mut m,
                out(x),
                out(next),
                flat,
                [0.23, 0.05],
                &mut rng,
                shade(dye, 1. - 0.05 * (x * 3.).sin()),
            )?;
            let red = rust(&mut rng);
            // (The last plank of a strake may be a hand long.)
            bolt(
                &mut m,
                out(x + ((next - x) * 0.5).min(0.2)) + flat * 0.025,
                flat,
                0.022,
                red,
            )?;
            x = next;
        }
    }
    // The stem leans forward over the sand.
    let dye = silver(&mut rng);
    let stem = [
        (Vec3::new(half - 0.25, -0.1, 0.), 0.15),
        (Vec3::new(half + 0.12, 0.6, 0.02), 0.14),
        (Vec3::new(half + 0.3, 1.3, 0.03), 0.12),
        (Vec3::new(half + 0.36, 1.95, 0.05), 0.09),
    ];
    limb(&mut m, &stem, 8, dye, |a, h| {
        1. + 0.14 * (a * 2.).cos() - 0.05 * (h * 9.).sin()
    })?;
    wooden(&mut m)?;
    m.set_growth(Growth {
        moss: 0.12,
        lichen: 0.3,
        stains: 0.4,
    })?;
    Ok(m)
}

#[test]
fn a_board_looks_out_whichever_way_it_lies() -> EngineResult<()> {
    for (to, flat) in [
        (Vec3::X, Y),
        (-Vec3::X, Y),
        (Vec3::Z, Vec3::X),
        (Vec3::new(1., 0.4, 2.), Y),
    ] {
        let mut m = Mesh::new();
        board(
            &mut m,
            Vec3::ZERO,
            to * 2.,
            flat,
            [0.24, 0.1],
            &mut Rng::new(5),
            Color::WHITE,
        )?;
        assert_eq!(engine::inside_out::find(&m.build()), [], "{to} {flat}");
    }
    Ok(())
}
