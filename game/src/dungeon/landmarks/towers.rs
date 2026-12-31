//! The Inverted Towers (docs/dungeons/underways_inverted_towers.md): three towers that hang on
//! chains over a lake, because a tower that touches no ground pays no ground tax. The architect's
//! plan was stamped upside down, so they were built that way: the spires point down, and so do
//! the windows. Walks of stone slabs hang between them, with a kerb and no rail.
use super::forms::{arc_line, beam, boss, dimmed, lathe};
use super::hewn::{axes, block, stone_of, SAWN, SPLIT};
use super::room::Room;
use super::works::{jar, wooden, Works};
use super::*;
use solvane_areas::dungeon::Crossing;
use solvane_areas::noise::Rng;

/// The room whose pillars are the towers' cores, and the air over them.
const DROP: &str = "drop";
/// What the towers and the walks are built of.
const STONE: (&str, f32) = ("marble_face", 2.6);
/// Rooms with a marble floor.
const PAVED: [&str; 6] = ["anchors", "loadstone", "chain_court", "lodgings", "watch_loft", "north_landing"];
/// How high the towers are, from under their lowest course to the top.
const FOOT_M: f32 = -121.;
const HEAD_M: f32 = -92.;
/// The levels one walks on.
const LEVELS: [f32; 2] = [-116., -104.];
/// How far out from the cores their facing stands, and how thick it is.
const FACING_M: f32 = 0.34;
const COURSE_M: f32 = 1.15;

fn marble() -> Color {
    rgb(236, 230, 220)
}
fn rusty() -> Color {
    rgb(112, 78, 58)
}
fn amber() -> Color {
    rgb(255, 184, 96)
}
/// The lanterns on the walks: paler than the windows, so that marble stays marble.
fn candle() -> Color {
    rgb(255, 214, 160)
}
fn slate(rng: &mut Rng) -> Color {
    dimmed(rgb(196, 206, 222), rng.range([0.7, 1.1]))
}

/// A tower's core: its middle, its radius, and how many chains carry it.
struct Tower {
    at: Vec3,
    r: f32,
    chains: usize,
}

impl Tower {
    /// Where its pieces have their place.
    fn place(&self) -> Vec3 {
        self.at.with_y(LEVELS[1])
    }
}

fn towers(w: &Warren) -> EngineResult<Vec<Tower>> {
    let room = Room::of(w, DROP)?;
    let Some(PieceKind::Chamber { pillars: Some(cores), .. }) = w.file().pieces.iter().find(|p| p.id == DROP).map(|p| &p.kind) else {
        return Err(bad("the drop has no towers"));
    };
    Ok(cores
        .iter()
        .map(|[x, z, r]| Tower { at: room.mid + Vec3::new(x * room.size.x, 0., z * room.size.z), r: *r, chains: if *r > 10. { 6 } else { 4 } })
        .collect())
}

pub(super) fn furnish(k: &mut Works) -> EngineResult<()> {
    let was = std::mem::replace(&mut k.stone, STONE);
    for t in towers(k.w)? {
        facing(k, &t)?;
        crown(k, &t)?;
        spire(k, &t)?;
        great_chains(k, &t)?;
    }
    cold_light(k)?;
    for id in PAVED {
        paving(k, id)?;
    }
    pins(k)?;
    lodgings(k)?;
    k.stone = was;
    Ok(())
}

/// One link of a chain: a long ring, flat enough to be cheap and thick enough to be seen.
fn link(m: &mut Mesh, c: Vec3, way: Vec3, side: Vec3, half: f32, color: Color) -> EngineResult<()> {
    let round = if half > 0.5 { 8 } else { 6 };
    let thick = half * 0.2;
    let across = way.cross(side);
    let mut rings = vec![];
    for i in 0..round {
        let (s, co) = ((i as f32 + 0.5) * TAU / round as f32).sin_cos();
        let out = (side * s * 0.55 + way * co).normalize();
        let p = c + side * s * half * 0.58 + way * co * half;
        let mut ring = vec![];
        for d in [out + across, -out + across, -out - across, out - across] {
            let n = d.normalize();
            let id = m.add_point(p + n * thick)?;
            m.set_point_normal(id, n)?;
            m.set_point_color(id, color)?;
            ring.push(id);
        }
        rings.push(ring);
    }
    for i in 0..round {
        let (a, b) = (&rings[i], &rings[(i + 1) % round]);
        for j in 0..4 {
            let l = (j + 1) % 4;
            m.add_quad(a[j], b[j], b[l], a[l])?;
        }
    }
    Ok(())
}

