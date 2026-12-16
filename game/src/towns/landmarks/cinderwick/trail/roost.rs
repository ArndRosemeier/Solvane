//! Above the south bend the drakes have carried broken yardarms, copper
//! pipes and a valve up to their eyrie. Approach from the west to see the clutch.
use super::*;

pub(super) const CENTER: [f32; 2] = [7.65, -2.24];

pub(super) fn build(s: &mut Site<'_>) -> EngineResult<()> {
    let mut basalt = Mesh::new();
    let brown = rgb(139, 99, 66);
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
        let start = at.lerp(a, 0.93) + Vec3::Y * 0.54;
        let to = at.lerp(rim(angle + 1.18), 1.08) + Vec3::Y * 0.06;
        let splinter = start.lerp(to, 1.10 + 0.07 * (angle * 5.).sin());
        if i % 5 == 1 {
            bazaar::pipe(
                &mut s.metal,
                start,
                splinter,
                0.206,
                if i == 6 { patina() } else { copper() },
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
    // The tooth leans into the view, with a bright fracture running back
    // down a facet to the smoking breach beside the clutch.
    for (x, z, h, r) in [
        (12.5, -4.7, 10.45, 1.45),
        (10.1, -6.8, 5.5, 1.24),
        (11.6, 1.67, 3.54, 1.03),
    ] {
        let p = s.ground(x, z);
        let foot = p - Vec3::Y * 3.;
        let point = |i: usize, t: f32| {
            let a = TAU * i as f32 / 7.;
            let w = r * (1. - 0.98 * t);
            foot + v(
                a.cos() * w - t * t * r * 1.41,
                t * (h + 3.),
                a.sin() * w - t * 0.83,
            )
        };
        for i in 0..7 {
            for j in 0..6 {
                let t = j as f32 / 6.;
                let u = (j + 1) as f32 / 6.;
                let q = [point(i, t), point(i + 1, t), point(i + 1, u), point(i, u)];
                let n = (q[3] - q[0]).cross(q[1] - q[0]).normalize_or(Vec3::Y);
                quad(&mut basalt, &Mat4::IDENTITY, q, n, rgb(118, 109, 108))?;
                if i == 3 && j < 5 {
                    let vein = |k: usize| if k % 2 == 0 { 0.26 } else { 0.79 };
                    let a = q[0].lerp(q[1], vein(j));
                    let b = q[3].lerp(q[2], vein(j + 1));
                    beam(&mut s.glow, a, b, 0.09 * (1. - t), rgb(255, 87, 10))?;
                }
            }
        }
        s.solid(foot, v(r * 1.51, h * 0.5 + 3., r * 1.51));
    }
    s.art
        .steam
        .push(s.at.position + s.ground(10.3, -4.4) + Vec3::Y * 0.46);
    basalt.set_surface_material(SurfaceMaterial::STONE.with_variation(61., 2.8));
    s.art.add(basalt, s.at);
    Ok(())
}

// The shell is a second, inset mosaic over a hot core. Shared, jittered
// latitude samples keep the cracks narrow along the entire curved seam.
fn egg(shell: &mut Mesh, core: &mut Mesh, o: Vec3, r: f32) -> EngineResult<()> {
    let sample = |i: usize, j: usize| {
        let f = (i % 14) as f32;
        let wave = (j as f32 * 2.35 + f * 7.9 + r).sin();
        let a = (f + 0.29 * wave) * TAU / 14.;
        let b = (j as f32 + if j == 0 || j == 10 { 0. } else { 0.26 * wave }) * 0.31 - 1.55;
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
            let n = center.normalize();
            let shade = if (j * 7 + i * 19) % 5 == 0 {
                rgb(135, 99, 84)
            } else {
                rgb(100, 85, 79)
            };
            let hot = if (j + i) % 3 == 0 {
                rgb(255, 131, 12)
            } else {
                rgb(215, 51, 3)
            };
            quad(core, &Mat4::IDENTITY, cell.map(|p| o + p), n, hot)?;
            quad(
                shell,
                &Mat4::IDENTITY,
                cell.map(|p| o + p.lerp(center, 0.071) + n * 0.009),
                n,
                shade,
            )?;
        }
    }
    Ok(())
}
