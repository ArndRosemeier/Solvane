//! Repeated cast iron, numbered furnaces and the final drop hammer.
//! Local +Z faces the room. Keep every service aisle free.
use super::*;
const fn p(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn ember() -> Color {
    rgb(255, 66, 12)
}

impl Casting {
    fn toothed(&mut self, o: Vec3, a: Vec3, b: Vec3, r: f32, n: usize) -> EngineResult<()> {
        let normal = a.cross(b);
        for (f, w, c) in [
            (0.23, 0.22, iron()),
            (0.7, 0.065, gold()),
            (0.92, 0.23, iron()),
            (1., 0.08, gold()),
        ] {
            hoop(&mut self.bronze, o, a, b, r * f, w, c)?;
        }
        for i in 0..n {
            let t = TAU * i as f32 / n as f32;
            let u = a * t.cos() + b * t.sin();
            let tangent = -a * t.sin() + b * t.cos();
            add_turned_box(
                &mut self.bronze,
                o + u * r,
                [u, tangent, normal],
                p(0.25, 0.12, 0.18),
                iron(),
            )?;
            if i % 3 == 0 {
                beam(
                    &mut self.bronze,
                    o + u * r * 0.23,
                    o + u * r * 0.88,
                    0.16,
                    gold(),
                )?;
                jewel(
                    &mut self.light,
                    o + u * r * 0.84 + normal * 0.16,
                    0.11,
                    warm(),
                )?;
            }
        }
        Ok(())
    }

    pub(super) fn turntable(&mut self) -> EngineResult<()> {
        self.toothed(-Y * 0.15, X, Z, 4.6, 42)?;
        for k in BOTH {
            self.bronze
                .add_box(p(k * 1.1, 0., 0.), p(0.13, 0.1, 9.1), gold())?;
            let a = p(5.1 * k, 0., -3.);
            self.pier(a, 6.1, 0.69)?;
            self.banner(a + Y * 5.7 + Z * 0.65, 0.65, 0.85, teal())?;
            self.lamps.push((a + Y * 4. + Z, warm(), 6., 10.));
        }
        self.bronze
            .add_box(p(0., 6., -3.), p(11., 0.6, 0.6), iron())?;
        self.toothed(p(0., 5.8, -2.5), X, Y, 1.52, 18)
    }

    // Pair each pressure gauge with two cast mains reaching into the
    // side walls. Keep all flanges above the headroom of the service walk.
    fn pipe(&mut self, from: Vec3, to: Vec3, radius: f32) -> EngineResult<()> {
        let dir = (to - from).normalize();
        let main = Mesh::cylinder(
            (from + to) * 0.5,
            dir,
            radius,
            from.distance(to),
            24,
            iron(),
        )?;
        self.bronze.append_translated(&main, Vec3::ZERO)?;
        let normal = Y.cross(dir);
        for i in 0..(from.distance(to) / 3.).ceil() as usize {
            let at = from + dir * (i as f32 * 3.);
            hoop(
                &mut self.bronze,
                at,
                Y,
                normal,
                radius + 0.05,
                0.12,
                gold(),
            )?;
            hoop(
                &mut self.bronze,
                at + dir * 0.25,
                Y,
                normal,
                radius + 0.04,
                0.075,
                iron(),
            )?;
        }
        Ok(())
    }

    pub(super) fn regulator(&mut self) -> EngineResult<()> {
        for k in BOTH {
            let base = X * k * 4.9;
            for (height, radius) in [(5.4, 0.6), (7.15, 0.4)] {
                let start = base + Y * height;
                self.pipe(start, start + X * k * 19., radius)?;
                self.pipe(start, start - Z * 14., radius)?;
            }
            self.pier(base, 9., 1.)?;
            for j in 0..3 {
                let b = base + Z * 1.15 + X * (j as f32 - 1.) * 0.44;
                beam(&mut self.bronze, b, b + Y * 8., 0.19, iron())?;
                beam(
                    &mut self.light,
                    b + Z * 0.12 + Y,
                    b + Z * 0.12 + Y * (4. + j as f32),
                    0.065,
                    cold(),
                )?;
            }
            // Clamps hold the three risers to the pier.
            for y in [1.3, 4.5, 7.6] {
                self.bronze
                    .add_box(base + p(0., y, 0.85), p(1.24, 0.14, 0.72), iron())?;
            }
            // Hung in front of the mains below it, on two arms from the pier.
            let post = base + Y * 8.;
            let hung = post + Z * 0.9;
            for x in [0.2, 1.7] {
                beam(&mut self.bronze, post, hung + X * k * x, 0.1, iron())?;
            }
            self.banner(hung + X * k * 1.3, 0., 1.25, teal())?;
            self.lamps.push((base + Y * 4. + Z * 3., cold(), 10., 15.));
        }
        self.stone
            .add_box(p(0., 4., -0.8), p(9., 8., 1.5), iron())?;
        self.stops.push((p(0., 4., -0.65), p(4.5, 4., 1.1)));
        for j in 0..11 {
            let b = p(j as f32 * 0.78 - 3.9, 4., 0.05);
            self.bronze.add_box(b, p(0.18, 7.9, 0.21), gold())?;
        }
        let o = Y * 4.7 + Z * 0.6;
        beam(&mut self.bronze, o - Z * 0.7, o + Z * 0.1, 0.62, iron())?;
        self.toothed(o, X, Y, 3.38, 36)?;
        hoop(&mut self.light, o + Z * 0.22, X, Y, 2.38, 0.075, cold())?;
        beam(
            &mut self.bronze,
            o,
            o + Z * 0.5 + Y * 1.86 + X * 1.8,
            0.14,
            warm(),
        )?;
        jewel(&mut self.light, o + Z * 0.3, 0.43, cold())
    }

    pub(super) fn furnace(&mut self, number: usize) -> EngineResult<()> {
        let body = rgb(97, 74, 68);
        rib(
            &mut self.stone,
            [
                (Y * (-0.4), 4.6),
                (Y * 2., 4.7),
                (Y * 6., 4.),
                (Y * 9., 2.8),
                (Y * 10., 2.6),
                (Y * 10.4, 3.1),
                (Y * 12., 3.1),
            ],
            body,
        )?;
        self.stops.push((Y * 5., p(4.1, 5., 4.1)));
        for (y, r) in [
            (0.55, 4.78),
            (1.2, 4.81),
            (5.5, 4.22),
            (6., 4.15),
            (9., 2.96),
            (11.8, 3.18),
        ] {
            hoop(&mut self.bronze, Y * y, X, Z, r, 0.19, iron())?;
            hoop(&mut self.bronze, Y * (y + 0.12), X, Z, r, 0.058, gold())?;
        }
        let mouth = p(0., 3.4, 4.48);
        rib(
            &mut self.light,
            [(mouth, 2.14), (mouth + Z * 0.1, 2.14)],
            ember(),
        )?;
        for (r, w, c) in [(2.27, 0.24, iron()), (2.6, 0.105, gold())] {
            hoop(&mut self.bronze, mouth, X, Y, r, w, c)?;
        }
        for i in -4..=4 {
            let x = i as f32 * 0.46;
            let h = (4.8 - x * x).sqrt();
            self.bronze
                .add_box(mouth + p(x, 0., 0.18), p(0.21, 2. * h, 0.21), iron())?;
        }
        for side in BOTH {
            let foot = p(4.64 * side, 0., 2.);
            self.pier(foot, 9.1, 1.18)?;
            beam(
                &mut self.bronze,
                foot + Y * 8.6,
                p(2.2 * side, 11., 1.),
                0.4,
                gold(),
            )?;
            self.banner(foot + Y * 8. + Z * 1.2, 1.2, 1.15, rgb(163, 40, 22))?;
        }
        let crest = p(0., 7.8, 3.75);
        self.bronze.add_box(crest, p(3.2, 2.8, 0.45), iron())?;
        for i in 0..number {
            self.light.add_box(
                crest + p((i as f32 - (number - 1) as f32 * 0.5) * 0.55, 0., 0.245),
                p(0.18, 1.73, 0.08),
                warm(),
            )?;
        }
        self.lamps.push((mouth + Z * 2., ember(), 22., 21.));
        self.lamps.push((crest + Z * 2., warm(), 7., 14.));
        Ok(())
    }

    // Match the lip and drop in the moving hammer. The upstage end of
    // the flume vanishes into the rock. Gratings return the water under
    // the floor, leaving the stamping die and retreat path dry.
    fn quench(&mut self) -> EngineResult<()> {
        let back = -Z * 7.;
        self.stone
            .add_box(back + p(0., 12.3, -5.), p(11., 1.24, 10.), iron())?;
        self.bronze
            .add_box(back + Y * 12.88, p(10.3, 0.24, 0.46), gold())?;
        for side in BOTH {
            let at = back + X * side * 5.25;
            self.stone
                .add_box(at + p(0., 13.4, -5.), p(0.65, 1.3, 10.), iron())?;
            self.pier(at, 13.7, 0.76)?;
            beam(
                &mut self.bronze,
                at + Y * 9.,
                p(side * 6.7, 15., 0.),
                0.36,
                gold(),
            )?;
            self.lamps.push((at + Y * 8. + Z, cold(), 9., 12.));
        }
        let basin = back + p(0., 0.06, 1.55);
        self.stone.add_box(basin, p(10.6, 0.24, 4.6), iron())?;
        self.enamel
            .add_box(basin + Y * 0.15, p(10., 0.1, 4.2), teal())?;
        for i in -17..=17 {
            self.bronze.add_box(
                basin + p(i as f32 * 0.28, 0.23, 0.),
                p(0.1, 0.1, 4.35),
                iron(),
            )?;
        }
        for side in BOTH {
            self.bronze.add_box(
                basin + p(0., 0.21, 2.18 * side),
                p(10.5, 0.18, 0.19),
                gold(),
            )?;
        }
        Ok(())
    }

    pub(super) fn anvil(&mut self) -> EngineResult<()> {
        self.quench()?;
        let finish = rgb(108, 96, 98);
        for side in BOTH {
            let root = X * side * 6.7;
            self.pier(root, 16., 1.75)?;
            self.banner(root + Y * 13. + Z * 2., 2., 2., rgb(133, 37, 18))?;
            for j in 0..3 {
                let b = root + X * side * (j as f32 * 1.3 + 1.6);
                beam(
                    &mut self.bronze,
                    b,
                    b + Y * (13. - j as f32 * 2.),
                    0.55,
                    iron(),
                )?;
                hoop(&mut self.bronze, b + Y * 5., X, Z, 0.42, 0.1, gold())?;
            }
            self.lamps.push((root + Y * 7. + Z * 3., warm(), 18., 22.));
        }
        // Its top stays under the piers' caps.
        self.bronze.add_box(Y * 14.97, p(14., 2., 2.), iron())?;
        self.toothed(Y * 15. + Z * 1.2, X, Y, 3.5, 36)?;
        for (y, size, c) in [
            (0.7, p(8., 1.6, 5.), iron()),
            (1.7, p(5.6, 0.6, 4.), gold()),
            (2.4, p(4.9, 1., 3.7), finish),
            (3.3, p(8., 0.9, 4.6), iron()),
        ] {
            self.bronze.add_box(Y * y, size, c)?;
        }
        self.stops.push((Y * 2., p(4., 2., 2.5)));
        self.light.add_box(Y * 3.89, p(4.2, 0.32, 1.6), warm())?;
        self.lamps.push((Y * 5. + Z * 2., ember(), 13., 18.));
        Ok(())
    }
}
