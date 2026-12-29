//! The glasshouse, north gables and clock keep different profiles even at
//! the far end of the quay. All spring from the same edges as the doors.
use super::*;

pub(super) fn glaze(key: &str) -> Color {
    match key {
        "garden" | "roses" => rgba(43, 159, 126, 76),
        "library" | "index" => rgba(102, 79, 172, 80),
        "linen" | "suite" | "dressing" => rgba(189, 95, 115, 76),
        "laboratory" | "storm" | "winter" => rgba(54, 143, 190, 80),
        "kitchen" | "pantry" => rgba(211, 144, 71, 54),
        "crown" => rgba(55, 91, 139, 34),
        "drum" => rgba(154, 66, 74, 114),
        _ => rgba(63, 118, 163, 59),
    }
}
/// How high above its floor a room's top is, where its chandelier hangs.
pub(super) fn apex(key: &str) -> f32 {
    match key {
        "rotunda" | "gallery" => 35.5,
        "clock" => 39.5,
        "library" => 37.6,
        "linen" => 30.6,
        "suite" | "dressing" => 25.6,
        "index" => 23.9,
        "garden" => 32.5,
        "laboratory" => 23.5,
        "roses" => 25.5,
        "kitchen" => 21.8,
        "winter" => 23.8,
        "drum" => 46.36,
        "storm" => 45.8,
        // The pantry's middle, between its two domes.
        _ => 13.9,
    }
}
const SIDES: [Vec3; 4] = [X, Z, Vec3::NEG_X, Vec3::NEG_Z];
fn ray(i: usize, n: usize) -> Vec3 {
    let (a, b) = (TAU * i as f32 / n as f32).sin_cos();
    X * a + Z * b
}
fn curved(
    m: &mut Mesh,
    a: Vec3,
    b: Vec3,
    c: Vec3,
    r: f32,
    s: f32,
    tint: Color,
) -> EngineResult<()> {
    rib(m, &tapered(&bend(a, b, c, 6), r, s), tint)
}

impl Cut {
    pub(super) fn lancet(&mut self, l: Vec3, r: Vec3, height: f32) -> EngineResult<()> {
        let mid = (l + r) * 0.5;
        let crown = mid + Y * (height - 0.18);
        let spring = height * 0.62;
        let axis = (r - l).normalize();
        let tilt = Quat::from_rotation_arc(Y, axis.cross(Y));
        for u in [l, r] {
            let peak = mid.lerp(u, 0.54) + Y * (spring + (height - spring) * 0.48);
            curved(
                &mut self.metal,
                u + Y * spring,
                u + Y * (height - 1.04),
                crown,
                0.124,
                0.065,
                gold(),
            )?;
            curved(
                &mut self.metal,
                u + Y * (spring - 0.6),
                mid.lerp(u, 0.97) + Y * (spring + 0.69),
                peak,
                0.05,
                0.045,
                gold(),
            )?;
            curved(
                &mut self.metal,
                mid + Y * spring,
                mid + Y * (spring + 0.79),
                peak,
                0.05,
                0.045,
                gold(),
            )?;
        }
        let eye = mid + Y * (spring + (height - spring) * 0.63);
        hoop(&mut self.metal, eye, 0.32, 0.052, tilt, gold())?;
        line(&mut self.metal, eye + Y * 0.32, crown, 0.03, gold())?;
        self.post(l, spring)?;
        line(
            &mut self.metal,
            mid + Y * 1.21,
            mid + Y * (spring + 0.05),
            0.032,
            gold(),
        )
    }

    /// The slender column an arch of a wall springs from.
    pub(super) fn post(&mut self, p: Vec3, spring: f32) -> EngineResult<()> {
        let form = [
            (0.17, 0.27),
            (0.62, 0.22),
            (0.74, 0.15),
            (spring - 0.22, 0.14),
            (spring, 0.24),
            (spring + 0.12, 0.17),
        ];
        rib(&mut self.metal, &form.map(|(y, r)| (p + Y * y, r)), gold())
    }

