//! The Lost Assay: a silver mine without silver. The board with the sixty
//! tags that nobody took down again, the chutes from bench to bench, the
//! baskets that queue, and the scales they queue for.
use super::forms::{dimmed, lathe};
use super::hewn::{axes, block, tumbled, SPLIT};
use super::low_shift::{hung, lamp};
use solvane_areas::noise::Rng;
use super::room::Room;
use super::works::{drift, drift_top, foot_along, roof_over, Works, DRIFT_RINGS, DRIFT_ROUND};
use super::*;
use crate::towns::landmarks::span;

fn pine() -> Color {
    rgb(150, 122, 92)
}
fn brass() -> Color {
    rgb(216, 170, 92)
}
fn wicker() -> Color {
    rgb(146, 114, 74)
}
/// The rock they took for silver: a paler piece of the wall's own.
fn grey() -> Color {
    rgb(214, 220, 232)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    tag_board(&mut k)?;
    timbering(&mut k)?;
    chutes(&mut k)?;
    queue(&mut k)?;
    fallen(&mut k)?;
    nineteen(&mut k)?;
    scales(&mut k)?;
    furnace(&mut k)?;
    drawers(&mut k)?;
    trusses(&mut k)?;
    stope(&mut k)?;
    Ok(k.art)
}

/// A miner's basket full of stones, `h` high.
fn basket(m: &mut Casting, foot: Vec3, h: f32, rng: &mut Rng) -> EngineResult<()> {
    let tint = dimmed(wicker(), rng.range([0.75, 1.05]));
    let r = h * 0.42;
    let side = [(-0.03, 0., 0.), (-0.02, r * 0.72, 0.), (h * 0.5, r * 0.9, 0.012), (h, r, 0.012), (h, r * 0.9, 0.), (h * 0.8, 0., 0.)];
    turned(&mut m.cloth, foot, side, 18, tint)?;
    for t in [0.06, 0.36, 0.68, 0.98] {
        hoop(&mut m.cloth, foot + Y * h * t, X, Z, r * (0.735 + 0.28 * t), 0.035, dimmed(tint, 1.2))?;
    }
    for i in 0..13 {
        let a = rng.range([0., TAU]);
        let out = if i < 7 { r * 0.62 } else { r * 0.3 };
        let up = if i < 7 { h * 0.98 } else { h * 1.12 };
        let half = Vec3::new(rng.range([0.09, 0.14]), rng.range([0.06, 0.1]), rng.range([0.07, 0.12])) * (h / 0.75);
        block(&mut m.stone, foot + Vec3::new(a.sin() * out, up, a.cos() * out), tumbled(40., rng), half, grey(), SPLIT, rng)?;
    }
    m.stops.push((foot + Y * h * 0.55, Vec3::new(r * 0.85, h * 0.6, r * 0.85)));
    Ok(())
}

