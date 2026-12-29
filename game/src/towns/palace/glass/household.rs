//! Objects at hand height, shaped for the people who actually use them.
use super::*;
use canopy::carving::{moulding, round};

fn copper() -> Color {
    rgb(175, 89, 44)
}
fn china() -> Color {
    rgb(221, 211, 182)
}
fn wine() -> Color {
    rgb(98, 36, 51)
}

// A turned profile in (height, radius), bottom to top.
fn turn(m: &mut Mesh, c: Vec3, profile: &[(f32, f32)], color: Color) -> EngineResult<()> {
    let base = profile.iter().map(|v| v.1).fold(f32::INFINITY, f32::min);
    let path: Vec<_> = profile
        .iter()
        .rev()
        .map(|&(y, r)| Vec2::new(r - base, y))
        .collect();
    moulding(
        m,
        c,
        &round(base, if base > 0.38 { 32 } else { 12 }),
        &path,
        color,
    )
}

impl Cut {
    pub(super) fn household(&mut self, h: &Palace) -> EngineResult<()> {
        for (key, d) in &h.decks {
            if !h.source.rooms.contains_key(*key) {
                continue;
            }
            let p = d.center;
            for side in [X, Z, -X, -Z] {
                let v = side.cross(Y);
                let a = side * (d.half - vec(1.6, 0., 1.6));
                let b = v * (d.half - vec(1.6, 0., 1.6));
                for k in [0.83, 0.86, 1.] {
                    line(
                        &mut self.metal,
                        p + (a - b) * k + Y * 0.012,
                        p + (a + b) * k + Y * 0.012,
                        0.023,
                        gold(),
                    )?;
                }
                let post = p + (a + b) * 0.82;
                self.pillar(post, 8.)?;
                self.lantern(post + Y * 3.35 - (side + v) * 0.67)?;
                line(
                    &mut self.metal,
                    post + Y * 4.,
                    post + Y * 4. - (side + v) * 0.67,
                    0.055,
                    gold(),
                )?;
            }
            if *key != "crown" {
                let c = p + Y * 5.7;
                self.chandelier(c)?;
            }
        }
        let cook = h.decks["kitchen"].center;
        self.kitchen(cook + vec(-4., 0., 6.))?;
        self.scullery(cook)?;
        let crown = h.decks["crown"].center;
        self.supper(crown - Z * 3.)?;
        self.supper(h.decks["suite"].center - Z * 5.)?;
        self.saloon(crown)?;
        self.stair_hall(h)?;
        self.stacks(h)?;
        Ok(())
    }

    pub(super) fn newels(&mut self, d: &Deck) -> EngineResult<()> {
        let c = d.center;
        for side in [X, -X, Z, -Z] {
            let v = side.cross(Y);
            let foot = c + (side + v) * d.half;
            self.pillar(foot, 3.8)?;
            self.needle(foot + Y * 3.79, 1.93, 0.79, rgba(74, 114, 156, 120))?;
            let lamp = foot + Y * 2.39 - (side + v) * 0.71;
            self.lantern(lamp)?;
            line(
                &mut self.metal,
                foot + Y * 3.04,
                lamp + Y * 0.65,
                0.046,
                gold(),
            )?;
            for k in [0.72, 0.82] {
                let p = c + side * d.half * k + Y * 0.01;
                let u = v * d.half * k;
                line(&mut self.metal, p - u, p + u, 0.017, gold())?;
            }
        }
        Ok(())
    }

