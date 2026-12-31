//! The Sheared Spire inside: the Keepers' halls round the light, the storeys
//! of the half that fell and now lie on their side, the stones the light
//! pulled out of the walls and the Keepers chained down, and the open cut.
use super::forms::dimmed;
use super::room::Room;
use super::*;
use solvane_areas::noise::{fbm2, smoothstep, Rng};

mod carried;

fn marble() -> Color {
    rgb(214, 207, 196)
}
fn worn() -> Color {
    rgb(176, 168, 160)
}
fn bronze() -> Color {
    rgb(172, 134, 80)
}
/// The rings that steer the light: a pale bronze, or its violet turns them red.
fn way_metal() -> Color {
    rgb(214, 204, 170)
}
fn blue() -> Color {
    rgb(36, 54, 128)
}
/// The way-light, and the glass it leaves where it cut.
fn ley() -> Color {
    rgb(168, 124, 255)
}
/// Storm light through a window.
fn storm() -> Color {
    rgb(138, 160, 214)
}

pub(super) fn build(
    w: &Warren,
    s: &Setting,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<()> {
    let room = Room::of(w, &s.chamber)?;
    let mut m = Casting::default();
    match s.form {
        Form::SpireHall => {
            m.keepers_hall(&room, !s.windowless)?;
            if s.chamber == "foundation_hall" {
                carried::stack(&mut m, &room, Vec3::new(7.6, 0., 4.7), 32.)?;
            }
        }
        Form::SpireStorey => {
            m.fallen_storey(&room)?;
            if s.chamber == "sideways_observatory" {
                carried::dead_watchers(&room, batches, solids)?;
            }
        }
        Form::SpireHanging => m.hanging_stones(&room)?,
        Form::SpireShaft => m.light_shaft(&room)?,
        Form::SpireRound => {
            let ways = (s.ways).ok_or_else(|| bad("spire_round needs its `ways`"))?;
            m.round(&room, ways)?
        }
        Form::SpireCut => m.open_cut(&room)?,
        other => return Err(bad(format!("{other:?} is no part of a spire"))),
    }
    if m.stone.face_count() > 0 {
        let marble = crate::land::textures_dir().join("marble_face");
        crate::material_assets::layer(marble, 6.4)?.apply_triplanar(&mut m.stone)?;
        m.stone.set_surface_material(SurfaceMaterial::STONE.with_seed(5201.));
        m.stone.set_growth(Growth { moss: 0., lichen: 0.05, stains: 0.45 })?;
    }
    m.publish(vec![room.place()], batches, lamps, solids)
}

/// A curve on the wall from the foot at angle `a` to the crown over `eye`.
fn rib_line(room: &Room, eye: Vec3, a: f32, reach: f32) -> Vec<Vec3> {
    const POINTS: usize = 9;
    let out = X * a.sin() + Z * a.cos();
    let line: Vec<_> = (0..POINTS)
        .map_while(|i| {
            let up = -0.32 + (PI * 0.5 + 0.30) * i as f32 / (POINTS - 1) as f32;
            room.wall(eye, out * up.cos() + Y * up.sin(), reach)
        })
        .collect();
    if line.len() == POINTS {
        line
    } else {
        vec![]
    }
}

/// Where the wall along `out` is, if it stands upright for `tall` metres
/// over `from` and no way leaves through it.
fn flat_wall(room: &Room, from: Vec3, out: Vec3, tall: f32) -> Option<Vec3> {
    let reach = room.size.x.max(room.size.z) * 1.5;
    let side = Y.cross(out);
    let hits: Option<Vec<f32>> = [
        (0., 0.),
        (0., 0.75),
        (-1., 0.2),
        (1., 0.2),
        (-0.8, 0.7),
        (0.8, 0.7),
    ]
    .into_iter()
    .map(|(u, v)| {
        let eye = from + side * u + Y * v * tall;
        room.wall(eye, out, reach).map(|p| (p - eye).dot(out))
    })
    .collect();
    let hits = hits?;
    let (near, far) = hits
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), d| (a.min(*d), b.max(*d)));
    (far - near < 1.3).then(|| from + out * near)
}

/// A wedge of cut stone broken off the tower: a box out of true.
fn rubble(m: &mut Mesh, at: Vec3, half: Vec3, rng: &mut Rng, c: Color) -> EngineResult<()> {
    let q = engine::glam::Quat::from_euler(
        engine::glam::EulerRot::YXZ,
        rng.range([0., TAU]),
        rng.range([-0.4, 0.4]),
        rng.range([-0.4, 0.4]),
    );
    add_turned_box(
        m,
        at,
        [q * X, q * Y, q * Z],
        half,
        c.lerp(worn(), rng.f32()),
    )
}

/// A chain from `a` to `b`: every other link stands across.
fn chain(m: &mut Mesh, a: Vec3, b: Vec3) -> EngineResult<()> {
    const LINK_M: f32 = 0.3;
    let d = (b - a).normalize();
    let u = d.cross(if d.y.abs() > 0.9 { X } else { Y }).normalize();
    let v = d.cross(u);
    let links = (a.distance(b) / LINK_M).max(1.) as usize;
    for i in 0..links {
        let mid = a + d * LINK_M * (i as f32 + 0.5);
        let w = if i % 2 == 0 { u } else { v } * 0.075;
        let half = d * LINK_M * 0.6;
        for s in BOTH {
            beam(m, mid - half + w * s, mid + half + w * s, 0.055, iron())?;
            beam(m, mid + half * s - w, mid + half * s + w, 0.055, iron())?;
        }
    }
    Ok(())
}

