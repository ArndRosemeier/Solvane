//! What the cellars are furnished with: arches that follow the rock, barred
//! and shelved recesses, casks, bottles, tombs, roses and the briar itself.
use super::*;

/// A direction on the level, `a` radians round from +x towards +z.
pub(super) fn round(a: f32) -> Vec3 {
    v(a.cos(), 0., a.sin())
}

/// A smooth line through all of `path`, finely stepped.
pub(super) fn bent(path: &[(Vec3, f32)]) -> [(Vec3, f32); 44] {
    let at = |i: isize| path[i.clamp(0, path.len() as isize - 1) as usize];
    std::array::from_fn(|k| {
        let u = k as f32 / 43. * (path.len() - 1) as f32;
        let i = (u as usize).min(path.len() - 2);
        let t = u - i as f32;
        let i = i as isize;
        let [a, b, c, d] = [i - 1, i, i + 1, i + 2].map(at);
        let p = b.0
            + (c.0 - a.0) * (0.5 * t)
            + (a.0 * 2. - b.0 * 5. + c.0 * 4. - d.0) * (0.5 * t * t)
            + (b.0 * 3. - a.0 - c.0 * 3. + d.0) * (0.5 * t * t * t);
        (p, b.1 + (c.1 - b.1) * t)
    })
}

