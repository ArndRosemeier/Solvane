use super::*;

// Two-sided panes share the canopy's clear-glass shading convention.
fn pane(m: &mut Mesh, corners: [Vec3; 4], [left, right]: [f32; 2]) -> EngineResult<()> {
    let n = (corners[1] - corners[0])
        .cross(corners[3] - corners[0])
        .normalize();
    let mut ids = Vec::new();
    for (q, uv) in corners
        .into_iter()
        .zip([[left, 0.], [right, 0.], [right, 1.], [left, 1.]])
    {
        let i = m.add_point(q)?;
        m.set_point_normal(i, n)?;
        m.set_point_color(i, rgba(49, 135, 156, 41))?;
        m.set_point_uv(i, uv)?;
        ids.push(i);
    }
    m.add_face(&ids)?;
    ids.reverse();
    m.add_face(&ids)
}

#[test]
fn an_arch_and_its_glass_are_both_scanned_and_never_overlap() -> EngineResult<()> {
    let mut art = Art::default();
    let at = frame(Vec3::ZERO, 0.);
    let mut hall = Hall { art: &mut art, at, f: Fabric::default() };
    hall.window(0., H, false)?;
    let Fabric { enamel, glass, .. } = hall.f;
    assert!(glass.face_count() > 0 && enamel.face_count() > 0);
    art.add(enamel, at);
    let opaque = art.near().count();
    art.glass(glass, at);
    assert!(art.near().count() > opaque);
    let mut world = World::new();
    for (place, piece) in art.near() {
        world.place_prepared(piece.clone(), place)?;
    }
    world.find_z_fighting().assert_clean();
    Ok(())
}

