//! Weir-Sluice Cistern: an old waterworks that gnolls take apart for its stone.
//! Boards for the haul from the hall up to daylight, piers on props, stacks with
//! a tally, the gang's fire of doors, the dry canal under its shut gate, and the
//! bronze rider who shows how far the gate stands open.
use super::forms::{boss, dimmed};
use super::hewn::{axes, block, SAWN, SPLIT};
use super::room::Room;
use super::works::{arch, foot_along, rope, roof_over, standing_wood, Onto, Stream, Works};
use super::*;

/// How far out of the hall's middle its piers stand (their own middles, m).
const PIER_M: f32 = 5.4;
/// How far up the canal's walls the river used to stand (m).
const RIVER_M: f32 = 3.7;

fn amber() -> [Color; 2] {
    [rgb(216, 176, 118), rgb(192, 152, 98)]
}
/// Stone that was inside a wall until yesterday.
fn fresh() -> Color {
    rgb(238, 212, 160)
}
fn timber() -> Color {
    rgb(140, 106, 72)
}
fn rust() -> Color {
    rgb(108, 78, 58)
}
fn green() -> Color {
    rgb(104, 138, 112)
}
fn weed() -> Color {
    rgb(74, 92, 48)
}
fn fire() -> Color {
    rgb(255, 156, 72)
}
fn lamp() -> Color {
    rgb(255, 196, 118)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    mouth(&mut k)?;
    haul_way(&mut k)?;
    landing(&mut k)?;
    hall(&mut k)?;
    home(&mut k)?;
    canal(&mut k)?;
    vault(&mut k)?;
    stash(&mut k)?;
    rider(&mut k)?;
    Ok(k.art)
}

/// An arch, one pier of which has already gone up the hill.
fn mouth(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = k.w.mouths().map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw())).collect();
    let (mut m, mut posts) = (Casting::default(), Mesh::new());
    let mut pier = Mesh::new();
    for i in 0..4 {
        block(&mut pier, Vec3::new(3.9, 0.36 + 0.74 * i as f32, 3.2), axes(0.), Vec3::new(0.6, 0.365, 0.62), amber()[i % 2], SPLIT, &mut k.rng)?;
    }
    m.solid(&pier);
    m.stone.append_translated(&pier, Vec3::ZERO)?;
    block(&mut m.stone, Vec3::new(-3.9, 0.36, 3.2), axes(4.), Vec3::new(0.6, 0.365, 0.62), amber()[1], SPLIT, &mut k.rng)?;
    arch(&mut m.stone, Vec3::new(0., 2.95, 3.2), X, [3.85, 2.7], [0.8, 1.1], amber(), &mut k.rng)?;
    for (x, z) in [(-4.25, 2.8), (-3.55, 3.6)] {
        beam(&mut posts, Vec3::new(x, 0.68, z), Vec3::new(-3.9, 3.0, 3.2), 0.26, timber())?;
    }
    beam(&mut m.enamel, Vec3::new(-4.7, 3.0, 3.2), Vec3::new(-3.1, 3.0, 3.2), 0.24, dimmed(timber(), 0.8))?;
    m.stops.push((Vec3::new(-3.9, 1.5, 3.2), Vec3::new(0.6, 1.5, 0.6)));
    standing_wood(&mut posts)?;
    k.show(posts, places.clone());
    k.lay(m, places)
}

/// Cleats across the whole way that a stone takes: from the hall's middle over the
/// landing up to the daylight, polished where the feet go.
fn haul_way(k: &mut Works) -> EngineResult<()> {
    let mut m = Casting::default();
    for id in ["mouth", "link_1"] {
        let w = k.w;
        let piece = w.file().pieces.iter().find(|p| p.id == id).ok_or_else(|| bad("the haul has no way"))?;
        let PieceKind::Tunnel { points, .. } = &piece.kind else { return Err(bad("the haul's way is no passage")) };
        for ends in points.windows(2) {
            let [a, b] = [ends[0], ends[1]].map(Vec3::from_array);
            let flat = (b - a).with_y(0.);
            if flat.length() < 0.5 {
                continue;
            }
            let (dir, n) = (flat.normalize(), (flat.length() / 0.85).round().max(1.) as usize);
            let side = Y.cross(dir);
            for i in 0..n {
                let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
                let at = |s: f32| {
                    let q = p + side * s;
                    w.drawn_floor(q.x, q.y + 0.6, q.z).filter(|y| (y - p.y).abs() < 0.7).map(|y| q.with_y(y))
                };
                let (Some(l), Some(r), true) = (at(-1.15), at(1.15), k.rng.f32() > 0.08) else { continue };
                let x = (r - l).normalize();
                let along = (b - a).normalize();
                let up = along.cross(x).normalize() * if along.cross(x).y < 0. { -1. } else { 1. };
                let z = x.cross(up);
                let half = Vec3::new(k.rng.range([1.05, 1.32]), 0.045, k.rng.range([0.1, 0.15]));
                add_turned_box(&mut m.enamel, (l + r) * 0.5 + up * 0.035, [x, up, z], half, dimmed(timber(), k.rng.range([0.7, 1.1])))?;
            }
        }
    }
    let middle = k.room("room_0")?.mid;
    k.lay_round(m, middle)
}