/// A chain from `a` to `b`, its links `half` long from their middle.
fn chain(m: &mut Mesh, a: Vec3, b: Vec3, half: f32, rng: &mut Rng) -> EngineResult<()> {
    let way = (b - a).normalize();
    let side = way.any_orthonormal_vector();
    let n = (a.distance(b) / (half * 1.5)).ceil().max(1.) as usize;
    for i in 0..n {
        let c = a.lerp(b, (i as f32 + 0.5) / n as f32);
        let s = if i % 2 == 0 { side } else { way.cross(side) };
        link(m, c, way, s, half, dimmed(rusty(), rng.range([0.6, 1.1])))?;
    }
    Ok(())
}

/// The rock over a point of the drop, in the world's metres. None where the point is in the rock itself.
fn rock_over(w: &Warren, p: Vec3) -> EngineResult<Option<Vec3>> {
    let room = Room::of(w, DROP)?;
    let local = p - room.mid;
    if room.air(local) < 0.25 {
        return Ok(None);
    }
    room.wall(local, Y, 60.).map(|top| Some(top + room.mid)).ok_or_else(|| bad(format!("no rock over the walk at {p}")))
}

/// A walk of slabs that hangs on chains, with a low kerb half of which has gone over the edge.
pub(super) fn walk(w: &Warren, span: &Crossing, batches: &mut Batch, lamps: &mut Vec<Lamp>, solids: &mut Stops) -> EngineResult<()> {
    let (a, b) = (Vec3::from_array(span.from), Vec3::from_array(span.to));
    let mid = (a + b) * 0.5;
    let place = Place::new(mid.x, mid.y, mid.z).with_yaw_deg(flat::yaw_along_x(b - a));
    let at = place.to_matrix();
    let mut rng = Rng::new(w.file().seed ^ span.length().to_bits() as u64 ^ (mid.x.to_bits() as u64) << 7);
    let mut m = Casting::default();
    let (half, wide) = (span.length() * 0.5, span.width_m * 0.5);
    let n = (span.length() / 1.25).round() as i32;
    let step = span.length() / n as f32;
    let rows = (span.width_m / 1.5).round().max(2.) as i32;
    let row = span.width_m / rows as f32;
    for i in 0..n {
        let x = -half + step * (i as f32 + 0.5);
        for r in 0..rows {
            let z = -wide + row * (r as f32 + 0.5);
            // The slabs at the edges have lost corners; none has lost so much that one falls through.
            let edge = r == 0 || r == rows - 1;
            let deep = rng.range([0.2, 0.27]);
            let top = -rng.range([0., 0.035]);
            let shade = dimmed(marble(), rng.range([0.66, 0.96]));
            let h = Vec3::new(step * 0.5 - 0.014, deep, row * 0.5 - 0.014);
            block(&mut m.stone, Vec3::new(x, top - deep, z), axes(0.), h, shade, if edge { SPLIT } else { SAWN }, &mut rng)?;
        }
        for s in BOTH {
            if rng.f32() < 0.42 {
                continue;
            }
            let tall = rng.range([0.08, 0.15]);
            let c = Vec3::new(x + rng.range([-0.04, 0.04]), tall - 0.05, s * (wide - 0.13));
            block(&mut m.stone, c, axes(rng.range([-3., 3.])), Vec3::new(step * 0.46, tall, 0.13), dimmed(marble(), rng.range([0.7, 1.])), SPLIT, &mut rng)?;
        }
    }
    m.stops.push((-Y * 0.35, Vec3::new(half, 0.35, wide)));
    // Iron beams under the slabs, a chain at each of their ends.
    let bays = (span.length() / 5.2).ceil().max(2.) as i32;
    let mut hung = vec![];
    for i in 0..bays {
        let x = -half + span.length() * (i as f32 + 0.5) / bays as f32;
        let out = wide + 0.3;
        beam(&mut m.bronze, Vec3::new(x, -0.72, -out - 0.25), Vec3::new(x, -0.72, out + 0.25), 0.3, dimmed(rusty(), 0.8))?;
        for s in BOTH {
            let foot = Vec3::new(x, -0.5, s * out);
            boss(&mut m.bronze, foot - Y * 0.05, 0.24, rusty())?;
            // A beam near a walk's end may lie in the wall: that carries it, without a chain.
            let Some(top) = rock_over(w, at.transform_point3(foot + Y * 0.8))? else {
                continue;
            };
            let top = top + Y * 0.3;
            if s > 0. {
                hung.push(x);
            }
            chain(&mut m.bronze, foot, at.inverse().transform_point3(top), 0.3, &mut rng)?;
            m.stops.push((foot + Y * 1.3, Vec3::new(0.12, 1.5, 0.12)));
        }
    }
    for s in BOTH {
        beam(&mut m.bronze, Vec3::new(-half, -0.49, s * wide * 0.62), Vec3::new(half, -0.49, s * wide * 0.62), 0.24, dimmed(rusty(), 0.7))?;
    }
    for s in BOTH {
        mouth_frame(&mut m, w, &at, s, half, &mut rng)?;
    }
    // A lantern on every second chain of one side.
    for x in hung.into_iter().step_by(2) {
        let p = Vec3::new(x, 2.35, wide + 0.3 - 0.02);
        lantern(&mut m, p)?;
        m.lamps.push((p - Z * 0.35, candle(), 8., 10.));
    }
    stone_of(STONE.0, STONE.1, &mut m.stone)?;
    super::super::weather::metal().apply_scaled(&mut m.bronze, 1.6)?;
    wooden(&mut m.enamel)?;
    m.publish(vec![place], batches, lamps, solids)
}