    pub(super) fn baluster(&mut self, p: Vec3) -> EngineResult<()> {
        let stem = [
            (-0.03, 0.17),
            (0.14, 0.17),
            (0.29, 0.092),
            (1.04, 0.088),
            (1.14, 0.14),
            (1.25, 0.096),
            (1.35, 0.145),
            (1.46, 0.04),
        ];
        rib(&mut self.metal, &stem.map(|(h, r)| (p + Y * h, r)), gold())
    }
    pub(super) fn arcade(&mut self, a: Vec3, b: Vec3, offset: Vec3) -> EngineResult<()> {
        let n = (a.distance(b) / 5.5).ceil() as usize;
        // The deck stays level. Its ribs carry the load out to each pier.
        if a.y == b.y && a.distance(b) > 24. {
            let sag = (a.distance(b) * 0.21).min(9.8);
            let centre = (a + b) * 0.5 - Y * 0.63;
            for foot in [a, b] {
                let heel = foot - Y * sag;
                let control = foot.lerp(centre, 0.25).with_y(centre.y);
                curved(&mut self.stone, heel, control, centre, 0.54, 0.27, deep())?;
                let edge = offset.normalize() * 0.3;
                curved(
                    &mut self.metal,
                    heel + edge - Y * 0.06,
                    control + edge,
                    centre + edge,
                    0.39,
                    0.12,
                    gold(),
                )?;
                line(&mut self.metal, heel, foot - Y * 0.06, 0.29, gold())?;
                for t in [0.18, 0.37, 0.56] {
                    let p = heel.lerp(control, t).lerp(control.lerp(centre, t), t);
                    line(&mut self.metal, p, p.with_y(a.y), 0.105, gold())?;
                }
            }
        }
        for i in 0..n {
            let l = a.lerp(b, i as f32 / n as f32);
            let r = a.lerp(b, (i + 1) as f32 / n as f32);
            let head = (l + r) * 0.5 + Y * 5.45;
            line(&mut self.stone, l + Y * 1.25, l + Y * 5.7, 0.128, milk())?;
            self.solid(l + Y * 2.2, vec(0.26, 2., 0.26));
            for u in [l, r] {
                curved(
                    &mut self.metal,
                    u + Y * 2.83,
                    u + Y * 4.68,
                    head,
                    0.145,
                    0.091,
                    gold(),
                )?;
            }
            // (Its ends reach a little into the walls it comes from.)
            let on = (b - a).normalize() * 0.03;
            let from = if i == 0 { l - on } else { l };
            let to = if i + 1 == n { r + on } else { r };
            line(
                &mut self.stone,
                from + Y * 5.64,
                to + Y * 5.64,
                0.21,
                deep(),
            )?;
            line(&mut self.glow, l + Y * 5.45, r + Y * 5.45, 0.046, light())?;
            let ridge = Y * 6.93 - offset;
            line(&mut self.metal, l + Y * 5.64, l + ridge, 0.12, gold())?;
            self.pane(
                [l + Y * 5.64, r + Y * 5.64, r + ridge, l + ridge],
                rgba(64, 118, 160, 103),
            )?;
            self.pane(
                [l + Y * 1.26, r + Y * 1.26, r + Y * 5.54, l + Y * 5.54],
                rgba(59, 115, 170, 41),
            )?;
        }
        Ok(())
    }

    pub(super) fn pendant(&mut self, d: &Deck, drop: f32) -> EngineResult<()> {
        let c = d.center - Y * 0.53;
        let foot = c - Y * drop;
        for side in SIDES {
            let p = c + side * d.half;
            let v = side.cross(Y) * d.half;
            let n = if drop > 7. { 6 } else { 2 };
            for j in 0..n {
                let base = p + v * (j as f32 * 2. / n as f32 - 1.);
                let path = bend(base, foot.lerp(c, 0.73), foot, 7);
                let tint = if j % 2 == 0 { gold() } else { milk() };
                rib(&mut self.metal, &tapered(&path, 0.28, 0.112), tint)?;
                if j == 0 && drop > 7. {
                    shard(
                        &mut self.panes,
                        base,
                        base - Y * 6.9,
                        1.05,
                        7,
                        rgba(71, 161, 188, 135),
                    )?;
                    line(&mut self.metal, base, base - Y * 7.6, 0.133, gold())?;
                }
            }
        }
        shard(
            &mut self.panes,
            c,
            foot - Y * 1.7,
            drop * 0.26,
            10,
            rgba(58, 113, 164, 162),
        )?;
        jewel(&mut self.glow, foot, 0.32, light())
    }