/// Cut stones laid up `n` long, `high` high and two deep, the top row not full.
/// `at` is the middle of the foot, `yaw_deg` the way the long side looks.
fn stack(m: &mut Casting, room: &Room, at: Vec3, yaw_deg: f32, [n, high]: [usize; 2], k: &mut Works) -> EngineResult<()> {
    let [x, _, z] = axes(yaw_deg);
    let foot = room.floor(at).ok_or_else(|| bad(format!("a stack has no floor at {at}")))?;
    let (long, tall, deep) = (0.82, 0.46, 0.56);
    for row in 0..high {
        for i in 0..n {
            for d in BOTH {
                if row + 1 == high && k.rng.f32() < 0.45 {
                    continue;
                }
                let shift = (i as f32 - (n as f32 - 1.) * 0.5) * long + if row % 2 == 0 { 0. } else { 0.14 };
                let c = foot + x * (shift + k.rng.range([-0.02, 0.02])) + z * d * deep * 0.52 + Y * (tall * (row as f32 + 0.5) - 0.02);
                let half = Vec3::new(long * 0.485, tall * 0.485, deep * 0.5);
                let tint = dimmed(if k.rng.f32() < 0.3 { fresh() } else { amber()[(i + row) % 2] }, k.rng.range([0.88, 1.04]));
                block(&mut m.stone, c, axes(yaw_deg + k.rng.range([-2.5, 2.5])), half, tint, SAWN, &mut k.rng)?;
                if d > 0. && k.rng.f32() < 0.6 {
                    tally(&mut m.lens, c + z * (half.z + 0.012), x, 0.05 + 0.03 * k.rng.f32())?;
                }
            }
        }
    }
    let half = Vec3::new(long * n as f32 * 0.5 + 0.08, tall * high as f32 * 0.5, deep * 1.05);
    let mut stop = Place::new(foot.x, foot.y + half.y, foot.z).with_yaw_deg(yaw_deg);
    stop.scale = 1.;
    m.turned.push((stop, half));
    Ok(())
}

/// Four strokes and one across, in chalk.
fn tally(m: &mut Mesh, c: Vec3, x: Vec3, h: f32) -> EngineResult<()> {
    let chalk = rgb(236, 232, 220);
    for i in 0..4 {
        let p = c + x * (i as f32 - 1.5) * 0.05;
        beam(m, p - Y * h, p + Y * h, 0.014, chalk)?;
    }
    beam(m, c - x * 0.12 - Y * h * 0.5, c + x * 0.12 + Y * h * 0.6, 0.014, chalk)
}

/// Chips and lumps of stone lying where they fell, away from the ways.
fn chips(m: &mut Casting, room: &Room, at: Vec3, reach: f32, n: usize, k: &mut Works) -> EngineResult<()> {
    for _ in 0..n {
        let (a, r) = (k.rng.range([0., TAU]), reach * k.rng.f32().sqrt());
        let Some(p) = room.floor(at + Vec3::new(a.sin(), 0., a.cos()) * r) else { continue };
        let s = k.rng.range([0.05, 0.2]);
        let half = Vec3::new(s, s * k.rng.range([0.4, 0.8]), s * k.rng.range([0.6, 1.]));
        let tint = dimmed(if k.rng.f32() < 0.6 { fresh() } else { amber()[0] }, k.rng.range([0.85, 1.05]));
        block(&mut m.stone, p + Y * half.y * 0.6, axes(k.rng.range([0., 180.])), half, tint, SPLIT, &mut k.rng)?;
    }
    Ok(())
}

/// A sledge of two runners and slats, with a stone on it if it is `laden`.
fn sledge(m: &mut Casting, at: Vec3, yaw_deg: f32, laden: bool, k: &mut Works) -> EngineResult<()> {
    let [x, _, z] = axes(yaw_deg);
    for s in BOTH {
        let r = at + x * s * 0.46;
        beam(&mut m.enamel, r - z * 1.05 + Y * 0.1, r + z * 0.95 + Y * 0.1, 0.15, timber())?;
        beam(&mut m.enamel, r + z * 0.9 + Y * 0.1, r + z * 1.32 + Y * 0.42, 0.13, timber())?;
    }
    for i in 0..5 {
        let c = at + z * (i as f32 * 0.42 - 0.9) + Y * 0.22;
        beam(&mut m.enamel, c - x * 0.62, c + x * 0.62, 0.1, dimmed(timber(), k.rng.range([0.75, 1.05])))?;
    }
    if laden {
        let c = at + Y * 0.55 - z * 0.1;
        block(&mut m.stone, c, axes(yaw_deg + 3.), Vec3::new(0.5, 0.29, 0.72), fresh(), SAWN, &mut k.rng)?;
        for s in BOTH {
            let p = c + z * s * 0.36;
            for y in BOTH {
                rope(&mut m.cloth, p + x * 0.52 * y + Y * 0.31, p + x * 0.6 * y - Y * 0.34, 0., 0.018)?;
            }
            rope(&mut m.cloth, p - x * 0.52 + Y * 0.31, p + x * 0.52 + Y * 0.31, 0., 0.018)?;
        }
    }
    rope(&mut m.cloth, at + z * 1.3 + x * 0.46 + Y * 0.36, at + z * 2.3 + x * 0.1 + Y * 0.05, 0.12, 0.02)?;
    rope(&mut m.cloth, at + z * 1.3 - x * 0.46 + Y * 0.36, at + z * 2.3 + x * 0.1 + Y * 0.05, 0.12, 0.02)?;
    let mut stop = Place::new(at.x, at.y + 0.42, at.z).with_yaw_deg(yaw_deg);
    stop.scale = 1.;
    m.turned.push((stop, Vec3::new(0.6, 0.42, 1.2)));
    Ok(())
}