/// The cut stones round the mouth at one end of a walk (`s`: which), square to the wall it opens in:
/// two jambs that stand on the last slab and a pointed head.
fn mouth_frame(m: &mut Casting, w: &Warren, at: &engine::glam::Mat4, s: f32, half: f32, rng: &mut Rng) -> EngineResult<()> {
    const SPRING_M: f32 = 2.9;
    let room = Room::of(w, DROP)?;
    // From over the walk towards its end: how far to the rock, beside the mouth and not through it.
    let rock = |z: f32| {
        let from = Vec3::new(s * (half - 4.), 1.5, z);
        let hit = room.wall(at.transform_point3(from) - room.mid, at.transform_vector3(X * s), 7.5)?;
        Some(from + X * s * (hit + room.mid).distance(at.transform_point3(from)))
    };
    let jamb = |k: f32| (12..45).find_map(|i| rock(k * (i as f32 * 0.1 + 0.3))).map(|p| p.with_y(0.));
    let (Some(a), Some(b)) = (jamb(-1.), jamb(1.)) else {
        return Err(bad(format!("no wall round the mouth at {}", at.transform_point3(X * s * half))));
    };
    let (mid, along) = ((a + b) * 0.5, (b - a).normalize());
    let (wide, out) = (a.distance(b) * 0.5, along.cross(Y));
    let square = [out, Y, along];
    let tints = [dimmed(marble(), 0.98), dimmed(marble(), 0.8)];
    for k in BOTH {
        for i in 0..4 {
            let long = 0.4 + 0.13 * (i % 2) as f32;
            let tall = (SPRING_M + 0.3) / 4.;
            let c = mid + along * k * (wide + long - 0.4) + Y * (tall * (i as f32 + 0.5) - 0.3);
            block(&mut m.stone, c, square, Vec3::new(0.62 + 0.05 * (i % 2) as f32, tall * 0.5 - 0.012, long), tints[i % 2], SPLIT, rng)?;
        }
        let turn = Place::new(0., 0., 0.).with_yaw_deg(flat::yaw_along_x(out));
        let c = mid + along * k * (wide + 0.1) + Y * SPRING_M * 0.5;
        m.turned.push((Place { position: c, ..turn }, Vec3::new(0.62, SPRING_M * 0.5, 0.5)));
    }
    // Two arcs that meet in a point.
    let line = arc_line(12, wide + 0.05, wide * 0.95, 0.35);
    for (i, pair) in line.windows(2).enumerate() {
        let [a, b] = [pair[0], pair[1]].map(|(z, y)| mid + along * z + Y * (SPRING_M + y));
        let run = (b - a).normalize();
        let half = Vec3::new(0.66 + 0.05 * (i % 2) as f32, 0.36, a.distance(b) * 0.49);
        block(&mut m.stone, (a + b) * 0.5, [out, out.cross(run), run], half, tints[i % 2], SPLIT, rng)?;
    }
    Ok(())
}

