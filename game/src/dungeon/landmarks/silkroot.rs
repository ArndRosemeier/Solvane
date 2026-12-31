//! Silkroot Grotto: the spiders' caves under a forest. Its roots come through every roof, the
//! brood hangs between them, and three people who cut old silk for a living hid in here.
use super::forms::dimmed;
use super::hewn::{axes, block};
use super::room::Room;
use super::wild::{across, cocoon, web};
use super::works::{drift, roof_over, rope, Works};
use super::*;

fn bark_brown() -> Color {
    rgb(196, 172, 150)
}
fn moss() -> [Color; 2] {
    [rgb(112, 114, 82), rgb(70, 66, 50)]
}
fn shell() -> Color {
    rgb(232, 222, 196)
}

/// What a room has of the forest over it: (room, great roots down its walls, threads of root under
/// its roof, webs in its corners, what hangs wrapped).
const ROOMS: [(&str, usize, usize, usize, usize); 7] = [
    ("room_0", 15, 22, 2, 0),
    ("room_1", 11, 14, 2, 5),
    ("larder", 9, 12, 2, 7),
    ("room_2", 24, 46, 5, 5),
    ("brood_pit", 22, 34, 5, 6),
    ("room_3", 25, 44, 6, 6),
    ("hide", 9, 14, 0, 0),
];
/// Roots thicker than a man that go through a room and out of its floor: (room, x and z in the
/// world, thick).
const GREAT: [(&str, [f32; 2], f32); 4] =
    [("room_0", [-12.5, -2656.8], 0.62), ("room_2", [42.5, -2691.5], 0.95), ("brood_pit", [27.5, -2739.7], 1.25), ("room_3", [-35.5, -2737.], 1.5)];
/// The sacs of `data/encounters/silkroot_grotto.json`: (room, x and z in the world).
const SACS: [(&str, [f32; 2]); 12] = [
    ("room_0", [-13.0, -2650.6]),
    ("room_2", [46.5, -2700.0]),
    ("room_2", [38.6, -2675.6]),
    ("room_2", [27.0, -2678.6]),
    ("room_2", [25.5, -2706.6]),
    ("brood_pit", [30.5, -2753.0]),
    ("brood_pit", [12.0, -2737.6]),
    ("brood_pit", [33.6, -2736.4]),
    ("brood_pit", [20.5, -2734.0]),
    ("room_3", [-42.5, -2716.5]),
    ("room_3", [-13.6, -2731.0]),
    ("room_3", [-37.0, -2743.0]),
];
/// Roots along a wall leave so much room to a chest, and with their branches to a brood (m).
const BERTH_M: [f32; 2] = [2.4, 3.6];
/// A web to the roots is no wider than this, or its threads look like ropes.
const WEB_M: [f32; 2] = [1.1, 2.3];

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    for (id, roots, threads, webs, catch) in ROOMS {
        let room = k.room(id)?;
        let mut silk = Mesh::new();
        rooted(&mut k, &room, id, roots, threads)?;
        for _ in 0..webs {
            corner_web(&mut k, &room, &mut silk)?;
        }
        hung(&mut k, &room, catch, &mut silk)?;
        spanned(&mut k, &room, webs / 2, &mut silk)?;
        super::finish::cloth()?.apply_triplanar(&mut silk)?;
        k.show(silk, vec![room.place()]);
    }
    taproot(&mut k)?;
    broods(&mut k)?;
    cutters(&mut k)?;
    bell_hangers(&mut k)?;
    Ok(k.art)
}

/// Where a brood stands when it hatches, from its sac (m): nothing lies there.
const HATCH: [[f32; 2]; 3] = [[0., 0.], [1.1, 0.3], [-1., 0.6]];

/// A place in the world, on the floor of the room and in its own metres.
fn within(room: &Room, [x, z]: [f32; 2]) -> Vec3 {
    room.place().to_matrix().inverse().transform_point3(Vec3::new(x, room.mid.y, z))
}