impl Casting {
    /// A vaulted hall: engaged pillars and ribs on the walls it really has,
    /// tall windows outwards (+z), round ones in to the light (-z), and the
    /// star chart in its floor. The halls inside the hill have no `windows`.
    fn keepers_hall(&mut self, room: &Room, windows: bool) -> EngineResult<()> {
        const RIBS: usize = 12;
        let eye = Y * room.size.y * 0.42;
        let reach = room.size.x.max(room.size.z) * 1.6 + room.size.y;
        for i in 0..RIBS {
            let a = TAU * (i as f32 + 0.5) / RIBS as f32;
            let line = rib_line(room, eye, a, reach);
            if line.is_empty() {
                continue;
            }
            let inward = -(X * a.sin() + Z * a.cos());
            // Where the wall curves in over the floor the pillar stands before
            // the curve: its foot would drown in the rock.
            let curve = (room.wall(Y * 0.6, -inward, reach))
                .map_or(0., |low| (line[0] - low).dot(-inward).clamp(0., 0.8));
            let foot = Vec3::new(line[0].x, 0., line[0].z) + inward * (0.12 + curve);
            // A way leaves here: a pillar would stand in it.
            if [1.2, 2.8].iter().any(|y| room.air(foot + Y * *y - inward * 0.9) > 0.) {
                continue;
            }
            let head = line[2].y.max(room.size.y * 0.3);
            self.engaged_pillar(foot, inward, head)?;
            for pair in line[2..].windows(2) {
                beam(
                    &mut self.stone,
                    pair[0] + inward * 0.1,
                    pair[1] + inward * 0.1,
                    0.44,
                    marble(),
                )?;
            }
        }
        if let Some(top) = room.wall(eye, Y, room.size.y) {
            boss(&mut self.bronze, top - Y * 0.12, 0.55, bronze())?;
            hoop(&mut self.bronze, top - Y * 0.3, X, Z, 1.15, 0.12, bronze())?;
        }
        for i in 0..RIBS {
            let a = TAU * i as f32 / RIBS as f32;
            let out = X * a.sin() + Z * a.cos();
            if out.z > 0.45 && windows {
                self.lancet_window(room, Vec3::ZERO, out, 5.2)?;
            } else if out.z < -0.92 {
                self.round_window(room, Vec3::ZERO, out, 1.55)?;
            }
        }
        match chart_room(room, room.size.x.min(room.size.z) * 0.62) {
            Some(r) => self.star_chart(Vec3::ZERO, [X, Z], r, &|p| room.floor(p).unwrap_or(p) + Y * 0.035),
            None => Ok(()),
        }
    }

    /// A half pillar on the wall at `foot`, facing `inward`, `h` high.
    fn engaged_pillar(&mut self, foot: Vec3, inward: Vec3, h: f32) -> EngineResult<()> {
        let side = Y.cross(inward);
        add_turned_box(
            &mut self.stone,
            foot + Y * 0.3,
            [side, Y, inward],
            Vec3::new(0.62, 0.42, 0.5),
            worn(),
        )?;
        turned(
            &mut self.stone,
            foot,
            [
                (0.7, 0.5, 0.),
                (0.86, 0.52, 0.),
                (1.0, 0.4, 0.),
                (1.1, 0.36, 0.04),
                (h * 0.55, 0.36, 0.04),
                (h - 0.5, 0.32, 0.04),
                (h - 0.42, 0.4, 0.),
                (h - 0.3, 0.42, 0.),
                (h, 0.58, 0.),
            ],
            20,
            marble(),
        )?;
        for y in [1.32, h - 0.66] {
            hoop(&mut self.bronze, foot + Y * y, X, Z, 0.4, 0.07, bronze())?;
        }
        add_turned_box(
            &mut self.stone,
            foot + Y * (h + 0.13),
            [side, Y, inward],
            Vec3::new(0.64, 0.15, 0.6),
            worn(),
        )?;
        self.stops
            .push((foot + Y * h * 0.5, Vec3::new(0.5, h * 0.5, 0.5)));
        Ok(())
    }

    /// A tall pointed window with the storm behind it, on the wall that
    /// `out` meets.
    /// `floor` is a point of the floor before it, `tall` the pane's height.
    fn lancet_window(
        &mut self,
        room: &Room,
        floor: Vec3,
        out: Vec3,
        tall: f32,
    ) -> EngineResult<()> {
        let tall = tall.min(room.size.y * 0.5);
        let Some(at) = flat_wall(room, floor + Y * 1.4, out, tall) else {
            return Ok(());
        };
        let side = Y.cross(-out);
        let foot = at - out * 0.12;
        self.storm_pane(foot, side, Y, tall, 0.78)?;
        for k in BOTH {
            let jamb = foot + side * k * 0.98 - out * 0.08;
            beam(
                &mut self.stone,
                jamb - Y * 0.2,
                jamb + Y * tall * 0.74,
                0.42,
                marble(),
            )?;
            // Two arcs meet over the pane.
            let mut last = jamb + Y * tall * 0.74;
            for i in 1..=5 {
                let t = i as f32 / 5.;
                let next = foot - out * 0.08
                    + side * k * 0.98 * (1. - t * t)
                    + Y * (tall * 0.74 + (tall * 0.26 + 0.3) * (t * PI * 0.5).sin());
                beam(&mut self.stone, last, next, 0.38, marble())?;
                last = next;
            }
        }
        beam(
            &mut self.stone,
            foot - out * 0.2 - side * 1.35 - Y * 0.12,
            foot - out * 0.2 + side * 1.35 - Y * 0.12,
            0.36,
            worn(),
        )?;
        beam(
            &mut self.bronze,
            foot - out * 0.05,
            foot - out * 0.05 + Y * tall * 0.97,
            0.07,
            bronze(),
        )?;
        for i in 1..5 {
            let y = Y * tall * 0.17 * i as f32;
            beam(
                &mut self.bronze,
                foot - out * 0.05 - side * 0.8 + y,
                foot - out * 0.05 + side * 0.8 + y,
                0.055,
                bronze(),
            )?;
        }
        self.lamps
            .push((foot - out * 1.4 + Y * tall * 0.5, storm(), 7., 10.));
        Ok(())
    }

    /// Clouds with a dim break in them, pointed at the top.
    /// It runs `tall` along `up` and is seen from `side` x `up`.
    fn storm_pane(
        &mut self,
        foot: Vec3,
        side: Vec3,
        up: Vec3,
        tall: f32,
        half: f32,
    ) -> EngineResult<()> {
        const N: usize = 12;
        let mut ids = Vec::with_capacity((N + 1) * (N + 1));
        for j in 0..=N {
            let v = j as f32 / N as f32;
            let wide = half * (1. - smoothstep(0.7, 1.02, v) * 0.94);
            for i in 0..=N {
                let u = i as f32 / N as f32 * 2. - 1.;
                let p = foot + side * u * wide + up * v * tall;
                let cloud = fbm2(619, p.x * 0.7 + p.z * 0.9, p.y * 1.1 + p.z * 0.3, 4);
                let dark = fbm2(77, p.x * 0.35 - p.z * 0.4, p.y * 0.6, 3);
                let day = (0.42 + v * 0.3 + cloud * 0.75 - dark * 0.5).clamp(0., 1.);
                let id = self.light.add_point(p)?;
                self.light
                    .set_point_color(id, rgb(22, 27, 44).lerp(rgb(146, 160, 200), day * day))?;
                ids.push(id);
            }
        }
        for j in 0..N {
            for i in 0..N {
                let k = j * (N + 1) + i;
                self.light
                    .add_quad(ids[k], ids[k + 1], ids[k + N + 2], ids[k + N + 1])?;
            }
        }
        Ok(())
    }