/// A square lantern with its middle at `p`.
fn lantern(m: &mut Casting, p: Vec3) -> EngineResult<()> {
    let (w, h) = (0.17, 0.24);
    for (x, z) in [(-w, -w), (-w, w), (w, -w), (w, w)] {
        beam(&mut m.bronze, p + Vec3::new(x, -h, z), p + Vec3::new(x, h, z), 0.05, rusty())?;
    }
    lathe(&mut m.bronze, p + Y * h, [Y, X], &[(-0.02, 0.01, 0.), (0., 0.3, 0.), (0.05, 0.28, 0.), (0.2, 0.06, 0.), (0.24, 0.01, 0.)], 8, |_| rusty())?;
    lathe(&mut m.bronze, p - Y * h, [-Y, X], &[(-0.02, 0.01, 0.), (0., 0.27, 0.), (0.06, 0.24, 0.), (0.08, 0.01, 0.)], 8, |_| rusty())?;
    m.light.add_box(p, [w * 1.3, h * 1.66, w * 1.3], amber())?;
    Ok(())
}

/// Whether a way leads through the wall there.
fn way_through(room: &Room, t: &Tower, out: Vec3, y: f32, wide: f32) -> bool {
    let side = out.cross(Y);
    let deep = [0.5, 1.4];
    [-1., 0., 1.].iter().any(|s| {
        deep.iter().any(|d| {
            let p = Vec3::new(t.at.x, y, t.at.z) + out * (t.r - d) + side * wide * *s;
            room.air(p - room.mid) > -0.12
        })
    })
}

/// The courses of cut stone round a tower, its cornices, and its windows, all upside down.
fn facing(k: &mut Works, t: &Tower) -> EngineResult<()> {
    let room = k.room(DROP)?;
    let mut m = Casting::default();
    let r = t.r + FACING_M;
    let rows = ((HEAD_M - FOOT_M) / COURSE_M).round() as i32;
    let high = (HEAD_M - FOOT_M) / rows as f32;
    let around = (TAU * r / 2.1).round() as i32;
    let windows = (TAU * r / 6.5).round() as i32;
    let sill = |y: f32| LEVELS.iter().map(|l| l + 3.3).chain([-96.6]).find(|c| (y - c).abs() < 1.45);
    let window_at = |a: f32| {
        let turn = TAU / windows as f32;
        ((a / turn - 0.5).round() + 0.5) * turn
    };
    for i in 0..rows {
        let y = FOOT_M + high * (i as f32 + 0.5);
        for j in 0..around {
            let a = TAU * (j as f32 + if i % 2 == 0 { 0. } else { 0.5 }) / around as f32;
            let out = Vec3::new(a.sin(), 0., a.cos());
            // Beside a mouth half a stone goes up to its frame. (None stands up out of a sill.)
            let free = |a: f32, wide: f32| [-0.42, 0., 0.42].iter().all(|k| !way_through(&room, t, dir(a), y + k * high, wide));
            let step = TAU / around as f32;
            if !free(a, 0.95) {
                for half in BOTH.map(|s| a + s * step * 0.25).into_iter().filter(|a| free(*a, 0.45)) {
                    let c = Vec3::new(t.at.x, y, t.at.z) + dir(half) * r;
                    let h = Vec3::new(step * r * 0.25 - 0.012, high * 0.5 - uneven(j, around), 0.42);
                    block(&mut m.stone, c, axes(half.to_degrees()), h, dimmed(marble(), k.rng.range([0.66, 0.9])), SAWN, &mut k.rng)?;
                }
                continue;
            }
            let behind_window = sill(y).is_some() && (a - window_at(a)).abs() * r < 1.25 && !way_through(&room, t, dir(window_at(a)), sill(y).unwrap_or(y), 1.);
            let stands = if behind_window { -0.3 } else { k.rng.range([-0.05, 0.06]) };
            let c = Vec3::new(t.at.x, y, t.at.z) + out * (r + stands);
            let h = Vec3::new(TAU * r / around as f32 * 0.5 - 0.012, high * 0.5 - uneven(j, around), 0.42);
            let grime = 0.72 + 0.28 * (i as f32 / rows as f32);
            block(&mut m.stone, c, axes(a.to_degrees()), h, dimmed(marble(), grime * k.rng.range([0.8, 1.02])), SAWN, &mut k.rng)?;
        }
    }
    for level in LEVELS.iter().map(|l| l + 3.3).chain([-96.6]) {
        for j in 0..windows {
            let a = window_at(TAU * (j as f32 + 0.5) / windows as f32);
            if way_through(&room, t, dir(a), level, 1.) || way_through(&room, t, dir(a), level - 1.4, 1.) {
                continue;
            }
            let lit = k.rng.f32() < 0.55;
            let c = Vec3::new(t.at.x, level, t.at.z) + dir(a) * (r + 0.34);
            window(&mut m, c, dir(a), lit, &mut k.rng)?;
            if lit && j % 2 == 0 {
                m.lamps.push((c + dir(a) * 1.1, amber(), 26., 13.));
            }
        }
    }
    k.lay_round(m, t.place())
}

