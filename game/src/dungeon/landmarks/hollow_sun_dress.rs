//! What the lower Hollow Sun is full of: the clock's weights on their chains, pipes that sweat,
//! wheels half sunk in the walls, and the books of a year that never ended.
use super::forms::{dimmed, hoop};
use super::hewn::{axes, block, SAWN};
use super::hollow_sun::{brass, gold, old_oak, pale_stone, polished_at};
use super::hollow_sun_low::{gear, white};
use super::room::Room;
use super::works::{drift, roof_over, Foot, Works};
use super::*;

/// How many of each stand in a room.
struct Full {
    room: &'static str,
    weights: usize,
    pipes: usize,
    gears: usize,
    cases: usize,
}

const fn full(room: &'static str, [weights, pipes, gears, cases]: [usize; 4]) -> Full {
    Full { room, weights, pipes, gears, cases }
}

const ROOMS: [Full; 19] = [
    full("night_lamp", [0, 0, 0, 2]),
    full("true_chart", [0, 0, 0, 3]),
    full("water_clock", [9, 5, 0, 0]),
    full("brass_wheel", [5, 3, 1, 0]),
    full("cistern", [3, 4, 0, 0]),
    full("sluice", [0, 3, 0, 0]),
    full("toll", [4, 3, 0, 0]),
    full("chart_room", [0, 0, 0, 6]),
    full("scriptorium", [0, 0, 0, 14]),
    full("binder", [0, 0, 0, 4]),
    full("index", [0, 0, 0, 5]),
    full("ink_vault", [0, 0, 0, 7]),
    full("last_light", [0, 0, 0, 5]),
    full("umbra", [3, 0, 4, 0]),
    full("nightfall", [2, 0, 3, 0]),
    full("equinox", [4, 0, 4, 0]),
    full("corona", [0, 0, 4, 0]),
    full("windlass", [0, 0, 2, 0]),
    full("black_sun", [6, 0, 6, 0]),
];

/// `taken`: where something large stands already, in the metres of the room named.
pub(super) fn prepare(k: &mut Works, taken: &[(&str, Vec3)]) -> EngineResult<()> {
    let mut stacks: [Vec<Place>; 3] = Default::default();
    let mut trains: [Vec<Place>; 2] = Default::default();
    for full in &ROOMS {
        let room = k.room(full.room)?;
        weights(k, &room, full.weights)?;
        let mut held: Vec<Vec3> = taken.iter().filter(|(id, _)| *id == full.room).map(|(_, p)| *p).collect();
        for foot in spots(k, &room, 0.55, 3.9, 6.5, full.gears, &mut held) {
            let n = trains[0].len() + trains[1].len();
            trains[n % 2].push(foot.place(&room));
        }
        for foot in spots(k, &room, 0.3, 1.2, 2.6, full.cases, &mut held) {
            let n: usize = stacks.iter().map(Vec::len).sum();
            stacks[n % 3].push(foot.place(&room));
        }
        let feet = spots(k, &room, 0.34, 0.5, 2.6, full.pipes, &mut held);
        pipes(k, &room, &feet)?;
        if full.cases > 0 {
            pages(k, &room, &held)?;
        }
    }
    for places in stacks {
        let m = bookcase(k)?;
        k.lay(m, places)?;
    }
    for (i, places) in trains.into_iter().enumerate() {
        gear_train(k, i, places)?;
    }
    Ok(())
}

