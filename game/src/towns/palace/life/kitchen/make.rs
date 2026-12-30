//! What the kitchen, the pantry's cupboard and Ada's piano are turned and
//! joined from. Every piece stands on the origin, unless it turns about something.
use super::super::*;
use crate::dungeon::landmarks::finish;
use engine::rng::SplitMix64;
use std::f32::consts::TAU;

pub(in super::super) fn walnut() -> Color {
    rgb(148, 88, 58)
}
pub(in super::super) fn gilt() -> Color {
    rgb(226, 180, 96)
}
pub(in super::super) fn flour() -> Color {
    rgb(244, 238, 224)
}
fn copper() -> Color {
    rgb(214, 116, 66)
}
fn steel() -> Color {
    rgb(176, 182, 190)
}

/// A turned piece about Y: its outline as (radius, height), from the middle of
/// its foot up the outside and, for a vessel, down again inside.
pub(in super::super) fn turned(m: &mut Mesh, c: Vec3, line: &[(f32, f32)], sides: usize, color: Color) -> EngineResult<()> {
    let spot = |r: f32, y: f32, k: usize| {
        let (s, cos) = (TAU * k as f32 / sides as f32).sin_cos();
        c + Vec3::new(cos * r, y, s * r)
    };
    for pair in line.windows(2) {
        let [(r, y), (to_r, to_y)] = [pair[0], pair[1]];
        for k in 0..sides {
            let mut four = vec![spot(r, y, k), spot(to_r, to_y, k), spot(to_r, to_y, k + 1), spot(r, y, k + 1)];
            four.dedup_by(|a, b| a.distance_squared(*b) < 1e-10);
            if four[0].distance_squared(four[four.len() - 1]) < 1e-10 {
                four.pop();
            }
            let mut ids = Vec::with_capacity(4);
            for p in four {
                let id = m.add_point(p)?;
                m.set_point_color(id, color)?;
                ids.push(id);
            }
            m.add_face(&ids)?;
        }
    }
    Ok(())
}

/// A round bar from `a` to `b`.
pub(in super::super) fn bar(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, color: Color) -> EngineResult<()> {
    m.append_translated(&Mesh::cylinder((a + b) * 0.5, (b - a).normalize(), r, a.distance(b), 12, color)?, Vec3::ZERO)
}

pub(in super::super) fn wood(mut m: Mesh) -> EngineResult<PreparedMesh> {
    m.smooth_normals(40.);
    m.set_surface_material(SurfaceMaterial { roughness: 0.75, ..Default::default() });
    crate::dungeon::landmarks::hewn::stone_of("sawn_pine", 1.3, &mut m)?;
    Ok(m.prepare())
}

pub(in super::super) fn metal(mut m: Mesh) -> EngineResult<PreparedMesh> {
    m.smooth_normals(40.);
    m.set_surface_material(SurfaceMaterial { metallic: 0.75, roughness: 0.4, ..Default::default() });
    finish::gilding()?.apply_triplanar(&mut m)?;
    Ok(m.prepare())
}

/// Dough, china, roots: neither wood nor metal.
pub(in super::super) fn matt(mut m: Mesh, roughness: f32) -> PreparedMesh {
    m.smooth_normals(50.);
    m.set_surface_material(SurfaceMaterial { roughness, ..Default::default() });
    m.prepare()
}

/// A worktop of planks `size` across on six turned legs, its top at `size.y`.
pub(super) fn table(size: Vec3) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let mut rng = SplitMix64::new(61);
    let thick = 0.075;
    const PLANKS: usize = 6;
    let wide = size.z / PLANKS as f32;
    for i in 0..PLANKS {
        // No two planks are quite as high, as long or as dark.
        let k = rng.unit();
        let z = (i as f32 + 0.5) * wide - size.z * 0.5;
        let dark = 0.86 + 0.2 * k;
        let tone = rgb((172. * dark) as u8, (126. * dark) as u8, (84. * dark) as u8);
        m.add_box(Vec3::new(0., size.y - thick * 0.5 - 0.004 * k, z), Vec3::new(size.x - 0.2 - 0.02 * k, thick, wide - 0.006), tone)?;
    }
    for s in [-1., 1.] {
        m.add_box(Vec3::new(s * (size.x * 0.5 - 0.06), size.y - 0.045, 0.), Vec3::new(0.12, 0.09, size.z + 0.03), walnut())?;
        m.add_box(Vec3::new(0., size.y - thick - 0.09, s * (size.z * 0.5 - 0.14)), Vec3::new(size.x - 0.5, 0.16, 0.05), walnut())?;
        for x in [-1., 0., 1.] {
            let foot = Vec3::new(x * (size.x * 0.5 - 0.24), 0., s * (size.z * 0.5 - 0.14));
            let h = size.y - thick - 0.01;
            let leg = [(0., 0.), (0.05, 0.), (0.065, 0.05), (0.04, 0.1), (0.055, 0.3), (0.07, 0.42), (0.045, 0.5), (0.075, 0.56), (0.075, h), (0., h)];
            turned(&mut m, foot, &leg, 14, walnut())?;
        }
        m.add_box(Vec3::new(0., 0.2, s * (size.z * 0.5 - 0.14)), Vec3::new(size.x - 0.55, 0.05, 0.045), walnut())?;
    }
    wood(m)
}