/// Neighbours in a ring reach into each other behind their faces: so that no two of them end at
/// one height there, each is a little lower than the one before it (m).
fn uneven(j: i32, n: i32) -> f32 {
    if j == n - 1 && n % 2 == 1 { 0.026 } else { 0.012 + 0.007 * (j % 2) as f32 }
}

fn dir(a: f32) -> Vec3 {
    Vec3::new(a.sin(), 0., a.cos())
}

/// A lancet that stands on its point.
fn window(m: &mut Casting, c: Vec3, out: Vec3, lit: bool, rng: &mut Rng) -> EngineResult<()> {
    let side = Y.cross(out);
    let (w, h) = (0.52, 1.15);
    let stone = dimmed(marble(), rng.range([0.9, 1.05]));
    // Straight at the top, drawn together to the point below.
    let outline = [(-w, h), (w, h), (w, -h * 0.25), (0., -h), (-w, -h * 0.25)];
    let glass = if lit { amber() } else { rgb(20, 24, 30) };
    let pane: &mut Mesh = if lit { &mut m.light } else { &mut m.bronze };
    let ids = outline
        .iter()
        .map(|(x, y)| {
            let id = pane.add_point(c - out * 0.09 + side * *x + Y * *y)?;
            pane.set_point_color(id, glass)?;
            pane.set_point_normal(id, out)?;
            Ok(id)
        })
        .collect::<EngineResult<Vec<_>>>()?;
    for i in 1..4 {
        pane.add_triangle(ids[0], ids[i + 1], ids[i])?;
    }
    for i in 0..5 {
        let ([x0, y0], [x1, y1]) = (<[f32; 2]>::from(outline[i]), <[f32; 2]>::from(outline[(i + 1) % 5]));
        beam(&mut m.stone, c + side * x0 + Y * y0, c + side * x1 + Y * y1, 0.26, stone)?;
    }
    beam(&mut m.bronze, c + Y * h, c - Y * h, 0.07, dimmed(rusty(), 0.6))?;
    for y in [0.55, 0., -0.45] {
        beam(&mut m.bronze, c + side * w * 0.96 + Y * y, c - side * w * 0.96 + Y * y, 0.055, dimmed(rusty(), 0.6))?;
    }
    // Its sill, over it.
    block(&mut m.stone, c + Y * (h + 0.22), [side, Y, out], Vec3::new(w + 0.28, 0.12, 0.26), stone, SPLIT, rng)
}

/// The mouldings round a tower, and the paved top it was never meant to have.
fn crown(k: &mut Works, t: &Tower) -> EngineResult<()> {
    let room = k.room(DROP)?;
    let mut m = Casting::default();
    let r = t.r + FACING_M;
    for (y, deep) in [(FOOT_M, 1.15), (LEVELS[1] - 2.6, 0.75), (HEAD_M - 0.2, 1.25)] {
        let n = (TAU * r / 1.7).round() as i32;
        for j in 0..n {
            let a = TAU * j as f32 / n as f32;
            if way_through(&room, t, dir(a), y, 0.9) {
                continue;
            }
            // Upside down: the mouldings step out as they go down.
            for (step, h) in [(0.35, 0.42), (0.7, 0.05), (1., -0.32)] {
                let c = Vec3::new(t.at.x, y + h, t.at.z) + dir(a) * (r + deep * step * 0.5);
                let half = Vec3::new(TAU * (r + deep * step) / n as f32 * 0.5 - 0.01, 0.19 - uneven(j, n), 0.3 + deep * step * 0.5);
                block(&mut m.stone, c, axes(a.to_degrees()), half, dimmed(marble(), k.rng.range([0.74, 1.])), SPLIT, &mut k.rng)?;
            }
        }
    }
    // Iron bands hold the stones together.
    for y in [LEVELS[0] - 3., LEVELS[1] + 7.6] {
        let profile = [(-0.2, r + 0.3, 0.), (-0.2, r + 0.56, 0.), (0.2, r + 0.56, 0.), (0.2, r + 0.3, 0.)];
        lathe(&mut m.bronze, Vec3::new(t.at.x, y, t.at.z), [Y, X], &profile, 56, |_| dimmed(rusty(), 0.85))?;
    }
    k.lay_round(m, t.place())
}