/// A root from `top` to `foot`, `r` thick where it comes in, that parts into toes on the floor.
fn great_root(m: &mut Mesh, top: Vec3, foot: Vec3, r: f32, k: &mut Works) -> EngineResult<()> {
    let run = foot - top;
    let side = Vec3::new(k.rng.range([-1., 1.]), 0., k.rng.range([-1., 1.])).normalize_or(X);
    let (bend, turn) = (k.rng.range([0.09, 0.17]) * run.length().min(8.), k.rng.range([0., TAU]));
    let tint = dimmed(bark_brown(), k.rng.range([0.72, 1.08]));
    let sway = |t: f32| (side * (t * 5.3 + turn).sin() + side.cross(Y) * (t * 3.7 + turn).cos() + side * 0.35 * (t * 11. + turn).sin()) * bend * (PI * t).sin();
    let path: [(Vec3, f32); 13] = std::array::from_fn(|i| {
        let t = i as f32 / 12.;
        (top + run * t + sway(t), r * (1.05 - 0.3 * (PI * t).sin() - 0.25 * t))
    });
    root(m, path, 0.9, tint)?;
    // Younger ones that have climbed down it.
    for i in 0..(2. + r * 3.) as usize {
        let a = turn + i as f32 * 2.4;
        let twist: [(Vec3, f32); 9] = std::array::from_fn(|j| {
            let t = j as f32 / 8.;
            let b = a + t * 2.6;
            (top + run * t + sway(t) + Vec3::new(b.cos(), 0., b.sin()) * r * (1.02 - 0.42 * t), r * 0.2 * (1.1 - 0.6 * t))
        });
        root(m, twist, 0.7, dimmed(tint, k.rng.range([0.75, 1.15])))?;
    }
    // And those that leave it halfway, for the wall or the roof.
    for i in 0..3 + (r * 2.) as usize {
        let t = k.rng.range([0.12, 0.62]);
        let b = turn + i as f32 * 2.1;
        let out = Vec3::new(b.cos(), 0., b.sin());
        let from = top + run * t + sway(t);
        let long = k.rng.range([1.1, 2.4]) * (0.7 + r);
        let up = Y * k.rng.range([-0.9, 0.6]);
        root(
            m,
            [(from, r * 0.42), (from + out * (r + long * 0.3) + up * 0.1, r * 0.3), (from + out * (r + long * 0.7) + up * long * 0.4, r * 0.18), (from + out * (r + long) + up * long, r * 0.05)],
            0.8,
            dimmed(tint, k.rng.range([0.75, 1.1])),
        )?;
    }
    let toes = 4 + (r * 3.) as usize;
    for i in 0..toes {
        let a = turn + TAU * (i as f32 + k.rng.range([-0.3, 0.3])) / toes as f32;
        let out = Vec3::new(a.cos(), 0., a.sin());
        let long = r * k.rng.range([1.9, 3.3]) + 0.35;
        let from = foot + Y * (r * 0.9 + 0.2) + out * r * 0.2;
        root(
            m,
            [(from, r * 0.55), (foot + out * long * 0.45 + Y * r * 0.3, r * 0.4), (foot + out * long * 0.8 + Y * 0.02, r * 0.26), (foot + out * long - Y * 0.3, r * 0.12)],
            0.8,
            dimmed(tint, k.rng.range([0.8, 1.1])),
        )?;
    }
    Ok(())
}

