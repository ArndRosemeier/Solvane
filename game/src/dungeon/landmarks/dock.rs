//! Authored crossings in a salvage dock. Local X always follows the
//! walk, so the loft, footbridges and through-deck share their stops.
use super::super::weather;
use super::forms::dimmed;
use super::*;
use solvane_areas::dungeon::{Crossing, SpanKind};
use solvane_areas::noise::{fbm2, smoothstep, Rng};

fn timber() -> Color {
    rgb(127, 106, 85)
}
fn pitch() -> Color {
    rgb(66, 58, 55)
}
fn rope() -> Color {
    rgb(156, 119, 76)
}

pub(super) fn crossing(
    w: &Warren,
    span: &Crossing,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<()> {
    let a = Vec3::from_array(span.from);
    let b = Vec3::from_array(span.to);
    let p = (a + b) * 0.5;
    let place = Place::new(p.x, p.y, p.z).with_yaw_deg(flat::yaw_along_x(b - a));
    let mut m = Casting::default();
    let brig = span.kind == SpanKind::Brig;
    m.walkway(span.length(), span.width_m, brig, |from, to| {
        if w.id() != super::super::underways::ID {
            return Ok(to);
        }
        let world = place.to_matrix();
        let anchor = super::super::underways::anchor(w, world.transform_point3(from), world.transform_point3(to))?;
        Ok(world.inverse().transform_point3(anchor))
    })?;
    let boards = worn_boards(span.length(), span.width_m)?;
    batches.push((boards.prepare(), vec![place]));
    if brig {
        let half = (span.length() * 0.32).min(34.);
        m.hull(half, span.width_m * 0.5)?;
        m.cabin(-half * 0.64, span.width_m * 0.5)?;
        let mut canvas = Mesh::new();
        m.mast(&mut canvas, -half * 0.22, 23., 1.)?;
        m.mast(&mut canvas, half * 0.39, 18., -1.)?;
        canvas.set_surface_material(SurfaceMaterial {
            roughness: 0.95,
            ..Default::default()
        });
        weather::canvas().apply_uv(&mut canvas)?;
        batches.push((canvas.prepare(), vec![place]));
        m.stowage()?;
        m.lamps
            .push((Vec3::new(-8., 17., -10.), rgb(156, 214, 249), 840., 37.));
        m.lamps
            .push((Vec3::new(10., -15., -11.), cold(), 380., 29.));
        let prow = X * half;
        beam(&mut m.enamel, prow, prow + X * 9. + Y * 4., 0.39, timber())?;
        beam(
            &mut m.bronze,
            prow + X * 9. + Y * 4.,
            X * half * 0.39 + Y * 16.,
            0.085,
            rope(),
        )?;
        m.lamps
            .push((Y * 17. + X * 4., rgb(170, 221, 255), 770., 42.));
        m.lamps.push((-Y * 16. + Z * 4., cold(), 360., 28.));
    }
    weather::wood().apply_scaled(&mut m.enamel, 2.45)?;
    weather::metal().apply_scaled(&mut m.bronze, 1.94)?;
    m.bronze.set_surface_material(SurfaceMaterial {
        metallic: 0.31,
        roughness: 0.88,
        ..Default::default()
    });
    m.publish(vec![place], batches, lamps, solids)
}

/// Shift the grain for every cut. The timber wears pale underfoot, the edges
/// under the rails collect grime and the irregular arrises catch the light.
fn worn_boards(len: f32, width: f32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(4159 ^ len.to_bits() as u64);
    let count = (len / 0.41).ceil() as usize;
    let dx = len / count as f32;
    let rows = (width / 0.57).ceil() as usize;
    let mut prev = Vec::new();
    let mut row = Vec::new();
    for i in 0..count {
        let x = dx * (i as f32 + 0.5) - len * 0.5;
        let grain = rng.f32();
        let tone = rng.range([0.06, 0.66]);
        let base = rgb(121, 98, 78).lerp(rgb(206, 180, 158), tone);
        let plank_y = rng.range([-0.008, 0.008]);
        let path = (0.32 * x).sin() * 0.32;
        for j in 0..=rows {
            let z = width * (j as f32 / rows as f32 - 0.5);
            let grit = fbm2(573, x * 0.71, z * 0.92, 3);
            let wear = 1. - smoothstep(0.35, width * 0.46, (z - path).abs() + grit);
            let shade = base
                .lerp(rgb(227, 211, 183), (0.66 * wear + grit).clamp(0., 1.))
                .lerp(rgb(52, 46, 43), (0.52 - wear * 0.71 - grit).clamp(0., 0.82));
            for (f, height) in [(-0.49, -0.062), (-0.43, 0.), (0.43, 0.), (0.49, -0.062)] {
                let edge = rng.range([-0.011, 0.011]);
                let y = plank_y + height + grit * 0.018;
                let id = m.add_point(Vec3::new(x + f * dx + edge, y, z))?;
                m.set_point_uv(id, [z / 2.63 + grain, f * dx / 1.76 + tone])?;
                m.set_point_color(id, if height < 0. { pitch() } else { shade })?;
                row.push(id);
            }
            if j > 0 {
                for k in 0..3 {
                    m.add_quad(prev[k], row[k], row[k + 1], prev[k + 1])?;
                }
            }
            std::mem::swap(&mut row, &mut prev);
            row.clear();
        }
    }
    weather::wood().apply_uv(&mut m)?;
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.84,
        ..Default::default()
    });
    Ok(m)
}