/// The first thing one sees: sixty tags under IN THE HILL, none under HOME.
fn tag_board(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_0")?;
    let Some(foot) = foot_along(&room, Vec3::new(0., 2.4, 3.4), X, 0.35) else {
        return Err(bad("the tag board needs the wall of its hall"));
    };
    let mut m = Casting::default();
    let (long, low, high) = (2.55, 1.2, 3.75);
    for i in 0..6 {
        let h = (high - low) / 6.;
        let y = low + h * (i as f32 + 0.5);
        let tint = dimmed(pine(), k.rng.range([0.42, 0.6]));
        add_turned_box(&mut m.enamel, Y * y, [X, Y, Z], Vec3::new(long + k.rng.range([-0.05, 0.05]), h * 0.485, 0.045), tint)?;
    }
    let split = 0.62;
    for x in [-long + 0.1, split, long - 0.1] {
        beam(&mut m.enamel, Vec3::new(x, -0.3, -0.12), Vec3::new(x, high + 0.25, -0.12), 0.16, dimmed(pine(), 0.7))?;
        beam(&mut m.enamel, Vec3::new(x, low, 0.06), Vec3::new(x, high, 0.06), 0.07, dimmed(pine(), 0.8))?;
    }
    m.stops.push((Y * (high * 0.5), Vec3::new(long, high * 0.5, 0.2)));
    for (text, mid, wide) in [("In the hill", (split - long) * 0.5, 2.3), ("Home", (split + long) * 0.5, 1.2)] {
        let name = Inscription::new(SignFont::Noble, wide, 0.3).raised(text, 0.02, brass())?;
        m.bronze.append_translated(&name, Vec3::new(mid, high - 0.27, 0.047))?;
    }
    let hooks = |from: f32, to: f32, n: usize| (0..n).map(move |i| from + (to - from) * (i as f32 + 0.5) / n as f32);
    for row in 0..4 {
        let y = high - 0.72 - 0.43 * row as f32;
        for x in hooks(split + 0.1, long - 0.15, 9) {
            beam(&mut m.bronze, Vec3::new(x, y, 0.03), Vec3::new(x, y + 0.015, 0.1), 0.016, iron())?;
        }
        for x in hooks(-long + 0.15, split - 0.1, 15) {
            beam(&mut m.bronze, Vec3::new(x, y, 0.03), Vec3::new(x, y + 0.015, 0.1), 0.016, iron())?;
            let tilt = k.rng.range([-0.09, 0.09]);
            let c = Vec3::new(x + tilt * 0.4, y - 0.09, 0.07);
            let face = (Z + X * tilt).normalize();
            let tint = dimmed(brass(), k.rng.range([0.6, 1.05]));
            lathe(&mut m.lens, c, [face, Y], &[(0., 0., 0.), (0., 0.066, 0.), (0.012, 0.066, 0.), (0.014, 0., 0.)], 10, |_| tint)?;
        }
    }
    for x in [-long + 0.1, long - 0.1] {
        let tip = Vec3::new(x, high + 0.2, 0.55);
        beam(&mut m.bronze, Vec3::new(x, high + 0.2, -0.1), tip, 0.045, iron())?;
        hung(&mut m, tip, 0.12, (5., 8.))?;
    }
    k.lay(m, vec![foot.place(&room)])
}

/// A pair of props with a cap between them, and boards over it.
fn timbering(k: &mut Works) -> EngineResult<()> {
    let hall = k.room("room_0")?;
    let mine = hall.place().to_matrix();
    // Right of the way in and along it, from the middle of the tag hall; the
    // floor; how far the frame is turned; half its width; its height; broken.
    let frames = [
        (1.7, 9.4, 0., 9., 2.45, 4.4, false),
        (2., 17.6, 0., 0., 2.45, 4.4, false),
        (-28.4, 12., 0., 5., 1.95, 3.9, false),
        (36.5, 25.6, -2.4, 14., 2.05, 4., true),
        (36.6, 43.4, -4.2, -8., 2.1, 4., false),
        (25., 87.6, -8.3, 93., 2., 3.9, false),
        (47., 81.5, -5.3, 117., 2., 3.9, true),
    ];
    for (lat, long, up, turn, half, high, broken) in frames {
        let c = mine.transform_point3(Vec3::new(lat, up, long));
        let Some(floor) = k.w.drawn_floor(c.x, c.y + 0.5, c.z) else {
            return Err(bad("a frame of the Lost Assay stands on nothing"));
        };
        let mut m = Casting::default();
        let tint = dimmed(pine(), k.rng.range([0.6, 0.85]));
        for s in BOTH {
            let (foot, head) = (Vec3::new(s * half, -0.6, 0.), Vec3::new(s * (half - 0.2), high, 0.));
            let snapped = broken && s > 0.;
            let end = if snapped { foot.lerp(head, 0.45) } else { head };
            beam(&mut m.enamel, foot, end, 0.32, tint)?;
            if snapped {
                for _ in 0..5 {
                    let d = Vec3::new(k.rng.range([-0.12, 0.12]), 0., k.rng.range([-0.12, 0.12]));
                    beam(&mut m.enamel, end + d - Y * 0.15, end + d * 1.5 + Y * k.rng.range([0.12, 0.38]), 0.06, dimmed(pine(), 1.2))?;
                }
            } else {
                let brace = Vec3::new(s * (half - 1.1), high + 0.05, 0.);
                beam(&mut m.enamel, foot.lerp(head, 0.76), brace, 0.17, dimmed(tint, 0.85))?;
            }
            let tall = (end.y + 0.1) * 0.5;
            m.stops.push((Vec3::new(s * (half - 0.05), tall, 0.), Vec3::new(0.2, tall, 0.18)));
        }
        let sag = if broken { 0.85 } else { 0. };
        let ends = [Vec3::new(-half - 0.35, high + 0.17, 0.), Vec3::new(half + 0.35, high + 0.17 - sag, 0.)];
        beam(&mut m.enamel, ends[0], ends[1], 0.36, dimmed(tint, 0.92))?;
        for i in 0..6 {
            let t = (i as f32 + 0.5) / 6.;
            let c = ends[0].lerp(ends[1], t) + Y * 0.225 + Z * k.rng.range([-0.2, 0.2]);
            let half = Vec3::new(0.3, 0.035, k.rng.range([0.75, 1.05]));
            block(&mut m.enamel, c, axes(k.rng.range([-5., 5.])), half, dimmed(pine(), k.rng.range([0.5, 0.75])), SPLIT, &mut k.rng)?;
        }
        k.lay(m, vec![Place::new(c.x, floor, c.z).with_yaw_deg(hall.place().yaw_degrees + turn)])?;
    }
    Ok(())
}