/// Two posts and a rail `wide` long and `high` up, for pans to hang from.
pub(super) fn rack(wide: f32, high: f32) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let foot = [(0., 0.), (0.2, 0.), (0.2, 0.04), (0.07, 0.09), (0.05, 0.3), (0.034, 0.36), (0.034, high - 0.2), (0.06, high - 0.16), (0.034, high - 0.1), (0.034, high + 0.05), (0.075, high + 0.14), (0., high + 0.24)];
    for s in [-1., 1.] {
        turned(&mut m, Vec3::X * s * wide * 0.5, &foot, 16, gilt())?;
        // A brace, so that nobody asks what keeps it upright.
        bar(&mut m, Vec3::new(s * wide * 0.5, high - 0.5, 0.), Vec3::new(s * (wide * 0.5 - 0.5), high, 0.), 0.02, gilt())?;
    }
    bar(&mut m, Vec3::new(-wide * 0.5, high, 0.), Vec3::new(wide * 0.5, high, 0.), 0.03, gilt())?;
    metal(m)
}

/// A copper pot, `r` wide and `h` high, open.
pub(super) fn pot(r: f32, h: f32) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let line = [(0., 0.), (r - 0.03, 0.), (r, 0.03), (r, h - 0.02), (r + 0.018, h - 0.012), (r + 0.018, h), (r - 0.014, h), (r - 0.018, h - 0.03), (r - 0.018, 0.05), (0., 0.05)];
    turned(&mut m, Vec3::ZERO, &line, 36, copper())?;
    for s in [-1., 1.] {
        let ear: Vec<_> = (0..=8)
            .map(|i| {
                let (sin, cos) = (std::f32::consts::PI * i as f32 / 8.).sin_cos();
                (Vec3::new(s * (r - 0.01 + 0.1 * sin), h * 0.68, 0.13 * cos), 0.017)
            })
            .collect();
        crate::towns::canopy::carving::rib(&mut m, &ear, gilt())?;
    }
    metal(m)
}

/// The lid of a pot `r` wide: it sits on the rim, its edge at the origin's height.
pub(super) fn lid(r: f32) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let line = [(0., 0.006), (r + 0.03, 0.006), (r + 0.034, 0.02), (r * 0.8, 0.055), (r * 0.45, 0.09), (0.03, 0.1), (0.022, 0.13), (0.05, 0.155), (0.045, 0.185), (0., 0.2)];
    turned(&mut m, Vec3::ZERO, &line, 36, copper())?;
    metal(m)
}

/// The top of a soup, `r` wide: brown and golden eyes of fat, and what swims in it.
pub(super) fn soup(r: f32) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    turned(&mut m, Vec3::ZERO, &[(r, 0.), (0., 0.)], 36, rgb(178, 98, 34))?;
    let mut rng = SplitMix64::new(9);
    for i in 0..26 {
        let at = Quat::from_rotation_y(rng.unit() * TAU) * X * r * 0.88 * rng.unit().sqrt();
        let (size, tone) = if i % 3 == 0 { (0.03, rgb(236, 128, 40)) } else { (0.016 + 0.016 * rng.unit(), rgb(226, 160, 62)) };
        let high = 0.005 + 0.004 * rng.unit();
        turned(&mut m, at.with_y(0.), &[(size, 0.), (size * 0.7, high), (0., high)], 9, tone)?;
    }
    Ok(matt(m, 0.22))
}