/// Three poles, a pulley and a stone on a hook.
fn hoist(m: &mut Casting, posts: &mut Mesh, at: Vec3, high: f32, k: &mut Works) -> EngineResult<()> {
    let top = at + Y * high;
    for i in 0..3 {
        let a = TAU * (i as f32 + 0.2) / 3.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        beam(posts, at + out * 1.35 - Y * 0.05, top - out * 0.16 + Y * 0.3, 0.16, dimmed(timber(), 0.9 + 0.08 * i as f32))?;
        m.stops.push((at + out * 1.2 + Y * 0.7, Vec3::new(0.14, 0.7, 0.14)));
    }
    for i in 0..4 {
        hoop(&mut m.cloth, top + Y * (0.02 + 0.05 * i as f32), X, Z, 0.17, 0.05, rgb(176, 146, 100))?;
    }
    boss(&mut m.bronze, top - Y * 0.28, 0.13, rust())?;
    rope(&mut m.cloth, top - Y * 0.1, at + Y * 1.35, 0., 0.024)?;
    let c = at + Y * 0.72;
    block(&mut m.stone, c, axes(24.), Vec3::new(0.42, 0.27, 0.34), fresh(), SAWN, &mut k.rng)?;
    let [x, _, z] = axes(24.);
    for s in BOTH {
        rope(&mut m.cloth, at + Y * 1.35, c + x * s * 0.44 + Y * 0.2, 0., 0.02)?;
        rope(&mut m.cloth, c + x * s * 0.44 + Y * 0.2, c + x * s * 0.3 - Y * 0.29 + z * 0.1, 0., 0.02)?;
    }
    m.stops.push((c, Vec3::new(0.45, 0.6, 0.4)));
    Ok(())
}