    // The upper lights run over the doors. An odd number of bays always
    // centres the middle arch over the entire walking lane.
    fn clerestory(
        &mut self,
        rim: Vec3,
        out: Vec3,
        v: Vec3,
        height: f32,
        tint: Color,
    ) -> EngineResult<()> {
        let bays = if v.length() > 21. { 7 } else { 5 };
        let base = rim + out * 0.71;
        let sill = Y * 8.46;
        let eave = Y * height;
        let inner = (bays - 1) / 2;
        let jamb = v.normalize() * (HALF + 0.96);
        let axis = |i: usize| {
            if i <= inner {
                (-v).lerp(-jamb, i as f32 / inner as f32)
            } else {
                jamb.lerp(v, (i - inner - 1) as f32 / inner as f32)
            }
        };
        for i in 0..bays {
            let l = base + axis(i);
            let r = base + axis(i + 1);
            let half = (r - l) * 0.5;
            let mid = l + half;
            let a = l - out * 0.71;
            let b = r - out * 0.71;
            self.pane(
                [a + sill, b + sill, b + eave, a + eave],
                Color { a: 0.31, ..tint },
            )?;
            let tip = mid + eave - Y * 0.37;
            let eye = mid + (sill + eave) * 0.5;
            for p in [l, r] {
                let spring = p + Y * 6.7;
                let guide = p + eave - Y * 2.52;
                curved(&mut self.stone, spring, guide, tip, 0.39, 0.24, deep())?;
                let lip = out * 0.29;
                curved(
                    &mut self.metal,
                    spring + lip + Y * 0.06,
                    guide + lip,
                    tip + lip,
                    0.245,
                    0.095,
                    gold(),
                )?;
                let start = p.lerp(mid, 0.42) + sill;
                curved(
                    &mut self.glow,
                    start,
                    start + Y * 1.65,
                    eye + Y * 1.6,
                    0.125,
                    0.088,
                    rgb(255, 171, 83),
                )?;
            }
            let tilt = Quat::from_rotation_arc(Y, out);
            hoop(&mut self.metal, eye, 0.91, 0.147, tilt, gold())?;
            // What shines before the glass is held by it.
            for held in [
                eye,
                eye + Y * 0.91,
                l.lerp(mid, 0.42) + sill + Y * 0.05,
                r.lerp(mid, 0.42) + sill + Y * 0.05,
            ] {
                line(&mut self.metal, held, held - out * 0.73, 0.06, gold())?;
            }
            jewel(&mut self.glow, eye, 0.41, light())?;
            if i > 0 {
                let p = l - out * 0.08;
                rib(
                    &mut self.stone,
                    &[
                        (p - Y * 3.78, 0.09),
                        (p - Y * 0.55, 0.76),
                        (p + Y * 1.03, 0.55),
                        (p + Y * 6.94, 0.39),
                        (p + sill, 0.59),
                        (p + eave, 0.30),
                    ],
                    deep(),
                )?;
                let flute = p + out * 0.46;
                line(
                    &mut self.metal,
                    flute - Y * 0.72,
                    flute + eave,
                    0.179,
                    gold(),
                )?;
                for side in [-1., 1.] {
                    let glow = p + half.normalize() * side * 0.44 + out * 0.12;
                    line(
                        &mut self.glow,
                        glow + Y * 1.27,
                        glow + Y * 6.95,
                        0.108,
                        rgb(255, 187, 94),
                    )?;
                }
                self.needle(p + eave - Y * 1.8, 5.64, 0.76, tint)?;
            }
        }
        for (dy, r, color) in [(-0.49, 0.38, deep()), (0., 0.19, gold())] {
            let c = rim + eave + Y * dy;
            line(&mut self.metal, c - v * 0.999, c + v * 0.999, r, color)?;
        }
        Ok(())
    }