/// Continuous warp and weft across the folds. Share vertices along
/// each side of the sail so dye loss and lighting cross panel boundaries.
fn sail(canvas: &mut Mesh, cloth: impl Fn(i32, i32) -> Vec3, cut: usize) -> EngineResult<()> {
    let tear = [4, 17, 15, 7][cut];
    let mend: i32 = [17, 8, 6, 18][cut];
    for back in [false, true] {
        let mut rows = Vec::with_capacity(250);
        for k in 0..=9 {
            for j in 0..=24 {
                let u = j as f32;
                let v = k as f32;
                let stain = fbm2(761 + cut as u64, u * 0.32, v * 0.2, 3);
                let mut dye =
                    rgb(178, 39, 26).lerp(rgb(99, 32, 19), (stain + 0.14).clamp(0., 0.78));
                if j == 0 || j == 24 || k == 0 {
                    dye = rgb(216, 139, 62);
                } else if (j - mend).abs() <= 1 && (4..=5).contains(&k) {
                    dye = rgb(168, 92, 48);
                }
                let bleach = (0.32 * (v / 9.).powi(3) - stain * 0.43).clamp(0., 0.53);
                let id = canvas.add_point(cloth(j, k))?;
                canvas.set_point_color(id, dye.lerp(rgb(214, 138, 85), bleach))?;
                canvas.set_point_uv(id, [u * 0.16, v * 0.19])?;
                rows.push(id);
                if j == 0 || k == 0 || (j == tear && k >= 7) {
                    continue;
                }
                let end = rows.len() - 1;
                let [a, b, c] = [26, 25, 1].map(|d| rows[end - d]);
                if back {
                    canvas.add_quad(a, c, id, b)?;
                } else {
                    canvas.add_quad(a, b, id, c)?;
                }
            }
        }
    }
    Ok(())
}

