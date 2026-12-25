use super::*;

impl Casting {
    /// A banner on a bar at `top`, held off the post whose middle stands
    /// `back` behind it. A negative `back` turns the cloth to face -Z.
    pub(super) fn banner(&mut self, top: Vec3, back: f32, s: f32, c: Color) -> EngineResult<()> {
        let (x, z) = (X * back.signum(), Z * back.signum());
        beam(&mut self.bronze, top - x * s, top + x * s, 0.12, gold())?;
        if back != 0. {
            for k in BOTH {
                let post = top - Z * back;
                beam(
                    &mut self.bronze,
                    top + x * (k * s * 0.45),
                    post,
                    0.09,
                    iron(),
                )?;
            }
        }
        // Wool in soft folds. `u` runs across (-0.5 to 0.5), `v` down (0 to 1).
        let point = |u: f32, v: f32| {
            top + s
                * (x * u * 1.52 - Y * v * (2.5 + 0.9 * u.abs())
                    + z * (0.14 * (u * 16. + v * 1.6).cos() + 0.18 * v))
        };
        self.wool(&point, z, c)?;
        // Cords on both folds and along the forked hem, and the tassels.
        let cord = |u: f32, v: f32| point(u, v) + z * (s * 0.018);
        for u in [-0.375, 0.375] {
            for j in 0..6 {
                let [a, b] = [j, j + 1].map(|j| cord(u, j as f32 / 6.));
                beam(&mut self.bronze, a, b, 0.026 * s, gold())?;
                if j > 0 {
                    boss(&mut self.bronze, a, 0.045 * s, gold())?;
                }
            }
        }
        for i in 0..24 {
            let [a, b] = [i, i + 1].map(|i| cord(i as f32 / 24. - 0.5, 1.));
            beam(&mut self.bronze, a, b, s * 0.04, gold())?;
            if i % 2 == 0 {
                let a = a.lerp(b, 0.5);
                beam(&mut self.bronze, a, a - Y * s * 0.15, s * 0.035, gold())?;
            }
        }
        // A sun sewn on each face: every stitch of it follows the folds, a
        // little proud of the wool so that no fold swallows it.
        for face in BOTH {
            let sewn = |turn: f32, r: f32| {
                let (across, up) = (turn.sin() * r, turn.cos() * r - 1.14);
                let u = across / 1.52;
                point(u, -up / (2.5 + 0.9 * u.abs())) + z * (face * s * 0.034)
            };
            for i in 0..32 {
                let [t, next] = [i, i + 1].map(|i| TAU * i as f32 / 32.);
                beam(
                    &mut self.bronze,
                    sewn(t, 0.32),
                    sewn(next, 0.32),
                    s * 0.04,
                    gold(),
                )?;
                if i % 4 == 0 {
                    let far = if i % 8 == 0 { 0.56 } else { 0.47 };
                    for j in 0..3 {
                        let [a, b] = [j, j + 1].map(|j| 0.32 + (far - 0.32) * j as f32 / 3.);
                        beam(&mut self.bronze, sewn(t, a), sewn(t, b), s * 0.036, gold())?;
                    }
                }
            }
        }
        Ok(())
    }