    pub(super) fn roof(&mut self, d: &Deck, key: &str, tint: Color) -> EngineResult<()> {
        if key != "crown" && key != "kitchen" {
            self.star(d.center, 4.2)?;
        }
        let p = d.center;
        let h = d.half;
        let tier = match key {
            "rotunda" | "gallery" => 36.,
            "clock" => 40.,
            _ => 0.,
        };
        let glass = Color { a: 0.52, ..tint };
        let eave = match key {
            "garden" | "roses" | "library" | "linen" | "laboratory" | "suite" => 15.6,
            "pantry" | "kitchen" | "index" | "dressing" | "winter" | "storm" => 13.9,
            _ => 8.46,
        };
        for side in SIDES {
            let along = side.cross(Y);
            let rim = p + side * h;
            let v = along * h;
            for (height, r, col) in [
                (-0.68, 0.38, deep()),
                (-1.04, 0.115, gold()),
                (8.15, 0.26, deep()),
                (8.44, 0.107, gold()),
            ] {
                let a = rim + Y * height;
                line(&mut self.metal, a - v * 0.999, a + v * 0.999, r, col)?;
            }
            if tier > 0. {
                self.tower_side(rim, side, v, tier, glass)?;
            } else if eave > 8.46 {
                self.clerestory(rim, side, v, eave, glass)?;
            }
            let corner = rim - v;
            self.pier(corner, if tier > 0. { tier } else { eave + 0.34 })?;
            if tier > 0. {
                self.buttresses(corner, side, along, tier, glass)?;
            }
            if matches!(
                key,
                "garden" | "roses" | "kitchen" | "winter" | "laboratory"
            ) {
                self.needle(corner + Y * eave, 7., 0.82, glass)?;
            }
        }
        if !matches!(key, "clock" | "gallery" | "crown") {
            self.pendant(
                d,
                if key == "rotunda" {
                    29.
                } else if key == "library" || key == "laboratory" {
                    11.
                } else {
                    18.
                },
            )?;
        }
        self.crest(p + Y * eave, h, key, glass)
    }