impl Casting {
    fn walkway(
        &mut self,
        len: f32,
        width: f32,
        brig: bool,
        anchor: impl Fn(Vec3, Vec3) -> EngineResult<Vec3>,
    ) -> EngineResult<()> {
        let r = width * 0.5;
        self.stops.push((-Y * 0.19, Vec3::new(len * 0.5, 0.19, r)));
        self.enamel
            .add_box(-Y * 0.21, Vec3::new(len, 0.32, width), pitch())?;
        let bays = (len / 2.5).round() as usize;
        for side in BOTH {
            let edge = Z * side * (r - 0.075);
            self.stops
                .push((edge + Y * 0.59, Vec3::new(len * 0.5, 0.59, 0.1)));
            for y in [-0.46, 0.48, 1.14] {
                self.enamel.add_box(
                    edge + Y * y,
                    Vec3::new(len, 0.14, 0.13),
                    if y > 1. { timber() } else { pitch() },
                )?;
            }
            for i in 0..=bays {
                let x = len * (i as f32 / bays as f32 - 0.5);
                let foot = edge + X * x;
                self.enamel
                    .add_box(foot + Y * 0.35, Vec3::new(0.21, 1.83, 0.22), timber())?;
                self.bronze
                    .add_box(foot + Y * 1.26, Vec3::new(0.28, 0.13, 0.26), iron())?;
                for y in [0.48, 1.14] {
                    let strap = foot + Y * y;
                    self.bronze
                        .add_box(strap, Vec3::new(0.31, 0.19, 0.252), iron())?;
                    self.bronze
                        .add_box(strap - Z * side * 0.14, Vec3::splat(0.072), gold())?;
                }
                if i % 6 == 2 {
                    for j in -2..=2 {
                        hoop(
                            &mut self.enamel,
                            foot + Y * 0.86 - Z * side * (0.20 + j as f32 * 0.028),
                            X,
                            Y,
                            0.31,
                            0.046,
                            rope(),
                        )?;
                    }
                }
                if !brig && i % 4 == 1 {
                    beam(
                        &mut self.bronze,
                        foot + Y,
                        anchor(foot + Y, foot + Y * 31. + Z * side * 1.7)?,
                        0.11,
                        iron(),
                    )?;
                    beam(
                        &mut self.enamel,
                        foot - Y * 0.49,
                        X * x - Y * 2.7,
                        0.22,
                        timber(),
                    )?;
                }
                if i % 7 == 3 {
                    self.dock_lantern(foot + Y * 1.75, warm())?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn dock_lantern(&mut self, p: Vec3, tint: Color) -> EngineResult<()> {
        self.light.add_box(p, Vec3::new(0.3, 0.62, 0.3), tint)?;
        for s in BOTH {
            self.bronze
                .add_box(p + Y * s * 0.37, Vec3::new(0.46, 0.13, 0.46), gold())?;
            for k in BOTH {
                self.bronze.add_box(
                    p + (X * s + Z * k) * 0.16,
                    Vec3::new(0.045, 0.65, 0.045),
                    iron(),
                )?;
            }
        }
        self.lamps.push((p, tint, 15., 9.));
        Ok(())
    }

    /// A lantern on an arm that reaches `out` along Z from the middle of a post.
    fn post_lantern(&mut self, post: Vec3, out: f32, tint: Color) -> EngineResult<()> {
        let arm = post + Y * 0.39;
        beam(&mut self.bronze, arm, arm + Z * out, 0.1, iron())?;
        self.dock_lantern(post + Z * out, tint)
    }

    fn hull(&mut self, h: f32, r: f32) -> EngineResult<()> {
        let skin = |u: f32, t: f32, s: f32| {
            let taper = 1. - u.abs().powi(4);
            let y = -10.7 * t + 1.65 * u.powi(4);
            let wide = r * (1. + 0.44 * taper + 0.14 * (t * PI).sin()) * (1. - t.powf(2.4));
            X * (u * h * (1. - 0.16 * t)) + Y * y + Z * s * wide
        };
        for s in BOTH {
            for i in 0..40 {
                let a = i as f32 / 20. - 1.;
                let b = a + 0.05;
                for j in 0..15 {
                    let t = j as f32 / 15.;
                    let u = (j + 1) as f32 / 15.;
                    let c = match j {
                        1 | 5 => rgb(169, 40, 28),
                        2 | 9 => pitch(),
                        _ => timber(),
                    };
                    // Old draught line. Tar and weed below, dried salt above.
                    let tide = 10.1 + 1.5 * fbm2(625, a * 16., s * 3.2, 3);
                    let band = j as f32 - tide;
                    let wet = smoothstep(-0.5, 1.8, band);
                    let salt = 1. - smoothstep(0., 1.15, band.abs());
                    let c = c
                        .lerp(rgb(66, 91, 77), wet)
                        .lerp(rgb(214, 209, 157), salt * 0.75)
                        .lerp(
                            pitch(),
                            (0.19 + fbm2(42, a * 9., t * 7., 2)).clamp(0., 0.72),
                        );
                    sheet(
                        &mut self.enamel,
                        [skin(a, t, s), skin(b, t, s), skin(b, u, s), skin(a, u, s)],
                        c,
                    )?;
                    if [1, 5, 10].contains(&j) {
                        beam(&mut self.bronze, skin(a, t, s), skin(b, t, s), 0.14, gold())?;
                    }
                }
                if i % 3 == 0 {
                    let rib_path =
                        std::array::from_fn::<_, 16, _>(|k| (skin(a, k as f32 / 15., s), 0.18));
                    rib(&mut self.enamel, rib_path, pitch())?;
                }
                let lip = skin(a, 0., s);
                sheet(
                    &mut self.enamel,
                    [
                        lip,
                        skin(b, 0., s),
                        X * b * h + Z * s * r - Y * 0.14,
                        X * a * h + Z * s * r - Y * 0.14,
                    ],
                    pitch(),
                )?;
                if i % 4 == 1 && a.abs() < 0.8 {
                    let p = skin(a, 0.23, s);
                    self.enamel
                        .add_box(p, Vec3::new(1.44, 1.12, 0.4), pitch())?;
                    self.bronze.append_translated(
                        &Mesh::cylinder(p + Z * s * 0.42, Z, 0.3, 1.3, 12, iron())?,
                        Vec3::ZERO,
                    )?;
                    hoop(&mut self.bronze, p + Z * s * 1.07, X, Y, 0.3, 0.065, gold())?;
                }
            }
            // Close the cutwater and transom around the boarding lane.
            for j in 0..15 {
                let t = j as f32 / 15.;
                let u = (j + 1) as f32 / 15.;
                let at = |q: f32, k: f32| skin(s, q, k).min(Vec3::new(f32::MAX, -0.23, f32::MAX));
                sheet(
                    &mut self.enamel,
                    [at(t, 1.), at(t, -1.), at(u, -1.), at(u, 1.)],
                    timber(),
                )?;
            }
            for x in [-0.6, -0.28, 0.3, 0.57] {
                let p = skin(x, 0.72, s);
                let foot = X * p.x + Z * s * 8. - Y * 23.6;
                // Stained masonry courses follow the brine line, with a
                // pale salt lip just above the weed on each support.
                let wet = 1.24 + fbm2(647, p.x, p.z, 2) * 0.21;
                for (lo, hi, width, tint) in [
                    (-2.05, wet, 2.01, rgb(55, 75, 58)),
                    (wet, wet + 0.11, 1.99, rgb(154, 143, 111)),
                    (wet + 0.11, 2.05, 1.95, rgb(115, 106, 90)),
                ] {
                    self.stone.add_box(
                        foot + Y * ((lo + hi) * 0.5),
                        Vec3::new(width, hi - lo, width + 0.35),
                        tint,
                    )?;
                }
                self.bronze
                    .add_box(foot + Y * 1.98, Vec3::new(2.08, 0.34, 2.4), iron())?;
                let damp = foot.lerp(p, 0.25);
                beam(&mut self.enamel, foot, damp, 1.02, rgb(67, 87, 68))?;
                beam(&mut self.enamel, damp, p, 0.97, timber())?;
                let tie = foot.lerp(p, 0.44);
                if s > 0. {
                    beam(&mut self.enamel, tie, tie - Z * (2. * tie.z), 0.48, pitch())?;
                }
                beam(&mut self.enamel, tie, p - Z * s * 4., 0.47, timber())?;
                self.bronze.add_box(tie, Vec3::splat(1.06), iron())?;
                beam(&mut self.bronze, foot + Y * 3., p + X * 3., 0.19, iron())?;
                self.stops
                    .push((foot + Y * 1.8 - Z * s * 0.54, Vec3::new(0.96, 1.9, 1.15)));
            }
        }
        self.enamel
            .add_box(-Y * 10.67, Vec3::new(h * 1.48, 0.68, 0.6), pitch())?;
        Ok(())
    }

    fn stowage(&mut self) -> EngineResult<()> {
        for (x, side) in [(-14., -1.), (-3., 1.), (5., -1.), (19., 1.)] {
            let p = X * x + Z * side * 3.;
            self.enamel
                .add_box(p + Y * 0.52, Vec3::new(1.88, 1.04, 1.21), timber())?;
            self.stops.push((p + Y * 0.52, Vec3::new(0.94, 0.52, 0.61)));
            for k in BOTH {
                self.bronze.add_box(
                    p + Y * 0.52 + X * k * 0.71,
                    Vec3::new(0.1, 1.08, 1.24),
                    iron(),
                )?;
                let end = p + Z * k * 0.62;
                beam(
                    &mut self.enamel,
                    end - X * 0.85,
                    end + X * 0.85 + Y,
                    0.12,
                    rope(),
                )?;
            }
            for i in 0..4 {
                hoop(
                    &mut self.enamel,
                    p + Y * (1.1 + 0.067 * i as f32),
                    X,
                    Z,
                    0.38,
                    0.072,
                    rope(),
                )?;
            }
        }
        Ok(())
    }

    fn cabin(&mut self, x: f32, r: f32) -> EngineResult<()> {
        let top = X * x + Y * 4.8;
        self.enamel
            .add_box(top, Vec3::new(10., 0.44, 2. * r + 1.), pitch())?;
        for s in BOTH {
            let side = X * x + Z * s * (r - 0.19);
            self.enamel
                .add_box(side + Y * 2.38, Vec3::new(9., 4.7, 0.26), timber())?;
            for i in -3..=3 {
                let p = side + X * i as f32 * 1.22 + Y * 2.73;
                self.light.add_box(p, Vec3::new(0.81, 1.55, 0.32), warm())?;
                for y in [-0.83, 0., 0.83] {
                    self.bronze
                        .add_box(p + Y * y, Vec3::new(0.98, 0.09, 0.39), gold())?;
                }
                self.enamel.add_box(
                    p + X * 0.56 - Y * 0.35,
                    Vec3::new(0.23, 4.59, 0.53),
                    pitch(),
                )?;
            }
            for k in BOTH {
                let p = X * (x + k * 4.4) + Z * s * (r * 0.5 + 0.87);
                self.enamel
                    .add_box(p + Y * 2.31, Vec3::new(0.38, 4.62, r - 1.74), timber())?;
                self.stops
                    .push((p + Y * 2.3, Vec3::new(0.2, 2.3, r * 0.5 - 0.87)));
                self.dock_lantern(p + X * k * 0.41 + Y * 2.6, warm())?;
            }
        }
        self.lamps.push((top - Y * 1.5, warm(), 25., 10.));
        Ok(())
    }
    fn mast(&mut self, canvas: &mut Mesh, x: f32, height: f32, side: f32) -> EngineResult<()> {
        let foot = X * x + Z * side * 1.72;
        let head = X * x + Y * height;
        rib(&mut self.enamel, [(foot - Y, 0.44), (head, 0.17)], timber())?;
        self.stops.push((foot + Y * 1.8, Vec3::new(0.5, 1.8, 0.55)));
        for s in BOTH {
            for j in -2..=2 {
                let p = X * (x + j as f32 * 1.96) + Z * s * 4.48;
                beam(&mut self.enamel, p, head - Y * 3., 0.067, rope())?;
            }
            for i in 1..19 {
                let q = i as f32 / 20.;
                let p = (X * x + Z * s * 4.48).lerp(head - Y * 3., q);
                let d = X * 3.93 * (1. - q);
                beam(&mut self.enamel, p - d, p + d, 0.042, rope())?;
            }
        }
        for (i, (y, r, h)) in [
            (height * 0.62, 8., height * 0.39),
            (height * 0.92, 5.4, height * 0.27),
        ]
        .into_iter()
        .enumerate()
        {
            let arm = Z + X * (0.24 * side);
            let p = foot.lerp(head, y / height) + X * 0.34;
            beam(
                &mut self.enamel,
                p - arm * (r + 0.9),
                p + arm * (r + 0.9),
                0.28,
                timber(),
            )?;
            let cloth = |j: i32, k: i32| {
                let a = j as f32 / 12. - 1.;
                let t = k as f32 / 9.;
                let edge = (t.powi(6)) * (0.37 * (a * 22.).sin() + 0.68 * (a * 5.).cos());
                p + arm * (a * (r + 0.74 * t)) - Y * (h * t + edge)
                    + X * ((PI * t).sin() * (1.85 + 0.24 * (a * 32.).sin()) + 0.82 * t)
            };
            for j in (0..24).step_by(3) {
                hoop(&mut self.enamel, cloth(j, 0), Y, X, 0.21, 0.055, rope())?;
            }
            sail(canvas, cloth, (side > 0.) as usize * 2 + i)?;
        }
        self.dock_lantern(head + Y * 0.4, warm())
    }

    pub(super) fn quays(&mut self, form: Form) -> EngineResult<()> {
        if form == Form::CountHouse {
            for s in BOTH {
                self.pier(X * s * 4.3, 5.6, 0.95)?;
                self.post_lantern(X * s * 4.3 + Y * 2.7, 1.23, cold())?;
            }
            self.stone
                .add_box(Y * 6.09, Vec3::new(11., 1., 2.55), rgb(208, 201, 187))?;
            self.bronze
                .add_box(Y * 6.61, Vec3::new(11.45, 0.16, 2.88), gold())?;
            for i in 0..53 {
                let f = i as f32;
                let p = X * (3.25 + 1.1 * (f * 2.4).sin()) + Z * (1.82 + 0.72 * f.cos());
                self.bronze.append_translated(
                    &Mesh::cylinder(p, Y, 0.16, 0.28 + 0.23 * (f * 4.).sin(), 10, gold())?,
                    Vec3::ZERO,
                )?;
            }
            return Ok(());
        }
        let mouth = form == Form::SluiceArch;
        let r = if mouth { 4.1 } else { 3.3 };
        let h = if mouth { 3. } else { 2.35 };
        for s in BOTH {
            let p = X * s * r;
            self.stone
                .add_box(p + Y * h * 0.5, Vec3::new(1.19, h, 1.35), rgb(122, 86, 72))?;
            for y in [0.24, h - 0.18] {
                self.bronze
                    .add_box(p + Y * y, Vec3::new(1.32, 0.27, 1.51), iron())?;
            }
            self.post_lantern(p + Y * 2., 1.03, warm())?;
            if mouth {
                let q = p * 1.6;
                self.bronze.append_translated(
                    &Mesh::cylinder(q + Y * 2., Y, 0.68, 6., 18, teal())?,
                    Vec3::ZERO,
                )?;
                for y in [1., 2., 4., 5.] {
                    hoop(&mut self.bronze, q + Y * y, X, Z, 0.73, 0.15, gold())?;
                }
                beam(&mut self.bronze, q + Y * 4., p + Y * 4., 0.47, teal())?;
            }
        }
        for j in 0..25 {
            let a = PI * (j as f32 + 0.5) / 25.;
            let n = X * a.cos() + Y * a.sin();
            add_turned_box(
                &mut self.stone,
                Y * h + n * r,
                [n, Z.cross(n), Z],
                Vec3::new(0.59, (r + 0.5) * 0.064, 0.72 + 0.03 * (j % 2) as f32),
                dimmed(rgb(140, 101, 84), 0.84 + 0.08 * (j * 7 % 5) as f32),
            )?;
        }
        if mouth {
            for j in -6..=6 {
                let x = j as f32 * 0.55;
                let p = Y * (h + (r * r - x * x).sqrt()) + X * x;
                beam(
                    &mut self.bronze,
                    p,
                    p - Y * (1.46 + 0.49 * x.sin()),
                    0.13,
                    iron(),
                )?;
            }
            self.bronze
                .add_box(Y * (h + 1.35), Vec3::new(9., 0.23, 0.19), gold())?;
        }
        Ok(())
    }
}