/// The slate roof of a tower, which hangs under it with its point to the water.
fn spire(k: &mut Works, t: &Tower) -> EngineResult<()> {
    let mut m = Casting::default();
    let top = Vec3::new(t.at.x, FOOT_M - 0.35, t.at.z);
    let (wide, long) = (t.r + 0.9, t.r * 0.62 + 1.6);
    let rows = 13;
    let mut slates = Mesh::new();
    // A dark body, and rows of slates that lap over each other the wrong way for rain.
    let radius = |f: f32| wide * (1. - f).max(0.).powf(1.35) + 0.12;
    let mut body = vec![(-2., 0.01, 0.), (-2., t.r * 0.8, 0.), (0., t.r * 0.8, 0.)]; // let into the core over it
    body.extend((0..=10).map(|i| i as f32 / 10.).map(|f| (f * long, (radius(f) - 0.16).max(0.02), 0.)));
    lathe(&mut m.bronze, top, [-Y, X], &body, 32, |_| rgb(38, 40, 46))?;
    for i in 0..rows {
        let f = (i as f32 + 0.5) / rows as f32;
        let r = radius(f);
        let n = (TAU * r / 0.95).round().max(6.) as i32;
        let next = radius(f + 1. / rows as f32);
        let lean = (r - next).atan2(long / rows as f32);
        for j in 0..n {
            if k.rng.f32() < 0.05 {
                continue;
            }
            let a = TAU * (j as f32 + if i % 2 == 0 { 0. } else { 0.5 }) / n as f32;
            let out = dir(a);
            let down = (-Y * lean.cos() - out * lean.sin()).normalize();
            let face = down.cross(out.cross(Y)).normalize();
            let face = if face.dot(out) < 0. { -face } else { face };
            let side = down.cross(face);
            let c = top - Y * (f * long) + out * r + face * 0.02;
            let half = Vec3::new(TAU * r / n as f32 * 0.5 - 0.012, long / rows as f32 * 0.62 / lean.cos().max(0.35), 0.045);
            let tilt = down * 0.995 + face * 0.1;
            let tilt = tilt.normalize();
            let color = slate(&mut k.rng);
            block(&mut slates, c, [side, tilt, side.cross(tilt)], half, color, SPLIT, &mut k.rng)?;
        }
    }
    let tip = top - Y * long;
    beam(&mut m.bronze, tip + Y * 0.8, tip - Y * 0.9, 0.16, rusty())?;
    boss(&mut m.bronze, tip - Y * 0.35, 0.26, dimmed(gold(), 0.7))?;
    for i in 0..5 {
        let f = i as f32 / 5.;
        let r = radius(f + 0.1) * 0.7;
        m.stops.push((top - Y * (f + 0.1) * long, Vec3::new(r, long * 0.1, r)));
    }
    let mut slates = made_round(&slates, t.place())?;
    stone_of("drowned_slate", 2.4, &mut slates)?;
    slates.set_surface_material(SurfaceMaterial { roughness: 0.62, ..Default::default() });
    k.show(slates, vec![Place::new(t.place().x, t.place().y, t.place().z)]);
    k.lay_round(m, t.place())
}

/// What carries the towers: chains as thick as a man, from rings in their tops into the rock.
fn great_chains(k: &mut Works, t: &Tower) -> EngineResult<()> {
    let mut m = Casting::default();
    for i in 0..t.chains {
        let a = TAU * (i as f32 + 0.5) / t.chains as f32;
        let foot = Vec3::new(t.at.x, HEAD_M + 0.2, t.at.z) + dir(a) * (t.r - 2.2);
        let top = rock_over(k.w, foot + Y * 1.2)?.ok_or_else(|| bad("a great chain in the rock"))? + Y * 0.8;
        // They lean a little together, as the weight has drawn them.
        chain(&mut m.bronze, foot, top - dir(a) * 0.4, 1.05, &mut k.rng)?;
        lathe(&mut m.bronze, foot - Y * 0.3, [Y, X], &[(0., 1.1, 0.), (0.4, 1.0, 0.), (0.55, 0.7, 0.), (0.56, 0.01, 0.)], 14, |_| dimmed(rusty(), 0.8))?;
    }
    k.lay_round(m, t.place())
}

/// An iron pin as long as a man: its shaft, its head and its point.
fn pin(m: &mut Mesh, foot: Vec3, way: Vec3, long: f32, color: Color) -> EngineResult<()> {
    let side = way.any_orthonormal_vector();
    let profile = [(0., 0.02, 0.), (0.25, 0.13, 0.), (long - 0.36, 0.15, 0.), (long - 0.35, 0.3, 0.), (long - 0.06, 0.32, 0.), (long, 0.24, 0.), (long + 0.01, 0.01, 0.)];
    lathe(m, foot, [way, side], &profile, 10, |_| color)
}