/// Up to `n` spots at the walls where something `half` to each side has room, `apart` from all in `held`.
fn spots(k: &Works, room: &Room, inset: f32, half: f32, apart: f32, n: usize, held: &mut Vec<Vec3>) -> Vec<Foot> {
    if n == 0 {
        return vec![];
    }
    let mut out = vec![];
    // Every fifth of the looks round the room first, so that few of them do not stand side by side.
    let looks = k.feet_in(room, 60, inset, half + 1.6);
    for start in 0..5 {
        for foot in looks.iter().skip(start * 2 % 5).step_by(5) {
            let side = foot.out.cross(Y);
            let clear = [-1., -0.5, 0.5, 1.].iter().all(|s| {
                let p = foot.at + side * (half * s) + Y * 1.4;
                room.air(p + foot.out * 0.3) > 0.05 && room.air(p - foot.out * (inset + 0.7)) < 0.3
            });
            if out.len() < n && clear && held.iter().all(|p| flat::dist(*p, foot.at) > apart) {
                held.push(foot.at);
                out.push(*foot);
            }
        }
    }
    out
}

/// The clock's weights: dressed stones in an iron strap, that hang from the roof at all heights.
fn weights(k: &mut Works, room: &Room, n: usize) -> EngineResult<()> {
    let mut m = Casting::default();
    let mut hung = vec![];
    for _ in 0..n * 12 {
        let p = Vec3::new(k.rng.range([-0.75, 0.75]) * room.size.x, 0., k.rng.range([-0.75, 0.75]) * room.size.z);
        let roof = roof_over(room, p.x, p.z);
        if hung.len() >= n || roof < 8. || room.air(p + Y * 3.6) < 1.2 || hung.iter().any(|q: &Vec3| flat::dist(*q, p) < 5.) {
            continue;
        }
        hung.push(p);
        let c = p + Y * k.rng.range([4.2, (roof * 0.55).max(4.6)]);
        let half = Vec3::new(0.34, 0.5, 0.34) * k.rng.range([0.8, 1.3]);
        let turn = axes(k.rng.range([0., 90.]));
        block(&mut m.stone, c, turn, half, pale_stone()[hung.len() % 3], SAWN, &mut k.rng)?;
        for y in [-0.55, 0.45] {
            let r = half + Vec3::new(0.025, 0., 0.025);
            add_turned_box(&mut m.bronze, c + Y * (half.y * y), turn, r.with_y(0.045), iron())?;
        }
        let eye = c + Y * (half.y + 0.14);
        hoop(&mut m.bronze, eye, X, Y, 0.14, 0.05, iron())?;
        links(&mut m.bronze, eye + Y * 0.1, eye.with_y(roof + 0.2))?;
    }
    k.lay(m, vec![room.place()])
}

/// A plain chain, straight up.
fn links(m: &mut Mesh, a: Vec3, b: Vec3) -> EngineResult<()> {
    let n = (a.distance(b) / 0.2).ceil().max(1.) as usize;
    for i in 0..n {
        let c = a.lerp(b, (i as f32 + 0.5) / n as f32);
        let wide = if i % 2 == 0 { Vec3::new(0.055, 0.125, 0.018) } else { Vec3::new(0.018, 0.125, 0.055) };
        add_turned_box(m, c, axes(0.), wide, dimmed(iron(), 0.85 + 0.1 * (i % 3) as f32))?;
    }
    Ok(())
}

/// Pipes that stand at the walls and go up into the roof, with a hand wheel on every other one.
fn pipes(k: &mut Works, room: &Room, feet: &[Foot]) -> EngineResult<()> {
    let mut m = Casting::default();
    for (i, foot) in feet.iter().enumerate() {
        let side = foot.out.cross(Y);
        for (s, r) in [(-0.27, 0.13), (0.2, 0.19)] {
            let p = foot.at + side * s;
            let Some(top) = room.wall(p + Y * 0.6, Y, 26.) else { continue };
            let tint = dimmed(brass(), 0.42 + 0.1 * (i % 3) as f32);
            turned(&mut m.bronze, p.with_y(-0.3), [(0., r, 0.), (top.y + 0.6, r, 0.)], 14, tint)?;
            let mut y = 0.5 + 0.4 * r;
            while y < top.y {
                turned(&mut m.bronze, p.with_y(y), [(0., r * 0.9, 0.), (0., r * 1.35, 0.), (0.09, r * 1.35, 0.), (0.09, r * 0.9, 0.)], 14, dimmed(tint, 0.8))?;
                y += 2.3;
            }
        }
        if i % 2 == 0 {
            let c = foot.at + side * 0.2 + foot.out * 0.42 + Y * 1.35;
            beam(&mut m.bronze, c - foot.out * 0.42, c, 0.07, dimmed(brass(), 0.5))?;
            hoop(&mut m.bronze, c, side, Y, 0.24, 0.045, rgb(150, 54, 36))?;
            for d in [side, Y] {
                beam(&mut m.bronze, c - d * 0.23, c + d * 0.23, 0.035, rgb(140, 50, 34))?;
            }
        }
        m.turned.push((Place::new(foot.at.x, 1.2, foot.at.z).with_yaw_deg(flat::yaw_of(foot.out)), Vec3::new(0.45, 1.3, 0.26)));
    }
    k.lay(m, vec![room.place()])
}