    /// What stands on the eaves at `spring`: gables, domes, needles.
    fn crest(&mut self, spring: Vec3, h: Vec3, key: &str, glass: Color) -> EngineResult<()> {
        match key {
            "clock" | "gallery" | "rotunda" => (),
            "library" | "index" | "linen" | "dressing" | "suite" => {
                let tall = if key == "library" {
                    22.
                } else if key == "linen" {
                    15.
                } else {
                    10.
                };
                self.gable(spring, h, tall, glass)?;
                for s in SIDES {
                    let a = spring + (s + s.cross(Y)) * h;
                    if key == "library" {
                        self.needle(a, 13., 1.4, glass)?;
                    } else {
                        self.spindle(a, 2.4, 12., glass)?;
                        // (The winter hangs over the dressing room.)
                        let tall = if key == "dressing" { 7.5 } else { 12. };
                        self.needle(a + Y * 12., tall, 3.3, glass)?;
                    }
                }
            }
            "crown" => {
                self.dome(spring, h.x, 8., glass)?;
                for s in SIDES {
                    self.needle(spring + (s + s.cross(Y)) * h, 14., 1.85, glass)?;
                }
                self.orrery(spring + Y * 25., 15.4)?;
            }
            "garden" | "laboratory" | "roses" | "kitchen" | "winter" => {
                let r = h.x.min(h.z);
                let height = match key {
                    "garden" => 17.,
                    // (The drum hangs over it.)
                    "laboratory" => 8.,
                    "kitchen" => 8.,
                    _ => 10.,
                };
                self.dome(spring, r, height, glass)?;
                self.spindle(spring + Y * height, 2.1, 3.8, glass)?;
                self.dome(spring + Y * (height + 3.8), 2.26, 2.6, glass)?;
                for s in SIDES {
                    let a = spring + (s + s.cross(Y)) * h * 0.81;
                    self.dome(
                        a,
                        r * 0.232,
                        if key == "laboratory" { 9. } else { 4.6 },
                        glass,
                    )?;
                }
            }
            "drum" => {
                self.spindle(spring, 23., 15., glass)?;
                self.needle(spring + Y * 15., 23., 23., glass)?;
                for i in 0..13 {
                    self.needle(spring + ray(i, 13) * 23., 32., 2.2, glass)?;
                }
            }
            "pantry" => {
                for x in [-12., 12.] {
                    self.dome(spring + X * x, 12., 7., glass)?;
                }
                // The beams the two domes rest on, and the glass between
                // them and the walls.
                for s in [-1., 1.] {
                    let (z, x) = (Z * s * 12., X * s * 24.);
                    let (w, l) = (X * h.x, Z * h.z);
                    line(&mut self.stone, spring + z - w, spring + z + w, 0.2, deep())?;
                    line(
                        &mut self.stone,
                        spring + x - l,
                        spring + x + l,
                        0.19,
                        deep(),
                    )?;
                    let edge = Z * s * h.z;
                    let lid = Y * 0.03;
                    self.pane(
                        [
                            spring + z - w,
                            spring + z + w,
                            spring + edge + w,
                            spring + edge - w,
                        ]
                        .map(|p| p + lid),
                        glass,
                    )?;
                }
                line(
                    &mut self.stone,
                    spring - Z * h.z,
                    spring + Z * h.z,
                    0.19,
                    deep(),
                )?;
            }
            _ => {
                for s in SIDES {
                    self.needle(spring + s * 10., 16., 6., glass)?;
                }
                self.needle(spring, 32., 9., glass)?;
                // The beams that carry them all from wall to wall.
                for (u, w) in [(X, h.x), (Z, h.z)] {
                    line(
                        &mut self.stone,
                        spring - u * w,
                        spring + u * w,
                        0.24,
                        deep(),
                    )?;
                }
            }
        }
        Ok(())
    }
    fn buttresses(
        &mut self,
        corner: Vec3,
        side: Vec3,
        along: Vec3,
        tier: f32,
        glass: Color,
    ) -> EngineResult<()> {
        let clock = tier > 36.;
        let spire = corner + (side - along) * 2.1;
        let reach = if clock { 0.77 } else { 1. };
        self.spindle(spire, 3.27, tier * reach, Color { a: 0.36, ..glass })?;
        self.needle(
            spire + Y * tier * reach,
            if clock { 23. } else { 10. },
            4.2,
            glass,
        )?;
        for dy in [0., 0.85, tier * reach - 0.8] {
            hoop(
                &mut self.metal,
                spire + Y * dy,
                3.41,
                0.235,
                Quat::IDENTITY,
                gold(),
            )?;
        }
        for s in [side, -along] {
            curved(
                &mut self.stone,
                spire + s * 2.9 + Y * tier * 0.58,
                spire + s * 3.4 + Y * tier * 0.09,
                spire + s * 8.6 + Y * 1.6,
                0.42,
                0.86,
                deep(),
            )?;
            let small = spire + s * 8.6;
            curved(
                &mut self.metal,
                small + Y * 2.,
                small - Y * 2.5,
                spire - Y * 1.1,
                0.31,
                0.49,
                gold(),
            )?;
            self.needle(small + Y * 0.89, 12.4, 1.58, glass)?;
            shard(
                &mut self.panes,
                small + Y * 2.5,
                small - Y * 11.,
                1.91,
                8,
                rgba(161, 110, 62, 151),
            )?;
            line(
                &mut self.metal,
                small - Y * 10.,
                small + Y * 3.,
                0.212,
                gold(),
            )?;
        }
        Ok(())
    }

    fn pier(&mut self, c: Vec3, h: f32) -> EngineResult<()> {
        self.solid(c + Y * 1.2, vec(1.6, 2.4, 1.6));
        rib(
            &mut self.stone,
            &[
                (c - Y * 1.36, 1.08),
                (c + Y * 0.1, 1.12),
                (c + Y * 1.3, 0.65),
                (c + Y * (h - 1.6), 0.49),
                (c + Y * (h - 0.58), 0.92),
                (c + Y * h, 0.93),
            ],
            milk(),
        )?;
        for at in [0.24, 1.02, h - 0.74, h - 0.09] {
            hoop(
                &mut self.metal,
                c + Y * at,
                if at == 0.24 { 1.09 } else { 0.87 },
                0.12,
                Quat::IDENTITY,
                gold(),
            )?;
        }
        for u in SIDES {
            line(
                &mut self.metal,
                c + u * 0.63 + Y * 0.56,
                c + u * 0.51 + Y * (h - 0.61),
                0.102,
                gold(),
            )?;
        }
        Ok(())
    }

