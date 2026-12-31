//! Briarjaw Hollow: a wolf den dug under a briar as old as the hill. Its canes
//! close over both mouths like jaws, its roots hold the roof up, and at the
//! height of a wolf's shoulder they are rubbed bright. Behind it lie the two
//! places nobody was meant to find: the warden's hide and a cellar.
use super::forms::{dimmed, spike};
use super::room::Room;
use super::works::{drift, foot_along, jar, roof_over, Works};
use super::*;

fn cane() -> Color {
    rgb(142, 112, 84)
}
fn old_root() -> Color {
    rgb(150, 122, 94)
}
/// Where generations of wolves have rubbed the bark away.
fn rubbed() -> Color {
    rgb(214, 160, 104)
}
fn wool() -> Color {
    rgb(222, 214, 196)
}
fn board() -> Color {
    rgb(168, 134, 98)
}

/// Roots that carry the roof: the room and where in it, in shares of its half
/// width and depth. Off the ways, and off where the pack walks.
const ROOTS: [(&str, [f32; 2], f32); 10] = [
    ("room_1", [0.05, 0.], 1.),
    ("room_1", [0.55, -0.52], 0.8),
    ("room_1", [-0.6, -0.42], 0.8),
    ("room_1", [0.62, 0.52], 0.75),
    ("room_3", [-0.55, -0.55], 1.35),
    ("room_3", [0.3, -0.64], 1.15),
    ("room_3", [0.1, 0.62], 1.2),
    ("room_3", [-0.72, 0.3], 1.),
    ("room_3", [-0.02, 0.26], 1.4),
    ("whelping_den", [-0.45, 0.5], 0.8),
];
/// How many beds a room has, and how large they are.
const BEDS: [(&str, usize, f32); 4] = [("room_0", 5, 1.), ("room_1", 7, 1.1), ("room_3", 13, 1.35), ("whelping_den", 6, 0.95)];

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    jaws(&mut k)?;
    for (id, at, thick) in ROOTS {
        let room = k.room(id)?;
        let at = Vec3::new(at[0] * room.size.x, 0., at[1] * room.size.z);
        pillar(&mut k, &room, at, thick)?;
    }
    for (id, n, size) in BEDS {
        beds(&mut k, id, n, size)?;
    }
    for id in ["room_0", "room_1", "room_3", "whelping_den", "watchers_hide"] {
        hanging(&mut k, id)?;
    }
    high_bed(&mut k)?;
    hide(&mut k)?;
    cellar(&mut k)?;
    daylight(&mut k)?;
    Ok(k.art)
}

/// Fleece caught on something: a few soft lumps grown together.
fn tuft(m: &mut Mesh, at: Vec3, size: f32, k: &mut Works) -> EngineResult<()> {
    for _ in 0..5 {
        let off = Vec3::new(k.rng.range([-1., 1.]), k.rng.range([-1.1, 0.5]), k.rng.range([-1., 1.])) * size * 0.7;
        boss(m, at + off, size * k.rng.range([0.45, 0.8]), dimmed(wool(), k.rng.range([0.72, 1.05])))?;
    }
    Ok(())
}

/// Thorns along a cane, turned about it, each hooked a little downwards.
fn thorns(m: &mut Mesh, path: &[(Vec3, f32)], k: &mut Works) -> EngineResult<()> {
    for (i, ends) in path.windows(2).enumerate() {
        let run = ends[1].0 - ends[0].0;
        let dir = run.normalize();
        let side = dir.any_orthogonal_vector();
        let up = dir.cross(side);
        let n = (run.length() / 0.55) as usize;
        for j in 0..n {
            let t = (j as f32 + k.rng.f32()) / n as f32;
            let (at, r) = (ends[0].0 + run * t, ends[0].1 + (ends[1].1 - ends[0].1) * t);
            let turn = Vec2::from_angle((i * 7 + j) as f32 * 2.4);
            let out = side * turn.x + up * turn.y;
            let long = r * k.rng.range([0.9, 1.6]) + 0.08;
            let seed = k.rng.next_u64();
            spike(m, &[(at + out * r * 0.7, r * 0.34), (at + out * (r + long * 0.5) - Y * long * 0.1, r * 0.17), (at + out * (r + long) - Y * long * 0.35, 0.006)], seed, rgb(196, 170, 134))?;
        }
    }
    Ok(())
}