/// A rolling pin along X, `long` with its handles.
pub(super) fn pin(long: f32, r: f32) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let h = long * 0.5;
    let line = [(0., -h), (0.026, -h), (0.034, -h + 0.05), (0.02, -h + 0.13), (0.02, -h + 0.15), (r - 0.008, -h + 0.15), (r, -h + 0.165), (r, h - 0.165), (r - 0.008, h - 0.15), (0.02, h - 0.15), (0.02, h - 0.13), (0.034, h - 0.05), (0.026, h), (0., h)];
    turned(&mut m, Vec3::ZERO, &line, 20, rgb(214, 170, 118))?;
    // A band burnt round it, or nobody sees that it rolls.
    for k in 0..4 {
        let a = Quat::from_rotation_y(TAU * k as f32 / 4.) * X * (r - 0.001);
        bar(&mut m, a - Y * (h - 0.2), a + Y * (h - 0.2), 0.0035, rgb(120, 76, 44))?;
    }
    let mut lying = Mesh::new();
    lay(&mut lying, &m, Quat::from_rotation_z(-TAU / 4.), Vec3::ZERO)?;
    wood(lying)
}

/// `part` turned by `q` and moved by `by`, joined to `m`.
pub(in super::super) fn lay(m: &mut Mesh, part: &Mesh, q: Quat, by: Vec3) -> EngineResult<()> {
    let built = part.build();
    let ids = (built.positions.iter().zip(&built.colors))
        .map(|(p, c)| {
            let id = m.add_point(q * *p + by)?;
            m.set_point_color(id, Color { r: c.x, g: c.y, b: c.z, a: 1. })?;
            Ok(id)
        })
        .collect::<EngineResult<Vec<_>>>()?;
    for t in built.indices.as_chunks::<3>().0 {
        m.add_triangle(ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize])?;
    }
    Ok(())
}

/// A flat face with any number of corners and none that points inwards.
fn fan(m: &mut Mesh, ids: &[PointId]) -> EngineResult<()> {
    for k in 1..ids.len() - 1 {
        m.add_triangle(ids[0], ids[k], ids[k + 1])?;
    }
    Ok(())
}

/// A cook's knife: the blade along +Z, its edge at the origin's height, the handle behind.
pub(super) fn knife() -> EngineResult<(PreparedMesh, PreparedMesh)> {
    let (mut blade, mut grip) = (Mesh::new(), Mesh::new());
    // The profile from heel to point: how far along, the edge's height, the back's.
    let cut: [(f32, f32, f32); 6] = [(0., 0., 0.1), (0.14, 0., 0.1), (0.28, 0.004, 0.092), (0.38, 0.018, 0.078), (0.45, 0.038, 0.062), (0.49, 0.052, 0.054)];
    let ring = |&(z, low, high): &(f32, f32, f32)| {
        [Vec3::new(0., low, z), Vec3::new(0.005, high - 0.008, z), Vec3::new(0.003, high, z), Vec3::new(-0.003, high, z), Vec3::new(-0.005, high - 0.008, z)]
    };
    let mut face = |points: &[Vec3]| -> EngineResult<()> {
        let mut ids = vec![];
        for p in points {
            let id = blade.add_point(*p)?;
            blade.set_point_color(id, steel())?;
            ids.push(id);
        }
        fan(&mut blade, &ids)
    };
    for pair in cut.windows(2) {
        let (a, b) = (ring(&pair[0]), ring(&pair[1]));
        for k in 0..5 {
            let j = (k + 1) % 5;
            face(&[a[k], a[j], b[j], b[k]])?;
        }
    }
    let mut back = ring(&cut[0]);
    back.reverse();
    face(&back)?;
    face(&ring(&cut[5]))?;
    grip.add_box(Vec3::new(0., 0.068, -0.11), Vec3::new(0.026, 0.042, 0.2), rgb(74, 44, 30))?;
    grip.add_box(Vec3::new(0., 0.062, -0.22), Vec3::new(0.03, 0.056, 0.03), rgb(74, 44, 30))?;
    for z in [-0.05, -0.11, -0.17] {
        bar(&mut grip, Vec3::new(-0.015, 0.068, z), Vec3::new(0.015, 0.068, z), 0.007, gilt())?;
    }
    Ok((metal(blade)?, wood(grip)?))
}