    fn tower_side(
        &mut self,
        base: Vec3,
        dir: Vec3,
        v: Vec3,
        h: f32,
        tint: Color,
    ) -> EngineResult<()> {
        let bottom = base + Y * 8.46;
        let y = h - 9.55;
        for i in 0..6 {
            let l = bottom + v * (i as f32 / 3. - 1.);
            let r = l + v / 3.;
            self.pane([l, r, r + Y * y, l + Y * y], Color { a: 0.21, ..tint })?;
            self.lancet(l, r, y)?;
            // (Neighbours share their feet: one stands a finger before the other.)
            let mid = (l + r) * 0.5 + dir * (0.49 + 0.012 * (i % 2) as f32);
            let half = (r - l) * 0.5;
            for h in [0.85, 1.56, 7.06, 15.46, y - 0.92] {
                line(
                    &mut self.metal,
                    l + Y * h + dir * 0.41,
                    r + Y * h + dir * 0.41,
                    0.172,
                    gold(),
                )?;
            }
            for s in [-1., 1.] {
                let a = mid + half * s;
                let b = mid + Y * (y - 0.97);
                curved(
                    &mut self.stone,
                    a + Y * 13.,
                    a + Y * (y - 3.68),
                    b,
                    0.387,
                    0.252,
                    deep(),
                )?;
                curved(
                    &mut self.metal,
                    a + Y * 8.,
                    a + Y * 13.9,
                    mid + Y * 15.46,
                    0.193,
                    0.176,
                    gold(),
                )?;
                let spire = a.lerp(mid, 0.38) + Y * 5.82;
                curved(
                    &mut self.metal,
                    a + Y * 3.37,
                    a + Y * 5.35,
                    spire,
                    0.122,
                    0.095,
                    gold(),
                )?;
                curved(
                    &mut self.metal,
                    mid + Y * 3.37,
                    mid + Y * 5.35,
                    spire,
                    0.122,
                    0.095,
                    gold(),
                )?;
                line(
                    &mut self.glow,
                    mid + half * s * 0.39 + Y * 1.59,
                    mid + half * s * 0.39 + Y * 13.97,
                    0.143,
                    rgb(216, 139, 68),
                )?;
            }
            let tilt = Quat::from_rotation_arc(Y, dir);
            for h in [11.4, y - 5.8] {
                let eye = mid + Y * h;
                hoop(&mut self.metal, eye, 1.63, 0.163, tilt, gold())?;
                jewel(&mut self.glow, eye, 0.438, light())?;
                // Both are held off the glass by a bracket.
                for held in [eye, eye + Y * 1.63, eye - Y * 1.63] {
                    line(&mut self.metal, held, held - dir * 0.53, 0.07, gold())?;
                }
            }
            rib(
                &mut self.stone,
                &[
                    (l, 0.48),
                    (l + Y * 1.6, 0.32),
                    (l + Y * (y - 2.), 0.31),
                    (l + Y * y, 0.55),
                ],
                deep(),
            )?;
            line(
                &mut self.metal,
                l + dir * 0.3 + Y * 0.05,
                l + dir * 0.3 + Y * (y - 0.05),
                0.116,
                gold(),
            )?;
            for k in 1..4 {
                let a = l + v * (k as f32 / 12.);
                line(&mut self.metal, a, a + Y * (y - 4.9), 0.066, gold())?;
            }
            if i % 2 == 0 {
                self.needle(l + dir * 0.7 + Y * (y - 4.), 8.4, 1.1, tint)?;
            }
        }
        if h > 36. {
            self.clock_face(bottom + Y * (y * 0.515) + dir * 1.18, dir, 12.1)?;
        }
        Ok(())
    }