    /// A bronze-bound round window, `r` in radius, on the light in the shaft.
    fn round_window(&mut self, room: &Room, floor: Vec3, out: Vec3, r: f32) -> EngineResult<()> {
        // The vault bends in over a low way: the window stays under it.
        let (thick, low) = (r / 1.55, r * 0.97);
        let Some(at) = flat_wall(room, floor + Y * low, out, r * 1.94).map(|p| p + Y * low) else {
            return Ok(());
        };
        let side = Y.cross(-out);
        let mid = at - out * 0.14;
        const N: usize = 28;
        let heart = self.light.add_point(mid)?;
        self.light.set_point_color(heart, rgb(214, 190, 255))?;
        let mut rim = Vec::with_capacity(N);
        for i in 0..N {
            let a = TAU * i as f32 / N as f32;
            let p = mid + side * a.cos() * r + Y * a.sin() * r;
            // Brightest in an upright band: the shaft's own light.
            let id = self.light.add_point(p)?;
            self.light.set_point_color(
                id,
                rgb(48, 24, 104).lerp(rgb(166, 116, 250), a.sin().abs().powi(4)),
            )?;
            rim.push(id);
        }
        for i in 0..N {
            self.light.add_triangle(heart, rim[i], rim[(i + 1) % N])?;
        }
        hoop(
            &mut self.bronze,
            mid - out * 0.1,
            side,
            Y,
            r + 0.12 * thick,
            0.3 * thick,
            bronze(),
        )?;
        hoop(
            &mut self.stone,
            mid - out * 0.04,
            side,
            Y,
            r + 0.46 * thick,
            0.42 * thick,
            marble(),
        )?;
        for i in 0..8 {
            let a = TAU * (i as f32 + 0.5) / 8.;
            let d = side * a.cos() + Y * a.sin();
            boss(
                &mut self.bronze,
                mid - out * 0.24 * thick + d * (r + 0.12 * thick),
                0.13 * thick,
                bronze(),
            )?;
            if i % 2 == 0 {
                beam(
                    &mut self.bronze,
                    mid - out * 0.08 - d * r,
                    mid - out * 0.08 + d * r,
                    0.06,
                    bronze(),
                )?;
            }
        }
        self.lamps.push((mid - out * 1.8, ley(), 8., 10.));
        Ok(())
    }

    /// The Keepers' star chart: rings and rays of bronze in blue enamel,
    /// `r` wide round `mid`. It lies along `[u, v]` and is seen from `v` x `u`; `lay` puts each of its
    /// points on the ground there, which is never quite level.
    fn star_chart(
        &mut self,
        mid: Vec3,
        [u, v]: [Vec3; 2],
        r: f32,
        lay: &dyn Fn(Vec3) -> Vec3,
    ) -> EngineResult<()> {
        const N: usize = 48;
        /// The rays take this many steps from ring to ring.
        const ALONG: usize = 6;
        let up = v.cross(u);
        let dot = |k: usize, r: f32, lift: f32| {
            let a = TAU * k as f32 / N as f32;
            lay(mid + u * a.sin() * r + v * a.cos() * r) + up * lift
        };
        for k in 0..N {
            for (a, b, c) in [
                (0.02, 0.18, blue()),
                (0.18, 0.34, blue()),
                (0.34, 0.5, blue()),
                (0.5, 0.63, dimmed(blue(), 0.7)),
                (0.63, 0.76, dimmed(blue(), 0.7)),
                (0.76, 0.9, dimmed(blue(), 0.7)),
                (0.9, 1., worn()),
            ] {
                let mesh = if a > 0.8 {
                    &mut self.stone
                } else {
                    &mut self.enamel
                };
                sheet(
                    mesh,
                    [
                        dot(k, r * a, 0.),
                        dot(k, r * b, 0.),
                        dot(k + 1, r * b, 0.),
                        dot(k + 1, r * a, 0.),
                    ],
                    c,
                )?;
            }
        }
        for q in [0.24, 0.5, 0.74, 0.9] {
            for k in 0..N {
                beam(&mut self.bronze, dot(k, r * q, 0.), dot(k + 1, r * q, 0.), 0.05, gold())?;
            }
        }
        let mut rng = Rng::new(r.to_bits() as u64);
        for k in 0..12 {
            let from = if k % 3 == 0 { 0.05 } else { 0.5 };
            let on = |i: usize| dot(k * 4, r * (from + (0.9 - from) * i as f32 / ALONG as f32), 0.01);
            for i in 0..ALONG {
                beam(&mut self.bronze, on(i), on(i + 1), 0.045, gold())?;
            }
            let star = dot(
                rng.range([0., 47.]) as usize,
                r * rng.range([0.15, 0.85]),
                0.01,
            );
            boss(&mut self.bronze, star, rng.range([0.05, 0.11]), gold())?;
        }
        Ok(())
    }
}

/// How wide a star chart lies on this floor, `most` at the widest: it ends where the floor climbs towards a
/// wall or into a way. None where there is no room for one.
fn chart_room(room: &Room, most: f32) -> Option<f32> {
    let level = |r: f32| {
        (0..24).all(|i| {
            let a = TAU * i as f32 / 24.;
            (room.floor(Vec3::new(a.sin() * r, 0., a.cos() * r))).is_some_and(|floor| floor.y.abs() < 0.28)
        })
    };
    let steps = (most / 0.25) as usize;
    let whole = (1..=steps).map(|i| i as f32 * 0.25).take_while(|r| level(*r)).last()?;
    (whole >= 1.5).then_some(whole)
}