/// Two wheels that bite into each other, the great one half sunk in the floor, their axles in the wall
/// at their back. In the metres of a [`Foot::place`].
fn gear_train(k: &mut Works, kind: usize, places: Vec<Place>) -> EngineResult<()> {
    let mut m = Casting::default();
    let mut shining = Mesh::new();
    let s = if kind == 0 { 1. } else { -1. };
    let great = Vec3::new(-1.2 * s, 1.75, 0.);
    let turn = 34f32.to_radians();
    let (r, small) = (2.7, 1.25);
    let other = great + Vec3::new(s * turn.cos(), turn.sin(), 0.) * (r + small) * 1.05;
    gear(&mut m.bronze, great, [X, Y], r, 34, dimmed(gold(), 0.55))?;
    gear(&mut shining, other, [X, Y], small, 15, gold())?;
    for (c, w) in [(great, 0.26), (other, 0.14)] {
        beam(&mut m.bronze, c - Z * 1.5, c + Z * 0.5, w, dimmed(brass(), 0.4))?;
        turned(&mut m.bronze, c.with_z(0.), [(-w, 0.01, 0.), (-w, w, 0.), (w, w, 0.), (w, 0.01, 0.)], 10, dimmed(brass(), 0.45))?;
    }
    // The slot it runs in.
    for z in BOTH {
        block(&mut m.stone, Vec3::new(great.x, 0.05, z * 0.42), axes(0.), Vec3::new(2.3, 0.17, 0.13), pale_stone()[1], SAWN, &mut k.rng)?;
    }
    m.stops.push((great, Vec3::new(2.5, 2.4, 0.35)));
    m.stops.push((other, Vec3::new(1.15, 1.15, 0.3)));
    // Oil burns in a dish over the axle, for whoever greases it.
    m.lamps.push((great + Vec3::new(s * 1.6, 0.9, 1.9), super::hollow_sun::amber(), 3., 8.));
    polished_at(k, shining, places.clone())?;
    k.lay(m, places)
}