    fn clock_face(&mut self, c: Vec3, dir: Vec3, r: f32) -> EngineResult<()> {
        let x = Y.cross(dir);
        let turn = Quat::from_rotation_arc(Y, dir);
        let mark = |t: f32| {
            let a = t * TAU / 13.;
            Y * a.cos() + x * a.sin()
        };
        line(&mut self.stone, c - dir * 0.4, c, r, deep())?;
        line(
            &mut self.glow,
            c + dir * 0.014,
            c + dir * 0.054,
            r * 0.959,
            rgb(232, 151, 72),
        )?;
        for scale in [1.01, 0.965, 0.81, 0.59, 0.235] {
            hoop(
                &mut self.metal,
                c + dir * 0.07,
                r * scale,
                if scale > 1. { 0.42 } else { 0.17 },
                turn,
                gold(),
            )?;
        }
        for i in 0..13 {
            let v = mark(i as f32);
            let d = mark(i as f32 + 0.5);
            let face = c + dir * 0.14;
            rib(
                &mut self.stone,
                &[
                    (face + v * r * 0.63, 0.14),
                    (face + v * r * 0.76, 0.42),
                    (face + v * r * 0.935, 0.09),
                ],
                deep(),
            )?;
            rib(
                &mut self.metal,
                &[
                    (face + d * 1.1, 0.09),
                    (face + d * r * 0.42, 0.36),
                    (face + d * r * 0.76, 0.067),
                ],
                gold(),
            )?;
            for k in 1..5 {
                let a = mark(i as f32 + k as f32 / 5.);
                line(
                    &mut self.glow,
                    face + a * r * 0.858,
                    face + a * r * 0.932,
                    0.068,
                    light(),
                )?;
            }
        }
        self.hands(c, dir, r)?;
        line(&mut self.metal, c, c + dir * 1.48, 0.61, gold())?;
        jewel(&mut self.glow, c + dir * 1.7, 0.84, light())
    }

    /// The two hands of the face at `c`, apart from it so that they can turn.
    fn hands(&mut self, c: Vec3, dir: Vec3, r: f32) -> EngineResult<()> {
        let x = Y.cross(dir);
        let mark = |t: f32| {
            let a = t * TAU / 13.;
            Y * a.cos() + x * a.sin()
        };
        for (t, len, z) in [(11., 0.55, 0.66), (2., 0.91, 1.41)] {
            let a = mark(t);
            let foot = c + dir * z;
            rib(
                &mut self.metal,
                &[
                    (foot - a * 3.1, 0.38),
                    (foot, 0.28),
                    (foot + a * r * len * 0.72, 0.7),
                    (foot + a * r * len, 0.035),
                ],
                gold(),
            )?;
        }
        Ok(())
    }

    fn orrery(&mut self, c: Vec3, r: f32) -> EngineResult<()> {
        for (j, (tilt, yaw)) in [
            (0., 0.),
            (1.57, 0.),
            (1.57, 1.57),
            (0.73, 0.45),
            (-0.49, -0.36),
        ]
        .into_iter()
        .enumerate()
        {
            let q = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(tilt);
            let radius = r * (1.12 - j as f32 * 0.067);
            for s in [-1., 1.] {
                hoop(&mut self.metal, c, radius + s * 0.31, 0.214, q, gold())?;
            }
            for i in 0..13 {
                let v = q * ray(i, 13);
                line(
                    &mut self.metal,
                    c + v * (radius - 0.47),
                    c + v * (radius + 0.47),
                    0.135,
                    gold(),
                )?;
            }
            let at = c + q * ray(j + 2, 7) * radius;
            jewel(&mut self.glow, at, 0.78, light())?;
            hoop(&mut self.metal, at, 1.41, 0.13, q, gold())?;
        }
        line(
            &mut self.metal,
            c - Y * (r + 2.),
            c + Y * (r + 6.),
            0.35,
            gold(),
        )?;
        jewel(&mut self.glow, c, 2.38, light())?;
        shard(
            &mut self.panes,
            c + Y * (r + 7.),
            c + Y * r,
            1.4,
            8,
            rgba(212, 141, 52, 157),
        )
    }