/// The canes over the ways in: from both banks up and over each other, the
/// longest with their tips hanging where the light ends.
fn jaws(k: &mut Works) -> EngineResult<()> {
    let mouths: Vec<(Place, [f32; 2])> = (k.w.mouths().zip(&k.w.file().entrances))
        .filter_map(|(m, e)| {
            let piece = k.w.file().pieces.iter().find(|p| p.id == e.tunnel)?;
            let PieceKind::Tunnel { width_m, height_m, .. } = piece.kind else { return None };
            Some((Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()), [width_m * 0.5, height_m]))
        })
        .collect();
    for (place, [half, high]) in mouths {
        let mut m = Casting::default();
        for i in 0..12 {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let z = 1.1 + 0.42 * i as f32 + k.rng.range([-0.15, 0.15]);
            let foot = half + k.rng.range([0.5, 1.6]);
            let r = k.rng.range([0.13, 0.3]);
            let top = high * k.rng.range([0.86, 1.08]);
            let over = k.rng.range([0.15, 0.6]) * half;
            let lean = k.rng.range([-0.7, 0.7]);
            // Nothing hangs lower than a rider's head.
            let tip = (top - k.rng.range([0.2, 1.3])).max(3.9);
            let path = [
                (Vec3::new(side * foot, -0.6, z), r * 1.35),
                (Vec3::new(side * (foot + 0.25), high * 0.36, z + lean * 0.3), r * 1.15),
                (Vec3::new(side * foot * 0.82, top * 0.8, z + lean * 0.7), r),
                (Vec3::new(side * foot * 0.34, top + 0.35, z + lean), r * 0.8),
                (Vec3::new(-side * over, top - 0.1, z + lean * 1.2), r * 0.55),
                (Vec3::new(-side * (over + half * 0.4), tip, z + lean * 1.3), r * 0.22),
            ];
            root(&mut m.enamel, path, 0.8, dimmed(cane(), k.rng.range([0.7, 1.1])))?;
            thorns(&mut m.stone, &path, k)?;
            if i < 7 {
                let on = path[1].0.lerp(path[2].0, k.rng.f32()) - X * side * r;
                tuft(&mut m.cloth, on, k.rng.range([0.1, 0.19]), k)?;
            }
            if r > 0.2 {
                m.stops.push((Vec3::new(side * (foot + 0.1), 1.1, z), Vec3::new(r * 1.2, 1.7, r * 1.2)));
            }
        }
        // Thinner stuff that fills the corners between them.
        for i in 0..18 {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let from = Vec3::new(side * (half + k.rng.range([0.4, 2.2])), k.rng.range([-0.2, 1.6]), k.rng.range([0.6, 6.]));
            let to = Vec3::new(side * half * k.rng.range([0.35, 0.95]), high * k.rng.range([0.72, 1.05]), from.z + k.rng.range([-1., 1.]));
            let mid = from.lerp(to, 0.5) + X * side * 0.8;
            root(&mut m.enamel, [(from, 0.06), (mid, 0.05), (to, 0.015)], 0.4, dimmed(cane(), k.rng.range([0.55, 0.9])))?;
        }
        soft(&mut m.cloth)?;
        k.lay(m, vec![place])?;
    }
    Ok(())
}

/// Wool, leaves and blankets.
fn soft(m: &mut Mesh) -> EngineResult<()> {
    if m.face_count() > 0 {
        super::finish::cloth()?.apply_triplanar(m)?;
    }
    Ok(())
}