/// Light without a fire, from the glow-worms on the wet roof: blue, faint and from high up, so that
/// one sees the rock and the lake behind the towers.
fn cold_light(k: &mut Works) -> EngineResult<()> {
    let room = k.room(DROP)?;
    let blue = rgb(104, 152, 214);
    for (x, z) in [(0.05, -0.72), (0.62, -0.2), (-0.1, 0.02), (-0.72, 0.1), (0.1, 0.74), (-0.5, 0.62)] {
        let over = room.mid + Vec3::new(x * room.size.x, 0., z * room.size.z);
        k.light(Lamp::point(over.with_y(HEAD_M + 4.), blue, 60., 46.));
        // (Over the mist: a light in it shows as a ball.)
        k.light(Lamp::point(over.with_y(-125.), blue, 26., 30.));
    }
    Ok(())
}

/// A floor of marble flags in two tones, worn, cracked, and some gone.
fn paving(k: &mut Works, id: &str) -> EngineResult<()> {
    const FLAG_M: f32 = 1.3;
    let room = k.room(id)?;
    let mut flags = Mesh::new();
    let n = [room.size.x, room.size.z].map(|s| (s / FLAG_M).ceil() as i32);
    for (i, j) in (-n[0]..=n[0]).flat_map(|i| (-n[1]..=n[1]).map(move |j| (i, j))) {
        let p = Vec3::new(i as f32, 0., j as f32) * FLAG_M;
        let feet = [[0., 0.], [-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]].map(|[x, z]| room.floor(p + Vec3::new(x, 0., z) * FLAG_M));
        let [Some(c), ..] = feet else { continue };
        // Only where the floor is level: a way that climbs out of the room keeps its rock.
        let level = feet.iter().flatten().all(|f| (f.y - c.y).abs() < 0.12);
        if !level || room.air(c + Y * 0.8) < 0. || k.rng.f32() < 0.05 {
            continue;
        }
        let tint = if (i + j).rem_euclid(2) == 0 { marble() } else { rgb(138, 146, 158) };
        let top = feet.iter().flatten().fold(c.y, |a, f| a.max(f.y)) + k.rng.range([0.015, 0.045]);
        let turn = k.rng.range([-0.8, 0.8]);
        let half = Vec3::new(FLAG_M * 0.5 - 0.012, 0.09, FLAG_M * 0.5 - 0.012);
        block(&mut flags, c.with_y(top - 0.09), axes(turn), half, dimmed(tint, k.rng.range([0.6, 0.92])), SAWN, &mut k.rng)?;
    }
    stone_of(STONE.0, 1.9, &mut flags)?;
    k.show(flags, vec![room.place()]);
    Ok(())
}

/// The chain court: the ends of four great chains come through its roof and are pinned into the
/// floor. The pins that the Warden has drawn already lie in a heap.
fn pins(k: &mut Works) -> EngineResult<()> {
    let room = k.room("chain_court")?;
    let mut m = Casting::default();
    let half = room.size.x;
    for (x, z) in [(-0.62, -0.5), (0.62, -0.5), (-0.62, 0.6), (0.62, 0.6)] {
        let p = Vec3::new(x * half, 0., z * half);
        let foot = room.floor(p).ok_or_else(|| bad("no floor under a great chain"))?;
        let top = room.wall(foot + Y * 1.5, Y, 12.).ok_or_else(|| bad("no roof over a great chain"))?;
        let base = foot - Y * 0.1;
        for (r, h, y) in [(0.92, 0.22, 0.12), (0.7, 0.2, 0.5)] {
            block(&mut m.stone, base + Y * y, axes(k.rng.range([-4., 4.])), Vec3::new(r, h, r), dimmed(marble(), k.rng.range([0.7, 0.95])), SPLIT, &mut k.rng)?;
        }
        for s in BOTH {
            beam(&mut m.bronze, base + X * s * 0.42 + Y * 0.6, base + X * s * 0.42 + Y * 1.35, 0.2, rusty())?;
        }
        pin(&mut m.bronze, base + Y * 1.12 - X * 0.95, X, 1.75, dimmed(rusty(), 1.15))?;
        chain(&mut m.bronze, base + Y * 1.0, top + Y * 0.5, 0.62, &mut k.rng)?;
        let hung = base + Y * 3.1 - X * x.signum() * 0.62;
        beam(&mut m.bronze, hung + Y * 0.42, hung + Y * 0.42 + X * x.signum() * 0.62, 0.07, rusty())?;
        lantern(&mut m, hung)?;
        m.lamps.push((hung - X * x.signum() * 0.4, candle(), 13., 12.));
        m.stops.push((base + Y * 0.9, Vec3::new(0.85, 0.9, 0.85)));
    }
    // Eleven drawn.
    let heap = Vec3::new(-0.04 * half, 0., 0.86 * half);
    let floor = room.floor(heap).ok_or_else(|| bad("no floor under the drawn pins"))?;
    for i in 0..11 {
        let (layer, n) = if i < 5 { (0, i as f32 - 2.) } else if i < 9 { (1, i as f32 - 6.5) } else { (2, i as f32 - 9.5) };
        let turn = k.rng.range([-0.09, 0.09]);
        let way = Vec3::new(1., 0., turn).normalize();
        let c = floor + Vec3::new(k.rng.range([-0.12, 0.12]), 0.17 + 0.29 * layer as f32, n * 0.36 - 0.2);
        pin(&mut m.bronze, c - way * 1.05, way, 2.1, dimmed(rusty(), k.rng.range([0.7, 1.2])))?;
    }
    m.stops.push((floor + Y * 0.42 - Z * 0.2, Vec3::new(1.15, 0.45, 0.95)));
    k.lay(m, vec![room.place()])
}