/// One round of a carrot about X, `thick`, from radius `a` (at -X) to `b`; the last keeps its green.
pub(super) fn carrot(a: f32, b: f32, thick: f32, green: bool) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let h = thick * 0.5;
    let (skin, core) = (rgb(236, 112, 30), rgb(250, 164, 70));
    turned(&mut m, Vec3::ZERO, &[(a, -h), (b, h)], 14, skin)?;
    for (r, y, up) in [(a, -h, false), (b, h, true)] {
        let ring = if up { [(r, y), (r * 0.5, y), (0., y)] } else { [(0., y), (r * 0.5, y), (r, y)] };
        turned(&mut m, Vec3::ZERO, &ring[..2], 14, if up { skin } else { core })?;
        turned(&mut m, Vec3::ZERO, &ring[1..], 14, if up { core } else { skin })?;
    }
    if green {
        for k in 0..7 {
            let out = Quat::from_rotation_y(TAU * k as f32 / 7.) * X;
            let root = Vec3::Y * -h;
            let tip = root - Y * (0.2 + 0.03 * (k % 3) as f32) + out * 0.08;
            crate::towns::canopy::carving::rib(&mut m, &[(root + out * 0.012, 0.009), (root.lerp(tip, 0.5) + out * 0.015, 0.007), (tip, 0.016), (tip - Y * 0.04, 0.004)], rgb(86, 146, 54))?;
        }
    }
    let mut lying = Mesh::new();
    lay(&mut lying, &m, Quat::from_rotation_z(-TAU / 4.), Vec3::ZERO)?;
    Ok(matt(lying, 0.55))
}

/// A lump of dough, a metre across and one high: it is stretched to what it is just now.
pub(super) fn dough(seed: u64, cross: bool) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let mut rng = SplitMix64::new(seed);
    let bumps: Vec<f32> = (0..5).map(|_| rng.unit() * TAU).collect();
    const ROWS: usize = 10;
    const SIDES: usize = 30;
    let mut ids = vec![];
    for j in 0..=ROWS {
        let up = j as f32 / ROWS as f32;
        // Fuller than half a ball: it lies heavy on its foot.
        let r = 0.5 * (1. - up.powi(3)).max(0.).powf(0.42) * (0.92 + 0.08 * (up * 5.).min(1.));
        for k in 0..SIDES {
            let a = TAU * k as f32 / SIDES as f32;
            let wave = bumps.iter().enumerate().map(|(i, b)| ((i + 2) as f32 * a + b).sin()).sum::<f32>() * 0.012;
            let mut y = up;
            let p = Vec3::new(a.cos(), 0., a.sin()) * r * (1. + wave);
            let slit = p.x.abs().min(p.z.abs());
            let cut = cross && up > 0.55 && slit < 0.035;
            if cut {
                y -= 0.07;
            }
            let id = m.add_point(p.with_y(y))?;
            let dust = 0.92 + 0.08 * ((a * 7. + up * 9.).sin() * (a * 3. - up * 17.).cos());
            let tone = if cut { rgb(214, 178, 122) } else if cross { rgb((236. * dust) as u8, (206. * dust) as u8, (158. * dust) as u8) } else { rgb((242. * dust) as u8, (226. * dust) as u8, (196. * dust) as u8) };
            m.set_point_color(id, tone)?;
            ids.push(id);
        }
    }
    for j in 0..ROWS {
        for k in 0..SIDES {
            let n = (k + 1) % SIDES;
            let (a, b, c, d) = (ids[j * SIDES + k], ids[(j + 1) * SIDES + k], ids[(j + 1) * SIDES + n], ids[j * SIDES + n]);
            if j + 1 == ROWS {
                m.add_triangle(a, b, d)?;
            } else {
                m.add_quad(a, b, c, d)?;
            }
        }
    }
    fan(&mut m, &ids[..SIDES])?;
    Ok(matt(m, 0.85))
}

/// How high spilled flour lies at `share` of the way from its middle to its rim.
pub(in super::super) fn heaped(share: f32) -> f32 {
    let at = HEAP.iter().position(|(s, _)| *s > share).unwrap_or(HEAP.len() - 1).max(1);
    let ((a, low), (b, high)) = (HEAP[at - 1], HEAP[at]);
    low + (high - low) * ((share - a) / (b - a)).clamp(0., 1.)
}
const HEAP: [(f32, f32); 5] = [(0., 0.012), (0.35, 0.013), (0.7, 0.009), (0.93, 0.005), (1., 0.0005)];