    fn spindle(&mut self, p: Vec3, r: f32, height: f32, tint: Color) -> EngineResult<()> {
        let n = if r > 8. { 26 } else { 10 };
        for i in 0..n {
            let a = p + ray(i, n) * r;
            let b = p + ray(i + 1, n) * r;
            self.pane([a, b, b + Y * height, a + Y * height], tint)?;
            line(&mut self.metal, a, a + Y * height, 0.114, gold())?;
            if r > 8. {
                self.lancet(a, b, height)?;
            }
        }
        for a in [p, p + Y * height] {
            hoop(&mut self.metal, a, r, 0.21, Quat::IDENTITY, gold())?;
        }
        // A narrow one stands on spokes over whatever bears it.
        if r < 8. {
            for u in [X, Z] {
                line(&mut self.metal, p - u * r, p + u * r, 0.12, gold())?;
            }
        }
        Ok(())
    }

    fn dome(&mut self, p: Vec3, r: f32, height: f32, tint: Color) -> EngineResult<()> {
        let n = if r < 6. { 12 } else { 26 };
        let at = |i: usize, j: usize| {
            let t = j as f32 * 1.46 / 6.;
            p + ray(i, n) * r * t.cos() + Y * height * t.sin()
        };
        for i in 0..n {
            let curve: Vec<_> = (0..=6)
                .map(|j| (at(i, j), if r < 6. { 0.079 } else { 0.159 }))
                .collect();
            rib(&mut self.metal, &curve, gold())?;
            for j in 0..6 {
                self.pane(
                    [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                    tint,
                )?;
            }
        }
        for j in [0, 2, 5, 6] {
            let a = at(0, j);
            hoop(
                &mut self.metal,
                p.with_y(a.y),
                a.z - p.z,
                0.102,
                Quat::IDENTITY,
                gold(),
            )?;
        }
        // The eye at the top is spoked, and its needle stands on the hub.
        let (eye, top) = (at(0, 6).z - p.z, p + Y * height * 1.46f32.sin());
        for u in [X, Z] {
            line(&mut self.metal, top - u * eye, top + u * eye, 0.12, gold())?;
        }
        self.needle(p + Y * height, if r < 6. { 3.4 } else { 5.8 }, 0.62, tint)
    }

    pub(super) fn needle(&mut self, c: Vec3, h: f32, r: f32, tint: Color) -> EngineResult<()> {
        let point = c + Y * h;
        let n = if r > 5. { 16 } else { 8 };
        for i in 0..n {
            let a = c + ray(i, n) * r;
            let b = c + ray(i + 1, n) * r;
            let m = a.lerp(point, 0.97);
            self.pane([a, b, b.lerp(point, 0.97), m], tint)?;
            line(&mut self.metal, a, point, 0.103, gold())?;
        }
        hoop(&mut self.metal, c, r, 0.138, Quat::IDENTITY, gold())?;
        // A wide one overhangs what bears it: it sits there on spokes.
        if (2. ..5.).contains(&r) {
            for u in [X, Z] {
                line(&mut self.metal, c - u * r, c + u * r, 0.13, gold())?;
            }
        }
        line(
            &mut self.metal,
            point - Y * 0.71,
            point + Y * 1.66,
            0.105,
            gold(),
        )?;
        jewel(&mut self.glow, point, 0.24, light())
    }

    fn gable(&mut self, c: Vec3, h: Vec3, height: f32, tint: Color) -> EngineResult<()> {
        for side in [-1., 1.] {
            let base = c + Z * h.z * side;
            let peak = base + Y * height;
            for i in 0..8 {
                let a = base + X * h.x * (i as f32 / 4. - 1.);
                let b = a + X * h.x / 4.;
                self.pane([a, b, b.lerp(peak, 0.985), a.lerp(peak, 0.985)], tint)?;
                line(
                    &mut self.metal,
                    a.lerp(peak, 0.006),
                    a.lerp(peak, 0.994),
                    0.142,
                    gold(),
                )?;
                let e = c + X * h.x * side + Z * h.z * (i as f32 / 4. - 1.);
                let f = e + Z * h.z / 4.;
                let g = Y * height - X * h.x * side;
                self.pane([e, f, f + g, e + g], tint)?;
                line(&mut self.stone, e, e + g, 0.205, deep())?;
                if i % 2 == 0 {
                    self.needle(e + g, 5.5, 0.58, tint)?;
                }
            }
        }
        let top = c + Y * height;
        line(&mut self.metal, top - Z * h.z, top + Z * h.z, 0.24, gold())
    }
}