/// How the Lodger lives: a stone bed made with stone sheets, a table for one and a row of hooks.
fn lodgings(k: &mut Works) -> EngineResult<()> {
    let room = k.room("lodgings")?;
    let mut m = Casting::default();
    let at = |x: f32, z: f32| room.floor(Vec3::new(x, 0., z)).ok_or_else(|| bad(format!("no floor in the lodgings at {x}, {z}")));
    let bed = at(-2.6, -4.6)?;
    let mut lay = |m: &mut Casting, c: Vec3, h: Vec3, shade: f32| block(&mut m.stone, bed + c, axes(0.), h, dimmed(marble(), shade), SPLIT, &mut k.rng);
    lay(&mut m, Y * 0.3, Vec3::new(1.5, 0.32, 0.78), 0.74)?;
    lay(&mut m, Y * 0.7, Vec3::new(1.42, 0.1, 0.7), 1.)?;
    lay(&mut m, Vec3::new(-1.1, 0.88, 0.), Vec3::new(0.26, 0.1, 0.5), 1.05)?;
    lay(&mut m, Vec3::new(-1.62, 0.7, 0.), Vec3::new(0.14, 0.75, 0.84), 0.82)?;
    m.stops.push((bed + Y * 0.45, Vec3::new(1.6, 0.5, 0.8)));
    let table = at(2.7, -4.2)?;
    block(&mut m.stone, table + Y * 0.36, axes(8.), Vec3::new(0.3, 0.4, 0.3), dimmed(marble(), 0.75), SPLIT, &mut k.rng)?;
    block(&mut m.stone, table + Y * 0.84, axes(8.), Vec3::new(0.72, 0.09, 0.6), dimmed(marble(), 0.95), SPLIT, &mut k.rng)?;
    m.stops.push((table + Y * 0.45, Vec3::new(0.72, 0.5, 0.6)));
    jar(&mut m.stone, table + Vec3::new(0.25, 0.92, 0.1), 0.4, false, rgb(168, 122, 92))?;
    k.lay(m, vec![room.place()])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever finds no rock to hang from stops the whole place from loading.
    #[test]
    #[ignore = "slow: cuts every stone of three towers and nine walks"]
    fn the_towers_can_be_built() {
        let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "underways").unwrap();
        let (mut batches, mut lamps, mut solids) = Default::default();
        furnish(&mut Works::new(&w, "rubble", 3., &mut batches, &mut lamps, &mut solids)).unwrap();
        let walks: Vec<_> = w.file().crossings.iter().filter(|c| c.kind == solvane_areas::dungeon::SpanKind::Hung).collect();
        for span in &walks {
            walk(&w, span, &mut batches, &mut lamps, &mut solids).unwrap();
        }
        assert_eq!(walks.len(), 9);
        let triangles: usize = batches.iter().map(|b| b.0.triangle_count()).sum();
        println!("{} lamps, {} solids, {triangles} triangles", lamps.len(), solids.len());
        assert!(!lamps.is_empty() && triangles < 900_000);
    }
}