/// What has come loose, and what the Keepers did about it.
impl Casting {
    /// A storey of the fallen half: its floors stand up as the end walls,
    /// its ribs lie along the room, its stair winds along under the roof.
    fn fallen_storey(&mut self, room: &Room) -> EngineResult<()> {
        let (wide, long) = (room.size.x, room.size.z);
        let eye = Y * room.size.y * 0.4;
        // The storey's ring mouldings cross the room now.
        for k in -2..=2 {
            let z = Z * k as f32 * long * 0.4;
            let mut last: Option<Vec3> = None;
            for i in 0..=14 {
                let a = PI * (i as f32 / 14. * 1.16 - 0.08);
                let dir = X * a.cos() + Y * a.sin();
                let hit = room.wall(eye + z, dir, wide * 1.35).map(|p| p - dir * 0.14);
                if let (Some(a), Some(b)) = (last, hit) {
                    beam(
                        &mut self.stone,
                        a,
                        b,
                        if k == 0 { 0.62 } else { 0.4 },
                        if k == 0 { marble() } else { worn() },
                    )?;
                }
                last = hit;
            }
            let thick = if k == 0 { 0.62 } else { 0.4 };
            for side in BOTH {
                self.moulding_foot(room, eye + z, side, thick)?;
            }
        }
        // Its pillars lie along the walls.
        for i in 0..6 {
            let a = PI * (0.1 + 0.16 * i as f32);
            let dir = X * a.cos() + Y * a.sin();
            let ends = [-0.86, 0.86].map(|q| room.wall(eye + Z * q * long, dir, wide * 1.35));
            if let [Some(p), Some(q)] = ends {
                let (p, q) = (p - dir * 0.2, q - dir * 0.2);
                beam(&mut self.stone, p, q, 0.62, marble())?;
                for t in [0.03, 0.5, 0.97] {
                    hoop(&mut self.bronze, p.lerp(q, t), X, Y, 0.42, 0.1, bronze())?;
                }
            }
        }
        for s in BOTH {
            self.standing_floor(room, s)?;
        }
        self.lying_stair(room)?;
        // Windows underfoot.
        for (x, z) in [(-0.42, 0.3), (0.46, -0.36)] {
            let foot = Vec3::new(x * wide, 0.05, z * long - 1.7);
            self.storm_pane(foot, -X, Z, 3.6, 0.8)?;
            for k in BOTH {
                beam(
                    &mut self.stone,
                    foot + X * k - Z * 0.3,
                    foot + X * k + Z * 3.4,
                    0.4,
                    marble(),
                )?;
            }
            beam(
                &mut self.stone,
                foot - X * 1.2 - Z * 0.2,
                foot + X * 1.2 - Z * 0.2,
                0.4,
                marble(),
            )?;
            for i in 1..5 {
                beam(
                    &mut self.bronze,
                    foot - X * 0.85 + Z * i as f32 * 0.68 + Y * 0.03,
                    foot + X * 0.85 + Z * i as f32 * 0.68 + Y * 0.03,
                    0.07,
                    bronze(),
                )?;
            }
            self.lamps.push((foot + Z * 1.7 + Y * 0.9, storm(), 6., 8.));
        }
        let mut rng = Rng::new(5203);
        for (x, z) in [(-0.86, -0.62), (-0.88, 0.16), (-0.84, 0.66), (0.87, -0.5), (0.86, 0.6)] {
            let at = Vec3::new(x * wide, 0., z * long);
            if room.air(at + Y * 0.8) > 0.2 {
                self.books(at, rng.range([1.1, 1.9]), 46, &mut rng)?;
            }
        }
        self.lamps.push((
            Vec3::new(wide * 0.3, room.size.y * 0.62, 0.),
            ley(),
            16.,
            17.,
        ));
        Ok(())
    }

    /// The lowest piece of a ring moulding, from where the arch over `eye`
    /// ends on the wall on that `side` down into the floor. None where a way
    /// leaves the room.
    fn moulding_foot(&mut self, room: &Room, eye: Vec3, side: f32, thick: f32) -> EngineResult<()> {
        const LOW: f32 = 0.5;
        let reach = room.size.x * 1.35;
        let a = -PI * 0.08;
        let out = X * a.cos() * side + Y * a.sin();
        let floor = Vec3::new(0., LOW, eye.z);
        let (Some(end), Some(foot)) = (room.wall(eye, out, reach), room.wall(floor, X * side, reach))
        else {
            return Ok(());
        };
        if engine::flat::dist(end, foot) > 1.6 || room.on_a_way(foot, 2.) {
            return Ok(());
        }
        let out = out * 0.14;
        beam(
            &mut self.stone,
            end - out,
            foot - X * side * 0.14 - Y * (LOW + 0.3),
            thick,
            if thick > 0.5 { marble() } else { worn() },
        )
    }

    /// Books that slid off their shelves, `n` of them heaped at `mid`.
    fn books(&mut self, mid: Vec3, reach: f32, n: usize, rng: &mut Rng) -> EngineResult<()> {
        const BOARDS: [(u8, u8, u8); 5] =
            [(96, 44, 34), (52, 62, 92), (112, 82, 46), (62, 74, 52), (74, 50, 72)];
        for _ in 0..n {
            let (a, q) = (rng.range([0., TAU]), rng.range([0., 1.]));
            let out = q.powf(0.7);
            // Along the wall the heap runs farther than into the room.
            let at = Vec3::new(a.cos() * 0.45, 0., a.sin()) * (out * reach);
            let up = 0.08 + (1. - out) * reach * 0.36 * rng.range([0.2, 1.]);
            let lie = Quat::from_rotation_y(rng.range([0., TAU]))
                * Quat::from_rotation_x(rng.range([-0.5, 0.5]) * (1.2 - out))
                * Quat::from_rotation_z(rng.range([-0.4, 0.4]));
            let axes = [lie * X, lie * Y, lie * Z];
            let half = Vec3::new(rng.range([0.13, 0.2]), rng.range([0.03, 0.07]), 0.);
            let half = half.with_z(half.x * rng.range([1.25, 1.5]));
            let p = mid + at + Y * up;
            let (r, g, b) = BOARDS[(rng.range([0., 4.99])) as usize];
            let board = dimmed(rgb(r, g, b), rng.range([0.75, 1.1]));
            let m = &mut self.cloth;
            let leaves = half - Vec3::new(0.012, 0., 0.014);
            add_turned_box(m, p, axes, leaves, rgb(206, 192, 160))?;
            for s in BOTH {
                let lid = p + axes[1] * s * (half.y + 0.008);
                add_turned_box(m, lid, axes, half.with_y(0.012), board)?;
            }
            let spine = p - axes[0] * half.x;
            add_turned_box(m, spine, axes, Vec3::new(0.014, half.y + 0.02, half.z), board)?;
        }
        Ok(())
    }