/// Where the stones wait for daylight.
fn landing(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_0")?;
    let (mut m, mut posts) = (Casting::default(), Mesh::new());
    stack(&mut m, &room, Vec3::new(7.3, 0., 5.6), -90., [4, 3], k)?;
    stack(&mut m, &room, Vec3::new(-7.4, 0., -5.4), 90., [4, 3], k)?;
    stack(&mut m, &room, Vec3::new(4.3, 0., 7.3), 178., [2, 2], k)?;
    let at = room.floor(Vec3::new(-6.6, 0., 5.6)).ok_or_else(|| bad("the hoist has no floor"))?;
    hoist(&mut m, &mut posts, at, 4.1, k)?;
    let at = room.floor(Vec3::new(5.2, 0., 1.4)).ok_or_else(|| bad("the sledge has no floor"))?;
    sledge(&mut m, at, 62., false, k)?;
    chips(&mut m, &room, Vec3::new(-5., 0., 4.), 3., 26, k)?;
    chips(&mut m, &room, Vec3::new(5., 0., 4.6), 3., 22, k)?;
    chips(&mut m, &room, Vec3::new(-5., 0., -4.), 2.6, 16, k)?;
    m.lamps.push((Vec3::new(3.6, 3.2, 4.8), lamp(), 7., 11.));
    standing_wood(&mut posts)?;
    k.show(posts, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// Where the piers of an aisle stand along the hall.
fn piers(room: &Room, x: f32) -> Vec<f32> {
    let (mut out, mut from) = (vec![], None);
    for i in 0..=400 {
        let z = (room.size.z - 0.6) * (i as f32 / 200. - 1.);
        match (room.air(Vec3::new(x, 1.4, z)) > 0., from) {
            (false, None) => from = Some(z),
            (true, Some(a)) => {
                out.push((a + z) * 0.5);
                from = None;
            }
            _ => {}
        }
    }
    out
}

/// The hall whose piers are being taken out from under it.
fn hall(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_1")?;
    let (mut m, mut posts) = (Casting::default(), Mesh::new());
    for side in BOTH {
        let x = side * PIER_M;
        for (i, z) in piers(&room, x).into_iter().enumerate() {
            let face = x - side * 1.25;
            if i % 2 == (side > 0.) as usize {
                pier_on_props(&mut m, &mut posts, &room, [x, face, z], side, k)?;
            }
            chips(&mut m, &room, Vec3::new(face - side * 0.6, 0., z), 1.5, 15, k)?;
        }
    }
    // One sees at the far end of the hall what has gone already.
    stack(&mut m, &room, Vec3::new(8.7, 0., 16.4), 90., [4, 3], k)?;
    stack(&mut m, &room, Vec3::new(-8.8, 0., -5.4), -90., [3, 2], k)?;
    stack(&mut m, &room, Vec3::new(8.8, 0., -9.6), 90., [3, 3], k)?;
    let at = room.floor(Vec3::new(-1.0, 0., 16.4)).ok_or_else(|| bad("the hall's sledge has no floor"))?;
    sledge(&mut m, at, 172., true, k)?;
    let at = room.floor(Vec3::new(-7.6, 0., 15.6)).ok_or_else(|| bad("the hall's hoist has no floor"))?;
    hoist(&mut m, &mut posts, at, 4.3, k)?;
    for (x, z, power) in [(-3.4, 9.5, 8.), (3.4, -2., 7.), (-3.2, -13., 6.)] {
        m.lamps.push((Vec3::new(x, 3.4, z), fire(), power, 12.));
    }
    standing_wood(&mut posts)?;
    k.show(posts, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// Raking shores against a pier, a hole where its face was, and an iron wedge or two.
fn pier_on_props(m: &mut Casting, posts: &mut Mesh, room: &Room, [x, face, z]: [f32; 3], side: f32, k: &mut Works) -> EngineResult<()> {
    let foot = |x: f32, z: f32| room.floor(Vec3::new(x, 0., z));
    let high = (roof_over(room, face - side * 0.1, z) - 0.2).min(6.2);
    for s in BOTH {
        let Some(p) = foot(face - side * 0.55, z + s * 0.62) else { continue };
        let head = Vec3::new(face - side * 0.12, high, z + s * 0.5);
        beam(posts, p - Y * 0.05, head, 0.27, dimmed(timber(), k.rng.range([0.8, 1.05])))?;
        m.stops.push((p + Y * 0.9, Vec3::new(0.2, 0.9, 0.2)));
        // A foot plate, and wedges under the shore.
        add_turned_box(&mut m.enamel, p + Y * 0.04, axes(8. * s), Vec3::new(0.32, 0.055, 0.24), dimmed(timber(), 0.7))?;
    }
    for y in [1.7, 3.4] {
        let t = y / high;
        let q = Vec3::new(face - side * (0.55 - 0.43 * t), y, z);
        beam(&mut m.enamel, q - Z * 0.95 * (1. - t * 0.12), q + Z * 0.95 * (1. - t * 0.12), 0.14, dimmed(timber(), 0.86))?;
    }
    beam(&mut m.enamel, Vec3::new(face - side * 0.12, high + 0.06, z - 1.), Vec3::new(face - side * 0.12, high + 0.06, z + 1.), 0.26, dimmed(timber(), 0.76))?;
    // What the hammers have laid open: a bed of raw stone, stepped.
    for i in 0..5 {
        let c = Vec3::new(face - side * k.rng.range([-0.12, 0.02]), 0.55 + 0.42 * i as f32, z + k.rng.range([-0.3, 0.3]));
        let half = Vec3::new(0.16, 0.2, k.rng.range([0.34, 0.6]));
        block(&mut m.stone, c, axes(k.rng.range([-7., 7.])), half, dimmed(fresh(), k.rng.range([0.9, 1.06])), SPLIT, &mut k.rng)?;
    }
    for i in 0..3 {
        let p = Vec3::new(face - side * 0.12, 0.98 + 0.42 * i as f32, z - 0.42 + 0.4 * i as f32);
        beam(&mut m.bronze, p, p - X * side * 0.26 + Y * 0.02, 0.05, rust())?;
    }
    m.stops.push((Vec3::new(x, 1.2, z), Vec3::new(1.4, 1.2, 1.1)));
    Ok(())
}

/// The gang's home: a fire of somebody's doors, a slab on column drums, hides.
fn home(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut m = Casting::default();
    let c = room.floor(Vec3::new(0., 0., 6.4)).ok_or_else(|| bad("the hearth has no floor"))?;
    for i in 0..11 {
        let a = TAU * i as f32 / 11.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let half = Vec3::new(0.36, k.rng.range([0.18, 0.27]), 0.24);
        block(&mut m.stone, c + out * 1.32 + Y * 0.15, axes(a.to_degrees() + k.rng.range([-8., 8.])), half, dimmed(amber()[i % 2], 0.6), SPLIT, &mut k.rng)?;
    }
    for i in 0..7 {
        let a = TAU * (i as f32 + k.rng.range([0., 0.5])) / 7.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let x = out.cross(Y);
        let up = (Y * 1. - out * 0.55).normalize();
        let half = Vec3::new(k.rng.range([0.16, 0.34]), k.rng.range([0.7, 1.05]), 0.04);
        add_turned_box(&mut m.enamel, c + out * 0.6 + Y * (half.y * 0.8), [x, up, x.cross(up)], half, dimmed(timber(), k.rng.range([0.25, 0.6])))?;
    }
    m.beds.push((c + Y * 0.32, 0.78));
    m.stops.push((c + Y * 0.8, Vec3::new(1.4, 0.8, 1.4)));
    m.lamps.push((c + Vec3::new(0., 2.1, -1.3), fire(), 26., 16.));
    spit(&mut m, c)?;
    // The table: one paving slab, two drums of a column. None of it theirs.
    let t = room.floor(Vec3::new(4.9, 0., -4.6)).ok_or_else(|| bad("the table has no floor"))?;
    let [x, ..] = axes(24.);
    for s in BOTH {
        turned(&mut m.stone, t + x * s * 0.95, [(-0.05, 0.42, 0.03), (0.72, 0.4, 0.03), (0.74, 0.3, 0.)], 18, amber()[1])?;
    }
    block(&mut m.stone, t + Y * 0.84, axes(24.), Vec3::new(1.65, 0.11, 0.78), amber()[0], SPLIT, &mut k.rng)?;
    let mut stop = Place::new(t.x, t.y + 0.47, t.z).with_yaw_deg(24.);
    stop.scale = 1.;
    m.turned.push((stop, Vec3::new(1.6, 0.47, 0.75)));
    for (i, s) in [(-1.1, 0.2), (-0.5, -0.3), (0.3, 0.25), (1.1, -0.1)].into_iter().enumerate() {
        let p = t + x * s.0 + axes(24.)[2] * s.1 + Y * 0.95;
        turned(&mut m.bronze, p, [(0., 0.07, 0.), (0.03, 0.09, 0.), (0.16, 0.075, 0.), (0.165, 0.06, 0.), (0.04, 0.05, 0.)], 10, dimmed(rust(), 0.9 + 0.1 * i as f32))?;
    }
    for (x, z, yaw) in [(-6.4, -3.2, 20.), (-6.6, 5.9, -30.), (6.7, 4.4, 60.), (5.9, 1.9, 80.)] {
        hide(&mut m.cloth, &room, Vec3::new(x, 0., z), yaw, k)?;
    }
    k.lay(m, vec![room.place()])
}

/// Two forked irons and half an ox.
fn spit(m: &mut Casting, c: Vec3) -> EngineResult<()> {
    for s in BOTH {
        let p = c + X * s * 1.75;
        beam(&mut m.bronze, p - Y * 0.05, p + Y * 1.45, 0.07, rust())?;
        beam(&mut m.bronze, p + Y * 1.42, p + Y * 1.62 + Z * 0.12, 0.05, rust())?;
        beam(&mut m.bronze, p + Y * 1.42, p + Y * 1.62 - Z * 0.12, 0.05, rust())?;
    }
    beam(&mut m.bronze, c + Vec3::new(-2.05, 1.5, 0.), c + Vec3::new(2.05, 1.5, 0.), 0.05, rust())?;
    let meat = [(-0.75, 0.05), (-0.6, 0.2), (-0.3, 0.27), (0., 0.24), (0.3, 0.29), (0.6, 0.18), (0.75, 0.05)];
    root(&mut m.cloth, meat.map(|(x, r)| (c + Vec3::new(x, 1.48, 0.), r)), 0.7, rgb(134, 62, 40))
}

/// A hide thrown down to sleep on: it follows the floor.
fn hide(m: &mut Mesh, room: &Room, at: Vec3, yaw_deg: f32, k: &mut Works) -> EngineResult<()> {
    let [x, _, z] = axes(yaw_deg);
    let tint = dimmed([rgb(186, 142, 96), rgb(208, 172, 124), rgb(164, 140, 112)][(k.rng.f32() * 2.99) as usize], 1.);
    let edge = |a: f32| 1. + 0.16 * (a * 3.).sin() + 0.1 * (a * 7. + yaw_deg).sin();
    let mut rings = vec![];
    for r in 0..5 {
        let share = r as f32 / 4.;
        let mut ring = vec![];
        for i in 0..18 {
            let a = TAU * i as f32 / 18.;
            let p = at + (x * a.cos() * 0.72 + z * a.sin() * 1.12) * edge(a) * share.max(0.02);
            let Some(q) = room.floor(p) else { return Ok(()) };
            let lift = 0.075 * (1. - share.powi(4)) + 0.012 + 0.018 * (a * 5. + share * 9.).sin().abs() * (1. - share);
            let id = m.add_point(q + Y * lift)?;
            m.set_point_color(id, dimmed(tint, (0.55 + 0.5 * share) * (0.8 + 0.25 * (a * 9. + share * 11.).sin().abs())))?;
            ring.push(id);
        }
        rings.push(ring);
    }
    for pair in rings.windows(2) {
        for i in 0..18 {
            let j = (i + 1) % 18;
            m.add_quad(pair[0][i], pair[0][j], pair[1][j], pair[1][i])?;
        }
    }
    Ok(())
}

/// The river's old bed below the works: weed to the height the water had, and
/// at the end the gate that holds the river back, not quite.
fn canal(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let (mut m, mut posts) = (Casting::default(), Mesh::new());
    let long = room.size.z;
    for side in BOTH {
        let mut z = -long + 0.8;
        while z < long - 2.2 {
            let half = k.rng.range([0.5, 0.8]);
            let look = Vec3::new(0., RIVER_M, z + half);
            if let Some(hit) = room.wall(look, X * side, 8.).filter(|h| h.x.abs() < room.size.x + 0.6) {
                let c = hit + X * side * 0.1;
                block(&mut m.stone, c, axes(0.), Vec3::new(0.3, 0.17, half - 0.015), dimmed(amber()[(z > 0.) as usize], 0.8), SAWN, &mut k.rng)?;
                for _ in 0..3 {
                    let top = Vec3::new(hit.x - side * k.rng.range([0.2, 0.24]), RIVER_M + 0.1, c.z + k.rng.range([-half, half]));
                    let down = k.rng.range([0.5, 2.3]);
                    let end = top - Y * down - X * side * k.rng.range([-0.05, 0.03]);
                    super::works::cord(&mut m.cloth, top, end, [0., k.rng.range([0.012, 0.03])], dimmed(weed(), k.rng.range([0.6, 1.15])))?;
                }
            }
            z += half * 2.;
        }
    }
    sluice(&mut m, &mut posts, &room, k)?;
    winch(&mut m, &mut posts, &room, Vec3::new(-4.2, 0., long - 5.4))?;
    // Silt in the corners, and what the river had taken.
    let mud = [rgb(158, 130, 90), rgb(184, 154, 110)];
    for (x, z, a, b, h) in [(4.6, 15.5, 1.7, 2.8, 0.42), (-4.8, 6., 1.4, 3.2, 0.38), (4.9, -7., 1.3, 3.4, 0.36), (-4.7, -17., 1.6, 2.6, 0.4), (4.4, -18., 1.8, 2.4, 0.45)] {
        if let Some(p) = room.floor(Vec3::new(x, 0., z)) {
            super::works::drift(&mut m.stone, p, [a, b], h, 40 + (z.abs() * 3.) as u64, mud)?;
        }
    }
    chips(&mut m, &room, Vec3::new(2., 0., 17.), 3., 16, k)?;
    m.lamps.push((Vec3::new(-2.6, 4.4, long - 5.), rgb(176, 208, 204), 15., 16.));
    m.lamps.push((Vec3::new(1.8, 4.6, 2.), rgb(150, 178, 176), 6., 14.));
    standing_wood(&mut posts)?;
    k.show(posts, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// Two leaves of oak in a frame of stone. The river stands behind them.
fn sluice(m: &mut Casting, posts: &mut Mesh, room: &Room, k: &mut Works) -> EngineResult<()> {
    let wall = room.wall(Vec3::new(0., 2., room.size.z - 3.), Z, 8.).ok_or_else(|| bad("the sluice has no wall"))?.z;
    let z = wall - 0.35;
    for s in BOTH {
        for i in 0..6 {
            block(&mut m.stone, Vec3::new(s * 3.25, 0.38 + 0.78 * i as f32, z), axes(0.), Vec3::new(0.55, 0.385, 0.62), amber()[i % 2], SPLIT, &mut k.rng)?;
        }
        m.stops.push((Vec3::new(s * 3.25, 2.4, z), Vec3::new(0.55, 2.4, 0.62)));
        for i in 0..5 {
            let c = Vec3::new(s * (0.3 + 0.56 * i as f32), 2.35, z + 0.02);
            beam(posts, c - Y * 2.4, c + Y * 2.2, 0.27, dimmed(timber(), k.rng.range([0.45, 0.7])))?;
            add_turned_box(posts, c + X * s * 0.14, axes(0.), Vec3::new(0.29, 2.2, 0.06), dimmed(timber(), 0.42))?;
        }
        for y in [0.7, 2.4, 4.1] {
            beam(&mut m.bronze, Vec3::new(s * 0.14, y, z - 0.2), Vec3::new(s * 2.7, y, z - 0.2), 0.13, rust())?;
            for i in 0..4 {
                boss(&mut m.bronze, Vec3::new(s * (0.35 + 0.65 * i as f32), y, z - 0.28), 0.07, dimmed(rust(), 0.8))?;
            }
        }
    }
    block(&mut m.stone, Vec3::new(0., 5.0, z), axes(0.), Vec3::new(3.9, 0.36, 0.66), amber()[0], SPLIT, &mut k.rng)?;
    m.stops.push((Vec3::new(0., 2.4, z), Vec3::new(2.8, 2.4, 0.4)));
    // It holds, but it does not hold everything.
    for (x, y, width, speed) in [(-0.05, 3.3, 0.34, 2.2), (-1.75, 2.1, 0.3, 1.6), (1.6, 2.75, 0.42, 1.9)] {
        let lip = Vec3::new(x, y, z - 0.33);
        k.pour(room, Stream { lip, dir: -Z, width, speed, fed: false, onto: Onto::Solid(y - 0.04) })?;
    }
    Ok(())
}

/// The winch that shut it: a drum between two posts, and a rope up into the wall.
fn winch(m: &mut Casting, posts: &mut Mesh, room: &Room, at: Vec3) -> EngineResult<()> {
    let at = room.floor(at).ok_or_else(|| bad("the winch has no floor"))?;
    for s in BOTH {
        let p = at + Z * s * 0.85;
        beam(posts, p - Y * 0.05, p + Y * 1.7, 0.26, timber())?;
        beam(&mut m.enamel, p + X * 0.8 + Y * 0.08, p + Y * 1.1, 0.16, dimmed(timber(), 0.85))?;
    }
    let axle = at + Y * 1.3;
    root(&mut m.enamel, [(axle - Z * 0.7, 0.24), (axle, 0.25), (axle + Z * 0.7, 0.24)], 0.1, dimmed(timber(), 0.95))?;
    for i in 0..9 {
        hoop(&mut m.cloth, axle + Z * (i as f32 * 0.06 - 0.24), X, Y, 0.28, 0.055, rgb(170, 140, 96))?;
    }
    let hub = axle + Z * 1.12;
    for i in 0..4 {
        let a = PI * (i as f32 + 0.25) / 4.;
        let d = Vec3::new(a.cos(), a.sin(), 0.) * 0.85;
        beam(&mut m.enamel, hub - d, hub + d, 0.09, dimmed(timber(), 1.05))?;
    }
    hoop(&mut m.enamel, hub, X, Y, 0.7, 0.1, timber())?;
    if let Some(up) = room.wall(axle + X * 0.2, (Vec3::new(0.35, 1., 0.9)).normalize(), 14.) {
        rope(&mut m.cloth, axle + X * 0.2 + Y * 0.2, up, 0.15, 0.03)?;
    }
    m.stops.push((at + Y * 0.85, Vec3::new(0.7, 0.85, 1.1)));
    Ok(())
}

/// The vault they have left for last: the first shores already lean against its gallery.
fn vault(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_4")?;
    let (mut m, mut posts) = (Casting::default(), Mesh::new());
    for i in 0..16 {
        let a = TAU * (i as f32 + 0.5) / 16.;
        let Some(foot) = foot_along(&room, Y * 1.2, Vec3::new(a.sin(), 0., a.cos()), 1.25) else { continue };
        let side = foot.out.cross(Y);
        let head = foot.at - foot.out * 1.2 + Y * 4.7;
        if room.on_a_way(foot.at, 3.8) || foot.at.length() > 10. || room.air(head + foot.out * 0.4) <= 0. {
            continue;
        }
        let Some(p) = room.floor(foot.at) else { continue };
        beam(&mut posts, p - Y * 0.05, head, 0.3, dimmed(timber(), k.rng.range([0.8, 1.05])))?;
        beam(&mut m.enamel, head - side * 0.8 + foot.out * 0.1, head + side * 0.8 + foot.out * 0.1, 0.24, dimmed(timber(), 0.78))?;
        add_turned_box(&mut m.enamel, p + Y * 0.04, axes(flat::yaw_of(foot.out)), Vec3::new(0.34, 0.055, 0.26), dimmed(timber(), 0.7))?;
        m.stops.push((p + Y - foot.out * 0.3, Vec3::new(0.3, 1., 0.3)));
        chips(&mut m, &room, p + foot.out * 0.4, 0.8, 5, k)?;
    }
    standing_wood(&mut posts)?;
    k.show(posts, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// Where one of the haulers keeps what is too good to sell by weight.
fn stash(k: &mut Works) -> EngineResult<()> {
    let room = k.room("hauler_stash")?;
    let mut m = Casting::default();
    let at = |x: f32, z: f32| room.floor(Vec3::new(x, 0., z)).ok_or_else(|| bad("the stash has no floor"));
    // A shelf of two blocks and a board, with small carved things on it.
    let s = at(-0.6, -3.3)?;
    for x in BOTH {
        block(&mut m.stone, s + Vec3::new(x * 0.95, 0.27, 0.), axes(0.), Vec3::new(0.24, 0.29, 0.25), amber()[1], SAWN, &mut k.rng)?;
    }
    add_turned_box(&mut m.enamel, s + Y * 0.61, axes(0.), Vec3::new(1.45, 0.045, 0.28), timber())?;
    m.stops.push((s + Y * 0.33, Vec3::new(1.4, 0.33, 0.28)));
    for (i, x) in [-1.05f32, -0.3, 0.45, 1.1].into_iter().enumerate() {
        let p = s + Vec3::new(x, 0.655, 0.02);
        let h = 0.24 + 0.07 * (i % 3) as f32;
        turned(&mut m.stone, p, [(0., 0.13, 0.), (0.04, 0.14, 0.), (0.06, 0.09, 0.02), (h - 0.08, 0.08, 0.02), (h - 0.05, 0.12, 0.), (h, 0.14, 0.), (h + 0.005, 0.02, 0.)], 14, dimmed(fresh(), 0.9 + 0.05 * i as f32))?;
    }
    // One whole capital, turned to the light, dusted.
    let c = at(2.4, 2.1)?;
    turned(&mut m.stone, c, [(-0.04, 0.4, 0.), (0.14, 0.42, 0.), (0.2, 0.32, 0.03), (0.52, 0.34, 0.04), (0.8, 0.52, 0.05), (0.84, 0.46, 0.)], 24, fresh())?;
    block(&mut m.stone, c + Y * 0.93, axes(20.), Vec3::new(0.56, 0.1, 0.56), fresh(), SAWN, &mut k.rng)?;
    m.stops.push((c + Y * 0.5, Vec3::new(0.5, 0.5, 0.5)));
    m.lamps.push((Vec3::new(0.4, 2.4, -0.8), lamp(), 5., 8.));
    k.lay(m, vec![room.place()])
}

/// The keepers' own rider: a dial in the floor, and on it a man on a horse who
/// turns with the wheel far above. He faces upstream. The weir is shut.
fn rider(k: &mut Works) -> EngineResult<()> {
    let room = k.room("riders_niche")?;
    let mut m = Casting::default();
    let c = room.floor(Vec3::new(0., 0., 1.4)).ok_or_else(|| bad("the rider has no floor"))?;
    turned(&mut m.stone, c, [(-0.1, 1.3, 0.), (0.3, 1.3, 0.), (0.38, 1.2, 0.), (0.39, 0.02, 0.)], 32, amber()[0])?;
    hoop(&mut m.bronze, c + Y * 0.4, X, Z, 1.06, 0.05, green())?;
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let long = if i % 3 == 0 { 0.24 } else { 0.12 };
        beam(&mut m.bronze, c + out * 1.02 + Y * 0.41, c + out * (1.02 - long) + Y * 0.41, 0.045, green())?;
    }
    m.stops.push((c + Y * 0.9, Vec3::new(0.95, 0.9, 0.95)));
    horseman(&mut m.bronze, c + Y * 0.4, 30.)?;
    m.lamps.push((c + Vec3::new(-1.2, 2.6, -2.1), lamp(), 7., 9.));
    k.lay(m, vec![room.place()])
}

/// A horse 1.1 m high at the shoulder with somebody on it, as a founder makes them: thick legs.
fn horseman(m: &mut Mesh, at: Vec3, yaw_deg: f32) -> EngineResult<()> {
    let [x, _, z] = axes(yaw_deg);
    let p = |s: f32, y: f32, f: f32| at + x * s + Y * y + z * f;
    let tint = green();
    root(m, [(p(0., 0.84, -0.52), 0.1), (p(0., 0.86, -0.4), 0.2), (p(0., 0.83, -0.12), 0.21), (p(0., 0.84, 0.16), 0.22), (p(0., 0.88, 0.36), 0.17), (p(0., 0.9, 0.46), 0.08)], 0.06, tint)?;
    root(m, [(p(0., 0.9, 0.34), 0.15), (p(0., 1.12, 0.5), 0.11), (p(0., 1.32, 0.6), 0.085), (p(0., 1.36, 0.7), 0.08), (p(0., 1.24, 0.86), 0.055), (p(0., 1.2, 0.92), 0.04)], 0.06, tint)?;
    root(m, [(p(0., 0.9, -0.52), 0.05), (p(0., 0.8, -0.68), 0.06), (p(0., 0.45, -0.72), 0.03)], 0.2, dimmed(tint, 0.85))?;
    for (s, f, lift) in [(-0.12, 0.3, 0.), (0.12, 0.34, 0.24), (-0.12, -0.36, 0.), (0.12, -0.32, 0.)] {
        let knee = p(s, 0.42 + lift * 0.9, f + lift * 0.7);
        root(m, [(p(s, 0.8, f), 0.1), (knee, 0.058), (p(s, lift, f + lift * 0.45), 0.05)], 0.04, tint)?;
    }
    for s in BOTH {
        beam(m, p(s * 0.045, 1.4, 0.62), p(s * 0.06, 1.5, 0.61), 0.035, tint)?;
        root(m, [(p(s * 0.1, 1.08, 0.), 0.085), (p(s * 0.26, 0.86, 0.14), 0.07), (p(s * 0.26, 0.55, 0.06), 0.05)], 0.04, dimmed(tint, 0.92))?;
        root(m, [(p(s * 0.17, 1.52, -0.02), 0.06), (p(s * 0.22, 1.32, 0.12), 0.05), (p(s * 0.06, 1.24, 0.3), 0.04)], 0.04, dimmed(tint, 0.92))?;
    }
    root(m, [(p(0., 1.02, -0.02), 0.13), (p(0., 1.28, -0.03), 0.13), (p(0., 1.54, -0.02), 0.15), (p(0., 1.66, 0.), 0.06)], 0.05, tint)?;
    turned(m, p(0., 1.66, 0.01), [(0., 0.05, 0.), (0.06, 0.1, 0.), (0.16, 0.1, 0.), (0.18, 0.2, 0.), (0.2, 0.19, 0.), (0.21, 0.1, 0.), (0.29, 0.07, 0.), (0.3, 0.01, 0.)], 16, tint)
}
