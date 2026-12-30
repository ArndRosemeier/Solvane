//! Objects at hand height, shaped for the people who actually use them.
use super::*;
use canopy::carving::{moulding, round};

// A turned profile in (height, radius), bottom to top.
fn turn(m: &mut Mesh, c: Vec3, profile: &[(f32, f32)], color: Color) -> EngineResult<()> {
    let base = profile.iter().map(|v| v.1).fold(f32::INFINITY, f32::min);
    let path: Vec<_> = profile
        .iter()
        .rev()
        .map(|&(y, r)| Vec2::new(r - base, y))
        .collect();
    let mut form = Mesh::new();
    moulding(&mut form, c, &round(base, 32), &path, color)?;
    form.smooth_normals(40.);
    m.append_translated(&form, Vec3::ZERO)
}

/// A fluted shaft from `lo` to `hi` above `c`, a little fuller below.
fn shaft(m: &mut Mesh, c: Vec3, [lo, hi]: [f32; 2], color: Color) -> EngineResult<()> {
    const FLUTES: usize = 16;
    let plan = |r: f32| -> Vec<Vec2> {
        (0..FLUTES * 4)
            .map(|i| {
                let deep = [0., 0.024, 0.033, 0.024][i % 4];
                Vec2::from_angle(TAU * i as f32 / (FLUTES * 4) as f32) * (r - deep)
            })
            .collect()
    };
    let mut form = Mesh::new();
    let rings = [(lo, 0.385), (lo + (hi - lo) * 0.4, 0.372), (hi, 0.318)];
    for pair in rings.windows(2) {
        let (below, above) = (plan(pair[0].1), plan(pair[1].1));
        for i in 0..below.len() {
            let j = (i + 1) % below.len();
            let p = |v: Vec2, y: f32| c + vec(v.x, y, v.y);
            let four = [
                p(below[i], pair[0].0),
                p(above[i], pair[1].0),
                p(above[j], pair[1].0),
                p(below[j], pair[0].0),
            ];
            sheet(&mut form, four, [[0.; 2]; 4], color)?;
        }
    }
    form.smooth_normals(26.);
    m.append_translated(&form, Vec3::ZERO)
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
                self.chandelier(p + Y * 5.7, p.y + silhouette::apex(key))?;
            }
        }
        let crown = h.decks["crown"].center;
        self.supper(crown - Z * 3.)?;
        self.supper(h.decks["suite"].center - Z * 5.)?;
        self.saloon(crown)?;
        self.stair_hall(h)?;
        self.furniture(h)?;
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

    /// A column of milk glass on a carved plinth.
    pub(super) fn pillar(&mut self, p: Vec3, h: f32) -> EngineResult<()> {
        let base = if h < 4.5 {
            vec(0.8, 0.62, 0.8)
        } else {
            Vec3::ONE
        };
        let top = if h < 4.5 {
            vec(0.86, 0.66, 0.86)
        } else {
            Vec3::ONE
        };
        self.props.lay("plinth", at(p).with_stretch(base));
        self.props
            .lay("capital", at(p + Y * (h - 0.95 * top.y)).with_stretch(top));
        let (foot, head) = (1.14 * base.y, h - 0.95 * top.y);
        shaft(&mut self.stone, p, [foot - 0.13, head + 0.03], milk())?;
        self.solid(p + Y * h * 0.5, vec(0.74, h, 0.74));
        self.solid(p + Y * foot * 0.5, vec(1.24 * base.x, foot, 1.24 * base.z));
        for (y, r) in [
            (foot + 0.05, 0.4),
            (foot + 0.16, 0.392),
            (head - 0.1, 0.335),
        ] {
            hoop(&mut self.metal, p + Y * y, r, 0.026, Quat::IDENTITY, gold())?;
        }
        Ok(())
    }
    /// A lantern whose hook is 0.65 m above `c`.
    pub(super) fn lantern(&mut self, c: Vec3) -> EngineResult<()> {
        self.props.put("lantern", c + Y * 0.65, 0.);
        Ok(())
    }
    /// A chandelier on its chain from `from`, the height of the room's top.
    fn chandelier(&mut self, c: Vec3, from: f32) -> EngineResult<()> {
        self.props
            .lay("chandelier", at(c + Y * 1.4).with_scale(1.5));
        let links = ((from - c.y - 1.4) / 1.1).ceil() as usize;
        let chain = [c + Y * 1.38, c.with_y(from)];
        line(&mut self.metal, chain[0], chain[1], 0.034, gold())?;
        for i in 0..links {
            let p = chain[0].lerp(chain[1], i as f32 / links as f32);
            jewel(
                &mut self.metal,
                p,
                if i % 4 == 0 { 0.11 } else { 0.062 },
                gold(),
            )?;
        }
        self.lamps.push((c - Y * 0.6, 9., 17.));
        Ok(())
    }
    /// Supper for two under a cloth that hangs in folds.
    fn supper(&mut self, p: Vec3) -> EngineResult<()> {
        let white = rgb(236, 226, 202);
        turn(
            &mut self.cloth,
            p,
            &[(0.81, 0.86), (0.826, 0.856), (0.832, 0.83), (0.832, 0.002)],
            white,
        )?;
        self.props.put("table_foot", p, 0.);
        self.solid(p + Y * 0.41, vec(1.67, 0.82, 1.67));
        let fold = |i: usize| {
            let a = TAU * i as f32 / 144.;
            let r = vec(a.cos(), 0., a.sin());
            let hem = 0.25 + 0.094 * (a * 6.).cos();
            let swing = 0.044 * (a * 16.).sin();
            [
                p + r * 0.86 + Y * 0.812,
                p + r * (0.885 + swing * 0.45) + Y * 0.66,
                p + r * (0.93 + swing) + Y * hem,
            ]
        };
        let mut skirt = Mesh::new();
        for i in 0..144 {
            let (a, b) = (fold(i), fold(i + 1));
            for k in 0..2 {
                let four = [a[k], b[k], b[k + 1], a[k + 1]];
                sheet(&mut skirt, four, [[0.; 2]; 4], white)?;
                sheet(
                    &mut skirt,
                    [a[k + 1], b[k + 1], b[k], a[k]],
                    [[0.; 2]; 4],
                    white,
                )?;
            }
            line(&mut self.metal, a[2], b[2], 0.008, gold())?;
        }
        skirt.smooth_normals(60.);
        self.cloth.append_translated(&skirt, Vec3::ZERO)?;
        let top = p + Y * 0.834;
        self.props.put("candelabrum", top - Z * 0.2, 20.);
        self.bouquet(top + Z * 0.27, 7)?;
        self.props.put("decanter", top + vec(0.24, 0., -0.44), 0.);
        self.props.put("cloche", top + vec(-0.2, 0., 0.6), 15.);
        for s in [-1., 1.] {
            self.props.put("setting", top + X * s * 0.59, -90. * s);
            self.props
                .put("goblet", top + vec(s * 0.42, 0., -s * 0.27), 0.);
            self.props
                .put("cup", top + vec(s * 0.46, 0., s * 0.3), 40. * s);
            self.props.stand("chair", p + X * s * 1.24, -90. * s);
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
        self.lamps.push((p + Y * 1.72, 4.2, 8.5));
        Ok(())
    }
    /// A crystal vase with `n` roses and a hydrangea among them.
    pub(super) fn bouquet(&mut self, p: Vec3, n: usize) -> EngineResult<()> {
        self.props.put("vase", p, 0.);
        for i in 0..n {
            let ring = if i == 0 {
                0.
            } else {
                0.055 + 0.028 * (i % 2) as f32
            };
            let a = TAU * i as f32 / (n - 1).max(1) as f32;
            let head = p + vec(a.sin() * ring, 0.23 - ring * 0.35, a.cos() * ring);
            let id = if i % 3 == 2 {
                "rose_plum"
            } else {
                "rose_cream"
            };
            let lean = Quat::from_rotation_arc(Y, (Y * 0.11 + (head - p).with_y(0.)).normalize());
            self.props
                .lay(id, at(head).with_rotation(lean).with_scale(1.05));
        }
        Ok(())
    }

    fn saloon(&mut self, c: Vec3) -> EngineResult<()> {
        for j in 0..18 {
            let arm = |k: usize| Quat::from_rotation_y(TAU * (k as f32 + 0.5) / 18.) * Z;
            let a = c + arm(j) * 8.8;
            let b = c + arm(j + 1) * 8.8;
            // Open to the stair and to the view across from it.
            let (from, to) = (a - c, b - c);
            let open = from.z.abs() > 7.5 && to.z.abs() > 7.5;
            if from.x.abs() > 2. {
                self.pillar(a, 7.98)?;
            }
            if !open {
                self.lancet(a, b, 8.)?;
                let drop = (a + b) * 0.5 + Y * 1.217;
                jewel(&mut self.metal, drop, 0.086, gold())?;
            }
            let top = a + Y * 8.;
            line(&mut self.metal, top, b + Y * 8., 0.136, gold())?;
            rib(
                &mut self.metal,
                &tapered(&bend(top, top + Y * 7.46, c + Y * 15.3, 12), 0.22, 0.09),
                gold(),
            )?;
            if j % 2 == 1 && from.x.abs() > 2. {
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
            // (Leaned back, they pass over the roof of the stair from the dawn.)
            let q = Quat::from_rotation_x(0.3) * Quat::from_rotation_z(tilt);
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
        self.pendulum(head, foot + Y * 17.)
    }

    /// The rod and the shining bob, hung from `head`. Apart from the rest
    /// of the hall so that it can swing.
    fn pendulum(&mut self, head: Vec3, bob: Vec3) -> EngineResult<()> {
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
}