    /// An old floor on edge at the room's end `s`: joists, and the star
    /// chart that lay in it, upright beside the way through.
    fn standing_floor(&mut self, room: &Room, s: f32) -> EngineResult<()> {
        for x in [-0.55, 0.55].map(|q| q * room.size.x) {
            let mid = Vec3::new(x, 4.7, 0.);
            let Some(at) = flat_wall(room, mid - Y * 2.4, Z * s, 5.4) else {
                continue;
            };
            let at = Vec3::new(at.x, mid.y, at.z - s * 0.1);
            let axes = if s > 0. { [X, Y] } else { [Y, X] };
            self.star_chart(at, axes, 3.1, &|p| p)?;
            hoop(&mut self.stone, at, X, Y, 3.35, 0.45, marble())?;
            self.lamps
                .push((at - Z * s * 2.2, rgb(255, 196, 128), 9., 9.));
        }
        for i in -4..=4 {
            let x = i as f32 * room.size.x * 0.2;
            let eye = Vec3::new(x, room.size.y * 0.72, 0.);
            let Some(top) = room.wall(eye, Z * s, room.size.z * 1.3) else {
                continue;
            };
            beam(
                &mut self.stone,
                top - Z * s * 0.1 - Y * 0.9,
                top - Z * s * 0.1 + Y * 0.9,
                0.5,
                worn(),
            )?;
        }
        Ok(())
    }

    /// The tower's winding stair, on its side: treads round a newel that
    /// runs the length of the room, well over everyone's head.
    fn lying_stair(&mut self, room: &Room) -> EngineResult<()> {
        const TREADS: usize = 46;
        let line = Vec3::new(-room.size.x * 0.36, room.size.y * 0.69, 0.);
        let ends = BOTH.map(|s| room.wall(line, Z * s, room.size.z * 1.5));
        let [Some(a), Some(b)] = ends else {
            return Ok(());
        };
        beam(&mut self.stone, a - Z * 0.4, b + Z * 0.4, 0.62, marble())?;
        for i in 0..TREADS {
            // A stretch of treads has dropped out.
            if (17..22).contains(&i) || i == 33 {
                continue;
            }
            let at = a.lerp(b, (i as f32 + 0.5) / TREADS as f32);
            let turn = i as f32 * 0.31;
            let out = X * turn.cos() + Y * turn.sin();
            let long = if room.air(at + out * 2.3) > 0.1 {
                1.05
            } else {
                0.7
            };
            add_turned_box(
                &mut self.stone,
                at + out * (0.28 + long),
                [out, Z, out.cross(Z)],
                Vec3::new(long, 0.09, 0.36),
                worn(),
            )?;
        }
        Ok(())
    }

    /// Blocks, half a stair and a doorway that the light lifts: chained to
    /// the floor by the walls, clear of every head.
    fn hanging_stones(&mut self, room: &Room) -> EngineResult<()> {
        let mut rng = Rng::new(room.mid.x.to_bits() as u64 ^ 0x57A7);
        const STONES: usize = 9;
        for i in 0..STONES {
            let a = TAU * (i as f32 + rng.range([0.1, 0.6])) / STONES as f32;
            let q = rng.range([0.3, 0.66]);
            let p = Vec3::new(
                a.sin() * room.size.x * q,
                rng.range([4.6, 6.8]),
                a.cos() * room.size.z * q,
            );
            if room.air(p) < 1.3 {
                continue;
            }
            match i % 3 {
                0 => self.hung_stair(p, a, &mut rng)?,
                1 if i == 1 => self.hung_door(p, a)?,
                _ => {
                    let half = Vec3::new(
                        rng.range([0.6, 1.1]),
                        rng.range([0.4, 0.75]),
                        rng.range([0.5, 0.9]),
                    );
                    rubble(&mut self.stone, p, half, &mut rng, marble())?;
                    for _ in 0..3 {
                        let off = Vec3::new(
                            rng.range([-1.4, 1.4]),
                            rng.range([0.5, 1.5]),
                            rng.range([-1.4, 1.4]),
                        );
                        rubble(
                            &mut self.stone,
                            p + off,
                            half * rng.range([0.2, 0.42]),
                            &mut rng,
                            worn(),
                        )?;
                    }
                }
            }
            // The chain runs out to a ring bolt at the foot of the wall.
            let out = Vec3::new(a.sin(), 0., a.cos());
            let Some(wall) = room.wall(Y * 0.6, out, room.size.x * 1.5) else {
                continue;
            };
            let bolt = Vec3::new(wall.x, 0.15, wall.z) - out * 0.7;
            if bolt.length() > room.size.x.max(room.size.z) * 1.35 {
                continue;
            }
            chain(&mut self.bronze, bolt + Y * 0.2, p - Y * 0.45)?;
            hoop(&mut self.bronze, bolt + Y * 0.16, out, Y, 0.2, 0.09, iron())?;
            self.stone
                .add_box(bolt - Y * 0.05, Vec3::new(0.7, 0.3, 0.7), worn())?;
        }
        for k in 0..4 {
            let a = TAU * (k as f32 + 0.5) / 4.;
            self.lamps.push((
                Vec3::new(
                    a.sin() * room.size.x * 0.5,
                    3.6,
                    a.cos() * room.size.z * 0.5,
                ),
                ley(),
                7.5,
                12.,
            ));
        }
        Ok(())
    }

    fn hung_stair(&mut self, p: Vec3, a: f32, rng: &mut Rng) -> EngineResult<()> {
        let along = Vec3::new(a.cos(), 0.12, -a.sin()).normalize();
        let side = Y.cross(along).normalize();
        let up = along.cross(side);
        for i in 0..5 {
            let at = p + along * (i as f32 - 2.) * 0.5 + up * (i as f32 - 2.) * 0.27;
            add_turned_box(
                &mut self.stone,
                at,
                [side, up, along],
                Vec3::new(1.1 - 0.12 * rng.f32(), 0.14, 0.31),
                marble(),
            )?;
            add_turned_box(
                &mut self.stone,
                at - up * 0.36,
                [side, up, along],
                Vec3::new(0.85, 0.24, 0.27),
                worn(),
            )?;
        }
        Ok(())
    }