    fn pillar(&mut self, p: Vec3, h: f32) -> EngineResult<()> {
        let cut = [
            (0., 0.649),
            (0.16, 0.65),
            (0.32, 0.53),
            (0.85, 0.51),
            (1., 0.57),
            (1.2, 0.34),
            (h - 1., 0.32),
            (h - 0.42, 0.69),
            (h, 0.78),
        ];
        turn(&mut self.stone, p, &cut, milk())?;
        self.solid(p + Y * h * 0.5, vec(0.78, h, 0.78));
        for (at, r) in [
            (0.23, 0.62),
            (0.93, 0.57),
            (1.24, 0.354),
            (h - 0.97, 0.361),
            (h - 0.33, 0.74),
        ] {
            hoop(
                &mut self.metal,
                p + Y * at,
                r,
                0.057,
                Quat::IDENTITY,
                gold(),
            )?;
        }
        for i in 0..6 {
            let d = Quat::from_rotation_y(TAU * i as f32 / 6.) * X;
            line(
                &mut self.metal,
                p + d * 0.343 + Y * 1.22,
                p + d * 0.315 + Y * (h - 0.96),
                0.026,
                gold(),
            )?;
        }
        Ok(())
    }
    fn lantern(&mut self, c: Vec3) -> EngineResult<()> {
        let bars = [
            (-0.49, 0.035),
            (-0.31, 0.18),
            (0.18, 0.26),
            (0.26, 0.28),
            (0.46, 0.073),
            (0.65, 0.035),
        ];
        turn(&mut self.glow, c, &bars[1..3], light())?;
        turn(&mut self.metal, c, &bars[..2], gold())?;
        turn(&mut self.metal, c, &bars[2..], gold())?;
        for i in 0..6 {
            let d = Quat::from_rotation_y(i as f32 * TAU / 6.) * Z;
            line(
                &mut self.metal,
                c + d * 0.184 - Y * 0.314,
                c + d * 0.271 + Y * 0.19,
                0.024,
                deep(),
            )?;
        }
        Ok(())
    }
    fn chandelier(&mut self, c: Vec3) -> EngineResult<()> {
        line(&mut self.metal, c, c + Y * 3., 0.062, gold())?;
        hoop(&mut self.metal, c, 2., 0.089, Quat::IDENTITY, gold())?;
        for i in 0..8 {
            let u = Quat::from_rotation_y(i as f32 * TAU / 8.) * X;
            let p = c + u * 2.;
            rib(
                &mut self.metal,
                &tapered(&bend(c + Y * 2.6, c + u * 0.6, p, 5), 0.055, 0.077),
                gold(),
            )?;
            self.lantern(p - Y * 0.63)?;
        }
        shard(
            &mut self.panes,
            c + Y * 1.65,
            c - Y * 1.63,
            0.55,
            9,
            rgba(86, 181, 190, 130),
        )
    }
    fn candle(&mut self, c: Vec3, h: f32) -> EngineResult<()> {
        turn(
            &mut self.metal,
            c,
            &[
                (0., 0.097),
                (0.034, 0.099),
                (0.079, 0.042),
                (0.162, 0.016),
                (0.22, 0.061),
                (0.236, 0.057),
            ],
            gold(),
        )?;
        line(&mut self.stone, c + Y * 0.22, c + Y * h, 0.032, china())?;
        let p = c + Y * h;
        rib(
            &mut self.glow,
            &[
                (p, 0.017),
                (p + Y * 0.036, 0.031),
                (p + Y * 0.128 + X * 0.015, 0.005),
            ],
            rgb(255, 178, 58),
        )
    }
    fn rose(&mut self, p: Vec3) -> EngineResult<()> {
        turn(
            &mut self.metal,
            p,
            &[
                (0., 0.052),
                (0.02, 0.07),
                (0.16, 0.097),
                (0.22, 0.031),
                (0.26, 0.042),
            ],
            gold(),
        )?;
        let top = p + Y * 0.45;
        line(&mut self.stone, p + Y * 0.2, top, 0.009, rgb(44, 100, 65))?;
        for i in 0..8 {
            let a = TAU * i as f32 / 8.;
            let u = vec(a.cos(), 0., a.sin());
            jewel(&mut self.stone, top + u * 0.049, 0.047, china())?;
        }
        jewel(&mut self.stone, top + Y * 0.032, 0.054, rgb(255, 238, 201))
    }
    fn setting(&mut self, p: Vec3) -> EngineResult<()> {
        line(&mut self.metal, p, p + Y * 0.026, 0.209, gold())?;
        line(
            &mut self.stone,
            p + Y * 0.027,
            p + Y * 0.049,
            0.188,
            china(),
        )?;
        hoop(
            &mut self.metal,
            p + Y * 0.051,
            0.155,
            0.005,
            Quat::IDENTITY,
            gold(),
        )?;
        let goblet = p + Z * 0.285;
        turn(
            &mut self.metal,
            goblet,
            &[
                (0., 0.059),
                (0.015, 0.055),
                (0.031, 0.012),
                (0.102, 0.009),
                (0.157, 0.049),
                (0.239, 0.063),
            ],
            gold(),
        )?;
        line(
            &mut self.stone,
            goblet + Y * 0.218,
            goblet + Y * 0.224,
            0.057,
            wine(),
        )?;
        line(
            &mut self.metal,
            p - Z * 0.257 - X * 0.145 + Y * 0.01,
            p - Z * 0.257 + X * 0.124 + Y * 0.01,
            0.012,
            gold(),
        )?;
        jewel(
            &mut self.metal,
            p - Z * 0.257 + X * 0.119 + Y * 0.019,
            0.034,
            gold(),
        )
    }
    fn supper(&mut self, p: Vec3) -> EngineResult<()> {
        line(
            &mut self.stone,
            p + Y * 0.746,
            p + Y * 0.831,
            0.857,
            china(),
        )?;
        line(&mut self.metal, p, p + Y * 0.75, 0.156, gold())?;
        self.solid(p + Y * 0.41, vec(1.67, 0.82, 1.67));
        let fold = |i: usize| {
            let a = TAU * i as f32 / 96.;
            let r = vec(a.cos(), 0., a.sin());
            let hem = 0.25 + 0.094 * (a * 6.).cos();
            (
                p + r * 0.852 + Y * 0.825,
                p + r * (0.942 + 0.044 * (a * 16.).sin()) + Y * hem,
            )
        };
        for i in 0..96 {
            let (a, b) = fold(i);
            let (d, c) = fold(i + 1);
            let mut ids = Vec::new();
            for point in [a, d, c, b] {
                let id = self.stone.add_point(point)?;
                self.stone.set_point_color(id, china())?;
                ids.push(id);
            }
            self.stone.add_face(&ids)?;
            line(&mut self.metal, b, c, 0.011, gold())?;
        }
        self.candle(p + Y * 0.832 - Z * 0.14, 0.625)?;
        self.rose(p + Y * 0.832 + Z * 0.143)?;
        for s in [-1., 1.] {
            self.setting(p + Y * 0.835 + X * s * 0.548)?;
            let q = p + X * s * 1.235;
            self.solid(q + Y * 0.33, vec(0.61, 0.66, 0.58));
            self.stone
                .add_box(q + Y * 0.466, vec(0.61, 0.12, 0.6), wine())?;
            let back = q + X * s * 0.3;
            self.stone
                .add_box(back + Y * 0.952, vec(0.061, 0.805, 0.515), rgb(83, 45, 58))?;
            for t in [-1., 1.] {
                for w in [-1., 1.] {
                    let foot = q + vec(t * 0.258, 0., w * 0.263);
                    let knee = foot + Y * 0.43;
                    rib(
                        &mut self.metal,
                        &[
                            (foot, 0.045),
                            (foot + Y * 0.17 - X * t * 0.044, 0.026),
                            (knee, 0.061),
                        ],
                        gold(),
                    )?;
                }
                let b = back + Z * 0.271 * t;
                rib(
                    &mut self.metal,
                    &[
                        (b + Y * 0.41, 0.047),
                        (b + Y * 1.3, 0.036),
                        (b + Y * 1.44, 0.058),
                    ],
                    gold(),
                )?;
                rib(
                    &mut self.metal,
                    &tapered(
                        &bend(b + Y * 1.297, b + Y * 1.5, back + Y * 1.51, 6),
                        0.033,
                        0.042,
                    ),
                    gold(),
                )?;
            }
        }
        for radius in [2.91, 3.04, 3.72] {
            hoop(
                &mut self.metal,
                p + Y * 0.008,
                radius,
                0.015,
                Quat::IDENTITY,
                gold(),
            )?;
        }
        self.lamps.push(p + Y * 1.72);
        Ok(())
    }

