//! Above the south bend the drakes have carried broken yardarms, copper
//! pipes and a valve up to their eyrie. Approach from the west to see the clutch.
use super::*;

pub(super) const CENTER: [f32; 2] = [7.65, -2.24];

pub(super) fn build(s: &mut Site<'_>) -> EngineResult<()> {
    let mut basalt = Mesh::new();
    let brown = rgb(114, 94, 79);
    let at = s.ground(CENTER[0], CENTER[1]) + Vec3::Y * 0.50;
    // The lip rests on a tilted shelf cut into the east slope. All roots
    // and scraps share this plane, even where the terrain underneath drops.
    let rise = ((s.ground(9.7, at.z).y - s.ground(5.6, at.z).y) / 4.1).clamp(0.18, 0.87);
    let shelf = |dx: f32, dz: f32| at + v(dx, dx * rise - dz * 0.19, dz);
    let rim = |a: f32| shelf(2.28 * a.cos(), 2.69 * a.sin());
    for i in 0..16 {
        let angle = i as f32 * TAU / 16.;
        let a = rim(angle);
        let b = rim(angle + TAU / 16.);
        let ground = |p: Vec3| s.ground(p.x, p.z) - Vec3::Y * 0.71;
        let outside = (a.lerp(b, 0.5) - at).with_y(0.).normalize();
        quad(
            &mut basalt,
            &Mat4::IDENTITY,
            [a, b, ground(b), ground(a)],
            outside,
            rgb(128, 115, 98),
        )?;
        quad(
            &mut basalt,
            &Mat4::IDENTITY,
            [at.lerp(a, 0.001), a, b, at.lerp(b, 0.001)],
            v(-rise, 1., 0.19).normalize(),
            rgb(125, 94, 71),
        )?;
        // Cross the spars at the lashings and vary the break lengths.
        let start =
            at.lerp(a, 0.93) + Vec3::Y * (0.53 + 0.28 * angle.cos() + 0.14 * (angle * 5.).sin());
        let to = at.lerp(rim(angle + 1.18), 1.08) + Vec3::Y * 0.06;
        let splinter = start.lerp(to, 1.10 + 0.07 * (angle * 5.).sin());
        if i % 5 == 1 {
            bazaar::pipe(
                &mut s.metal,
                start,
                splinter,
                0.206,
                if i == 6 {
                    rgb(76, 110, 93)
                } else {
                    rgb(121, 81, 59)
                },
            )?;
        } else {
            beam(&mut s.oak, start, splinter, 0.28, brown)?;
            let knot = start.lerp(to, 0.19);
            drum(&mut s.metal, knot, to - start, 0.22, 0.14, brass())?;
            beam(
                &mut s.oak,
                to,
                splinter + Vec3::Y * 0.25,
                0.071,
                rgb(217, 180, 118),
            )?;
        }
        let fork = rim(angle + 0.49) + Vec3::Y * 0.44;
        beam(&mut s.oak, a, fork, 0.143, rgb(184, 132, 78))?;
    }

    for (x, z, scale) in [(0.48, -1., 1.), (0.49, 0.91, 1.11), (-0.88, 0.22, 0.96)] {
        let root = shelf(x, z);
        egg(
            &mut basalt,
            &mut s.glow,
            root + Vec3::Y * scale * 0.95,
            scale,
        )?;
    }
    s.art.lanterns.push(s.at.position + at + v(-1.87, 1.65, 0.));
    // Separate strips follow the slope so the lower edge is never an
    // invisible wall above the clutch.
    for i in -1..=1 {
        let dx = i as f32 * 1.41;
        let root = s.ground(at.x + dx, at.z) - Vec3::Y * 1.09;
        s.solid(
            root,
            v(
                1.43,
                (shelf(dx, 0.).y + 1.5 - root.y).max(0.5),
                if i == 0 { 5.14 } else { 3.81 },
            ),
        );
    }

    let wheel = super::super::wheel(0.64)?;
    s.art.add(
        wheel,
        s.place(shelf(-2.39, 0.95) + Vec3::Y * 0.09)
            .with_yaw_deg(-60.),
    );
    // Fractured lava flow. Each spine is a displaced stack, with a second
    // lower shoulder and a fan of scree. Keep the low west sightline open.
    for (i, (x, z, h, r)) in [
        (12.5, -4.7, 8.85, 1.71),
        (10.1, -6.8, 4.21, 1.37),
        (11.6, 1.67, 3.54, 1.29),
        (13.55, -1.8, 5.33, 1.49),
        (14.19, -7.12, 4.88, 1.43),
    ]
    .into_iter()
    .enumerate()
    {
        let p = s.ground(x, z);
        let seed = 297 + i as u32 * 7;
        for (k, (dx, dz, bottom, height, w)) in [
            (0., 0., -1.6, h * 0.64 + 1.6, 1.0),
            (-0.17, 0.07, h * 0.24, h * 0.76, 0.78),
            (0.32, -0.63, -1.2, h * 0.76 + 1.2, 0.72),
            (-0.28, 0.82, -1.2, h * 0.47 + 1.2, 0.71),
        ]
        .into_iter()
        .enumerate()
        {
            crag(
                &mut basalt,
                p + v(dx * r, bottom, dz * r),
                v(r * w, height, r * w * 0.93),
                seed + k as u32,
                rgb(198, 196, 211),
            )?;
        }
        s.solid(p - Vec3::Y * 1.6, v(1.62 * r, h * 0.83 + 1.6, 1.64 * r));
    }
    for i in 0..43 {
        let t = i as f32 * 2.4;
        let r = 0.16 + 0.38 * (t * 1.37).sin().abs();
        let p = s.ground(at.x + (2.33 + r) * t.cos(), at.z + (2.86 + r) * t.sin());
        crag(
            &mut basalt,
            p - Vec3::Y * r * 0.65,
            v(r, r * (1.12 + 0.47 * t.cos()), r * 0.72),
            386 + i,
            rgb(182, 161, 146),
        )?;
        if i % 4 == 0 {
            bracken(&mut s.oak, p + v(-0.25, -0.08, 0.), 0.51 + r)?;
        }
    }
    s.art
        .steam
        .push(s.at.position + s.ground(10.3, -4.4) + Vec3::Y * 0.46);
    basalt.set_surface_material(SurfaceMaterial::STONE.with_variation(61., 2.8));
    texture_layer(NaturalLayer::Basalt).apply_scaled(&mut basalt, 2.4)?;
    s.art.add(basalt, s.at);
    Ok(())
}