/// A case of five shelves, most of its books still in it. In the metres of a [`Foot::place`].
fn bookcase(k: &mut Works) -> EngineResult<Casting> {
    const HALF: f32 = 1.05;
    const HIGH: f32 = 3.05;
    let mut m = Casting::default();
    let level = axes(0.);
    let oak = |by: f32| dimmed(old_oak(), by);
    for s in BOTH {
        add_turned_box(&mut m.enamel, Vec3::new(s * HALF, HIGH * 0.5 - 0.2, 0.), level, Vec3::new(0.05, HIGH * 0.5 + 0.2, 0.21), oak(0.7))?;
    }
    add_turned_box(&mut m.enamel, Vec3::new(0., HIGH * 0.5, -0.185), level, Vec3::new(HALF - 0.05, HIGH * 0.5, 0.02), oak(0.45))?;
    add_turned_box(&mut m.enamel, Vec3::new(0., HIGH + 0.05, 0.015), level, Vec3::new(HALF + 0.12, 0.05, 0.25), oak(0.8))?;
    let leather = [rgb(112, 58, 38), rgb(70, 62, 52), rgb(128, 96, 56), rgb(58, 70, 82), rgb(92, 40, 36), rgb(146, 122, 84)];
    for shelf in 0..5 {
        let y = 0.12 + 0.6 * shelf as f32;
        add_turned_box(&mut m.enamel, Vec3::new(0., y, 0.005), level, Vec3::new(HALF - 0.05, 0.025, 0.2), oak(0.75 + 0.05 * (shelf % 2) as f32))?;
        let mut x = -HALF + 0.09;
        while x < HALF - 0.14 {
            if k.rng.chance(0.09) {
                x += k.rng.range([0.1, 0.4]);
                continue;
            }
            let wide = k.rng.range([0.022, 0.05]);
            let tall = k.rng.range([0.15, 0.235]);
            let c = Vec3::new(x + wide, y + 0.026 + tall, 0.02 + k.rng.range([-0.02, 0.03]));
            let tint = dimmed(leather[k.rng.count([0, 5]) as usize], k.rng.range([0.55, 1.]));
            add_turned_box(&mut m.cloth, c, level, Vec3::new(wide, tall, 0.13), tint)?;
            x += wide * 2. + 0.006;
        }
    }
    m.stops.push((Y * (HIGH * 0.5), Vec3::new(HALF + 0.05, HIGH * 0.5, 0.22)));
    Ok(m)
}

/// What was torn out of the books, before the cases it fell from.
fn pages(k: &mut Works, room: &Room, cases: &[Vec3]) -> EngineResult<()> {
    let mut m = Casting::default();
    let paper = rgb(214, 194, 150);
    for at in cases.iter().step_by(2) {
        let inward = (Vec3::ZERO - *at).with_y(0.).normalize_or(X);
        let Some(p) = room.floor((*at + inward * 1.1).with_y(0.)) else { continue };
        drift(&mut m.cloth, p, [0.95, 0.6], 0.16, at.x.to_bits() as u64, [dimmed(paper, 0.55), dimmed(paper, 0.85)])?;
        for _ in 0..14 {
            let q = p + X * k.rng.range([-1.7, 1.7]) + Z * k.rng.range([-1.7, 1.7]);
            let Some(q) = room.floor(q.with_y(0.)) else { continue };
            let turn = axes(k.rng.range([0., 180.]));
            add_turned_box(&mut m.cloth, q + Y * 0.012, turn, Vec3::new(0.1, 0.006, 0.14), dimmed(paper, k.rng.range([0.6, 1.])))?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// White light on its way through the dust, from each of `line` to the next.
pub(super) fn beams_between(k: &mut Works, room: &Room, line: &[Vec3]) -> EngineResult<()> {
    let mut m = Mesh::new();
    for ends in line.windows(2) {
        let [a, b] = [ends[0], ends[1]];
        let along = (b - a).normalize();
        let one = along.cross(Y).normalize();
        let two = along.cross(one);
        for i in 0..3 {
            let t = PI * i as f32 / 3.;
            let side = (one * t.cos() + two * t.sin()) * 0.24;
            let mut ids = vec![];
            for (p, y) in [(a, 0.), (b, 0.62)] {
                for (s, x) in [(-1., 0.), (1., 1.)] {
                    let id = m.add_point(p + side * s)?;
                    m.set_point_uv(id, [x, y])?;
                    m.set_point_color(id, dimmed(white(), 0.62))?;
                    ids.push(id);
                }
            }
            m.add_quad(ids[0], ids[1], ids[3], ids[2])?;
            m.add_quad(ids[2], ids[3], ids[1], ids[0])?;
        }
    }
    if m.face_count() > 0 {
        k.art.live.push(super::briar::beams(m, room.place()));
    }
    Ok(())
}