    fn saloon(&mut self, c: Vec3) -> EngineResult<()> {
        for j in 0..18 {
            let arm = |k: usize| Quat::from_rotation_y(TAU * (k as f32 + 0.5) / 18.) * Z;
            let a = c + arm(j) * 8.8;
            let b = c + arm(j + 1) * 8.8;
            if a.z - c.z > 7.5 && b.z - c.z > 7.5 {
                continue;
            }
            self.pillar(a, 7.98)?;
            self.lancet(a, b, 8.)?;
            let top = a + Y * 8.;
            line(&mut self.metal, top, b + Y * 8., 0.136, gold())?;
            rib(
                &mut self.metal,
                &tapered(&bend(top, top + Y * 7.46, c + Y * 15.3, 12), 0.22, 0.09),
                gold(),
            )?;
            let drop = (a + b) * 0.5 + Y * 1.217;
            jewel(&mut self.metal, drop, 0.086, gold())?;
            if j % 2 == 1 {
                self.lantern(a + Y * 2.7 - arm(j) * 0.89)?;
                line(
                    &mut self.metal,
                    a + Y * 3.35,
                    a + Y * 3.35 - arm(j) * 0.89,
                    0.041,
                    gold(),
                )?;
            }
        }
        let pivot = c - Y * 1.5;
        for tilt in [0.53, -0.79] {
            let q = Quat::from_rotation_z(tilt) * Quat::from_rotation_x(-0.02);
            for w in [29.8, 30.05, 31.12, 31.37] {
                hoop(&mut self.metal, pivot, w, 0.114, q, gold())?;
            }
            for i in 0..78 {
                let u = q * Quat::from_rotation_y(i as f32 * TAU / 78.) * X;
                line(
                    &mut self.metal,
                    pivot + u * 30.,
                    pivot + u * 31.21,
                    if i % 6 == 0 { 0.159 } else { 0.059 },
                    gold(),
                )?;
            }
        }
        Ok(())
    }
    fn scullery(&mut self, cook: Vec3) -> EngineResult<()> {
        // Leave the straight line between the landing, the cook and
        // the pantry open. Keep the tall drying racks against the sides.
        for side in [-1., 1.] {
            let at = cook + X * side * 10.48 - Z * 6.2;
            let bench = at + Y * 0.88;
            self.solid(at + Y * 0.44, vec(5.4, 0.88, 1.48));
            self.stone
                .add_box(at + Y * 0.38, vec(5.15, 0.76, 1.31), deep())?;
            self.stone
                .add_box(bench - Y * 0.06, vec(5.4, 0.12, 1.48), milk())?;
            for s in [-1., 1.] {
                self.metal.add_box(
                    bench - Y * 0.08 + Z * s * 0.746,
                    vec(5.41, 0.046, 0.033),
                    gold(),
                )?;
                let leg = bench + X * s * 2.52;
                line(
                    &mut self.metal,
                    leg - Y * 0.87,
                    leg + Y * 1.77,
                    0.067,
                    gold(),
                )?;
                self.lantern(leg + Y * 1.06 + Z * 0.35)?;
                line(
                    &mut self.metal,
                    leg + Y * 1.71,
                    leg + Y * 1.71 + Z * 0.35,
                    0.041,
                    gold(),
                )?;
            }
            line(
                &mut self.metal,
                bench + Y * 1.76 - X * 2.56,
                bench + Y * 1.76 + X * 2.56,
                0.088,
                gold(),
            )?;
            for i in -4..=4 {
                let row = bench + X * i as f32 * 0.505;
                let hook = row + Y * 1.72;
                let disc = hook - Y * (0.68 + 0.14 * (i % 2) as f32);
                line(&mut self.metal, hook, disc, 0.025, gold())?;
                line(
                    &mut self.metal,
                    disc - Z * 0.03,
                    disc + Z * 0.035,
                    0.205,
                    copper(),
                )?;
            }
            for j in -2..=2 {
                let place = bench + X * j as f32 * 0.836;
                if j % 2 == 0 {
                    self.kettle(place, if j == 0 { copper() } else { china() })?;
                } else {
                    for i in 0..7 {
                        let plate = place + Y * (0.054 * i as f32);
                        line(&mut self.stone, plate, plate + Y * 0.05, 0.264, china())?;
                        hoop(
                            &mut self.metal,
                            plate + Y * 0.038,
                            0.267,
                            0.01,
                            Quat::IDENTITY,
                            gold(),
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    fn kitchen(&mut self, p: Vec3) -> EngineResult<()> {
        let front = -Z;
        let bar = p + front * 1.05;
        // The worktop comes to Pella's waist. Keep the tall china and
        // candle flames to the sides of the two speaking posts.
        let work = bar + Y * 0.49;
        self.stone
            .add_box(bar + Y * 0.223, vec(4.8, 0.446, 0.77), deep())?;
        self.stone
            .add_box(work - Y * 0.027, vec(4.96, 0.054, 0.9), rgb(115, 91, 72))?;
        self.solid(bar + Y * 0.245, vec(4.9, 0.49, 0.87));
        for s in [-1., 1.] {
            self.metal.add_box(
                work - Y * 0.057 + front * s * 0.447,
                vec(4.97, 0.039, 0.038),
                gold(),
            )?;
            self.setting(work - X * (0.853 + s * 0.31))?;
        }
        self.candle(work - X * 1.53, 0.71)?;
        self.candle(work - X * 1.77 + front * 0.11, 0.54)?;
        self.rose(work - X * 0.167)?;
        self.kettle(work + X * 1.09, china())?;
        for (x, z, r) in [
            (-1.85, 0., 0.17),
            (-1.53, 0.07, 0.126),
            (-1.67, -0.13, 0.119),
        ] {
            let roll = work - X * x + front * z + Y * r * 0.68;
            jewel(&mut self.stone, roll, r, rgb(166, 88, 36))?;
            for k in -1..=1 {
                let b = roll + X * r * k as f32 * 0.35 + Y * r * 0.97;
                line(
                    &mut self.stone,
                    b - front * r * 0.31,
                    b + front * r * 0.31,
                    0.011,
                    rgb(225, 164, 97),
                )?;
            }
        }
        let hearth = p - front * 2.55;
        self.stone
            .add_box(hearth + Y * 1.89, vec(6., 3.78, 0.33), rgb(111, 77, 45))?;
        self.solid(hearth + Y * 1.89, vec(6., 3.78, 0.33));
        self.lancet(
            hearth - X * 1.53 + front * 0.21,
            hearth + X * 1.53 + front * 0.21,
            3.8,
        )?;
        for s in [-1., 1.] {
            let foot = hearth + X * s * 2.65;
            self.pillar(foot, 5.25)?;
            let shelf = foot + front * 0.75;
            self.stone
                .add_box(shelf + Y * 0.445, vec(1.95, 0.89, 0.93), deep())?;
            self.solid(shelf + Y * 0.445, vec(1.95, 0.89, 0.93));
            self.kettle(shelf + Y * 0.897, copper())?;
            self.lantern(foot + Y * 2.21 + front * 0.74)?;
            line(
                &mut self.metal,
                foot + Y * 2.86,
                foot + Y * 2.86 + front * 0.74,
                0.036,
                gold(),
            )?;
            line(
                &mut self.metal,
                foot + Y * 2.87 + front * 0.43,
                foot - X * s * 1.68 + Y * 2.87 + front * 0.43,
                0.048,
                gold(),
            )?;
            for j in 1..4 {
                let q = foot - X * s * j as f32 * 0.49 + front * 0.43;
                let b = q + Y * (1.95 - 0.18 * (j % 2) as f32);
                line(&mut self.metal, q + Y * 2.88, b, 0.032, gold())?;
                line(&mut self.metal, b, b + front * 0.121, 0.21, copper())?;
                hoop(
                    &mut self.metal,
                    b + front * 0.121,
                    0.209,
                    0.018,
                    Quat::from_rotation_arc(Y, front),
                    gold(),
                )?;
            }
        }
        let panel = hearth + front * 0.219;
        for i in -7..=7 {
            let at = panel + X * i as f32 * 0.194;
            let h = 2.98 - 0.016 * (i * i) as f32;
            self.glow.add_box(
                at + Y * (0.37 + h * 0.5),
                vec(0.178, h, 0.046),
                rgb(82, 61, 35),
            )?;
            for k in 0..5 {
                let b = at + Y * (0.54 + k as f32 * 0.45) + front * 0.034;
                for s in [-1., 1.] {
                    rib(
                        &mut self.metal,
                        &tapered(
                            &bend(b, b + X * 0.115 * s + Y * 0.16, b + Y * 0.362, 5),
                            0.009,
                            0.015,
                        ),
                        gold(),
                    )?;
                }
            }
        }
        let rose = panel + Y * 3.014 + front * 0.087;
        for i in 0..12 {
            let axis = Quat::from_rotation_z(TAU * i as f32 / 12.) * Y;
            let path = bend(
                rose,
                rose + axis * 0.77 - X.cross(Y).cross(axis) * 0.27,
                rose + axis * 0.76,
                6,
            );
            rib(&mut self.metal, &tapered(&path, 0.037, 0.021), gold())?;
        }
        self.lamps
            .extend([p + Y * 1.62 + front * 1.4, hearth + Y * 1.77 + front * 0.89]);
        Ok(())
    }
    fn kettle(&mut self, c: Vec3, body: Color) -> EngineResult<()> {
        turn(
            &mut self.metal,
            c,
            &[
                (0., 0.155),
                (0.039, 0.175),
                (0.106, 0.253),
                (0.175, 0.279),
                (0.26, 0.247),
                (0.29, 0.268),
                (0.364, 0.129),
                (0.396, 0.033),
            ],
            body,
        )?;
        for y in [0.066, 0.274, 0.309] {
            hoop(
                &mut self.metal,
                c + Y * y,
                if y < 0.1 { 0.215 } else { 0.258 },
                0.013,
                Quat::IDENTITY,
                gold(),
            )?;
        }
        for s in [-1., 1.] {
            let a = c + X * s * 0.26 + Y * 0.165;
            rib(
                &mut self.metal,
                &tapered(
                    &bend(a, a + X * s * 0.21 + Y * 0.133, a + Y * 0.112, 8),
                    0.019,
                    0.014,
                ),
                gold(),
            )?;
        }
        jewel(&mut self.metal, c + Y * 0.417, 0.042, gold())
    }
    // The high and low ways share an open light well. Leave its west,
    // east and south faces open so the other landings stay legible.
    fn stair_hall(&mut self, h: &Palace) -> EngineResult<()> {
        let deck = |k: &str| h.decks[k].center;
        let north = deck("platter") - Z * 10.;
        let lo = north.with_x(deck("first_sun").x - 5.) - Y * 6.;
        let hi = north.with_x(deck("basin").x + 5.) - Y * 6.;
        let top = deck("highest").y + 11.;
        for i in 0..15 {
            let a = lo.lerp(hi, i as f32 / 15.);
            let b = lo.lerp(hi, (i + 1) as f32 / 15.);
            let high = a.with_y(top);
            self.pillar(a, top - lo.y)?;
            for j in 0..3 {
                let rise = (top - lo.y) / 3.;
                let l = a + Y * rise * j as f32;
                let r = b + Y * rise * j as f32;
                self.pane([l, r, r + Y * rise, l + Y * rise], rgba(59, 90, 150, 52))?;
                self.lancet(l, r, rise)?;
                line(&mut self.stone, l, r, 0.28, deep())?;
                line(&mut self.metal, l + Y * 0.28, r + Y * 0.28, 0.104, gold())?;
                if i % 2 == 0 {
                    self.lantern(l + Y * 5.2 + Z * 0.67)?;
                    line(
                        &mut self.metal,
                        l + Y * 5.85,
                        l + Y * 5.85 + Z * 0.67,
                        0.068,
                        gold(),
                    )?;
                }
            }
            line(&mut self.stone, high, b.with_y(top), 0.326, deep())?;
            self.needle(
                high,
                if i % 3 == 0 { 9. } else { 3. },
                0.81,
                glaze("library"),
            )?;
            shard(
                &mut self.panes,
                a,
                a - Y * 6.2,
                0.88,
                6,
                rgba(86, 97, 163, 162),
            )?;
        }
        self.pillar(hi, top - hi.y)?;
        for name in ["first_sun", "second_sun", "platter", "basin"] {
            let a = deck(name) - Y * 0.69;
            for s in [-1., 1.] {
                let u = X * s * 3.;
                let join = (a.x + u.x).clamp(lo.x, hi.x);
                let bay = ((join - lo.x) * 15. / (hi.x - lo.x)).round();
                let anchor = lo.lerp(hi, bay / 15.).with_y((a.y - 6.).max(lo.y));
                rib(
                    &mut self.metal,
                    &tapered(&bend(a + u, anchor.with_y(a.y), anchor, 7), 0.26, 0.56),
                    gold(),
                )?;
            }
        }
        // The shaft of the pendulum occupies the void in the sun stair.
        let c = deck("fork").lerp(deck("second_sun"), 0.5);
        let head = c.with_y(top);
        let pivot = head.with_z(north.z);
        let foot = c.with_y(lo.y);
        for s in [-1., 1.] {
            let u = X * s * 1.52;
            rib(
                &mut self.stone,
                &tapered(
                    &bend(pivot + u - Y * 18., pivot + u, head + u, 13),
                    0.71,
                    0.33,
                ),
                deep(),
            )?;
            line(&mut self.metal, head + u, head, 0.36, gold())?;
        }
        let bob = foot + Y * 17.;
        line(&mut self.metal, head, bob, 0.23, gold())?;
        for i in 0..4 {
            let q = Quat::from_rotation_y(TAU * i as f32 / 8.) * Quat::from_rotation_x(1.5707964);
            hoop(&mut self.metal, bob, 6.4, 0.163, q, gold())?;
        }
        shard(
            &mut self.panes,
            bob + Y * 5.,
            bob - Y * 7.9,
            3.8,
            13,
            rgba(63, 164, 203, 177),
        )?;
        jewel(&mut self.glow, bob, 1.81, light())
    }

    fn stacks(&mut self, h: &Palace) -> EngineResult<()> {
        for key in ["library", "index", "linen", "dressing", "pantry"] {
            let d = &h.decks[key];
            for sign in [-1., 1.] {
                for side in [-1., 1.] {
                    let foot = d.center + vec(side * (d.half.x - 1.42), 0., sign * 6.96);
                    self.solid(foot + Y * 2.55, vec(0.82, 5.1, 6.1));
                    for i in 0..8 {
                        let edge = foot + Y * (0.15 + 0.655 * i as f32);
                        self.stone.add_box(edge, vec(0.86, 0.079, 6.12), deep())?;
                        for j in 0..16 {
                            let a = edge + Z * (j as f32 - 7.5) * 0.369;
                            let height = 0.36 + 0.045 * ((i + 2 * j) % 5) as f32;
                            let col = [wine(), deep(), gold(), china(), rgb(22, 102, 93)]
                                [(2 * i + 3 * j) % 5];
                            self.stone.add_box(
                                a + Y * (height * 0.5 + 0.05),
                                vec(0.73, height, 0.335),
                                col,
                            )?;
                            self.metal.add_box(
                                a + Y * 0.158 - X * side * 0.369,
                                vec(0.012, 0.021, 0.312),
                                gold(),
                            )?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