/// How the stones came down from bench to bench: open wooden slides. One
/// ladder is left between the upper two, and half of it is missing.
fn chutes(k: &mut Works) -> EngineResult<()> {
    let hall = k.room("room_0")?;
    for (from, to) in [((6., 0.45, 44.2), (6., -3.85, 52.4)), ((3.6, -3.7, 64.6), (3.6, -8.2, 73.4))] {
        let (a, b) = (Vec3::from(from), Vec3::from(to));
        let mut m = Casting::default();
        let lie = span(a, b, 0.);
        let frame = lie.to_matrix();
        let half = a.distance(b) * 0.5;
        let on = |x: f32, y: f32, z: f32| frame.transform_point3(Vec3::new(x, y, z));
        for i in 0..4 {
            let x = -0.45 + 0.3 * i as f32;
            beam(&mut m.enamel, on(x, 0., -half), on(x, 0., half), 0.27, dimmed(pine(), k.rng.range([0.5, 0.75])))?;
        }
        for s in BOTH {
            beam(&mut m.enamel, on(s * 0.68, 0.22, -half - 0.1), on(s * 0.68, 0.22, half - 0.1), 0.2, dimmed(pine(), 0.8))?;
            for t in [0.36, 0.72] {
                let p = a.lerp(b, t);
                let foot = Vec3::new(p.x + s * 0.75, b.y - 0.8, p.z);
                beam(&mut m.enamel, foot, p + X * s * 0.7, 0.2, dimmed(pine(), 0.62))?;
            }
        }
        for i in 0..20 {
            let t = k.rng.f32().sqrt();
            let half_m = Vec3::new(k.rng.range([0.1, 0.2]), k.rng.range([0.07, 0.13]), k.rng.range([0.09, 0.17]));
            let past = if i > 13 { 0.4 + k.rng.f32() } else { 0. };
            let mut p = on(k.rng.range([-0.4, 0.4]), 0.22, half * (2. * t - 1.));
            if past > 0. {
                p = Vec3::new(b.x + k.rng.range([-0.9, 0.9]), b.y - 0.38, b.z + past);
            }
            block(&mut m.stone, p, tumbled(35., &mut k.rng), half_m, grey(), SPLIT, &mut k.rng)?;
        }
        m.turned.push((lie, Vec3::new(0.7, 0.2, half)));
        k.lay(m, vec![hall.place()])?;
    }
    let mut m = Casting::default();
    let (foot, head) = (Vec3::new(-5., -4.4, 49.6), Vec3::new(-5., -1.3, 47.5));
    for s in BOTH {
        let off = X * s * 0.32;
        beam(&mut m.enamel, foot + off, foot.lerp(head, if s > 0. { 1. } else { 0.8 }) + off, 0.1, pine())?;
    }
    for i in 1..8 {
        let p = foot.lerp(head, i as f32 / 9.);
        let to = if i == 5 { 0.05 } else { 0.38 };
        beam(&mut m.enamel, p - X * 0.38, p + X * to, 0.055, dimmed(pine(), 0.8))?;
    }
    m.turned.push((span(foot, head, 0.), Vec3::new(0.36, 0.08, foot.distance(head) * 0.5)));
    k.lay(m, vec![hall.place()])
}