// The shell is a second, inset mosaic over a hot core. Shared, jittered
// latitude samples keep the cracks narrow along the entire curved seam.
fn egg(shell: &mut Mesh, core: &mut Mesh, o: Vec3, r: f32) -> EngineResult<()> {
    let sample = |i: usize, j: usize| {
        let f = (i % 14) as f32;
        let wave = (j as f32 * 2.35 + f * 7.9 + r).sin();
        let a = (f + 0.22 * wave + (j as f32 * 0.92).sin() * 0.43 + 0.41 * (j % 2) as f32) * TAU
            / 14.
            + r * 6.;
        let b = (j as f32
            + if j == 0 || j == 10 {
                0.
            } else {
                0.32 * (wave + (f * 3.1).cos() * 0.36)
            })
            * 0.31
            - 1.55;
        let w = 0.714 * b.cos() * (1. - 0.125 * b.sin());
        v(w * a.cos(), b.sin() * 1.225, w * a.sin()) * r
    };
    for i in 0..14 {
        for j in 0..10 {
            let cell = [
                sample(i, j),
                sample(i + 1, j),
                sample(i + 1, j + 1),
                sample(i, j + 1),
            ];
            let center = cell.iter().copied().sum::<Vec3>() * 0.25;
            let n = (center * v(1., 0.46, 1.)).normalize();
            let shade = if (j * 7 + i * 19) % 5 == 0 {
                rgb(154, 125, 120)
            } else {
                rgb(117, 111, 118)
            };
            let hot = if (j + i) % 3 == 0 {
                rgb(237, 82, 5)
            } else {
                rgb(170, 35, 3)
            };
            // Only a few plates separate. The neighbouring fused plates
            // still meet along their entire shared edge.
            let fault = (i as f32 * 2.7 + j as f32 * 0.86 + r * 27.).sin();
            let gap = if fault > 0.13 {
                (fault - 0.13) * 0.103
            } else {
                0.
            };
            quad(core, &Mat4::IDENTITY, cell.map(|p| o + p * 0.975), n, hot)?;
            quad(
                shell,
                &Mat4::IDENTITY,
                cell.map(|p| o + p.lerp(center, gap) + p.normalize() * 0.005),
                n,
                shade,
            )?;
        }
    }
    Ok(())
}

// Fit Engine's cut rock into the available footprint, retaining its
// weathered normals. Batch it into the site's own stone, including scree.
pub(super) fn crag(
    mesh: &mut Mesh,
    base: Vec3,
    extent: Vec3,
    seed: u32,
    tint: Color,
) -> EngineResult<()> {
    let source = engine::rocks::rock_mesh(
        RockShape::Block,
        seed,
        if extent.y > 1. { 2 } else { 1 },
        None,
    )?
    .mesh;
    let (a, b) = source.bounds().expect("a rock has vertices");
    let scale = extent * v(2., 1., 2.) / (b - a);
    let pivot = v((a.x + b.x) * 0.5, a.y, (a.z + b.z) * 0.5);
    let rock = source.build();
    let mut ids = Vec::with_capacity(rock.positions.len());
    for (p, n) in rock.positions.iter().zip(&rock.normals) {
        let offset = (*p - pivot) * scale;
        let k = offset.y / extent.y;
        let id = mesh.add_point(base + offset)?;
        mesh.set_point_normal(id, (*n / scale).normalize_or(Vec3::Y))?;
        mesh.set_point_color(id, rgb(71, 57, 51).lerp(tint, 0.36 + 0.63 * k))?;
        ids.push(id);
    }
    for t in rock.indices.chunks_exact(3) {
        mesh.add_triangle(ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize])?;
    }
    Ok(())
}

// Crooked fans growing from the same soil as the talus. Split each
// blade along its ridge, sharing the rough wood batch for the veins.
pub(super) fn bracken(mesh: &mut Mesh, p: Vec3, r: f32) -> EngineResult<()> {
    for i in 0..15 {
        let angle = i as f32 * 2.4 + p.x;
        let dir = v(angle.cos(), 0., angle.sin());
        let side = dir.cross(Vec3::Y) * r * 0.082;
        let reach = 0.46 + 0.24 * (angle * 1.7).sin();
        let mid = p + (dir * reach * 0.42 + Vec3::Y * (0.62 - reach * 0.39)) * r;
        let tip = p + (dir * reach + Vec3::Y * (0.78 - reach)) * r;
        for sign in [-1., 1.] {
            // Folded along the midrib, so the halves share an edge and no face.
            let q = [mid + side * sign, tip, mid + Vec3::Y * r * 0.048, p];
            let n = (Vec3::Y - dir * 0.58 + side * sign * 4.).normalize();
            let hue =
                rgb(66, 109, 38).lerp(rgb(190, 201, 60), 0.38 + sign * 0.24 + angle.cos() * 0.13);
            quad(mesh, &Mat4::IDENTITY, q, n, hue)?;
            quad(mesh, &Mat4::IDENTITY, q, -n, hue)?;
        }
    }
    Ok(())
}