    fn hung_door(&mut self, p: Vec3, a: f32) -> EngineResult<()> {
        let side = Vec3::new(a.cos(), 0.1, -a.sin()).normalize();
        let up = (Y - side * side.y).normalize();
        for k in BOTH {
            beam(
                &mut self.stone,
                p + side * k * 1.1 - up * 0.4,
                p + side * k * 1.1 + up * 1.9,
                0.5,
                marble(),
            )?;
        }
        beam(
            &mut self.stone,
            p - side * 1.5 + up * 2.1,
            p + side * 1.5 + up * 2.1,
            0.55,
            marble(),
        )?;
        beam(
            &mut self.stone,
            p - side * 1.5 - up * 0.55,
            p + side * 1.5 - up * 0.55,
            0.4,
            worn(),
        )
    }

    /// The light in the rings that once steered it, with a rail round each ledge.
    fn light_shaft(&mut self, room: &Room) -> EngineResult<()> {
        self.way_light()?;
        for (k, y) in [12., 21.5, 29., 37.5, 44.].into_iter().enumerate() {
            let tilt = 0.16 * (k as f32 * 2.1).sin();
            let (a, b) = ((X + Y * tilt).normalize(), (Z - Y * tilt * 0.6).normalize());
            hoop(&mut self.bronze, Y * y, a, b, 2.5, 0.42, way_metal())?;
            hoop(&mut self.bronze, Y * y, a, b, 2.05, 0.14, gold())?;
            for i in 0..4 {
                let t = TAU * (i as f32 + 0.5) / 4.;
                let out = a * t.cos() + b * t.sin();
                // The rings that hang level with a ledge are held from higher up: stones fly there.
                let up = Y * if k == 1 || k == 3 { 5. } else { 0. };
                if let Some(wall) = room.wall(Y * y + up + out * 2.8, out, 14.) {
                    chain(&mut self.bronze, Y * y + out * 2.6, wall + out * 1.1)?;
                }
            }
            self.lamps.push((Y * (y + 2.) + X * 3.4, ley(), 34., 21.));
        }
        self.lamps.push((Y * 7. - X * 2.5, ley(), 30., 18.));
        self.ledge_rail(room, 20., false)?;
        self.ledge_rail(room, 36., true)
    }

