//! The engine film. Fixed steps and two cameras on the same physical break.
use engine::glam::Vec3;
use engine::prelude::*;
use std::f32::consts::TAU;
fn prop(w: &mut World, file: &str, p: Vec3, h: f32, yaw: f32) -> EngineResult<()> {
    let root = solvane_base::repo::game().join("assets");
    let file = if file.starts_with("creatures/") {
        file.to_string()
    } else {
        format!("props/{file}")
    };
    let sc = Model::load_scene_with(
        root.join(format!("{file}.glb")),
        &root,
        &EngineLimits::default(),
    )?;
    let (lo, hi) = sc.bounds().unwrap();
    let s = h / (hi.y - lo.y);
    let offset = Vec3::new((hi.x + lo.x) * 0.5, lo.y, (hi.z + lo.z) * 0.5) * s;
    let q = p - engine::glam::Quat::from_rotation_y(yaw.to_radians()) * offset;
    w.spawn_model(&sc, Place::at(q.x, q.y, q.z)?.scale(s)?.yaw_deg(yaw)?)?;
    Ok(())
}
fn quad(m: &mut Mesh, pts: [Vec3; 4], c: Color) {
    let mut idx = 0;
    let q = pts.map(|x| {
        let a = m.add_point(x).unwrap();
        m.set_point_color(a, c).unwrap();
        m.set_point_uv(
            a,
            [[0.03, 0.06], [0.92, 0.06], [0.92, 0.94], [0.03, 0.94]][idx],
        )
        .unwrap();
        idx += 1;
        a
    });
    m.add_quad(q[0], q[1], q[2], q[3]).unwrap();
}
fn block(m: &mut Mesh, pos: (f32, f32, f32), size: (f32, f32, f32), c: Color) -> EngineResult<()> {
    let o = Vec3::from(pos);
    let h = Vec3::from(size) * 0.5;
    for (a, b) in [(Vec3::X, Vec3::Y), (Vec3::Z, Vec3::X), (Vec3::Y, Vec3::Z)] {
        for k in [-1., 1.] {
            let p = o + a.cross(b) * h * k;
            let u = a * h * k;
            let v = b * h;
            quad(m, [p - u - v, p + u - v, p + u + v, p - u + v], c);
        }
    }
    Ok(())
}
fn marbled(m: &mut Mesh) {
    let mut p = Vec::new();
    let noise = Noise::new(418);
    for j in 0..512 {
        for i in 0..512 {
            let x = i as f32;
            let y = j as f32;
            let s = noise.fbm2(x * 0.017, y * 0.019, 7, 2.1, 0.64);
            let f = noise.fbm2(x * 0.19, y * 0.22, 4, 2., 0.6);
            let k =
                (181. + s * 78. + f * 76. + (1. - (s * 15. + 0.05 * y).sin().abs()).powi(8) * 42.)
                    .clamp(65., 255.) as u8;
            p.extend([k, k, k, 255]);
        }
    }
    m.set_albedo_rgba(512, 512, p).unwrap();
}
fn wedge(m: &mut Mesh, o: Vec3, a: f32, b: f32, r: f32, s: f32, z: f32, c: Color) {
    let pt = |t: f32, r: f32| o + r * Vec3::new(t.cos(), t.sin(), 0.0);
    let q = [pt(a, r), pt(a, s), pt(b, s), pt(b, r)];
    let f = q.map(|p| p + Vec3::Z * z);
    let mut rev = q;
    rev.reverse();
    quad(m, rev, c);
    quad(m, f, c);
    for i in 0..4 {
        let j = (i + 1) % 4;
        quad(m, [q[i], q[j], f[j], f[i]], c)
    }
}
fn ring(m: &mut Mesh, o: Vec3, r: f32, width: f32, c: Color) {
    for i in 0..96 {
        wedge(
            m,
            o,
            i as f32 * TAU / 96.,
            (i + 1) as f32 * TAU / 96.,
            r,
            r + width,
            0.045,
            c,
        )
    }
}
fn ray(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, c: Color) {
    let v = b - a;
    let u = Vec3::Z.cross(v).normalize() * r;
    quad(m, [a - u, a + u, b + u, b - u], c);
}
fn glow(m: &mut Mesh, e: f32) {
    m.set_surface_material(SurfaceMaterial {
        emission: e,
        ..SurfaceMaterial::DEFAULT
    });
}
const BRAZIERS: [f32; 4] = [-7.8, -3.3, 4.6, 9.1];