    /// The cloth of a banner over `point`, seen from both sides, its borders
    /// in a second colour and darker towards the hem, where the smoke of the
    /// hall and many hands have been.
    fn wool(&mut self, point: &dyn Fn(f32, f32) -> Vec3, face: Vec3, c: Color) -> EngineResult<()> {
        const ACROSS: usize = 32;
        const DOWN: usize = 10;
        let lay = |i: usize, j: usize| (i as f32 / ACROSS as f32 - 0.5, j as f32 / DOWN as f32);
        #[cfg(test)]
        crate::flicker::note(
            &[
                point(-0.5, 0.),
                point(0.5, 0.),
                point(-0.5, 1.),
                point(0.5, 1.),
            ],
            0.2,
        );
        for side in BOTH {
            let mut ids = Vec::with_capacity((ACROSS + 1) * (DOWN + 1));
            for j in 0..=DOWN {
                for i in 0..=ACROSS {
                    let (u, v) = lay(i, j);
                    let e = 0.01;
                    let across = point(u + e, v) - point(u - e, v);
                    let down = point(u, v + e) - point(u, v - e);
                    let n = across.cross(down).normalize();
                    let n = if n.dot(face) * side < 0. { -n } else { n };
                    let base = if (4..=ACROSS - 4).contains(&i) {
                        c
                    } else {
                        gold()
                    };
                    let worn = 1. - 0.45 * v * v;
                    let id = self.cloth.add_point(point(u, v))?;
                    self.cloth.set_point_color(id, forms::dimmed(base, worn))?;
                    self.cloth.set_point_normal(id, n)?;
                    ids.push(id);
                }
            }
            // Which way round faces `face`.
            let flip = {
                let (a, b, d) = (point(0., 0.4), point(0.03, 0.4), point(0., 0.5));
                (b - a).cross(d - a).dot(face) * side < 0.
            };
            for j in 0..DOWN {
                for i in 0..ACROSS {
                    let a = j * (ACROSS + 1) + i;
                    let [a, b, c, d] = [a, a + 1, a + ACROSS + 2, a + ACROSS + 1].map(|k| ids[k]);
                    if flip {
                        self.cloth.add_quad(a, d, c, b)?;
                    } else {
                        self.cloth.add_quad(a, b, c, d)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Five cut shards out of one foot, the middle one the tallest.
    pub(super) fn crystal(&mut self, foot: Vec3, s: f32, col: Color) -> EngineResult<()> {
        for (lean, out, tall, thick) in [
            (0.04, 0.05, 2.25, 0.3),
            (-0.5, 0.33, 1.3, 0.2),
            (0.55, 0.36, 1.45, 0.22),
            (0.2, -0.3, 0.95, 0.17),
            (-0.3, -0.34, 0.75, 0.15),
        ] {
            // The small ones lean away before and behind as well.
            let z = if tall < 1. { out * 1.1 } else { -0.12 * lean };
            let a = foot + (X * lean * 0.62 + Z * z) * s;
            let b = a + (X * lean * 0.8 + Y * tall + Z * z * 0.9) * s;
            shard(&mut self.light, a - Y * 0.1 * s, b, thick * s, col)?;
        }
        Ok(())
    }

    pub(super) fn crystals(&mut self, pool: bool) -> EngineResult<()> {
        let span = if pool { 9. } else { 6.5 };
        for k in BOTH {
            for j in BOTH {
                let p = X * (k * span) + Z * j * 4.4;
                self.pier(p, 2.1, 1.02)?;
                self.crystal(p + Y * 2.1, if j == k { 1.86 } else { 1.12 }, cold())?;
            }
            if pool {
                let foot = X * k * span;
                for u in [-0.56, 0., 0.56] {
                    let p = foot + X * u;
                    rib(
                        &mut self.bronze,
                        [
                            (p + Y * 18., 0.23),
                            (p + Y * 6., 0.23),
                            (p - X * k * 1.1 + Y * 5., 0.23),
                            (p - X * k * 1.1 + Y * 3.1, 0.23),
                        ],
                        gold(),
                    )?;
                }
                jewel(&mut self.light, foot - X * k * 1.1 + Y * 2.8, 0.31, cold())?;
            }
            self.lamps
                .push((X * k * (span - 1.6) + Y * 3.6, cold(), 6., 11.));
        }
        Ok(())
    }

    pub(super) fn broken(&mut self) -> EngineResult<()> {
        // Reclaimed beams and a broken arc propped against the side of the hall.
        for k in BOTH {
            let a = X * k * 7. - Z * 4.;
            let b = a + Z * 8.;
            self.pier(a, 4.2, 0.83)?;
            self.pier(b, 3.8, 0.83)?;
            for d in [0., 1.4] {
                beam(
                    &mut self.bronze,
                    a + Y * 4. - X * k * d,
                    b + Y * 3.7 - X * k * d,
                    0.19,
                    iron(),
                )?;
            }
            for i in 0..8 {
                let v = a + Z * i as f32 + Y * (4. - i as f32 * 0.04);
                let d = X * k * 1.9 - Y * 0.17;
                let end = v + Z * 0.95;
                sheet(
                    &mut self.enamel,
                    [v, end, end - d, v - d],
                    if i % 2 == 0 {
                        rgb(141, 57, 29)
                    } else {
                        rgb(195, 132, 54)
                    },
                )?;
            }
            hoop(
                &mut self.bronze,
                a + Z * 2. + Y * 1.8,
                Y,
                Z,
                1.72,
                0.24,
                gold(),
            )?;
            self.crystal(b + Y * 3.76, 0.68, warm())?;
        }
        Ok(())
    }

    pub(super) fn balance(&mut self) -> EngineResult<()> {
        for k in BOTH {
            let base = X * k * 7. - Z * 4.;
            self.pier(base, 6.6, 1.12)?;
            self.banner(base + Y * 5.7 + Z, 1., 1.38, teal())?;
            let a = base + Y * 7.6;
            hoop(&mut self.bronze, a, X, Y, 1.41, 0.2, gold())?;
            for j in BOTH {
                let q = a + X * j * 1.4;
                let bottom = q - Y * (1.4 + k * j * 0.69);
                beam(&mut self.bronze, q, bottom, 0.108, iron())?;
                jewel(&mut self.light, bottom, 0.29, warm())?;
            }
            self.lamps.push((base + Y * 5. + Z * 2., warm(), 5., 11.));
        }
        beam(
            &mut self.bronze,
            Y * 7.6 - Z * 4. - X * 7.,
            Y * 7.6 - Z * 4. + X * 7.,
            0.28,
            gold(),
        )?;
        let p = Y * 6.4 - Z * 4.;
        hoop(&mut self.light, p, X, Y, 1.16, 0.075, warm())?;
        beam(&mut self.bronze, p - Y * 1.16, p + Y * 1.16, 0.09, iron())?;
        boss(&mut self.bronze, p, 0.73, iron())
    }

    fn corona(&mut self, o: Vec3, s: f32) -> EngineResult<()> {
        let rim = |i: usize| {
            let a = TAU * i as f32 / 56.;
            X * a.cos() + Y * a.sin()
        };
        for i in 0..56 {
            let d = rim(i);
            let e = rim(i + 1);
            // A black convex lens. Gold survives only on the edge.
            for k in BOTH {
                let c = o + Z * k * s * 1.18;
                let a = o + d * 4.32 * s;
                let b = o + e * 4.32 * s;
                let m = &mut self.lens;
                let ids = [c, a, b].map(|v| {
                    let idx = m.add_point(v)?;
                    m.set_point_color(idx, rgb(3, 5, 9))?;
                    Ok::<_, EngineError>(idx)
                });
                let [c, a, b] = ids;
                let (c, a, b) = (c?, a?, b?);
                if k > 0. {
                    m.add_triangle(c, a, b)?;
                } else {
                    m.add_triangle(c, b, a)?;
                }
            }
            let len = match i % 4 {
                0 => 9.6,
                2 => 8.1,
                _ => 6.93,
            };
            rib(
                &mut self.bronze,
                [
                    (o + d * 5.4 * s, 0.26 * s),
                    (o + d * 6.26 * s, 0.31 * s),
                    (o + d * len * s, 0.012),
                ],
                if i % 2 == 0 { gold() } else { rgb(154, 84, 38) },
            )?;
            if i % 4 == 0 {
                beam(
                    &mut self.light,
                    o + (d * 4.54 + Z * 0.09) * s,
                    o + (d * 6.22 + Z * 0.09) * s,
                    0.055 * s,
                    warm(),
                )?;
                jewel(
                    &mut self.light,
                    o + (d * 5.65 + Z * 0.32) * s,
                    0.14 * s,
                    warm(),
                )?;
            }
        }
        for r in [4.46, 5.63, 6.17] {
            hoop(&mut self.bronze, o, X, Y, r * s, 0.19 * s, gold())?;
        }
        hoop(&mut self.light, o, X, Y, 4.32 * s, 0.16 * s, warm())
    }

    pub(super) fn orrery(&mut self, s: f32) -> EngineResult<()> {
        let o = Y * (16.8 * s);
        self.corona(o, s)?;
        for k in BOTH {
            for side in BOTH {
                let p = (X * k * 13.8 + Z * side * 8.6) * s;
                self.pier(p, 18. * s, 2.06 * s)?;
                let q = p + Y * 18. * s;
                let hung = q + Z * 1.98 * s - Y * 1.4 * s;
                self.banner(hung, 1.98 * s, 3.4 * s, teal())?;
                self.crystal(q, 1.65 * s, cold())?;
                let hook = o + X * k * 5.54 * s;
                let link = |i| {
                    let u = i as f32 / 20.;
                    q.lerp(hook, u) - Y * 5.4 * s * u * (1. - u)
                };
                for i in 0..20 {
                    let a = link(i);
                    let b = link(i + 1);
                    for v in BOTH {
                        let shift = if i % 2 == 0 { Y } else { Z };
                        let mid = (a + b) * 0.5 + shift * v * 0.18 * s;
                        beam(&mut self.bronze, a, mid, 0.108 * s, iron())?;
                        beam(&mut self.bronze, mid, b, 0.108 * s, iron())?;
                    }
                }
                self.lamps
                    .push((p + Y * 10. * s - X * k * 3. * s, cold(), 10. * s, 20. * s));
            }
            // Rake across the gold rays, clear of the face of the lens.
            self.lamps
                .push((o + (X * k * 7. + Z * 3.) * s, warm(), 15. * s, 20. * s));
            if s > 0.9 {
                // Reflected blue light reveals the vault beyond the rig.
                self.lamps.push((
                    X * k * 11. + Y * 10. - Z * 24.,
                    rgb(115, 163, 183),
                    36.,
                    31.,
                ));
            }
        }
        let hub = Y * (5. + 3.45 * s);
        for i in 0..3 {
            let r = (5.4 + 2.35 * i as f32) * s;
            let v = (Z + Y * (i as f32 - 1.) * 0.21).normalize();
            hoop(&mut self.bronze, hub, X, v, r, 0.17 * s, gold())?;
            let t = 1.2 + 2.3 * i as f32;
            let p = hub + (X * t.cos() + v * t.sin()) * r;
            beam(&mut self.bronze, hub, p, 0.12 * s, gold())?;
            boss(&mut self.bronze, p, 0.78 * s, gold())?;
            hoop(&mut self.light, p, X, v, 1.01 * s, 0.05 * s, warm())?;
        }
        rib(
            &mut self.bronze,
            [
                (hub - Y * s * 2.1, 0.04),
                (hub - Y * 0.6 * s, 1.14 * s),
                (hub, 0.76 * s),
                (hub + Y * 1.38 * s, 0.08),
            ],
            gold(),
        )?;
        self.lamps.push((hub - Y * 2.5 * s, warm(), 9., 16.));
        Ok(())
    }
}