/// Baskets that wait for the scales, each a step behind the one before.
fn queue(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_4")?;
    let mut m = Casting::default();
    for i in 0..9 {
        let foot = Vec3::new(5.8 - 1.32 * i as f32, 0., 4.7 + k.rng.range([-0.18, 0.18]));
        let Some(foot) = room.floor(foot) else { continue };
        if room.on_a_way(foot, 0.8) {
            continue;
        }
        let h = k.rng.range([0.68, 0.82]);
        basket(&mut m, foot, h, &mut k.rng)?;
    }
    for (x, z) in [(4.4, 2.6), (-3.6, 2.6)] {
        let top = Vec3::new(x, roof_over(&room, x, z) + 0.1, z);
        hung(&mut m, top, top.y - 4., (4.5, 9.))?;
    }
    k.lay(m, vec![room.place()])
}

/// Where the hill came down: broken rock against the end wall, and the
/// timber that was meant to hold it.
fn fallen(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut m = Casting::default();
    let (mid, wide) = (Vec3::new(-4.3, 0., 5.1), 2.6);
    for i in 0..70 {
        let (a, d) = (k.rng.range([0., TAU]), k.rng.f32().sqrt() * wide);
        let p = mid + Vec3::new(a.sin() * d, 0., a.cos() * d);
        let Some(floor) = room.floor(p) else { continue };
        let size = if i % 6 == 0 { k.rng.range([0.4, 0.62]) } else { k.rng.range([0.12, 0.34]) };
        let up = (1. - d / wide) * 1.7 * k.rng.f32().sqrt();
        let half = Vec3::new(size, size * k.rng.range([0.5, 0.8]), size * k.rng.range([0.6, 0.95]));
        block(&mut m.stone, floor + Y * (up + size * 0.2), tumbled(45., &mut k.rng), half, dimmed(grey(), 0.8), SPLIT, &mut k.rng)?;
    }
    for (r, h) in [(1.9, 0.45), (1.1, 1.)] {
        m.stops.push((mid + Y * h * 0.5, Vec3::new(r * 0.8, h * 0.5 + 0.1, r * 0.8)));
    }
    for (from, to, thick) in [((-5.6, 0.2, 3.), (-3.4, 2.7, 5.4), 0.34), ((-1.9, -0.1, 3.4), (-4.6, 1.9, 5.2), 0.3), ((-6.1, 0.5, 5.6), (-2.6, 1.4, 4.4), 0.28)] {
        beam(&mut m.enamel, Vec3::from(from), Vec3::from(to), thick, dimmed(pine(), 0.7))?;
    }
    k.lay(m, vec![room.place()])
}

/// The nineteen who lived behind the fall set their lamps down side by side.
/// They went out one after the other; the last one has not.
fn nineteen(k: &mut Works) -> EngineResult<()> {
    let room = k.room("refuge")?;
    let mut m = Casting::default();
    for i in 0..19 {
        let p = Vec3::new(-4. + 0.3 * i as f32, 0., 3.55 + 0.05 * (i % 3) as f32);
        let Some(foot) = room.floor(p) else { continue };
        lamp(&mut m, foot, i == 18)?;
        if i == 18 {
            m.lamps.push((foot + Y * 0.3, rgb(255, 196, 128), 5., 9.));
        }
    }
    k.lay(m, vec![room.place()])
}