/// Flour spilled over a board or a floor, `r` wide: thin, in drifts, with
/// ragged edges and crumbs of it round about.
pub(in super::super) fn spill(r: Vec2, seed: u64) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = SplitMix64::new(seed);
    let waves: Vec<(f32, f32)> = (0..15).map(|i| (rng.unit() * TAU, 0.085 / (1. + i as f32 * 0.8))).collect();
    const SIDES: usize = 96;
    const RINGS: usize = 14;
    let edge = |a: f32| 1. + waves.iter().enumerate().map(|(i, (at, by))| ((i * 2 + 2) as f32 * a + at).sin() * by).sum::<f32>();
    let ring = |k: usize, share: f32| {
        let a = TAU * k as f32 / SIDES as f32;
        // Ragged at the rim, a round heap in the middle.
        Vec3::new(a.cos() * r.x, 0., a.sin() * r.y) * share * (1. + (edge(a) - 1.) * share)
    };
    // Where it lies thinner the floor greys it.
    let tone = |p: Vec3, share: f32| {
        let q = p * 5.3;
        let drift = (q.x + 1.7 * (q.z * 0.7).sin()).sin() * (q.z * 1.3 - 0.9 * (q.x * 0.6).sin()).cos();
        let grain = ((p.x * 71. + p.z * 23.).sin() * (p.z * 67. - p.x * 31.).cos()) * 0.03;
        let k = 0.93 + 0.055 * drift + grain - 0.13 * share.powi(5);
        (drift, Color { r: flour().r * k, g: flour().g * k, b: flour().b * (k + 0.01), a: 1. })
    };
    let mid = m.add_point(Y * HEAP[0].1)?;
    m.set_point_color(mid, flour())?;
    let mut last: Vec<PointId> = vec![];
    for j in 1..=RINGS {
        let share = j as f32 / RINGS as f32;
        let mut now = vec![];
        for k in 0..SIDES {
            let p = ring(k, share);
            let (drift, tone) = tone(p, share);
            let id = m.add_point(p + Y * (heaped(share) + 0.0016 * drift * (1. - share)))?;
            m.set_point_color(id, tone)?;
            now.push(id);
        }
        for k in 0..SIDES {
            let n = (k + 1) % SIDES;
            if last.is_empty() {
                m.add_triangle(mid, now[n], now[k])?;
            } else {
                m.add_quad(last[k], last[n], now[n], now[k])?;
            }
        }
        last = now;
    }
    for i in 0..70 {
        let a = rng.unit() * TAU;
        let far = edge(a) * (1.02 + 0.22 * rng.unit() * rng.unit());
        let size = (0.004 + 0.012 * rng.unit() * rng.unit()) * (r.x + r.y).sqrt().min(1.6);
        let at = Vec3::new(a.cos() * r.x, 0.0006, a.sin() * r.y) * Vec3::new(far, 1., far);
        turned(&mut m, at, &[(size, 0.), (size * 0.6, size * 0.25), (0., size * 0.3)], 5 + i % 3, tone(at, 0.8).1)?;
    }
    Ok(m)
}

/// A pancake, one side paler than the other.
pub(super) fn pancake(r: f32) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    turned(&mut m, Vec3::ZERO, &[(0., -0.009), (r * 0.8, -0.009), (r, 0.)], 28, rgb(244, 206, 122))?;
    turned(&mut m, Vec3::ZERO, &[(r, 0.), (r * 0.8, 0.009), (0., 0.009)], 28, rgb(202, 128, 52))?;
    for (i, d) in [(0.1, 0.3), (0.45, -0.2), (-0.3, 0.42), (-0.42, -0.35), (0.05, -0.62), (0.6, 0.35)].into_iter().enumerate() {
        let at = Vec3::new(d.0 * r, 0.0092, d.1 * r);
        turned(&mut m, at, &[(0.02 + 0.006 * (i % 3) as f32, 0.), (0., 0.002)], 8, rgb(158, 88, 34))?;
    }
    Ok(matt(m, 0.6))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "slow: paints the grain of its wood and metal first"]
    fn what_is_turned_and_kneaded_looks_outwards() {
        for (name, m) in [
            ("dough", dough(3, true).unwrap()),
            ("pancake", pancake(0.3).unwrap()),
            ("carrot", carrot(0.07, 0.06, 0.05, true).unwrap()),
            ("blade", knife().unwrap().0),
            ("grip", knife().unwrap().1),
            ("pin", pin(0.5, 0.05).unwrap()),
            ("lid", lid(0.3).unwrap()),
            ("table", table(Vec3::new(3., 0.9, 1.4)).unwrap()),
            ("rack", rack(3., 2.4).unwrap()),
        ] {
            assert!(engine::inside_out::find(m.built()).is_empty(), "{name}");
        }
        let mut m = Mesh::new();
        turned(&mut m, Vec3::ZERO, &[(0., 0.), (0.3, 0.), (0.3, 0.4), (0.27, 0.4), (0.27, 0.05), (0., 0.05)], 20, gilt()).unwrap();
        assert!(engine::inside_out::find(&m.build()).is_empty(), "pot");
    }
}