fn hall(
    w: &mut World,
    stone: &mut Mesh,
    metal: &mut Mesh,
    lit: &mut Mesh,
    rnd: &mut impl FnMut() -> f32,
) -> EngineResult<()> {
    let gold = rgb(221, 152, 62);
    let hot = rgb(255, 154, 40);
    let brass = rgb(146, 86, 42);
    let granite = rgb(95, 102, 109);
    for side in [-1., 1.] {
        for (x, z, dx, dz) in [(7.6, 0.3, 9.2, 1.35), (10., 0., 1.4, 29.)] {
            let id = w.spawn(Shape::box_at(
                (side * x, 5., z),
                (dx, 10., dz),
                rgb(38, 42, 51),
            )?);
            w.add_body(id, Body::fixed())?;
        }
        for j in 0..23 {
            for i in 0..7 {
                let c = rgb(91, 92, 100).lerp(rgb(136, 132, 128), rnd());
                let x = side * (3.72 + 1.47 * i as f32 + if j % 2 == 0 { 0. } else { -0.41 });
                block(
                    stone,
                    (x, j as f32 * 0.48 + 0.24, -0.25 - rnd() * 0.06),
                    (1.455, 0.469, 0.59),
                    c,
                )?;
            }
        }
        for z in [-9.5, -5.7, -1.28, 3.8, 8.4, 12.5] {
            let x = if z < 0. { 6.65 * side } else { 4.7 * side };
            for k in 0..16 {
                let cyl = Shape::cylinder(
                    (x, 0.357 + 0.68 * k as f32, z),
                    Vec3::Y,
                    0.63 + 0.02 * rnd(),
                    0.675,
                    16,
                    granite,
                )?;
                stone.append_translated(&cyl, Vec3::ZERO)?;
            }
            for (y, r, h) in [
                (0.218, 1., 0.484),
                (0.54, 0.88, 0.17),
                (0.75, 0.79, 0.24),
                (1., 0.69, 0.13),
                (5.5, 0.68, 0.05),
                (6., 0.69, 0.1),
                (8., 0.81, 0.28),
            ] {
                metal.append_translated(
                    &Shape::cylinder((x, y, z), Vec3::Y, r, h, 16, brass)?,
                    Vec3::ZERO,
                )?;
            }
            for i in 0..12 {
                let a = i as f32 * TAU / 12.;
                metal.add_box(
                    (x + 0.63 * a.cos(), 3.18, z + 0.63 * a.sin()),
                    (0.061, 4.23, 0.061),
                    gold,
                )?;
            }
        }
        let x = 4.91 * side;
        for (y, width, h) in [(0.155, 2.1, 0.37), (0.68, 1.84, 0.68), (1.12, 2., 0.2)] {
            block(stone, (x, y, -1.49), (width, h, width), granite)?;
        }
        prop(
            w,
            "creatures/creature_slate_gargoyle_v2",
            Vec3::new(x, 1.22, -1.45),
            2.82,
            180. + side * 36.,
        )?;
        for z in BRAZIERS {
            let x = if z < 0. { 5.05 * side } else { 3.1 * side };
            prop(
                w,
                "landmarks/prop_gate_brazier",
                Vec3::new(x, 0., z),
                1.35,
                0.,
            )?;
            let p = Vec3::new(x, 1.21, z);
            w.add_lamp(
                Lamp::fire(p + Vec3::Y * 0.46)
                    .intensity(11.5)
                    .flicker(0.055),
            )?;
            w.particles_mut().start_group([
                ParticleEmitter::flames(p, 0.92),
                ParticleEmitter::embers(p, 0.9),
            ])?;
            for j in 0..12 {
                let h = rnd() * 0.07;
                let a = j as f32 * TAU / 12.;
                lit.append_translated(
                    &Shape::ball(p + Vec3::new(a.sin() * 0.16, h, a.cos() * 0.16), 0.08, hot)?,
                    Vec3::ZERO,
                )?;
            }
        }
        for x in [2.41, 2.55] {
            metal.add_box((x * side, -0.017, -5.3), (0.026, 0.098, 10.6), gold)?;
        }
        for j in 0..19 {
            let c = rgb(120, 116, 122).lerp(rgb(141, 134, 124), rnd());
            block(
                stone,
                (side * 3.17, 0.25 + j as f32 * 0.5, -0.12),
                (0.61, if j == 0 { 0.47 } else { 0.488 }, 1.45),
                c,
            )?;
        }
    }
    Ok(())
}
fn sanctuary(w: &mut World, stone: &mut Mesh, lit: &mut Mesh) -> EngineResult<()> {
    let blue = rgb(33, 223, 246);
    let granite = rgb(95, 102, 109);
    block(stone, (0., 9.2, 0.), (26., 1., 28.), granite)?;
    block(stone, (0., 5., 14.015), (25., 11., 1.03), granite)?;
    for j in 0..7 {
        // Seat the bottom riser below the contact plane, so fallen stone
        // never shares a surface with the underside of the stairs.
        let depth = if j == 0 { 0.08 } else { 0. };
        let stair = w.spawn(Shape::box_at(
            (
                0.,
                0.11 + j as f32 * 0.22 - depth * 0.5,
                10. + 0.41 * j as f32,
            ),
            (7.7 - 0.3 * j as f32, 0.22 + depth, 9.8 - 0.82 * j as f32),
            granite,
        )?);
        w.set_name(stair, format!("step{j}"));
        w.add_body(stair, Body::fixed())?;
    }
    prop(
        w,
        "creatures/creature_astral_sphinx",
        Vec3::new(0., 1.54, 9.8),
        4.85,
        180.,
    )?;
    prop(
        w,
        "dungeon/prop_shrine_altar",
        Vec3::new(0., 1.54, 7.6),
        0.9,
        180.,
    )?;
    prop(
        w,
        "dungeon/prop_shrine_reliquary",
        Vec3::new(0., 2.44, 7.6),
        0.65,
        180.,
    )?;
    for i in 0..3 {
        ring(
            lit,
            Vec3::new(0., 5.1, 12.9),
            2.65 + i as f32 * 0.16,
            0.045,
            blue,
        );
    }
    w.add_lamp(Lamp::point((0., 4., 6.5), rgb(254, 182, 117), 27., 10.))?;
    w.add_lamp(Lamp::point((0., 4., 11.4), blue, 68., 11.))?;
    w.add_lamp(Lamp::point((-2., 5., -5.), rgb(144, 172, 255), 16., 14.))?;
    Ok(())
}
fn arch(
    stone: &mut Mesh,
    metal: &mut Mesh,
    lit: &mut Mesh,
    rnd: &mut impl FnMut() -> f32,
) -> EngineResult<()> {
    let gold = rgb(221, 152, 62);
    let hot = rgb(255, 154, 40);
    let brass = rgb(146, 86, 42);
    let granite = rgb(95, 102, 109);
    for i in -30..=30 {
        let x = i as f32 * 0.102;
        let dy = (2.72_f32.powi(2) - x * x).max(0.).sqrt();
        let top = 2.96 + dy;
        let bot = 2.96 - dy;
        for (y, h) in [
            ((top + 9.) / 2., 9. - top),
            ((bot - 0.018) / 2., bot + 0.018),
        ] {
            block(stone, (x, y, 0.1), (0.10195, h, 1.45), granite)?;
        }
    }
    for side in [-1., 1.] {
        for k in 0..28 {
            let b = k as f32 * 0.5;
            let left = if k % 2 == 0 { 3.24 } else { 3.40 };
            block(
                stone,
                (side * left, b + 0.25, -0.895),
                (0.52, 0.478, 0.42),
                granite,
            )?;
            metal.add_box((side * 3.48, b + 0.28, -1.08), (0.07, 0.49, 0.115), brass)?;
        }
        for k in 0..6 {
            let p = Vec3::new(side * 4.85, 4.2 + k as f32 * 0.32, -0.77);
            metal.add_box(p, (1.24 - k as f32 * 0.16, 0.065, 0.08), brass)?;
        }
        for i in (if side < 0. { 1 } else { 0 })..21 {
            let a = i as f32 / 20. * 1.34;
            let v = |a: f32, r: f32| Vec3::new(side * a.sin() * r, 2.96 + a.cos() * r, -0.97);
            let raylen = if i % 2 == 0 { 4.22 } else { 3.92 };
            ray(metal, v(a, 3.35), v(a, raylen), 0.039, brass);
            if i % 2 == 0 {
                let lift = Vec3::Z * 0.012;
                ray(lit, v(a, 3.52) - lift, v(a, 3.69) - lift, 0.014, hot);
            }
        }
    }
    let o = Vec3::new(0., 2.96, -0.88);
    for i in 0..40 {
        let a = i as f32 * TAU / 40.;
        let b = a + TAU / 40.;
        wedge(
            stone,
            o,
            a + 0.003,
            b - 0.003,
            2.66,
            3.32,
            1.9,
            granite.lerp(rgb(180, 167, 134), rnd() * 0.68),
        );
        wedge(
            metal,
            o - Vec3::Z * 0.09,
            a + 0.012,
            b - 0.012,
            2.86,
            3.05,
            0.13,
            brass,
        );
        wedge(
            lit,
            o - Vec3::Z * 0.126,
            a + 0.045,
            b - 0.045,
            2.925,
            2.985,
            0.066,
            hot,
        );
    }
    for i in 0..3 {
        ring(
            metal,
            o - Vec3::Z * 0.06,
            2.66 + i as f32 * 0.245,
            0.052,
            gold,
        );
    }
    Ok(())
}
fn scene(w: &mut World) -> EngineResult<(EntityId, EntityId)> {
    // Every brazier needs a slot. Otherwise a slight change in flame
    // brightness trades its shadow with another light across the room.
    let lights = 2 * BRAZIERS.len();
    w.set_lamp_shadow_budget(lights);
    w.check("All brazier shadows fit", w.lamp_shadow_budget() == lights);
    w.set_lamp_shadow_refresh(1);
    w.set_shadow_cascade_refresh([1; 3]);
    w.set_sun((-0.15, 0.6, 0.4), 0.065);
    w.set_sun_color(Vec3::new(0.13, 0.18, 0.26));
    w.set_clear_color(rgb(8, 11, 19));
    w.set_bloom(
        BloomSettings::default()
            .with_threshold(1.05)?
            .with_intensity(0.14)?,
    );
    let mut stone = Mesh::new();
    let mut floor = Mesh::new();
    let mut metal = Mesh::new();
    let mut lit = Mesh::new();
    let mut seal = Mesh::new();
    let hot = rgb(255, 154, 40);
    let granite = rgb(95, 102, 109);
    let mut rng = 713u32;
    let mut rnd = || engine::rng::unit_of_u32(engine::rng::xorshift32(&mut rng));
    for x in -12..=12 {
        for z in -16..20 {
            let c = rgb(66, 75, 82).lerp(rgb(105, 107, 99), rnd());
            block(
                &mut floor,
                (
                    x as f32 * 1.14 + if z % 2 == 0 { 0.57 } else { 0. },
                    -0.18 - 0.013 * rnd(),
                    z as f32 * 0.79,
                ),
                (1.128, 0.36, 0.778),
                c,
            )?;
        }
    }
    let base = w.spawn(Shape::box_at((0., -0.29, 1.), (26., 0.48, 28.), granite)?);
    w.add_body(base, Body::fixed())?;
    hall(w, &mut stone, &mut metal, &mut lit, &mut rnd)?;
    sanctuary(w, &mut stone, &mut lit)?;
    arch(&mut stone, &mut metal, &mut lit, &mut rnd)?;
    let center = Vec3::new(0., 2.96, 0.);
    let mut slab = Mesh::new();
    for i in 0..72 {
        let a = i as f32 * TAU / 72.;
        let b = (i + 1) as f32 * TAU / 72.;
        let v = |a: f32| Vec3::new(a.cos(), a.sin(), 0.) * 2.65;
        let p = center - Vec3::Z * 0.61;
        let t = Vec3::Z * 0.68;
        let c = rgb(139, 118, 92);
        quad(
            &mut slab,
            [p + v(a), p + v(b), p + v(b) + t, p + v(a) + t],
            c,
        );
        for pts in [[p, p + v(b), p + v(a)], [p + t, p + t + v(a), p + t + v(b)]] {
            let [u, v, w] = pts.map(|x| {
                let id = slab.add_point(x).unwrap();
                slab.set_point_color(id, c).unwrap();
                slab.set_point_uv(id, [(x.x + 2.7) / 5.4, (x.y - 0.26) / 5.4])
                    .unwrap();
                id
            });
            slab.add_triangle(u, v, w)?;
        }
    }
    marbled(&mut slab);
    marbled(&mut stone);
    marbled(&mut floor);
    slab.set_surface_material(SurfaceMaterial::STONE);
    let face = center - Vec3::Z * 0.707;
    for r in [0.31, 0.39, 0.98, 1.08, 1.93, 2.01, 2.44, 2.50] {
        ring(&mut seal, face, r, 0.023, hot);
    }
    for i in 0..32 {
        let a = i as f32 * TAU / 32.;
        let v = |d: f32, r: f32| face + Vec3::new((a + d).cos(), (a + d).sin(), -0.008) * r;
        ray(&mut seal, v(0., 2.07), v(0., 2.37), 0.022, hot);
        if i % 4 == 0 {
            for q in [-1., 1.] {
                ray(&mut seal, v(0., 1.91), v(q * 0.51, 0.43), 0.022, hot);
            }
        }
    }
    for (m, mat) in [
        (&mut floor, SurfaceMaterial::STONE),
        (&mut stone, SurfaceMaterial::STONE),
        (
            &mut metal,
            SurfaceMaterial {
                metallic: 0.65,
                roughness: 0.32,
                ..SurfaceMaterial::DEFAULT
            },
        ),
    ] {
        m.set_surface_material(mat);
    }
    glow(&mut lit, 2.5);
    glow(&mut seal, 2.1);
    for (m, name) in [
        (stone, "masonry"),
        (floor, "tiles"),
        (metal, "brass"),
        (lit, "glow"),
    ] {
        let obj = w.spawn(m);
        w.set_name(obj, name);
    }
    let slab = w.spawn(slab);
    let seal = w.spawn(seal);
    w.set_name(slab, "slab");
    w.set_name(seal, "sigil");
    Ok((slab, seal))
}
fn main() -> EngineResult<()> {
    let mut gate = None;
    let mut fx = VfxSystem::new();
    let mut light = None;
    let mut step = 0;
    let side = engine::env::flag("VAULT_SIDE", false);
    let scan = engine::env::flag("VAULT_SCAN", false);
    Engine::run("The Sun Vault", move |w, f| {
        w.set_vsync(false);
        w.set_destruction_effects(false);
        if f.first {
            gate = Some(scene(w)?);
        }
        step += 1;
        let t = (step as f32 - 1.) / 30.;
        let aim = Vec3::new(0., 2.96, 0.);
        let s = (t - 3.4).max(0.);
        let shake = 0.024 * (-s * 6.).exp() * (s * 40.).sin();

        let (eye, dest) = if side {
            (
                Vec3::new(5.15 - t * 0.20, 1.6 + t * 0.21, -6.8 - t * 0.12),
                aim + Vec3::Z * (s * 0.5),
            )
        } else {
            let advance = (t - 6.1).max(0.);
            // Ease to a stop before the altar. Lift the eye with the steps
            // so the sphinx's crown stays inside the frame.
            let approach = ((t - 10.) / 6.45).clamp(0., 1.);
            let lift = approach * approach * (3. - 2. * approach);
            let z = -12. + 0.46 * t + 0.91 * advance - 4.42 * approach * approach;
            (
                Vec3::new(
                    -1.6 * (1. - t / 5.).max(0.).powi(2) + shake,
                    2.27 + t.min(10.) * 0.087 + shake + lift * 0.8,
                    z.min(5.1),
                ),
                aim + Vec3::Z * (s * 0.97).min(9.8) + Vec3::Y * lift * 1.15,
            )
        };
        let gaze = dest - eye;
        w.look_first_person(
            eye,
            gaze.x.atan2(gaze.z).to_degrees(),
            (gaze.y / gaze.length()).asin().to_degrees(),
        );
        w.set_camera_lens(48., 0.24);
        if step == 99 {
            fx.spawn(
                w,
                EffectSpec {
                    kind: VisualKind::Lightning,
                    delivery: Delivery::SingleTarget,
                    origin: Vec3::new(-3.9, 1.0, -7.),
                    target: aim - Vec3::Z * 0.72,
                    range_m: 8.,
                    radius_m: 1.75,
                    angle_deg: 42.,
                    duration_s: 0.62,
                    scale: 1.7,
                    intensity: 1.6,
                    seed: 16,
                },
            )?;
            light = Some(w.add_lamp(Lamp::point(
                aim - Vec3::Z * 2.,
                rgb(167, 212, 255),
                74.,
                18.,
            ))?);
        }
        if step == 103 {
            let strike = aim - Vec3::Z * 0.71;
            w.particles_mut()
                .burst(ParticleEmitter::sparks(strike, -Vec3::Z, 96))?;
            w.particles_mut()
                .burst(ParticleEmitter::dust(strike, 0.48, rgb(192, 139, 92)))?;
            if let Some((id, sig)) = gate.take() {
                w.despawn(sig);
                let pieces = w.shatter(
                    id,
                    aim - Vec3::Z * 0.13 - Vec3::Y * 0.46,
                    Shatter {
                        speed: 12.,
                        pieces: 46,
                        seed: 61,
                        interior_shade: 0.87,
                        ..Shatter::default()
                    },
                )?;
                for (k, i) in pieces.iter().enumerate() {
                    w.set_name(*i, format!("shard{k}"));
                }
                w.check("Seal fractured", pieces.len() == 46);
                w.report("fragments", pieces.len());
            }
        }
        if let Some(l) = light {
            if step > 104 {
                w.set_lamp(
                    l,
                    Lamp::point(
                        aim - Vec3::Z * 2.,
                        rgb(167, 212, 255),
                        74. * (-s * 5.).exp(),
                        18.,
                    ),
                )?;
            }
        }
        if step == 425 {
            w.check("46 surviving bodies", w.debris_count() == 46);
            w.report("bodies_after_impact", w.debris_count());
        }
        fx.update(w, f.dt)?;

        if scan
            && matches!(
                step,
                1 | 90 | 102 | 103 | 104 | 110 | 150 | 210 | 300 | 425 | 494
            )
        {
            let report = w.find_z_fighting();
            println!("Frame {step} {}", report.summary(8));
        }
        Ok(())
    })
}