impl Hall<'_> {
    pub(super) fn galleries(&mut self, works: &[collection::Work]) -> EngineResult<()> {
        self.paving()?;
        for (r, w) in [
            (3.9, 0.045),
            (4.1, 0.09),
            (9.8, 0.07),
            (13., 0.05),
            (14., 0.09),
        ] {
            hoop(&mut self.f.metal, r, 0.008, w, brass())?;
        }
        for i in 0..16 {
            let a = i as f32 * TAU / 16.;
            let l = if i % 2 == 0 { 3.9 } else { 2.25 };
            for side in [-1., 1.] {
                beam(
                    &mut self.f.metal,
                    p(a, l, 0.012),
                    p(a + side * 0.39, 0.93, 0.012),
                    0.041,
                    brass(),
                )?;
            }
        }
        for level in 0..3 {
            let y = level as f32 * H;
            self.floor(level, y)?;
            for bay in 0..6 {
                let a = bay as f32 * TAU / 6.;
                self.window(a, y, level == 0 && bay == 0)?;
                self.hang(&works[level * 6 + bay], a + PI / 6., y)?;
                for s in [-1., 1.] {
                    self.pilaster(a + s * STEP * 2., y)?;
                }
            }
            for (dy, r, d) in [
                (0.23, R - 0.15, 0.19),
                (H - 0.48, R - 0.2, 0.16),
                (H - 0.12, R + 0.63, 0.25),
            ] {
                // At the first storey the broad outer band of the facade
                // already encloses the upper hoop.
                if level == 0 && (dy < 1. || r > R) {
                    continue;
                }
                hoop(&mut self.f.metal, r, y + dy, d, brass())?;
            }
        }
        Ok(())
    }

    fn floor(&mut self, level: usize, y: f32) -> EngineResult<()> {
        for i in 0..N {
            let b = i as f32 * STEP;
            let a = b + STEP * 0.5;
            let size = v(2. * (R + 0.57) * (STEP * 0.5).tan() + 0.012, H, 0.6);
            if (2..14).contains(&(i % 16)) {
                // Neighbouring wall blocks overlap at the bend. Stagger whole
                // columns so neither end shares a plane with its neighbour.
                let foot = y - if i % 2 == 0 { 0.008 } else { 0.020 };
                add_box(
                    &mut self.f.stone,
                    &frame(p(a, R + 0.28, foot), a).to_matrix(),
                    size,
                    cream(),
                )?;
            }
            if level != 0 || (2..N - 2).contains(&i) {
                self.solid(frame(p(a, R + 0.28, y + H * 0.5), a), size * 0.5);
            }
            if level == 0 {
                continue;
            }
            self.segment(
                b,
                RIM,
                R + 0.1,
                y,
                0.38,
                if i % 2 == 0 {
                    rgb(85, 104, 108)
                } else {
                    rgb(78, 93, 97)
                },
            )?;
            self.solid(
                frame(p(a, (RIM + R) * 0.5, y - 0.19), a),
                v(0.57, 0.19, (R - RIM) * 0.5 + 0.025),
            );
            let gap = (69..75).contains(&i);
            let landing = if level == 1 {
                gap
            } else {
                (21..27).contains(&i)
            };
            if !landing {
                self.rail(p(b, RIM + 0.07, y), p(b + STEP, RIM + 0.07, y), true)?;
            }
        }
        if level > 0 {
            for (r, dy, w) in [
                (RIM, -0.32, 0.14),
                (RIM, -0.06, 0.084),
                (RIM + 1., 0.01, 0.04),
                (R - 1.6, 0.01, 0.045),
            ] {
                hoop(&mut self.f.metal, r, y + dy, w, brass())?;
            }
        }
        Ok(())
    }

    fn pilaster(&mut self, a: f32, y: f32) -> EngineResult<()> {
        // Join the foot to the capital below inside the slab, clear of
        // both courses of the wall and of the polished gallery floor.
        const LAP: f32 = 0.028;
        for (dy, d, h, c) in [
            (-LAP, 0.9, 0.56 + LAP, deep()),
            (0.56, 0.78, 0.12, brass()),
            (0.68, 0.59, 4.52, deep()),
            (5.2, 0.77, 0.17, brass()),
            (5.37, 0.94, H - 5.37 - LAP, deep()),
        ] {
            add_box(
                &mut self.f.enamel,
                &frame(p(a, R + 0.1, y + dy), a).to_matrix(),
                v(d, h, d + 0.65),
                c,
            )?;
        }
        for r in [R - 0.54, R + 0.74] {
            beam(
                &mut self.f.metal,
                p(a, r, y + 0.6),
                p(a, r, y + 5.25),
                0.093,
                brass(),
            )?;
        }
        let q = p(a, R - 0.79, y + 3.38);
        self.f
            .light
            .add_box(q, v(0.17, 0.55, 0.17), rgb(255, 187, 78))?;
        for s in [-1., 1.] {
            self.f
                .metal
                .add_box(q + UP * s * 0.31, v(0.32, 0.08, 0.32), brass())?;
        }
        Ok(())
    }

    fn window(&mut self, a: f32, y: f32, door: bool) -> EngineResult<()> {
        let tangent = p(a + PI / 2., 1., 0.);
        let point = |x: f32, h| p(a, R + 0.13, y + h) + tangent * x;
        let r = 2.14;
        let base = 3.48;
        let top = |i: usize| {
            let t = PI * i as f32 / 16.;
            point(r * t.cos(), base + r * t.sin())
        };
        for i in 0..16 {
            let (q, b) = (top(i), top(i + 1));
            beam(&mut self.f.metal, q, b, 0.27, brass())?;
            let cap = |mut q: Vec3| {
                q.y = y + H;
                q
            };
            for n in [-1., 1.] {
                quad(
                    &mut self.f.enamel,
                    &Mat4::IDENTITY,
                    [q, b, cap(b), cap(q)],
                    p(a, n, 0.),
                    deep(),
                )?;
            }
            if door {
                continue;
            }
            // Glass below, enamel above: both end on the same brass arc.
            // Keep the shader's edge highlight at the two jambs only.
            let sill = |v: Vec3| v.with_y(y);
            let u = |v: Vec3| 2.5 + (v - point(0., 0.)).dot(tangent) / (2. * r);
            pane(&mut self.f.glass, [sill(b), sill(q), q, b], [u(b), u(q)])?;
            if i % 2 == 0 {
                beam(&mut self.f.metal, point(0., base), q, 0.063, brass())?;
            }
        }
        if !door {
            for x in [-1.4, -0.7, 0., 0.7, 1.4] {
                beam(
                    &mut self.f.metal,
                    point(x, 0.),
                    point(x, base),
                    0.074,
                    brass(),
                )?;
            }
            beam(
                &mut self.f.metal,
                point(-r, base),
                point(r, base),
                0.12,
                brass(),
            )?;
        } else {
            self.solid(frame(point(0., 5.92), a), v(r, 0.27, 0.32));
        }
        Ok(())
    }

    pub(super) fn dome(&mut self) -> EngineResult<()> {
        let height = 3. * H;
        let roof = |a: f32, j: usize| {
            let t = j as f32 * 1.49 / 12.;
            p(a, (R + 0.42) * t.cos(), height + RISE * t.sin())
        };
        for i in 0..48 {
            let a = TAU * i as f32 / 48.;
            let b = a + TAU / 48.;
            for j in 0..12 {
                let (u, w) = (roof(a, j), roof(a, j + 1));
                pane(&mut self.f.glass, [u, roof(b, j), roof(b, j + 1), w], [2., 3.])?;
                beam(
                    &mut self.f.metal,
                    u,
                    w,
                    if i % 2 == 0 { 0.19 } else { 0.07 },
                    brass(),
                )?;
                if j % 3 == 0 {
                    beam(&mut self.f.enamel, u, roof(b, j), 0.22, deep())?;
                }
            }
        }
        self.f.metal.append_translated(
            &Mesh::cylinder(UP * (height + 7.61), UP, 1.51, 0.29, 32, brass())?,
            Vec3::ZERO,
        )?;
        beam(&mut self.f.metal, UP * 14.5, UP * 28., 0.1, brass())?;
        let sun = UP * 14.6;
        self.f
            .light
            .append_translated(&Mesh::ball(sun, 0.58, rgb(255, 188, 82))?, Vec3::ZERO)?;
        self.lamp(sun, 12., 16.);
        for (i, r) in [1.65, 2.95, 4.63].into_iter().enumerate() {
            let mut orbit = Mesh::new();
            hoop(&mut orbit, r, 0., 0.065, brass())?;
            orbit.append_translated(
                &Mesh::ball(
                    Vec3::Z * r,
                    0.24 + i as f32 * 0.09,
                    [cream(), brass(), rgb(57, 134, 182)][i],
                )?,
                Vec3::ZERO,
            )?;
            self.art.animate(
                orbit,
                self.place(frame(sun, 0.).with_pitch_deg([-26., 16., -15.][i])),
                Motion::Revolve(7. - i as f32 * 2.),
            );
        }
        Ok(())
    }
}