    /// The light itself, from the pool to far over the cut: four strands wound
    /// round each other, deep violet in the grooves, drawn tight at each ring.
    fn way_light(&mut self) -> EngineResult<()> {
        const SIDES: usize = 24;
        const ROWS: usize = 114;
        let (white, deep) = (rgb(214, 192, 255), rgb(74, 30, 190));
        let m = &mut self.light;
        let mut below: Vec<_> = Vec::new();
        for row in 0..=ROWS {
            let y = 4.6 + row as f32 * 0.8;
            let swell = 0.5 + 0.12 * (y * 0.42).sin() * (y * 0.131).cos();
            let ring = (0..SIDES)
                .map(|i| {
                    let a = TAU * i as f32 / SIDES as f32;
                    let strand = 0.5 + 0.5 * (4. * a - y * 0.95).cos();
                    let r = swell * (0.62 + 0.46 * strand);
                    let id = m.add_point(Vec3::new(a.sin() * r, y, a.cos() * r))?;
                    m.set_point_color(id, deep.lerp(white, strand * strand))?;
                    Ok(id)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            for i in 0..below.len() {
                let j = (i + 1) % SIDES;
                m.add_quad(below[i], below[j], ring[j], ring[i])?;
            }
            below = ring;
        }
        Ok(())
    }

    /// Posts and two rails along the edge of the ledge at `y`. Where the stones of the light fly over
    /// the edge it is `torn`: stumps, bent the way they go round.
    fn ledge_rail(&mut self, room: &Room, y: f32, torn: bool) -> EngineResult<()> {
        const POSTS: usize = 24;
        // The edge: where the floor of the ledge begins, going outwards.
        let edge = |i: usize| {
            let a = TAU * i as f32 / POSTS as f32;
            let out = Vec3::new(a.sin(), 0., a.cos());
            let r = (0..40)
                .map(|k| 5. + k as f32 * 0.2)
                .find(|r| room.air(out * *r + Y * (y - 0.7)) <= 0.)?;
            Some(out * (r + 0.35) + Y * y)
        };
        for i in 0..POSTS {
            let (Some(a), Some(b)) = (edge(i), edge(i + 1)) else {
                continue;
            };
            if torn {
                let along = (b - a).normalize();
                let tall = 0.07 + 0.02 * (i * 5 % 4) as f32;
                beam(&mut self.bronze, a - Y * 0.2, a + Y * tall, 0.13, bronze())?;
                beam(&mut self.bronze, a + Y * (tall - 0.04), a + Y * (tall - 0.01) + along * 0.34, 0.07, bronze())?;
                continue;
            }
            turned(
                &mut self.bronze,
                a - Y * 0.2,
                [
                    (0., 0.13, 0.),
                    (0.3, 0.14, 0.),
                    (0.36, 0.06, 0.),
                    (1.1, 0.05, 0.),
                    (1.24, 0.1, 0.),
                    (1.34, 0.02, 0.),
                ],
                8,
                bronze(),
            )?;
            // A stretch of the rail is gone.
            if i % 7 == 3 {
                continue;
            }
            for h in [0.55, 1.] {
                beam(&mut self.bronze, a + Y * h, b + Y * h, 0.08, bronze())?;
            }
        }
        Ok(())
    }

    /// Pillars, arches and windows along the ways round the shaft, on every
    /// floor and climb: `[radius, top]`, metres from the chamber's middle.
    fn round(&mut self, room: &Room, [radius, top]: [f32; 2]) -> EngineResult<()> {
        const BAYS: usize = 48;
        for i in 0..BAYS {
            let a = TAU * i as f32 / BAYS as f32;
            let out = Vec3::new(a.sin(), 0., a.cos());
            let line = out * radius;
            let mut y = 12.;
            while y < top {
                y += 0.5;
                let floor = line + Y * y;
                if room.air(floor + Y * 0.5) <= 0. || room.air(floor) > 0. {
                    continue;
                }
                let eye = floor + Y * 2.4;
                let walls = BOTH.map(|s| room.wall(eye, out * s, 5.));
                let Some(head) = room.wall(eye, Y, 6.5) else {
                    continue;
                };
                let [Some(inner), Some(outer)] = walls else {
                    continue;
                };
                if i % 2 == 0 {
                    self.bay(room, eye, out)?;
                } else if i % 4 == 1 {
                    let foot = eye - Y * 2.4;
                    if outer.distance(eye) < 4.2 {
                        self.lancet_window(room, foot, out, (head.y - eye.y + 0.6).min(3.4))?;
                    }
                } else if inner.distance(eye) < 4.2 {
                    self.round_window(room, eye - Y * 2.4, -out, 1.05)?;
                }
            }
        }
        Ok(())
    }

    /// One arch across a way at `eye`, from the floor over the head.
    fn bay(&mut self, room: &Room, eye: Vec3, out: Vec3) -> EngineResult<()> {
        let mut last: Option<Vec3> = None;
        for i in 0..=12 {
            let a = PI * (i as f32 / 12. * 1.5 - 0.25);
            let dir = out * a.cos() + Y * a.sin();
            let hit = room.wall(eye, dir, 6.).map(|p| p - dir * 0.1);
            if let (Some(a), Some(b)) = (last, hit) {
                beam(&mut self.stone, a, b, 0.46, marble())?;
            }
            last = hit;
        }
        for s in BOTH {
            if let Some(p) = room.wall(eye - Y * 0.6, out * s, 5.) {
                hoop(
                    &mut self.bronze,
                    p - out * s * 0.1,
                    Y.cross(out),
                    out,
                    0.36,
                    0.09,
                    bronze(),
                )?;
            }
        }
        Ok(())
    }

    /// The open top: the storeys the stroke laid bare in the high wall, the
    /// glass it left on the cut, and the mouth of the shaft.
    fn open_cut(&mut self, room: &Room) -> EngineResult<()> {
        const BAYS: usize = 40;
        const STOREY_M: f32 = 6.4;
        let mut rng = Rng::new(0xC077);
        let out = |i: f32| {
            let a = TAU * i / BAYS as f32;
            Vec3::new(a.sin(), 0., a.cos())
        };
        let wall = |d: Vec3, y: f32| {
            room.wall(Y * y, d, room.size.x * 1.4)
                .filter(|p| room.crest(*p + d) > p.y + 0.4)
        };
        for storey in 0..6 {
            let y = storey as f32 * STOREY_M;
            for i in 0..BAYS {
                let (d, e) = (out(i as f32), out(i as f32 + 1.));
                let (Some(a), Some(b)) = (wall(d, y + 1.2), wall(e, y + 1.2)) else {
                    continue;
                };
                let (a, b) = (Vec3::new(a.x, y, a.z), Vec3::new(b.x, y, b.z));
                if room.crest(a + d).min(room.crest(b + e)) < y + STOREY_M - 0.4 {
                    continue;
                }
                self.engaged_pillar(a - d * 0.1, -d, STOREY_M - 0.9)?;
                self.bared_room(a, b, STOREY_M, (i * 7 + storey * 3) % 5 < 3)?;
                // The floor's broken edge.
                if storey > 0 && rng.f32() < 0.86 {
                    let deep = rng.range([0.5, 1.5]);
                    let mid = (a + b) * 0.5;
                    let n = -(d + e).normalize();
                    add_turned_box(
                        &mut self.stone,
                        mid + n * deep * 0.5 - Y * 0.32,
                        [Y.cross(n), Y, n],
                        Vec3::new(a.distance(b) * 0.5, 0.24, deep),
                        worn(),
                    )?;
                }
            }
        }
        for i in 0..BAYS * 2 {
            self.cut_face(room, out(i as f32 * 0.5), out(i as f32 * 0.5 + 0.5))?;
        }
        self.old_paving(room, &mut rng)?;
        self.shaft_mouth(Vec3::new(0., 0., -13.))
    }

    /// What is left of the storey's paving where the stroke took everything
    /// over it, and grass has come up between the slabs.
    fn old_paving(&mut self, room: &Room, rng: &mut Rng) -> EngineResult<()> {
        const SLAB_M: f32 = 2.1;
        // Near the land's own surface the floor wears the land's paint: grass.
        let n = (room.size.x.max(room.size.z) / SLAB_M) as i32;
        for (i, j) in (-n..=n).flat_map(|i| (-n..=n).map(move |j| (i, j))) {
            let p = Vec3::new(i as f32 + 0.5 * (j % 2) as f32, 0., j as f32) * SLAB_M;
            let top = room.crest(p);
            let gone = rng.f32() < 0.2 + fbm2(17, p.x * 0.11, p.z * 0.11, 3).max(0.);
            let on_shaft = p.distance(Vec3::new(0., 0., -13.)) < 9.;
            if gone || on_shaft || !(-0.7..14.).contains(&top) || room.air(p + Y * 1.2) <= 0. {
                continue;
            }
            let turn = rng.range([-0.05, 0.05]);
            let (across, along) = (X + Z * turn, Z - X * turn);
            let up = (Y + X * rng.range([-0.02, 0.02]) + Z * rng.range([-0.02, 0.02])).normalize();
            let half = Vec3::new(rng.range([0.8, 1.02]), 0.14, rng.range([0.8, 1.02]));
            let c = marble().lerp(worn(), rng.f32());
            let mid = p + Y * (top.min(0.) - 0.09);
            add_turned_box(&mut self.stone, mid, [across, up, along], half, c)?;
        }
        Ok(())
    }

    /// One arched room seen from outside between pillars at `a` and `b`,
    /// with a lamp still burning in it or dark.
    fn bared_room(&mut self, a: Vec3, b: Vec3, high: f32, lit: bool) -> EngineResult<()> {
        const N: usize = 8;
        let side = (b - a).normalize();
        let n = side.cross(Y);
        // Seen from inside the ring, `side` runs to the right or the left.
        let (side, n) = if n.dot(a) > 0. {
            (-side, -n)
        } else {
            (side, n)
        };
        let mid = (a + b) * 0.5 + n * 0.1;
        let (half, tall) = (a.distance(b) * 0.5 - 0.55, high - 1.6);
        let mut ids = vec![];
        for j in 0..=N {
            let v = j as f32 / N as f32;
            let wide = half * (1. - smoothstep(0.62, 1.04, v) * 0.9);
            for i in 0..=N {
                let u = i as f32 / N as f32 * 2. - 1.;
                let p = mid + side * u * wide + Y * (0.3 + v * tall);
                let glow = (1.1 - Vec3::new(u * 0.8, (v - 0.45) * 1.5, 0.).length())
                    .clamp(0., 1.)
                    .powi(2);
                let soot = fbm2(41, p.x * 0.8 + p.z, p.y * 0.9, 3) * 0.5 + 0.6;
                let c = if lit {
                    rgb(30, 15, 9).lerp(rgb(246, 156, 74), glow * soot)
                } else {
                    rgb(9, 8, 14).lerp(rgb(50, 32, 92), glow * soot)
                };
                let id = self.light.add_point(p)?;
                self.light.set_point_color(id, c)?;
                ids.push(id);
            }
        }
        for j in 0..N {
            for i in 0..N {
                let k = j * (N + 1) + i;
                self.light
                    .add_quad(ids[k], ids[k + 1], ids[k + N + 2], ids[k + N + 1])?;
            }
        }
        for k in BOTH {
            let mut last = mid + side * k * (half + 0.1) + n * 0.1;
            for i in 1..=6 {
                let v = i as f32 / 6.;
                let wide = (half + 0.1) * (1. - smoothstep(0.62, 1.04, v) * 0.96);
                let next = mid + side * k * wide + n * 0.1 + Y * (0.3 + v * (tall + 0.12));
                beam(&mut self.stone, last, next, 0.34, marble())?;
                last = next;
            }
        }
        if lit {
            self.lamps
                .push((mid + n * 1.6 + Y * high * 0.42, rgb(255, 164, 84), 11., 10.));
        }
        Ok(())
    }

    /// The cut between the arena's edge and the tower's rim, from `d` to
    /// `e`: sheared marble, and glass where the stroke was hottest.
    fn cut_face(&mut self, room: &Room, d: Vec3, e: Vec3) -> EngineResult<()> {
        const RIM_M: f32 = 40.;
        const STEPS: usize = 5;
        let heart = Vec3::new(0., 0., -13.);
        let edge = |d: Vec3| {
            room.wall(Y * 1.2, d, room.size.x * 1.5)
                .map(|p| Vec3::new(p.x, 0., p.z))
        };
        let (Some(a), Some(b)) = (edge(d), edge(e)) else {
            return Ok(());
        };
        // Out along `d` to the rim's circle round the tower's own middle.
        let rim = |d: Vec3| {
            let k = d.dot(-heart);
            d * (-k + (k * k + RIM_M * RIM_M - heart.length_squared()).sqrt())
        };
        let on_cut = |p: Vec3, lift: f32| Vec3::new(p.x, room.crest(p) + lift, p.z);
        let glass = |p: Vec3| {
            let v = fbm2(2203, p.x * 0.22, p.z * 0.22, 4);
            let vein = 1. - (fbm2(91, p.x * 0.4, p.z * 0.4, 4).abs() * 7.).min(1.);
            rgb(44, 22, 96)
                .lerp(rgb(150, 98, 246), (0.35 + v * 0.8).clamp(0., 1.))
                .lerp(rgb(226, 208, 255), vein * 0.7)
        };
        for i in 0..STEPS {
            let [q0, q1] = [i, i + 1].map(|k| k as f32 / STEPS as f32);
            let spots = [
                (a, rim(d), q0),
                (a, rim(d), q1),
                (b, rim(e), q1),
                (b, rim(e), q0),
            ]
            .map(|(p, q, t)| p.lerp(q, t));
            let hot = i == 0 || fbm2(5, spots[0].x * 0.13, spots[0].z * 0.13, 3) > 0.08;
            let corners = spots.map(|p| on_cut(p, if hot { 0.2 } else { 0.13 }));
            let m = if hot {
                &mut self.light
            } else {
                &mut self.stone
            };
            let ids: Vec<_> = corners
                .iter()
                .map(|p| {
                    let id = m.add_point(*p)?;
                    m.set_point_color(
                        id,
                        if hot {
                            glass(*p)
                        } else {
                            marble().lerp(worn(), fbm2(3, p.x, p.z, 2) + 0.5)
                        },
                    )?;
                    Ok(id)
                })
                .collect::<EngineResult<_>>()?;
            m.add_quad(ids[0], ids[1], ids[2], ids[3])?;
        }
        // The glass runs down over the edge.
        let [p, q] = [a, b].map(|v| on_cut(v, 0.2));
        if p.y > 1.6 {
            let ids = [q, p, p - d * 0.16 - Y * 1.5, q - e * 0.16 - Y * 1.5].map(|v| {
                let id = self.light.add_point(v)?;
                self.light.set_point_color(id, glass(v))?;
                Ok::<_, EngineError>(id)
            });
            let [i, j, k, l] = ids;
            self.light.add_quad(i?, j?, k?, l?)?;
        }
        Ok(())
    }

    /// The bronze collar where the light comes up through the floor, with
    /// posts and chains that leave four gaps.
    fn shaft_mouth(&mut self, mid: Vec3) -> EngineResult<()> {
        hoop(&mut self.stone, mid + Y * 0.02, X, Z, 7.1, 0.8, marble())?;
        hoop(&mut self.bronze, mid + Y * 0.3, X, Z, 6.75, 0.3, bronze())?;
        const POSTS: usize = 12;
        let spot = |i: usize| {
            let a = TAU * (i as f32 + 0.5) / POSTS as f32;
            mid + Vec3::new(a.sin(), 0., a.cos()) * 7.9
        };
        for i in 0..POSTS {
            turned(
                &mut self.bronze,
                spot(i) - Y * 0.2,
                [
                    (0., 0.34, 0.),
                    (0.5, 0.36, 0.),
                    (0.6, 0.16, 0.),
                    (1.5, 0.13, 0.),
                    (1.62, 0.24, 0.),
                    (1.85, 0.2, 0.),
                    (2.05, 0.03, 0.),
                ],
                12,
                bronze(),
            )?;
            self.stops
                .push((spot(i) + Y * 0.9, Vec3::new(0.3, 0.9, 0.3)));
            if i % 3 != 1 {
                let (a, b) = (spot(i) + Y * 1.3, spot(i + 1) + Y * 1.3);
                let low = (a + b) * 0.5 - Y * 0.42;
                chain(&mut self.bronze, a, low)?;
                chain(&mut self.bronze, low, b)?;
            }
        }
        for k in 0..4 {
            let a = TAU * k as f32 / 4.;
            self.lamps.push((
                mid + Vec3::new(a.sin() * 5., 3.2, a.cos() * 5.),
                ley(),
                90.,
                26.,
            ));
        }
        Ok(())
    }
}