impl Room<'_> {
    /// A box of `half` metres that stops walkers, its z turned to `out`.
    pub(super) fn stop(&mut self, c: Vec3, out: Vec3, half: Vec3) {
        let at = Place::new(c.x, c.y, c.z).with_yaw_deg(flat::yaw_of(out));
        self.m.turned.push((at, half));
    }

    /// An arch of single stones along the rock itself, across a vault whose
    /// middle at the springing is `c`: `deep` into the room, `wide` along it.
    /// Says where its two feet stand, or nothing where the wall is open.
    pub(super) fn arch(
        &mut self,
        c: Vec3,
        across: Vec3,
        most: f32,
        [deep, wide]: [f32; 2],
        brick: bool,
    ) -> EngineResult<Option<[Vec3; 2]>> {
        const RAYS: usize = 25;
        let to = |i: usize| {
            let a = PI * i as f32 / (RAYS - 1) as f32;
            across * a.cos() + Y * a.sin()
        };
        let found: Vec<f32> = (0..RAYS).map(|i| self.reach(c, to(i), most)).collect();
        if found.iter().any(|r| *r >= most || *r < 0.6) {
            return Ok(None);
        }
        // The rock is rough: the arch runs clear of its bumps, smoothly.
        let near = |r: &[f32], i: usize, f: &dyn Fn(f32, f32) -> f32| {
            let part = &r[i.saturating_sub(1)..=(i + 1).min(RAYS - 1)];
            part.iter().copied().reduce(f).unwrap_or(r[i])
        };
        let low: Vec<f32> = (0..RAYS).map(|i| near(&found, i, &f32::min)).collect();
        let even: Vec<f32> = (0..RAYS)
            .map(|i| {
                let part = &low[i.saturating_sub(2)..=(i + 2).min(RAYS - 1)];
                part.iter().sum::<f32>() / part.len() as f32
            })
            .collect();
        let line: Vec<Vec3> = (0..RAYS)
            .map(|i| c + to(i) * (even[i] - deep * 0.2))
            .collect();
        let along = across.cross(Y);
        let size = if brick { 0.34 } else { 0.72 };
        let mut left = 0.;
        for pair in line.windows(2) {
            let (a, d) = (pair[0], pair[1] - pair[0]);
            let long = d.length();
            left += long / size;
            let n = left.floor().max(1.);
            left -= n;
            let way = d / long;
            for k in 0..n as usize {
                if self.rng.f32() < 0.025 {
                    continue;
                }
                let p = a + d * ((k as f32 + 0.5) / n);
                let half = v(
                    long / n * 0.5 - 0.012,
                    deep * 0.5 * self.rng.range([0.93, 1.05]),
                    wide * 0.5 * self.rng.range([0.96, 1.02]),
                );
                let axes = [way, along.cross(way).normalize(), along];
                let shade = self.rng.range([0.62, 1.12]);
                self.lay(p, axes, half, brick, shade)?;
            }
        }
        Ok(Some([line[0], line[RAYS - 1]]))
    }

    /// A pier of dressed blocks from the floor up to `head`, against a wall
    /// or round a rock pillar, with a wider foot and a wider cap.
    pub(super) fn pier(&mut self, head: Vec3, out: Vec3, half: [f32; 2]) -> EngineResult<()> {
        let Some(floor) = self
            .ground(v(head.x, 0., head.z))
            .or_else(|| self.ground(head - Y * 2.))
        else {
            return Ok(());
        };
        let (side, up) = (Y.cross(out), head.y - floor);
        let n = (up / 0.62).round().max(1.) as usize;
        let h = up / n as f32;
        for i in 0..n {
            let more = if i == 0 {
                0.16
            } else if i + 1 == n {
                0.12
            } else {
                0.
            };
            let size = v(half[0] + more, h * 0.5 - 0.008, half[1] + more);
            let c = dimmed(
                limestone(),
                self.rng.range([0.66, 1.02]) * if i == 0 { 0.8 } else { 1. },
            );
            let p = v(head.x, floor + h * (i as f32 + 0.5), head.z);
            block(
                &mut self.m.stone,
                p,
                [side, Y, out],
                size,
                0.05,
                &mut self.rng,
                c,
            )?;
        }
        self.stop(
            v(head.x, floor + up * 0.5, head.z),
            out,
            v(half[0], up * 0.5, half[1]),
        );
        Ok(())
    }

    /// A recess built out from the wall at `p`, facing `out`: brick piers, an
    /// arch as deep as the recess and the wall over it. `point` is 0 for a
    /// round arch and 1 for a lancet.
    pub(super) fn recess(
        &mut self,
        p: Vec3,
        out: Vec3,
        [wide, high, deep]: [f32; 3],
        point: f32,
        brick: bool,
    ) -> EngineResult<()> {
        let side = Y.cross(out);
        // Neighbours share their jambs: no two of their faces in one plane.
        let near: Vec<_> = (self.recesses.iter())
            .filter(|(q, _)| q.distance(p) < wide + 3.)
            .map(|r| r.1)
            .collect();
        let step = (0..).find(|k| !near.contains(k)).unwrap_or(0);
        self.recesses.push((p, step));
        let proud = 0.026 * step as f32;
        let p = p + Y * proud + out * proud;
        let spring = high - wide * if point > 0.5 { 0.72 } else { 0.5 };
        let (mid, half) = (p + out * (deep * 0.5 - 0.35), deep * 0.5 + 0.35);
        for k in BOTH {
            let q = mid + side * (k * (wide * 0.5 + 0.32));
            let foot = dimmed(limestone(), self.rng.range([0.6, 0.85]));
            let size = v(0.4, 0.42, half + 0.09);
            block(
                &mut self.m.stone,
                q + Y * 0.3,
                [side, Y, out],
                size,
                0.05,
                &mut self.rng,
                foot,
            )?;
            let rows = ((spring - 0.72) / 0.46).round().max(1.) as usize;
            let h = (spring - 0.72) / rows as f32;
            for i in 0..rows {
                let shade = self.rng.range([0.66, 1.08]);
                let size = v(0.32, h * 0.5 - 0.006, half + self.rng.range([-0.01, 0.01]));
                let at = q + Y * (0.72 + h * (i as f32 + 0.5));
                self.lay(at, [side, Y, out], size, brick, shade)?;
            }
            let cap = dimmed(limestone(), self.rng.range([0.8, 1.]));
            let size = v(0.41, 0.1, half + 0.07);
            block(
                &mut self.m.stone,
                q + Y * (spring + 0.02),
                [side, Y, out],
                size,
                0.03,
                &mut self.rng,
                cap,
            )?;
            self.stop(q + Y * high * 0.5, out, v(0.34, high * 0.5, half));
        }
        let line = arc_line(14, wide * 0.5 + 0.17, high - spring + 0.1, point);
        for pair in line.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|(x, y)| mid + side * x + Y * (spring + 0.1 + y));
            let way = (b - a).normalize();
            let shade = self.rng.range([0.7, 1.15]);
            let size = v(a.distance(b) * 0.5 - 0.008, 0.19, half + 0.03);
            self.lay(
                (a + b) * 0.5,
                [way, out.cross(way).normalize(), out],
                size,
                brick,
                shade,
            )?;
            // The wall that stands on the arch, up to a level course.
            let (low, top) = (a.y.max(b.y) - p.y, high + 0.52);
            let x = (pair[0].0 + pair[1].0) * 0.5;
            let across = (pair[0].0 - pair[1].0).abs() * 0.5;
            if across > 0.03 && top - low > 0.04 {
                let shade = self.rng.range([0.6, 0.95]);
                let at = mid + side * x + Y * (p.y + (low + top) * 0.5) - Y * mid.y;
                let size = v(across - 0.004, (top - low) * 0.5, half - 0.03);
                self.lay(at, [side, Y, out], size, brick, shade)?;
            }
        }
        let n = (wide / 0.8).round() as usize + 1;
        for i in 0..n {
            let step = (wide + 1.3) / n as f32;
            let x = step * (i as f32 + 0.5) - (wide + 1.3) * 0.5;
            let c = dimmed(limestone(), self.rng.range([0.7, 1.]));
            let size = v(step * 0.5 - 0.01, 0.11, half + 0.08);
            block(
                &mut self.m.stone,
                mid + side * x + Y * (high + 0.6),
                [side, Y, out],
                size,
                0.03,
                &mut self.rng,
                c,
            )?;
        }
        Ok(())
    }

    /// Iron bars that fill a round-headed opening at `p`; `ajar` swings them
    /// open on their left post by so many degrees.
    pub(super) fn bars(
        &mut self,
        p: Vec3,
        out: Vec3,
        [wide, high]: [f32; 2],
        ajar: f32,
    ) -> EngineResult<()> {
        let side = Y.cross(out);
        let (s, c) = ajar.to_radians().sin_cos();
        let leaf = side * c + out * s;
        let hinge = p - side * (wide * 0.5);
        let n = (wide / 0.21).round() as usize;
        let spring = high - wide * 0.5;
        let top = |x: f32| {
            spring
                + ((wide * 0.5).powi(2) - (x - wide * 0.5).powi(2))
                    .max(0.)
                    .sqrt()
        };
        for i in 0..=n {
            // The outermost are let into the feet of the jambs.
            let x = (wide * i as f32 / n as f32).clamp(0.07, wide - 0.07);
            let q = hinge + leaf * x;
            let iron = dimmed(old_iron(), self.rng.range([0.7, 1.1]));
            beam(
                &mut self.m.bronze,
                q + Y * 0.06,
                q + Y * (top(x) - 0.03),
                0.05,
                iron,
            )?;
        }
        for y in [0.24, spring * 0.52, spring] {
            let half = v(wide * 0.5 - 0.02, 0.045, 0.02);
            let axes = [leaf, Y, leaf.cross(Y)];
            add_turned_box(
                &mut self.m.bronze,
                hinge + leaf * wide * 0.5 + Y * y,
                axes,
                half,
                old_iron(),
            )?;
        }
        let lock = hinge + leaf * (wide - 0.18) + Y * (spring * 0.52 + 0.02);
        add_turned_box(
            &mut self.m.bronze,
            lock,
            [leaf, Y, leaf.cross(Y)],
            v(0.13, 0.15, 0.05),
            dimmed(old_iron(), 0.8),
        )?;
        self.stop(
            hinge + leaf * wide * 0.5 + Y * high * 0.5,
            leaf.cross(Y),
            v(wide * 0.5, high * 0.5, 0.07),
        );
        Ok(())
    }

    /// A great cask on its cradle, its head towards `out`.
    pub(super) fn tun(&mut self, p: Vec3, out: Vec3, r: f32, long: f32) -> EngineResult<()> {
        let side = Y.cross(out);
        let c = p + Y * (r + 0.42);
        let back = c - out * (long * 0.5);
        let swell = |t: f32| r * (1. - 0.13 * (2. * t - 1.) * (2. * t - 1.));
        let mut profile = vec![(0.13, swell(0.) - 0.09, 0.), (0., swell(0.) - 0.07, 0.)];
        for i in 0..=8 {
            let t = i as f32 / 8.;
            profile.push((t * long, swell(t), 0.016));
        }
        profile.push((long, swell(1.) - 0.08, 0.));
        profile.push((long - 0.13, swell(1.) - 0.09, 0.));
        let tone: Vec<f32> = (0..30).map(|_| self.rng.range([0.62, 1.05])).collect();
        lathe(&mut self.m.enamel, back, [out, side], &profile, 30, |k| {
            dimmed(oak(), tone[k])
        })?;
        for t in [0.05, 0.2, 0.34, 0.66, 0.8, 0.95] {
            let iron = dimmed(old_iron(), self.rng.range([0.7, 1.]));
            hoop(
                &mut self.m.bronze,
                back + out * (t * long),
                side,
                Y,
                swell(t) + 0.004,
                0.055,
                iron,
            )?;
        }
        // The head: a cross board, the tap, and a chalked tally.
        let face = c + out * (long * 0.5 - 0.1);
        beam(
            &mut self.m.enamel,
            face - side * r * 0.76,
            face + side * r * 0.76,
            0.17,
            dimmed(oak(), 0.7),
        )?;
        let tap = c + out * (long * 0.5 - 0.1) - Y * r * 0.62;
        beam(
            &mut self.m.bronze,
            tap,
            tap + out * 0.34,
            0.09,
            rgb(150, 112, 62),
        )?;
        beam(
            &mut self.m.bronze,
            tap + out * 0.27,
            tap + out * 0.27 - Y * 0.16,
            0.06,
            rgb(150, 112, 62),
        )?;
        let marks = 3 + (self.rng.f32() * 4.) as usize;
        for i in 0..marks {
            let q = face + side * (0.13 * i as f32 - 0.3) + Y * r * 0.4 - out * 0.015;
            beam(
                &mut self.m.cloth,
                q,
                q + Y * 0.24 + side * 0.02,
                0.026,
                rgb(196, 192, 180),
            )?;
        }
        for t in [0.2, 0.8] {
            let q = p + out * (long * (t - 0.5));
            for k in BOTH {
                let a = q + side * (k * r * 0.92) + Y * 0.02;
                beam(
                    &mut self.m.enamel,
                    a,
                    q + side * (k * r * 0.38) + Y * 0.62,
                    0.26,
                    dimmed(oak(), 0.62),
                )?;
            }
            beam(
                &mut self.m.enamel,
                q - side * r + Y * 0.14,
                q + side * r + Y * 0.14,
                0.27,
                dimmed(oak(), 0.55),
            )?;
        }
        self.stop(p + Y * r, out, v(r * 0.9, r + 0.3, long * 0.5));
        Ok(())
    }

    /// One bottle from its foot at `p` along `way`.
    pub(super) fn bottle(&mut self, p: Vec3, way: Vec3, size: f32) -> EngineResult<()> {
        let tints = [
            rgb(44, 62, 36),
            rgb(58, 46, 26),
            rgb(34, 48, 40),
            rgb(78, 66, 38),
        ];
        let c = dimmed(
            tints[(self.rng.f32() * 4.) as usize % 4],
            self.rng.range([0.7, 1.3]),
        );
        let side = way.any_orthonormal_vector();
        let r = 0.05 * size;
        let profile = [
            (0., r * 0.94, 0.),
            (0.19 * size, r, 0.),
            (0.24 * size, r * 0.42, 0.),
            (0.32 * size, r * 0.36, 0.),
        ];
        lathe(&mut self.glass, p, [way, side], &profile, 6, |_| c)
    }

    /// A rack of bottles against a wall behind `p`, `wide` and `rows` high.
    pub(super) fn rack(&mut self, p: Vec3, out: Vec3, wide: f32, rows: usize) -> EngineResult<()> {
        let side = Y.cross(out);
        let (deep, step) = (0.52, 0.34);
        let high = 0.18 + step * rows as f32;
        let posts = (wide / 0.95).round() as usize;
        for i in 0..=posts {
            let x = wide * (i as f32 / posts as f32 - 0.5);
            for z in [0.06, deep] {
                let q = p + side * x + out * z;
                beam(
                    &mut self.m.enamel,
                    q - Y * 0.04,
                    q + Y * (high + 0.1),
                    0.085,
                    dimmed(oak(), self.rng.range([0.5, 0.8])),
                )?;
            }
        }
        for row in 0..=rows {
            let y = 0.16 + step * row as f32;
            for z in [0.13, deep - 0.09] {
                let a = p + out * z + Y * y;
                beam(
                    &mut self.m.enamel,
                    a - side * (wide * 0.5),
                    a + side * (wide * 0.5),
                    0.05,
                    dimmed(oak(), self.rng.range([0.6, 0.95])),
                )?;
            }
            if row == rows {
                break;
            }
            let n = (wide / 0.125) as usize;
            for i in 0..n {
                if self.rng.f32() < 0.42 {
                    continue;
                }
                let x = wide * ((i as f32 + 0.5) / n as f32 - 0.5);
                let q = p + side * x + out * self.rng.range([0.1, 0.2]) + Y * (y + 0.075);
                self.bottle(q, out, 1.12)?;
            }
        }
        self.stop(
            p + out * deep * 0.5 + Y * high * 0.5,
            out,
            v(wide * 0.5, high * 0.5, deep * 0.5),
        );
        Ok(())
    }

    /// Shelves of jars and crocks against the wall behind `p`.
    pub(super) fn larder(&mut self, p: Vec3, out: Vec3, wide: f32) -> EngineResult<()> {
        let side = Y.cross(out);
        for x in [-0.5, 0., 0.5] {
            for z in [0.07, 0.5] {
                let q = p + side * (x * wide) + out * z;
                beam(
                    &mut self.m.enamel,
                    q - Y * 0.04,
                    q + Y * 2.3,
                    0.09,
                    dimmed(oak(), 0.6),
                )?;
            }
        }
        for row in 0..4 {
            let y = 0.3 + 0.58 * row as f32;
            let half = v(wide * 0.5 + 0.06, 0.025, 0.27);
            add_turned_box(
                &mut self.m.enamel,
                p + out * 0.29 + Y * y,
                [side, Y, out],
                half,
                dimmed(oak(), self.rng.range([0.6, 0.85])),
            )?;
            if row == 3 {
                continue;
            }
            let mut x = -wide * 0.5 + 0.18;
            while x < wide * 0.5 - 0.14 {
                let r = self.rng.range([0.075, 0.135]);
                if self.rng.f32() < 0.78 {
                    let q = p + side * x + out * self.rng.range([0.22, 0.36]) + Y * (y + 0.025);
                    self.jar(q, r)?;
                }
                x += r * 2. + self.rng.range([0.03, 0.12]);
            }
        }
        self.stop(p + out * 0.28 + Y * 1.1, out, v(wide * 0.5, 1.1, 0.28));
        Ok(())
    }

    fn jar(&mut self, p: Vec3, r: f32) -> EngineResult<()> {
        let h = r * self.rng.range([2., 3.]);
        let clay = self.rng.f32() < 0.45;
        let tints = [
            rgb(120, 92, 40),
            rgb(96, 104, 52),
            rgb(132, 74, 44),
            rgb(108, 60, 72),
        ];
        let c = tints[(self.rng.f32() * 4.) as usize % 4];
        let c = if clay { rgb(150, 98, 66) } else { c };
        let mesh = if clay {
            &mut self.m.cloth
        } else {
            &mut self.glass
        };
        let shade = self.rng.range([0.6, 1.]);
        turned(
            mesh,
            p,
            [
                (0., r * 0.8, 0.),
                (h * 0.3, r, 0.),
                (h * 0.8, r * 0.95, 0.),
                (h, r * 0.7, 0.),
            ],
            9,
            dimmed(c, shade),
        )?;
        // Tied down with a cloth.
        turned(
            &mut self.m.cloth,
            p + Y * (h - 0.015),
            [
                (0., r * 0.86, 0.02),
                (0.03, r * 0.78, 0.),
                (0.04, r * 0.3, 0.),
            ],
            10,
            rgb(168, 156, 128),
        )
    }

    /// Candle ends in their own wax.
    pub(super) fn candles(&mut self, p: Vec3, count: usize, light: bool) -> EngineResult<()> {
        for i in 0..count {
            let q = p + round(i as f32 * 2.4) * (0.07 + 0.055 * i as f32);
            let h = self.rng.range([0.06, 0.34]);
            turned(
                &mut self.m.cloth,
                q,
                [
                    (-0.02, 0.09, 0.),
                    (0.02, 0.066, 0.),
                    (0.04, 0.04, 0.),
                    (h, 0.036, 0.),
                ],
                8,
                rgb(222, 208, 172),
            )?;
            rib(
                &mut self.m.light,
                [
                    (q + Y * h, 0.01),
                    (q + Y * (h + 0.045), 0.022),
                    (q + Y * (h + 0.13), 0.002),
                ],
                candle(),
            )?;
        }
        if light {
            self.m.lamps.push((p + Y * 0.6, candle(), 2.6, 7.5));
        }
        Ok(())
    }

    /// An iron lantern on a chain from the rock over `p`, burning at `p`.
    pub(super) fn lantern(&mut self, p: Vec3, power: f32, reach: f32) -> EngineResult<()> {
        let up = self.reach(p, Y, 24.);
        if up >= 23.9 {
            return Ok(());
        }
        self.m
            .chain(p + Y * (up + 0.1), p + Y * 0.5, 0.12, old_iron())?;
        for (y, r) in [(-0.3, 0.2), (0.24, 0.2)] {
            hoop(&mut self.m.bronze, p + Y * y, X, Z, r, 0.05, old_iron())?;
        }
        for i in 0..6 {
            let q = p + round(TAU * i as f32 / 6.) * 0.2;
            beam(
                &mut self.m.bronze,
                q - Y * 0.32,
                q + Y * 0.26,
                0.026,
                old_iron(),
            )?;
            beam(
                &mut self.m.bronze,
                q + Y * 0.24,
                p + Y * 0.5,
                0.026,
                old_iron(),
            )?;
        }
        turned(
            &mut self.m.bronze,
            p,
            [(-0.34, 0.21, 0.), (-0.3, 0.21, 0.), (-0.28, 0.05, 0.)],
            6,
            old_iron(),
        )?;
        rib(
            &mut self.m.light,
            [
                (p - Y * 0.28, 0.05),
                (p - Y * 0.1, 0.075),
                (p + Y * 0.12, 0.006),
            ],
            candle(),
        )?;
        self.m.lamps.push((p, candle(), power, reach));
        Ok(())
    }

    /// Worn slabs with the names of those below, `rows` of them along `way`.
    pub(super) fn ledgers(
        &mut self,
        from: Vec3,
        way: Vec3,
        rows: usize,
        across: i32,
    ) -> EngineResult<()> {
        let side = Y.cross(way);
        let half = v(0.66, 0.1, 1.08);
        for i in 0..rows {
            for k in -across..=across {
                if self.rng.f32() < 0.12 {
                    continue;
                }
                let p = from + way * (2.24 * i as f32) + side * (1.38 * k as f32);
                let Some(y) = self.ground(p) else { continue };
                let tip = round(self.rng.range([0., TAU])) * self.rng.range([0., 0.022]);
                let up = (Y + tip).normalize();
                let x = up.cross(way).normalize();
                let at = v(p.x, y - 0.045, p.z);
                let c = dimmed(limestone(), self.rng.range([0.62, 0.98]));
                block(
                    &mut self.m.stone,
                    at,
                    [x, up, x.cross(up)],
                    half,
                    0.035,
                    &mut self.rng,
                    c,
                )?;
                // A cross and a worn line or two of letters, sunk and dark.
                let top = at + up * (half.y + 0.002);
                let dark = dimmed(c, 0.42);
                let z = x.cross(up);
                for (a, b) in [(z * 0.8, z * 0.1), (z * 0.6 - x * 0.2, z * 0.6 + x * 0.2)] {
                    beam(&mut self.m.stone, top + a, top + b, 0.035, dark)?;
                }
                for n in 0..4 {
                    let row = -z * (0.12 + 0.17 * n as f32);
                    let mut s = -0.42;
                    while s < 0.36 {
                        let long = self.rng.range([0.05, 0.17]);
                        beam(
                            &mut self.m.stone,
                            top + row + x * s,
                            top + row + x * (s + long),
                            0.02,
                            dark,
                        )?;
                        s += long + 0.05;
                    }
                }
            }
        }
        Ok(())
    }

    /// Fallen masonry and dust round `p`.
    pub(super) fn rubble(
        &mut self,
        p: Vec3,
        count: usize,
        spread: f32,
        brick: bool,
    ) -> EngineResult<()> {
        for _ in 0..count {
            let out = spread * self.rng.f32().sqrt();
            let q = p + round(self.rng.range([0., TAU])) * out;
            let Some(y) = self.ground(q) else { continue };
            let s = if brick {
                0.1
            } else {
                0.12 + 0.3 * self.rng.f32().powi(2)
            };
            let a = self.rng.range([0., TAU]);
            let up = (Y + round(a) * self.rng.range([0., 0.35])).normalize();
            let x = up.cross(round(a + 1.)).normalize();
            let half = if brick {
                v(0.13, 0.045, 0.065)
            } else {
                v(s, s * 0.6, s * self.rng.range([0.6, 1.1]))
            };
            let shade = self.rng.range([0.55, 1.]);
            let at = v(q.x, y + half.y * 0.75, q.z);
            if brick {
                add_turned_box(
                    &mut self.brick,
                    at,
                    [x, up, x.cross(up)],
                    half,
                    dimmed(red_brick(), shade),
                )?;
            } else {
                block(
                    &mut self.m.stone,
                    at,
                    [x, up, x.cross(up)],
                    half,
                    0.04,
                    &mut self.rng,
                    dimmed(limestone(), shade),
                )?;
            }
        }
        Ok(())
    }

    /// Straw, dead leaves or petals strewn round `p`.
    pub(super) fn strewn(
        &mut self,
        p: Vec3,
        count: usize,
        spread: f32,
        long: [f32; 2],
        tint: Color,
    ) -> EngineResult<()> {
        for _ in 0..count {
            let out = spread * self.rng.f32().sqrt();
            let q = p + round(self.rng.range([0., TAU])) * out;
            let Some(y) = self.ground(q) else { continue };
            let a = round(self.rng.range([0., TAU]));
            let tip = (a + Y * self.rng.range([-0.08, 0.25])).normalize();
            let c = dimmed(tint, self.rng.range([0.5, 1.1]));
            let size = [long[0] * self.rng.range([0.6, 1.2]), long[1]];
            leaf(&mut self.m.cloth, v(q.x, y + 0.02, q.z), tip, size, c)?;
        }
        Ok(())
    }

    /// A stem of the briar along `path`: bark, thorns, and where `alive` a
    /// thread of its red light in the furrows.
    pub(super) fn briar(&mut self, path: &[(Vec3, f32)], alive: bool) -> EngineResult<()> {
        let line = bent(path);
        let tone = self.rng.range([0.75, 1.05]);
        root(&mut self.bark, line, 0.85, dimmed(bark(), tone))?;
        let ways: Vec<Vec3> = (0..line.len() - 1)
            .map(|i| (line[i + 1].0 - line[i].0).normalize_or(Y))
            .collect();
        for i in 1..line.len() - 1 {
            let (p, r) = line[i];
            let way = ways[i];
            let side = way.any_orthonormal_vector();
            for _ in 0..2 {
                if self.rng.f32() < 0.35 {
                    continue;
                }
                let d = Vec2::from_angle(self.rng.range([0., TAU]));
                let out = side * d.x + side.cross(way) * d.y;
                let long = 0.1 + r * self.rng.range([0.25, 0.55]);
                let tip = (out + way * self.rng.range([-0.5, 0.1])).normalize();
                let thick = 0.018 + r * 0.09;
                let axes = [tip, tip.any_orthonormal_vector()];
                lathe(
                    &mut self.bark,
                    p + out * r * 0.86,
                    axes,
                    &[
                        (0., thick * 1.6, 0.),
                        (long * 0.4, thick * 0.7, 0.),
                        (long, 0.003, 0.),
                    ],
                    5,
                    |_| rgb(96, 62, 54),
                )?;
            }
        }
        if alive {
            let turn = self.rng.range([0., TAU]);
            for k in 0..2 {
                let thread: [(Vec3, f32); 14] = std::array::from_fn(|j| {
                    let i = 2 + j * 3;
                    let (p, r) = line[i];
                    let side = (X - ways[i.min(42)] * ways[i.min(42)].x).normalize_or(Z);
                    let other = side.cross(ways[i.min(42)]);
                    let d = Vec2::from_angle(turn + PI * k as f32 + 0.24 * j as f32);
                    let thick = if j == 0 || j == 13 {
                        0.004
                    } else {
                        0.014 + r * 0.06
                    };
                    (p + (side * d.x + other * d.y) * (r * 1.05), thick)
                });
                rib(&mut self.veins, thread, heart_red())?;
            }
        }
        Ok(())
    }

    /// A rose as wide as two hands, open towards `out`, and its leaves.
    pub(super) fn rose(&mut self, p: Vec3, out: Vec3, r: f32, tint: Color) -> EngineResult<()> {
        let side = out.any_orthonormal_vector();
        let c = dimmed(tint, self.rng.range([0.78, 1.05]));
        let profile = [
            (0., 0.24, 0.),
            (0.3, 0.82, 0.12),
            (0.56, 1., 0.2),
            (0.6, 0.76, 0.1),
            (0.42, 0.6, 0.),
            (0.7, 0.5, 0.12),
            (0.52, 0.34, 0.),
            (0.74, 0.22, 0.05),
            (0.66, 0.06, 0.),
        ];
        let profile = profile.map(|(h, w, g)| (h * r, w * r, g * r));
        lathe(&mut self.m.cloth, p, [out, side], &profile, 10, |k| {
            dimmed(c, if k % 2 == 0 { 1. } else { 0.78 })
        })?;
        for _ in 0..3 {
            let d = Vec2::from_angle(self.rng.range([0., TAU]));
            let way = (side * d.x + out.cross(side) * d.y + out * 0.2).normalize();
            leaf(
                &mut self.m.cloth,
                p + way * r * 0.5,
                way,
                [r * 1.5, r * 0.55],
                rgb(58, 78, 44),
            )?;
        }
        Ok(())
    }

    /// A stone tomb, its foot towards `out`; with its lid and the figure on it,
    /// or `robbed`: open, the lid against its side.
    pub(super) fn tomb(&mut self, p: Vec3, out: Vec3, robbed: bool) -> EngineResult<()> {
        let side = Y.cross(out);
        let axes = [side, Y, out];
        let tone = self.rng.range([0.78, 1.]);
        let c = dimmed(limestone(), tone);
        block(
            &mut self.m.stone,
            p + Y * 0.14,
            axes,
            v(0.92, 0.2, 1.62),
            0.05,
            &mut self.rng,
            dimmed(c, 0.75),
        )?;
        block(
            &mut self.m.stone,
            p + Y * 0.42,
            axes,
            v(0.8, 0.09, 1.5),
            0.04,
            &mut self.rng,
            dimmed(c, 0.9),
        )?;
        let walls = [
            (side * 0.62, v(0.1, 0.34, 1.38)),
            (-side * 0.62, v(0.1, 0.34, 1.38)),
            (out * 1.3, v(0.53, 0.34, 0.09)),
            (-out * 1.3, v(0.53, 0.34, 0.09)),
        ];
        for (d, half) in walls {
            add_turned_box(&mut self.m.stone, p + d + Y * 0.82, axes, half, c)?;
        }
        // Blind arcades along both flanks.
        for k in BOTH {
            for i in 0..5 {
                let q = p + side * (k * 0.735) + out * (0.54 * (i as f32 - 2.)) + Y * 0.5;
                beam(
                    &mut self.m.stone,
                    q - out * 0.25,
                    q - out * 0.25 + Y * 0.58,
                    0.075,
                    dimmed(c, 0.95),
                )?;
                for (a, b) in [(-0.25, 0.), (0.25, 0.)] {
                    beam(
                        &mut self.m.stone,
                        q + out * a + Y * 0.4,
                        q + out * b + Y * 0.6,
                        0.06,
                        dimmed(c, 0.95),
                    )?;
                }
            }
        }
        self.stop(p + Y * 0.6, out, v(0.8, 0.62, 1.5));
        let lid = v(0.86, 0.08, 1.56);
        if robbed {
            add_turned_box(
                &mut self.m.cloth,
                p + Y * 0.62,
                axes,
                v(0.5, 0.02, 1.2),
                rgb(18, 15, 14),
            )?;
            let lean = (side * 0.42 + Y * 0.9).normalize();
            let at = p + side * 1.38 + Y * 0.72;
            block(
                &mut self.m.stone,
                at,
                [out, lean, out.cross(lean)],
                v(1.5, 0.8, 0.08),
                0.04,
                &mut self.rng,
                c,
            )?;
            return Ok(());
        }
        block(
            &mut self.m.stone,
            p + Y * 1.23,
            axes,
            lid,
            0.04,
            &mut self.rng,
            dimmed(c, 1.05),
        )?;
        self.effigy(p + Y * 1.3, out, dimmed(c, 1.04))
    }

    /// The figure on a tomb: robes that fall in folds, hands together.
    fn effigy(&mut self, p: Vec3, out: Vec3, c: Color) -> EngineResult<()> {
        const ACROSS: usize = 12;
        let side = Y.cross(out);
        // (along from the head, half across, how high)
        let shape = [
            (-0.86, 0.13, 0.12),
            (-0.8, 0.26, 0.2),
            (-0.62, 0.33, 0.25),
            (-0.3, 0.3, 0.27),
            (0., 0.29, 0.24),
            (0.4, 0.31, 0.2),
            (0.85, 0.34, 0.17),
            (1.16, 0.36, 0.2),
            (1.24, 0.33, 0.24),
            (1.3, 0.3, 0.03),
        ];
        let mut last: Option<Vec<PointId>> = None;
        for (n, (z, half, h)) in shape.into_iter().enumerate() {
            let ring = (0..=ACROSS)
                .map(|k| {
                    let a = PI * k as f32 / ACROSS as f32;
                    let fold = if n > 3 {
                        0.022 * (6. * a + 0.7 * n as f32).cos()
                    } else {
                        0.008 * (4. * a).cos()
                    };
                    let q = p
                        + side * (a.cos() * half)
                        + Y * (a.sin().max(0.).powf(0.7) * h + fold - 0.01)
                        + out * z;
                    let id = self.m.stone.add_point(q)?;
                    self.m
                        .stone
                        .set_point_color(id, dimmed(c, 1. + 5. * fold))?;
                    Ok::<_, EngineError>(id)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            if let Some(over) = &last {
                for k in 0..ACROSS {
                    self.m
                        .stone
                        .add_quad(over[k], over[k + 1], ring[k + 1], ring[k])?;
                }
            }
            last = Some(ring);
        }
        let head = p - out * 1.07;
        block(
            &mut self.m.stone,
            head + Y * 0.05,
            [side, Y, out],
            v(0.34, 0.07, 0.2),
            0.04,
            &mut self.rng,
            dimmed(c, 0.92),
        )?;
        boss(&mut self.m.stone, head + Y * 0.21 + out * 0.03, 0.135, c)?;
        for k in BOTH {
            beam(
                &mut self.m.stone,
                p - out * 0.52 + side * (k * 0.3) + Y * 0.18,
                p - out * 0.2 + side * (k * 0.05) + Y * 0.31,
                0.11,
                c,
            )?;
        }
        beam(
            &mut self.m.stone,
            p - out * 0.22 + Y * 0.28,
            p - out * 0.42 + Y * 0.42,
            0.085,
            c,
        )
    }

    /// Light from `a` down to `b`, `wide` metres across: three crossed sheets.
    pub(super) fn beam_of_light(
        &mut self,
        a: Vec3,
        b: Vec3,
        wide: [f32; 2],
        tint: Color,
        strength: f32,
    ) -> EngineResult<()> {
        let way = (b - a).normalize();
        let (side, other) = way.any_orthonormal_pair();
        for i in 0..4 {
            let d = Vec2::from_angle(PI * i as f32 / 4. + 0.3);
            let s = side * d.x + other * d.y;
            let corners = [
                a - s * wide[0] * 0.5,
                a + s * wide[0] * 0.5,
                b + s * wide[1] * 0.5,
                b - s * wide[1] * 0.5,
            ];
            self.glow_sheet(
                corners,
                Color {
                    a: strength,
                    ..tint
                },
            )?;
        }
        Ok(())
    }

    /// A sheet of the falling light, seen from both sides: `p` runs along its
    /// source and back along its end.
    pub(super) fn glow_sheet(&mut self, p: [Vec3; 4], tint: Color) -> EngineResult<()> {
        let uv = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
        for order in [[0, 1, 2, 3], [3, 2, 1, 0]] {
            let mut ids = Vec::with_capacity(4);
            for i in order {
                let id = self.beams.add_point(p[i])?;
                self.beams.set_point_uv(id, uv[i])?;
                self.beams.set_point_color(id, tint)?;
                ids.push(id);
            }
            self.beams.add_quad(ids[0], ids[1], ids[2], ids[3])?;
        }
        Ok(())
    }
}

/// A leaf, a straw or a petal from `p` along `way`: `size` long and wide,
/// folded a little along its middle, seen from both sides.
pub(super) fn leaf(m: &mut Mesh, p: Vec3, way: Vec3, size: [f32; 2], c: Color) -> EngineResult<()> {
    let side = way.cross(Y).normalize_or(X);
    let up = side.cross(way);
    let mid = p + way * size[0] * 0.45;
    let edge = |k: f32| mid + side * (k * size[1] * 0.5) + up * size[1] * 0.16;
    for flip in [false, true] {
        let ids = [p, edge(1.), p + way * size[0], edge(-1.)]
            .into_iter()
            .map(|q| {
                let id = m.add_point(q)?;
                m.set_point_color(id, c)?;
                Ok::<_, EngineError>(id)
            })
            .collect::<EngineResult<Vec<_>>>()?;
        if flip {
            // Folded along the same line as the front, from stem to tip.
            m.add_quad(ids[0], ids[3], ids[2], ids[1])?;
        } else {
            m.add_quad(ids[0], ids[1], ids[2], ids[3])?;
        }
    }
    Ok(())
}