/// Roots grown round each other from the floor into the roof, rubbed bright
/// where the pack goes by, its hair stuck in the bark.
fn pillar(k: &mut Works, room: &Room, at: Vec3, thick: f32) -> EngineResult<()> {
    let roof = roof_over(room, at.x, at.z);
    let mut m = Casting::default();
    const N: usize = 9;
    for j in 0..4 {
        let turn = TAU * j as f32 / 4. + k.rng.f32();
        let r = 0.27 * thick * k.rng.range([0.75, 1.15]);
        let path: [(Vec3, f32); N] = std::array::from_fn(|i| {
            let t = i as f32 / (N - 1) as f32;
            // Spread like a hand at both ends.
            let ends = (2. * t - 1.).abs().powi(4);
            let out = thick * (0.27 + 1.15 * ends);
            let a = turn + t * 3.2;
            let y = -0.5 + (roof + 1.3) * t;
            (at + Vec3::new(a.sin() * out, y, a.cos() * out), r * (1. + 0.45 * ends))
        });
        root(&mut m.enamel, path, 0.75, dimmed(old_root(), k.rng.range([0.72, 1.05])))?;
        // The same root again between knee and shoulder, a hair thicker and bare.
        let spot = |y: f32| {
            let t = ((y + 0.5) / (roof + 1.3)).clamp(0., 1.) * (N - 1) as f32;
            let (i, f) = (t as usize, t.fract());
            path[i].0.lerp(path[(i + 1).min(N - 1)].0, f)
        };
        let worn: [(Vec3, f32); 5] = std::array::from_fn(|i| (spot(0.55 + 0.24 * i as f32), r * [0.9, 1.16, 1.2, 1.16, 0.9][i]));
        root(&mut m.bronze, worn, 0.12, dimmed(rubbed(), k.rng.range([0.85, 1.1])))?;
        for _ in 0..7 {
            let y = k.rng.range([0.7, 1.35]);
            let a = k.rng.f32() * TAU;
            let out = Vec3::new(a.sin(), 0., a.cos());
            let from = spot(y) + out * r * 1.1;
            root(&mut m.cloth, [(from, 0.012), (from + out * 0.07 - Y * 0.08, 0.009), (from + out * 0.08 - Y * 0.24, 0.004)], 0., rgb(150, 150, 150))?;
        }
    }
    let half = thick * 0.52;
    m.stops.push((at + Y * roof * 0.5, Vec3::new(half, roof * 0.5, half)));
    super::finish::walnut()?.apply_scaled(&mut m.bronze, 1.2)?;
    let bare = std::mem::take(&mut m.bronze);
    k.show(bare, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// A hollow trodden into the floor and lined with leaves and fleece.
fn bed(m: &mut Casting, at: Vec3, size: f32, seed: u64, k: &mut Works) -> EngineResult<()> {
    let leaves = [rgb(128, 92, 54), rgb(84, 62, 42)];
    drift(&mut m.cloth, at, [1.25 * size, 1.05 * size], 0.13, seed, leaves)?;
    let turn = k.rng.f32() * TAU;
    let rim: [(Vec3, f32); 12] = std::array::from_fn(|i| {
        let a = turn + TAU * 0.86 * i as f32 / 11.;
        let r = size * (1.2 + 0.1 * (a * 3.).sin());
        let thick = size * 0.17 * if i == 0 || i == 11 { 0.35 } else { 1. + 0.2 * (a * 5.).sin() };
        (at + Vec3::new(a.sin() * r * 1.12, 0.02, a.cos() * r), thick)
    });
    root(&mut m.stone, rim, 0.35, rgb(150, 124, 100))?;
    for _ in 0..3 {
        let a = k.rng.f32() * TAU;
        let p = at + Vec3::new(a.sin(), 0., a.cos()) * size * k.rng.range([0.2, 0.7]);
        drift(&mut m.cloth, p + Y * 0.1, [0.42, 0.3], 0.13, seed ^ (a * 99.) as u64, [wool(), dimmed(wool(), 0.7)])?;
    }
    Ok(())
}

fn beds(k: &mut Works, id: &str, n: usize, size: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Casting::default();
    for (i, foot) in k.feet(&room, n, 1.9 * size, 3.4).into_iter().enumerate() {
        let s = size * k.rng.range([0.85, 1.1]);
        bed(&mut m, foot.at, s, 0x6b1a ^ (i as u64) << 3 ^ n as u64, k)?;
    }
    soft(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}

/// Grey Latch's own: a bank of earth at the far wall, the fleeces of nineteen
/// winters on it, and the bells of the sheep that wore them.
fn high_bed(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let mut m = Casting::default();
    let at = Vec3::new(-0.36 * room.size.x, 0., 0.36 * room.size.z);
    bed(&mut m, at, 2.1, 0x91a7, k)?;
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let p = at + Vec3::new(a.sin(), 0., a.cos()) * (0.5 + 0.17 * i as f32);
        drift(&mut m.cloth, p + Y * 0.08, [0.75, 0.55], 0.2, 0x55 + i, [wool(), dimmed(wool(), 0.62)])?;
        if i % 3 == 0 {
            let p = p + Vec3::new(a.cos(), 0., -a.sin()) * 0.6;
            turned(&mut m.bronze, p, [(0., 0.1, 0.), (0.09, 0.085, 0.), (0.15, 0.04, 0.), (0.19, 0.035, 0.)], 10, gold())?;
        }
    }
    soft(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}

/// Rootlets out of the roof, well over every head.
fn hanging(k: &mut Works, id: &str) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Casting::default();
    let n = (room.size.x * room.size.z * 0.55) as usize;
    for i in 0..n {
        let a = i as f32 * 2.4;
        let r = ((i as f32 + 0.5) / n as f32).sqrt() * 0.86;
        let p = Vec3::new(a.sin() * r * room.size.x, 0., a.cos() * r * room.size.z);
        let roof = roof_over(&room, p.x, p.z);
        let long = k.rng.range([0.5, 2.6]).min(roof - 2.7);
        if long < 0.35 {
            continue;
        }
        let thick = k.rng.range([0.018, 0.07]);
        let sway = Vec3::new(k.rng.range([-0.4, 0.4]), 0., k.rng.range([-0.4, 0.4])) * long;
        let top = p + Y * (roof + 0.3);
        root(&mut m.enamel, [(top, thick), (top + sway * 0.6 - Y * (0.3 + long * 0.5), thick * 0.7), (top + sway * 0.4 - Y * (0.3 + long), 0.006)], 0.3, dimmed(old_root(), k.rng.range([0.55, 0.95])))?;
    }
    k.lay(m, vec![room.place()])
}

/// The warden's hide: a wall of boards with nineteen winters on it, a stool,
/// a blanket, a candle, and a log to lean on over the den.
fn hide(k: &mut Works) -> EngineResult<()> {
    let room = k.room("watchers_hide")?;
    let mut m = Casting::default();
    let den = k.room("room_3")?.mid;
    let to_den = room.place().to_matrix().inverse().transform_point3(den).with_y(0.).normalize();
    // The boards stand at the wall behind whoever looks down.
    let side = to_den.cross(Y);
    if let Some(foot) = foot_along(&room, Y * 1.2, (side - to_den * 0.35).normalize(), 0.35) {
        let along = foot.out.cross(Y);
        for i in 0..7 {
            let c = foot.at + along * (i as f32 - 3.) * 0.36;
            beam(&mut m.enamel, c, c + Y * k.rng.range([1.9, 2.3]), 0.17, dimmed(board(), k.rng.range([0.72, 1.05])))?;
            for row in 0..6 {
                let y = 0.55 + row as f32 * 0.22;
                for j in 0..4 {
                    let p = c + foot.out * 0.095 + along * (-0.105 + 0.05 * j as f32) + Y * y;
                    beam(&mut m.stone, p, p + Y * 0.13, 0.012, rgb(236, 226, 204))?;
                }
                let p = c + foot.out * 0.1 + Y * (y + 0.02);
                beam(&mut m.stone, p - along * 0.13, p + along * 0.07 + Y * 0.09, 0.012, rgb(236, 226, 204))?;
            }
        }
        m.stops.push((foot.at + Y, Vec3::new(along.x.abs() * 1.3 + 0.2, 1.1, along.z.abs() * 1.3 + 0.2)));
        let stool = foot.at + foot.out * 1.35 + along * 0.9;
        for j in 0..3 {
            let a = TAU * j as f32 / 3.;
            let d = Vec3::new(a.sin(), 0., a.cos());
            beam(&mut m.enamel, stool + d * 0.2, stool + d * 0.12 + Y * 0.36, 0.028, dimmed(board(), 0.8))?;
        }
        turned(&mut m.enamel, stool + Y * 0.35, [(0., 0.2, 0.), (0.02, 0.23, 0.), (0.06, 0.22, 0.)], 14, board())?;
        let candle = foot.at + foot.out * 0.55 - along * 1.55;
        turned(&mut m.stone, candle, [(0., 0.16, 0.), (0.03, 0.18, 0.), (0.035, 0.05, 0.), (0.16, 0.045, 0.)], 10, rgb(238, 226, 190))?;
        let at = room.place().to_matrix().transform_point3(candle + Y * 0.45);
        k.light(Lamp::point(at, rgb(255, 186, 110), 2.4, 7.));
    }
    drift(&mut m.cloth, side * -1.9 - to_den * 0.8, [1.1, 0.7], 0.12, 0x31, [rgb(132, 52, 44), rgb(96, 60, 52)])?;
    soft(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}

/// A halfling's cellar with its stair fallen in: shelves of what the
/// tithe-man was never told of.
fn cellar(k: &mut Works) -> EngineResult<()> {
    let room = k.room("root_cellar")?;
    let mut m = Casting::default();
    let (w, d) = (room.size.x, room.size.z);
    for side in BOTH {
        let z = side * (d - 0.45);
        for y in [0.55, 1.15, 1.75] {
            for off in [-0.16, 0.16] {
                beam(&mut m.enamel, Vec3::new(-w * 0.55, y, z + off), Vec3::new(w * 0.62, y, z + off), 0.13, dimmed(board(), k.rng.range([0.7, 1.])))?;
            }
            for i in 0..11 {
                let p = Vec3::new(-w * 0.5 + i as f32 * w * 0.106, y + 0.07, z + k.rng.range([-0.08, 0.08]));
                if (i * 5 + (y * 7.) as usize) % 4 == 0 {
                    for j in 0..5 {
                        let q = p + Vec3::new(0.11 * (j % 3) as f32 - 0.1, 0.06, 0.11 * (j / 3) as f32 - 0.05);
                        boss(&mut m.cloth, q, 0.062, dimmed(rgb(172, 58, 40), k.rng.range([0.7, 1.15])))?;
                    }
                } else {
                    let h = k.rng.range([0.24, 0.4]);
                    jar(&mut m.stone, p, h, k.rng.f32() < 0.1, dimmed(rgb(196, 152, 110), k.rng.range([0.7, 1.15])))?;
                }
            }
        }
        for x in [-0.55, 0.04, 0.62] {
            beam(&mut m.enamel, Vec3::new(w * x, -0.1, z), Vec3::new(w * x, 2.1, z), 0.09, dimmed(board(), 0.75))?;
        }
        m.stops.push((Vec3::new(w * 0.035, 1.05, z), Vec3::new(w * 0.6, 1.05, 0.3)));
    }
    // What is left of the way up: a heap of earth, and three steps under it.
    let far = Vec3::new(w - 1.1, 0., 0.);
    for i in 0..3 {
        let p = far + Vec3::new(-0.75 + 0.36 * i as f32, 0.16 + 0.24 * i as f32, 0.);
        beam(&mut m.enamel, p - Z * 0.8, p + Z * 0.8, 0.13, dimmed(board(), 0.8))?;
    }
    drift(&mut m.stone, far + X * 0.7, [1.2, 1.5], 1.9, 0x7e1, [rgb(140, 112, 88), rgb(104, 82, 64)])?;
    m.stops.push((far + X * 0.4 + Y * 0.6, Vec3::new(0.75, 0.7, 1.1)));
    soft(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}

/// Holes in the turf, and the day that comes through them.
fn daylight(k: &mut Works) -> EngineResult<()> {
    for (id, at, power) in [("room_3", [-0.36, 0.3], 300.), ("room_1", [0.1, -0.35], 110.), ("root_cellar", [0.55, 0.], 60.)] {
        let room = k.room(id)?;
        let p = Vec3::new(at[0] * room.size.x, 0., at[1] * room.size.z);
        let top = p.with_y(roof_over(&room, p.x, p.z) - 0.5);
        let lit = room.place().to_matrix().transform_point3(top);
        k.light(Lamp::spot(lit, -Y, 26., rgb(226, 232, 208), power, 30.));
    }
    Ok(())
}