/// The scales of the company: one pan full of grey stone, the other with an
/// iron pound in it that has been filed hollow.
fn scales(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_5")?;
    let mut m = Casting::default();
    let c = Vec3::new(5.2, 0., 0.4);
    let Some(foot) = room.floor(c) else {
        return Err(bad("the scales of the Lost Assay stand on nothing"));
    };
    for (h, r) in [(0.2, 1.05), (0.62, 0.72)] {
        block(&mut m.stone, foot + Y * (h - 0.2), axes(0.), Vec3::new(r, 0.22, r), dimmed(grey(), 0.9), SPLIT, &mut k.rng)?;
    }
    m.stops.push((foot + Y * 0.4, Vec3::new(0.9, 0.45, 0.9)));
    let post = [(0.6, 0.42, 0.), (0.75, 0.42, 0.), (0.95, 0.24, 0.), (2.3, 0.2, 0.02), (2.4, 0.29, 0.), (2.5, 0.2, 0.), (4.5, 0.15, 0.015), (4.6, 0.26, 0.), (4.75, 0.26, 0.), (4.9, 0.1, 0.)];
    turned(&mut m.bronze, foot, post, 18, brass())?;
    m.stops.push((foot + Y * 2.7, Vec3::new(0.3, 2.2, 0.3)));
    let hub = foot + Y * 5.;
    boss(&mut m.bronze, hub, 0.24, brass())?;
    let arm = Vec3::new(0., -0.17, 1.).normalize() * 2.7;
    for s in BOTH {
        beam(&mut m.bronze, hub, hub + arm * s, 0.17, brass())?;
        beam(&mut m.bronze, hub + Y * 0.5, hub + arm * s * 0.96 + Y * 0.06, 0.06, dimmed(brass(), 0.8))?;
        let end = hub + arm * s;
        boss(&mut m.bronze, end, 0.12, brass())?;
        let pan = end - Y * 3.35;
        for i in 0..4 {
            let a = TAU * (i as f32 + 0.5) / 4.;
            beam(&mut m.bronze, end - Y * 0.1, pan + Vec3::new(a.sin(), 0.02, a.cos()) * 0.98, 0.035, iron())?;
        }
        let bowl = [(-0.3, 0., 0.), (-0.29, 0.4, 0.), (-0.16, 0.82, 0.), (0., 1.05, 0.), (0.03, 1.05, 0.), (-0.13, 0.74, 0.), (-0.22, 0., 0.)];
        turned(&mut m.bronze, pan, bowl, 28, dimmed(brass(), 0.92))?;
        m.stops.push((pan - Y * 0.1, Vec3::new(0.85, 0.25, 0.85)));
        if s > 0. {
            for _ in 0..26 {
                let (a, d) = (k.rng.range([0., TAU]), k.rng.f32().sqrt() * 0.72);
                let half = Vec3::new(k.rng.range([0.12, 0.2]), k.rng.range([0.09, 0.14]), k.rng.range([0.1, 0.18]));
                let up = (0.8 - d) * 0.62 * k.rng.f32();
                block(&mut m.stone, pan + Vec3::new(a.sin() * d, up - 0.02, a.cos() * d), tumbled(40., &mut k.rng), half, grey(), SPLIT, &mut k.rng)?;
            }
        } else {
            let pound = [(-0.24, 0.24, 0.), (0.12, 0.22, 0.), (0.17, 0.1, 0.), (0.2, 0.05, 0.), (0.25, 0.09, 0.), (0.32, 0.07, 0.), (0.34, 0., 0.)];
            turned(&mut m.bronze, pan, pound, 16, iron())?;
        }
    }
    let pointer = hub + Vec3::new(-0.2, 0., 0.);
    beam(&mut m.bronze, pointer, pointer - Y * 1.2 + Z * 0.2, 0.045, iron())?;
    for (x, z) in [(3.2, 3.6), (4.6, 4.3), (3.4, 5.)] {
        if let Some(f) = room.floor(Vec3::new(x, 0., z)) {
            basket(&mut m, f, 0.76, &mut k.rng)?;
        }
    }
    for (x, z) in [(2.6, -3.), (2.6, 3.2), (-4.2, 0.)] {
        let top = Vec3::new(x, roof_over(&room, x, z) + 0.1, z);
        hung(&mut m, top, top.y - 5.2, (8., 12.))?;
    }
    k.lay(m, vec![room.place()])
}