/// The forest's roots in a room: great ones, those along the walls, threads under the roof, and
/// the moss and the stones where they come out of the ground.
fn rooted(k: &mut Works, room: &Room, id: &str, along: usize, threads: usize) -> EngineResult<()> {
    let mut wood = Mesh::new();
    let mut m = Casting::default();
    let fixtures = k.w.fittings.fixtures.iter().map(|f| [f.at[0], f.at[2]]);
    let taken: Vec<(Vec3, f32)> = fixtures.map(|at| (at, BERTH_M[0])).chain(SACS.iter().map(|s| (s.1, BERTH_M[1]))).map(|(at, far)| (within(room, at), far)).collect();
    for (_, at, r) in GREAT.into_iter().filter(|g| g.0 == id) {
        let at = within(room, at);
        let foot = room.floor(at).ok_or_else(|| bad(format!("{id}: no floor for its great root")))?;
        if room.on_a_way(foot, r + 2.2) {
            return Err(bad(format!("{id}: its great root stands in the way")));
        }
        let top = roof_over(room, at.x, at.z) + 0.8;
        great_root(&mut wood, at + Y * top + X * 0.4, foot, r, k)?;
        m.stops.push((foot + Y * 1.6, Vec3::new(r * 0.95, 1.6, r * 0.95)));
        drift(&mut m.cloth, foot + X * (r + 0.7), [1.5, 1.2], 0.24, k.rng.next_u64(), moss())?;
    }
    for (i, foot) in k.feet(room, along, 0.35, 2.7).into_iter().enumerate() {
        if taken.iter().any(|(t, far)| flat::dist(*t, foot.at) < *far) {
            continue;
        }
        let r = k.rng.range([0.14, 0.3]) * if i % 3 == 0 { 1.7 } else { 1. };
        let lean = foot.out * k.rng.range([0.1, 0.8]) + foot.out.cross(Y) * k.rng.range([-1.6, 1.6]);
        let high = roof_over(room, foot.at.x + foot.out.x, foot.at.z + foot.out.z).clamp(2.6, 9.5);
        let top = foot.at + lean + Y * (high + 0.5);
        let ground = room.floor(foot.at + foot.out * 0.3).unwrap_or(foot.at + foot.out * 0.3);
        great_root(&mut wood, top, ground, r, k)?;
        m.stops.push((ground + Y * 1.2, Vec3::new(r, 1.2, r)));
        let side = foot.out.cross(Y);
        let half = Vec3::new(k.rng.range([0.3, 0.7]), k.rng.range([0.2, 0.5]), k.rng.range([0.3, 0.6]));
        let by = ground + side * (r + half.x + 0.3) * if i % 2 == 0 { 1. } else { -1. };
        let rough = super::hewn::Dress { chip_m: 0.2, worn: 1. };
        block(&mut m.stone, by + Y * half.y * 0.4, axes(k.rng.range([0., 180.])), half, rgb(150, 148, 138), rough, &mut k.rng)?;
        if i % 2 == 0 {
            drift(&mut m.cloth, ground + foot.out * 0.8, [k.rng.range([0.8, 1.5]), 0.8], 0.16, k.rng.next_u64(), moss())?;
        }
    }
    for i in 0..threads {
        let a = i as f32 * 2.4;
        let out = 0.86 * ((i as f32 + 0.5) / threads as f32).sqrt();
        let p = Vec3::new(a.sin() * out * room.size.x, 0., a.cos() * out * room.size.z);
        let roof = roof_over(room, p.x, p.z);
        // Above every head.
        let low = (roof - k.rng.range([0.7, 3.4])).max(3.1);
        if roof - low < 0.5 {
            continue;
        }
        for _ in 0..3 {
            let r = k.rng.range([0.012, 0.045]);
            let by = p + Vec3::new(k.rng.range([-0.4, 0.4]), 0., k.rng.range([-0.4, 0.4]));
            let mut at = by + Y * (roof_over(room, by.x, by.z) + 0.3);
            let step = (at.y - low).max(0.5) * k.rng.range([0.5, 1.]) / 5.;
            let path: [(Vec3, f32); 6] = std::array::from_fn(|j| {
                let here = at;
                at += Vec3::new(k.rng.range([-0.5, 0.5]) * step, -step, k.rng.range([-0.5, 0.5]) * step);
                (here, r * (1. - 0.17 * j as f32))
            });
            root(&mut wood, path, 0.7, dimmed(bark_brown(), k.rng.range([0.6, 1.1])))?;
        }
    }
    super::finish::bark()?.apply_scaled(&mut wood, 1.5)?;
    k.show(wood, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// A web across a corner of the room, tied to the rock on all sides.
fn corner_web(k: &mut Works, room: &Room, silk: &mut Mesh) -> EngineResult<()> {
    let a = k.rng.range([0., TAU]);
    let look = Vec3::new(a.sin(), 0., a.cos());
    let up = k.rng.range([2.2, 3.4]);
    let Some(hit) = room.wall(Y * up, look, 40.) else { return Ok(()) };
    let c = hit - look * 1.1;
    if room.on_a_way(c.with_y(0.), 3.4) || SACS.iter().any(|s| flat::dist(within(room, s.1), c) < BERTH_M[1]) {
        return Ok(());
    }
    let size = k.rng.range(WEB_M);
    let [u, v] = [look.cross(Y), (Y * 0.92 - look * 0.4).normalize()];
    web(silk, c, [u * size, v * size * 0.85], 1.3, 0.14, &mut k.rng)?;
    tied(room, silk, c, [u, v])
}

/// Lines from a web's middle on to the rock.
fn tied(room: &Room, silk: &mut Mesh, c: Vec3, [u, v]: [Vec3; 2]) -> EngineResult<()> {
    for (x, y) in [(1., 0.5), (0.8, -0.6), (-1., 0.45), (-0.7, -0.7), (0.1, 1.)] {
        let look = (u * x + v * y).normalize();
        if let Some(hit) = room.wall(c, look, 9.) {
            root(silk, [(c, 0.011), (c.lerp(hit, 0.5) - Y * 0.12, 0.008), (hit + look * 0.5, 0.012)], 0., super::wild::silk())?;
        }
    }
    Ok(())
}

/// Webs high up between two walls, each hung from a thread that spans the room.
fn spanned(k: &mut Works, room: &Room, n: usize, silk: &mut Mesh) -> EngineResult<()> {
    for i in 0..n {
        let off = Vec3::new(k.rng.range([-0.4, 0.4]) * room.size.x, 0., k.rng.range([-0.4, 0.4]) * room.size.z);
        let Some([a, b]) = across(room, room.size.y * k.rng.range([0.55, 0.7]), off, 35. + 70. * i as f32) else { continue };
        let u = (b - a).normalize();
        let on = |t: f32| a.lerp(b, t) - Y * 3.2 * t * (1. - t);
        let line: [(Vec3, f32); 9] = std::array::from_fn(|j| (on(j as f32 / 8.), 0.012));
        root(silk, line, 0., super::wild::silk())?;
        for j in [2, 5] {
            let size = k.rng.range(WEB_M);
            let c = line[j].0 - Y * (size * 0.8 + 0.5);
            if c.y - size > 3. {
                web(silk, c, [u * size, (Y + u.cross(Y) * 0.2).normalize() * size * 0.9], 1.25, 0.2, &mut k.rng)?;
                for to in [line[j].0, line[j - 1].0, line[j + 1].0] {
                    root(silk, [(c, 0.01), (c.lerp(to, 0.5), 0.008), (to, 0.01)], 0., super::wild::silk())?;
                }
            }
        }
    }
    Ok(())
}

/// What the spiders put by, wrapped, over everybody's head.
fn hung(k: &mut Works, room: &Room, n: usize, silk: &mut Mesh) -> EngineResult<()> {
    for i in 0..n {
        let a = i as f32 * 2.4 + 0.8;
        let out = 0.7 * ((i as f32 + 0.7) / n as f32).sqrt();
        let p = Vec3::new(a.sin() * out * room.size.x, 0., a.cos() * out * room.size.z);
        let roof = roof_over(room, p.x, p.z);
        // A deer, a mule, somebody.
        let long = [1.9, 1.3, 2.3][i % 3];
        let low = if room.on_a_way(p, 2.2) { 2.7 } else { 1.1 };
        let foot = (roof - long - k.rng.range([0.8, 2.4])).clamp(low, 4.6);
        if foot + long + 0.4 < roof {
            cocoon(silk, p + Y * (roof + 0.2), foot, long, long * 0.23, &mut k.rng)?;
        }
    }
    Ok(())
}

/// The matron's seat: limbs of the great root reach over the den to its walls, with her silk
/// spread between them like a tent.
fn taproot(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let (_, at, r) = GREAT[3];
    let trunk = within(&room, at);
    let (mut wood, mut silk) = (Mesh::new(), Mesh::new());
    let mut limbs: Vec<[Vec3; 4]> = vec![];
    for i in 0..7 {
        let a = TAU * (i as f32 + k.rng.range([-0.2, 0.2])) / 7.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let start = trunk + Y * k.rng.range([3.6, 5.]);
        let Some(hit) = room.wall(start + out * (r + 0.6), out, 17.) else { continue };
        let long = start.distance(hit);
        let side = out.cross(Y) * k.rng.range([-0.1, 0.1]) * long;
        // Over every head, and into the wall.
        let path = [start, start + out * long * 0.35 + side + Y * 0.9, start + out * long * 0.72 - side + Y * 0.2, hit + out * 0.8 - Y * 0.7];
        let thick = r * k.rng.range([0.26, 0.42]);
        root(&mut wood, std::array::from_fn::<_, 4, _>(|j| (path[j], thick * (1. - 0.2 * j as f32))), 0.9, dimmed(bark_brown(), k.rng.range([0.75, 1.05])))?;
        limbs.push(path);
    }
    if limbs.len() < 4 {
        return Err(bad("the den has no walls for its great root to hold on to"));
    }
    // One knot round the trunk, tied to the roof; every line starts at it or ends on another line.
    let roof = roof_over(&room, trunk.x, trunk.z);
    let top = trunk + Y * (roof - 0.8).min(8.6);
    let line = |silk: &mut Mesh, a: Vec3, b: Vec3, sag: f32, r: f32| root(silk, [(a, r), (a.lerp(b, 0.5) - Y * sag, r * 0.9), (b, r)], 0., super::wild::silk());
    line(&mut silk, top, top.with_y(roof + 0.4), 0., 0.012)?;
    for i in 0..limbs.len() {
        let (a, b) = (limbs[i][2], limbs[(i + 1) % limbs.len()][2]);
        line(&mut silk, top, a, 0., 0.009)?;
        if a.distance(b) > 14. {
            continue;
        }
        line(&mut silk, a, b, 0., 0.009)?;
        for j in 1..9 {
            line(&mut silk, top, a.lerp(b, j as f32 / 9.), k.rng.range([0.1, 0.4]), 0.007)?;
        }
        for (j, t) in [0.3, 0.5, 0.7, 0.88].into_iter().enumerate() {
            line(&mut silk, top.lerp(a, t), top.lerp(b, t), 0.25 + 0.1 * j as f32, 0.006)?;
        }
    }
    super::finish::bark()?.apply_scaled(&mut wood, 1.5)?;
    super::finish::cloth()?.apply_triplanar(&mut silk)?;
    k.show(wood, vec![room.place()]);
    k.show(silk, vec![room.place()]);
    Ok(())
}

/// Small eggs in heaps, and torn shells, round every sac that may be there: whoever sees them
/// knows where not to walk.
fn broods(k: &mut Works) -> EngineResult<()> {
    for (id, [x, z]) in SACS {
        let room = k.room(id)?;
        let at = within(&room, [x, z]);
        let hatch = HATCH.map(|[dx, dz]| within(&room, [x + dx, z + dz]));
        let clear = |p: Vec3, r: f32| hatch.iter().all(|h| flat::dist(*h, p) > r + 0.5);
        let mut eggs = Mesh::new();
        for i in 0..24 {
            let a = i as f32 * 2.4 + x;
            let p = at + Vec3::new(a.sin(), 0., a.cos()) * k.rng.range([0.8, 2.3]);
            let Some(p) = room.floor(p) else { continue };
            let r = k.rng.range([0.09, 0.22]);
            if !clear(p, if i % 4 == 3 { r * 2.6 } else { r }) {
                continue;
            }
            if i % 4 == 3 {
                super::wild::egg(&mut eggs, p - Y * 0.03, r * 2.6, true, dimmed(shell(), 0.8))?;
            } else {
                boss(&mut eggs, p + Y * r * 0.55, r, dimmed(shell(), k.rng.range([0.8, 1.05])))?;
            }
        }
        // The larger ones lie banked up against the nearest wall, and higher ones are glued to it.
        let near = (0..16).map(|i| TAU * i as f32 / 16.).map(|a| Vec3::new(a.sin(), 0., a.cos()));
        let wall = near.filter_map(|d| Some((room.wall(at + Y * 0.8, d, 9.)?.distance(at + Y * 0.8), d))).min_by(|a, b| a.0.total_cmp(&b.0));
        let mut silk = Mesh::new();
        if let Some((_, look)) = wall {
            let side = look.cross(Y);
            for i in 0..13 {
                let up = [0.15, 0.2, 0.9, 1.6, 2.3][i % 5] + k.rng.range([-0.1, 0.35]);
                let from = at + Y * up.max(0.5) + side * k.rng.range([-2.4, 2.4]);
                let Some(hit) = room.wall(from, look, 9.) else { continue };
                let r = k.rng.range([0.2, 0.46]) * (1.15 - 0.2 * up);
                let c = if i % 5 < 2 { room.floor((hit - look * k.rng.range([0.3, 0.9])).with_y(0.)).map(|p| p + Y * r * 0.7) } else { Some(hit - look * r * 0.35) };
                let Some(c) = c.filter(|c| clear(*c, r)) else { continue };
                boss(&mut eggs, c, r, dimmed(shell(), k.rng.range([0.72, 1.])))?;
                for j in 0..3 {
                    let b = j as f32 * 2.1 + i as f32;
                    let to = c + (side * b.sin() + Y * b.cos()) * (r + 0.7) + look * 0.5;
                    if !clear(to, 0.1) || !clear(c.lerp(to, 0.5), 0.1) {
                        continue;
                    }
                    root(&mut silk, [(c - look * r * 0.9, 0.007), (c + (to - c) * 0.6 - look * r * 0.5, 0.006), (to, 0.009)], 0., super::wild::silk())?;
                }
            }
        }
        super::finish::cloth()?.apply_triplanar(&mut silk)?;
        k.show(silk, vec![room.place()]);
        super::finish::cloth()?.apply_triplanar(&mut eggs)?;
        eggs.set_surface_material(super::super::glow(0.03));
        k.show(eggs, vec![room.place()]);
        k.light(Lamp::point(Vec3::new(x, room.mid.y + 1.7, z), rgb(222, 255, 196), 2.4, 6.));
    }
    Ok(())
}

/// The cutters' hide: hanks of silk on a line, and a lantern that they left burning.
fn cutters(k: &mut Works) -> EngineResult<()> {
    let room = k.room("hide")?;
    let mut m = Casting::default();
    let mut silk = Mesh::new();
    if let Some([a, b]) = across(&room, 2.7, Vec3::new(0., 0., room.size.z * 0.34), 90.) {
        rope(&mut m.enamel, a, b, 0.22, 0.02)?;
        let run = b - a;
        for i in 1..9 {
            let t = i as f32 / 9.;
            let top = a + run * t - Y * 0.22 * 4. * t * (1. - t);
            let long = k.rng.range([0.7, 1.2]);
            let w = k.rng.range([0.07, 0.12]);
            // Many thin strands, looped over the line, that hang apart and end unevenly.
            for j in 0..11 {
                let a = j as f32 * 2.4;
                let off = run.normalize() * w * a.sin() + run.normalize().cross(Y) * w * 0.7 * a.cos();
                let end = long * k.rng.range([0.8, 1.05]);
                let tint = dimmed(shell(), k.rng.range([0.7, 1.05]));
                root(&mut silk, [(top + Y * 0.02, 0.012), (top + off - Y * end * 0.35, 0.013), (top + off * 1.15 - Y * end * 0.75, 0.011), (top + off * 0.7 - Y * end, 0.005)], 0.2, tint)?;
            }
        }
    }
    let foot = room.floor(Vec3::new(-room.size.x * 0.5, 0., -room.size.z * 0.3)).ok_or_else(|| bad("the hide has no floor"))?;
    let rough = super::hewn::Dress { chip_m: 0.1, worn: 1. };
    block(&mut m.stone, foot + Y * 0.2, axes(24.), Vec3::new(0.5, 0.3, 0.4), rgb(150, 148, 138), rough, &mut k.rng)?;
    super::finish::cloth()?.apply_triplanar(&mut silk)?;
    k.show(silk, vec![room.place()]);
    k.lay(m, vec![room.place()])?;
    let lit = room.place().to_matrix().transform_point3(Vec3::new(0., 2.3, 0.));
    k.light(Lamp::point(lit, rgb(255, 176, 98), 7., 9.));
    Ok(())
}

/// Behind the den: the room of the people who hung the bells, long before there was a town.
fn bell_hangers(k: &mut Works) -> EngineResult<()> {
    let room = k.room("old_vault")?;
    let mut m = Casting::default();
    let green = rgb(120, 168, 142);
    for i in 0..9 {
        let a = TAU * (i as f32 + 0.5) / 9.;
        let p = Vec3::new(a.sin() * room.size.x * 0.56, 0., a.cos() * room.size.z * 0.56);
        let roof = roof_over(&room, p.x, p.z);
        let h = 0.34 + 0.05 * ((i * 4) % 9) as f32;
        let mouth = p + Y * (2.75 + 0.12 * (i % 3) as f32);
        if roof < mouth.y + h + 0.2 {
            continue;
        }
        turned(
            &mut m.bronze,
            mouth,
            [(0., h * 0.62, 0.), (h * 0.12, h * 0.55, 0.), (h * 0.5, h * 0.42, 0.), (h * 0.85, h * 0.34, 0.), (h, h * 0.12, 0.)],
            18,
            green,
        )?;
        root(&mut m.bronze, [(mouth + Y * h * 0.8, 0.014), (mouth + Y * h * 0.2, 0.016), (mouth - Y * 0.06, 0.04)], 0., dimmed(green, 0.7))?;
        rope(&mut m.enamel, mouth + Y * h, p + Y * (roof + 0.2), 0., 0.016)?;
    }
    // One hook without a bell.
    let roof = roof_over(&room, 0., 0.);
    rope(&mut m.enamel, Y * (roof + 0.2), Y * 3.1, 0., 0.018)?;
    let rough = super::hewn::Dress { chip_m: 0.16, worn: 1. };
    for foot in k.feet(&room, 7, 0.8, 2.6) {
        let half = Vec3::new(k.rng.range([0.3, 0.6]), k.rng.range([0.2, 0.42]), k.rng.range([0.3, 0.5]));
        block(&mut m.stone, foot.at + Y * half.y * 0.6, axes(k.rng.range([0., 180.])), half, rgb(168, 170, 164), rough, &mut k.rng)?;
        m.stops.push((foot.at + Y * half.y * 0.6, half * 0.85));
    }
    k.lay(m, vec![room.place()])?;
    let lit = room.place().to_matrix().transform_point3(Vec3::new(0., 3.6, 0.));
    k.light(Lamp::point(lit, rgb(150, 232, 206), 5., 9.));
    Ok(())
}