/// The assay furnace: still lit, for there is always one more sample.
fn furnace(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_5")?;
    let Some(foot) = foot_along(&room, Vec3::new(4., 1.2, -4.9), X, 0.95) else {
        return Err(bad("the furnace of the Lost Assay needs its wall"));
    };
    let mut m = Casting::default();
    for (y, h, r) in [(0.22, 0.26, Vec2::new(1.25, 0.95)), (0.66, 0.22, Vec2::new(1.1, 0.8))] {
        block(&mut m.stone, Y * y, axes(0.), Vec3::new(r.x, h, r.y), dimmed(grey(), 0.75), SPLIT, &mut k.rng)?;
    }
    m.stops.push((Y * 0.45, Vec3::new(1.2, 0.5, 0.9)));
    let brick = rgb(150, 92, 72);
    for s in BOTH {
        for z in [-0.6, 0.6] {
            beam(&mut m.enamel, Vec3::new(s * 0.92, 0.8, z), Vec3::new(s * 0.92, 2., z), 0.24, brick)?;
        }
    }
    let hood = [(1.9, 1.3, 0.), (2.05, 1.32, 0.), (2.1, 1.2, 0.), (2.9, 0.42, 0.), (3., 0.34, 0.), (5.9, 0.3, 0.), (6.15, 0.2, 0.), (2.9, 0.2, 0.), (2., 1.1, 0.)];
    let sooty = dimmed(iron(), 0.8);
    turned(&mut m.bronze, Vec3::ZERO, hood, 20, sooty)?;
    // The pipe turns at its top and goes out through the rock.
    beam(&mut m.bronze, Vec3::new(0., 5.7, 0.1), Vec3::new(0., 6.3, -3.), 0.56, sooty)?;
    for y in [3.1, 4.6] {
        hoop(&mut m.bronze, Y * y, X, Z, 0.33, 0.05, iron())?;
    }
    turned(&mut m.bronze, Y * 0.86, [(0., 0.4, 0.), (0.05, 0.62, 0.), (0.24, 0.72, 0.), (0.26, 0.66, 0.), (0.1, 0.5, 0.), (0.08, 0., 0.)], 18, iron())?;
    m.beds.push((Y * 1.02, 0.5));
    m.lamps.push((Vec3::new(0., 1.5, 0.75), rgb(255, 150, 78), 20., 14.));
    // Cupels in a row on the rim, for the next sixty-one years.
    for i in 0..6 {
        let p = Vec3::new(-0.8 + 0.32 * i as f32, 0.87, 0.68);
        turned(&mut m.stone, p, [(0., 0.06, 0.), (0.09, 0.085, 0.), (0.1, 0.06, 0.), (0.06, 0., 0.)], 10, rgb(255, 250, 240))?;
    }
    k.lay(m, vec![foot.place(&room)])
}

/// Every sample he ever took, in its own drawer, and the same word over all.
fn drawers(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_5")?;
    for (from, look) in [(Vec3::new(-4., 1.4, 4.4), -X), (Vec3::new(6.4, 1.4, 3.), Z), (Vec3::new(-6., 1.4, 3.), Z)] {
        let Some(foot) = foot_along(&room, from, look, 0.5) else {
            return Err(bad("the sample drawers of the Lost Assay need their wall"));
        };
        let m = cabinet(&mut k.rng)?;
        k.lay(m, vec![foot.place(&room)])?;
    }
    Ok(())
}

/// Seventy drawers with a lamp over them.
fn cabinet(rng: &mut Rng) -> EngineResult<Casting> {
    let mut m = Casting::default();
    let (half, high) = (1.75, 2.6);
    add_turned_box(&mut m.enamel, Y * high * 0.5, [X, Y, Z], Vec3::new(half, high * 0.5, 0.3), dimmed(pine(), 0.5))?;
    m.stops.push((Y * high * 0.5, Vec3::new(half, high * 0.5, 0.4)));
    for (y, more) in [(0.08, 0.08), (high + 0.04, 0.12)] {
        add_turned_box(&mut m.enamel, Y * y, [X, Y, Z], Vec3::new(half + more, 0.07, 0.3 + more), dimmed(pine(), 0.68))?;
    }
    for row in 0..7 {
        for col in 0..10 {
            let c = Vec3::new(-half + 0.35 * (col as f32 + 0.5), 0.36 + 0.325 * row as f32, 0.3);
            let open = if (row * 7 + col * 3) % 11 == 0 { rng.range([0.08, 0.2]) } else { 0.02 };
            let tint = dimmed(pine(), rng.range([0.6, 0.85]));
            add_turned_box(&mut m.enamel, c + Z * open * 0.5, [X, Y, Z], Vec3::new(0.155, 0.14, open * 0.5 + 0.01), tint)?;
            boss(&mut m.bronze, c + Z * (open + 0.03), 0.026, brass())?;
        }
    }
    let word = Inscription::new(SignFont::Noble, 2.2, 0.34).raised("Silver", 0.02, brass())?;
    let shield = Vec3::new(0., high + 0.4, 0.05);
    add_turned_box(&mut m.enamel, shield, [X, Y, Z], Vec3::new(1.3, 0.28, 0.05), dimmed(pine(), 0.6))?;
    m.bronze.append_translated(&word, shield + Z * 0.052)?;
    let tip = Vec3::new(half - 0.25, high + 1.15, 0.75);
    beam(&mut m.bronze, tip.with_z(-0.5), tip, 0.045, iron())?;
    hung(&mut m, tip, 0.1, (5., 8.))?;
    Ok(m)
}

/// The weigh-house was built to impress: three trusses from wall to wall.
fn trusses(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_5")?;
    let mut m = Casting::default();
    let y = 6.9;
    for z in [-5.6, 2.9, 6.2] {
        let ends = BOTH.map(|s| room.wall(Vec3::new(0., y, z), X * s, 30.));
        let [Some(a), Some(b)] = ends else {
            return Err(bad("a truss of the weigh-house meets no wall"));
        };
        let tint = dimmed(pine(), k.rng.range([0.5, 0.62]));
        beam(&mut m.enamel, a - X * 0.4, b + X * 0.4, 0.38, tint)?;
        let mid = a.lerp(b, 0.5);
        let top = roof_over(&room, mid.x, z) + 0.2;
        beam(&mut m.enamel, mid, mid.with_y(top), 0.3, tint)?;
        for s in BOTH {
            beam(&mut m.enamel, mid + X * s * 3.2, mid.with_y(top - 0.7), 0.22, dimmed(tint, 0.9))?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// The great stope: what they broke out lies in heaps along its walls and
/// glitters, a lamp on a post by each. Day falls on the lowest bench.
fn stope(k: &mut Works) -> EngineResult<()> {
    for (id, most) in [("upper_bench", 3), ("middle_bench", 3), ("room_3", 4)] {
        let room = k.room(id)?;
        let mut m = Casting::default();
        for foot in k.feet(&room, 9, 1.3, 2.6).into_iter().take(most) {
            let side = foot.out.cross(Y);
            heap(&mut m, &room, foot.at, k.rng.range([1.5, 2.1]), &mut k.rng)?;
            let Some(post) = room.floor(foot.at + side * 2.2) else { continue };
            let top = post + Y * 2.75;
            beam(&mut m.enamel, post - Y * 0.4, top, 0.15, dimmed(pine(), 0.7))?;
            let tip = top - Y * 0.12 + foot.out * 0.5 - side * 0.35;
            beam(&mut m.enamel, top - Y * 0.12, tip, 0.09, dimmed(pine(), 0.7))?;
            hung(&mut m, tip, 0.1, (11., 13.))?;
            m.stops.push((post + Y * 1.2, Vec3::new(0.12, 1.3, 0.12)));
        }
        if id == "room_3" {
            m.lamps.push((Y * 11.5, rgb(188, 216, 255), 48., 30.));
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

/// Broken stone, `wide` round `mid`; every fourth piece has a bright face.
fn heap(m: &mut Casting, room: &Room, mid: Vec3, wide: f32, rng: &mut Rng) -> EngineResult<()> {
    let (high, seed) = (wide * 0.62, rng.next_u64());
    // Grit fills the heap and every stone lies on it.
    drift(&mut m.stone, mid, [wide, wide], high, seed, [dimmed(grey(), 0.8), dimmed(grey(), 0.6)])?;
    for i in 0..46 {
        let ring = 1 + (rng.f32().sqrt() * (DRIFT_RINGS - 1) as f32) as usize;
        let top = drift_top(mid, [wide, wide], high, seed, [ring, rng.next_u64() as usize % DRIFT_ROUND]);
        let Some(floor) = room.floor(top) else { continue };
        let size = rng.range([0.12, 0.34]);
        let half = Vec3::new(size, size * rng.range([0.5, 0.8]), size * rng.range([0.6, 0.95]));
        let (into, tint) = if i % 4 == 0 { (&mut m.lens, rgb(226, 236, 250)) } else { (&mut m.stone, grey()) };
        block(into, top.with_y(top.y.max(floor.y)) + Y * size * 0.15, tumbled(45., rng), half, tint, SPLIT, rng)?;
    }
    m.stops.push((mid + Y * high * 0.4, Vec3::new(wide * 0.62, high * 0.42, wide * 0.62)));
    Ok(())
}
