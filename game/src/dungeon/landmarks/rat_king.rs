//! The rats under the market (docs/dungeons/underways_drains.md): what they carried off, what they
//! lie on, and the shaft below the street grate where all of it comes from. Nothing here was built;
//! it was dropped, dragged and gnawed. The mudlark's room behind the clean wall is the exception.
use super::cooper_den::{caged_flame, oak, old_iron, spot};
use super::forms::{dimmed, hoop, lathe};
use super::room::Room;
use super::works::{decking, drift, drift_top, foot_along, jar, Loose, Works, DRIFT_RINGS, DRIFT_ROUND};
use super::*;

fn brass() -> Color {
    rgb(222, 172, 92)
}
fn silver() -> Color {
    rgb(206, 208, 204)
}
fn cheese() -> Color {
    rgb(232, 178, 78)
}
fn straw() -> [Color; 2] {
    [rgb(196, 164, 98), rgb(132, 104, 62)]
}
/// Daylight that has come down twenty metres of brick.
fn day() -> Color {
    rgb(186, 208, 222)
}

pub(super) fn furnish(k: &mut Works) -> EngineResult<()> {
    gnawed(k)?;
    larder(k)?;
    nursery(k)?;
    hall(k)?;
    sump(k)?;
    mudlark(k)
}

/// A direction on the floor.
fn heading(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0., a.sin())
}

/// `p` set down on the rock that is really there; none over a hole or in a wall.
fn down(room: &Room, p: Vec3) -> Option<Vec3> {
    [0., -0.3, -0.55].iter().find_map(|y| room.floor(p + Y * *y))
}

/// Forty years of trodden straw and worse. The brick shows where feet run.
fn filth(k: &mut Works, room: &Room) -> EngineResult<impl Fn(Vec3) -> f32> {
    Loose { stone: ("trodden_earth", 2.6), tints: [rgb(226, 206, 170), rgb(158, 142, 116)], deep: [0.035, -0.12, 0.15], waves: 0.36, line: &[] }.over(k, room)
}

/// Loose straw round `c`, thinner outward, on what lies `over` the floor.
fn litter_on(k: &mut Works, room: &Room, m: &mut Mesh, over: &impl Fn(Vec3) -> f32, c: Vec3, reach: f32, n: usize) -> EngineResult<()> {
    for _ in 0..n {
        let p = c + heading(k.rng.f32() * TAU) * reach * k.rng.f32().powf(0.7);
        let d = heading(k.rng.f32() * TAU) * k.rng.range([0.1, 0.24]);
        let tint = straw()[0].lerp(straw()[1], k.rng.f32());
        let Some(p) = down(room, p) else { continue };
        let p = p.with_y(p.y.max(over(p)));
        beam(m, p - d - Y * 0.05, p + d + Y * k.rng.range([0.02, 0.06]), 0.014, tint)?;
    }
    Ok(())
}

/// Straw on the bare floor.
fn litter(k: &mut Works, room: &Room, m: &mut Mesh, c: Vec3, reach: f32, n: usize) -> EngineResult<()> {
    litter_on(k, room, m, &|_| -1., c, reach, n)
}

/// Bricks that teeth have loosened, lying about the hole they came out of.
fn bricks(k: &mut Works, room: &Room, m: &mut Casting, c: Vec3, reach: f32, n: usize) -> EngineResult<()> {
    for _ in 0..n {
        let p = c + heading(k.rng.f32() * TAU) * reach * k.rng.range([0.35, 1.]);
        let along = heading(k.rng.f32() * TAU);
        let up = (Y + along * k.rng.range([-0.3, 0.3])).normalize();
        let along = (along - up * along.dot(up)).normalize();
        let half = Vec3::new(k.rng.range([0.09, 0.15]), 0.045, 0.07);
        let Some(p) = down(room, p) else { continue };
        add_turned_box(&mut m.stone, p + Y * 0.025, [along, up, along.cross(up)], half, dimmed(rgb(150, 98, 78), k.rng.range([0.6, 1.])))?;
    }
    Ok(())
}

/// A spoon lying along `d`, its bowl at `p`.
fn spoon(m: &mut Mesh, p: Vec3, d: Vec3, up: Vec3, tint: Color) -> EngineResult<()> {
    rib(m, [(p - d * 0.07, 0.016), (p, 0.046), (p + d * 0.07, 0.018)], tint)?;
    beam(m, p + d * 0.06, p + d * 0.36 + up * 0.03, 0.02, tint)
}

/// A round cheese on its rim or flat: its middle at `c`, its faces along `axis`.
fn wheel(m: &mut Casting, c: Vec3, axis: Vec3, r: f32, thick: f32, tint: Color) -> EngineResult<()> {
    let axis = axis.normalize();
    let side = if axis.y.abs() > 0.9 { X } else { axis.cross(Y).normalize() };
    let rim = dimmed(tint, 0.72);
    let profile = [(-0.5, 0.004, 0.), (-0.5, r * 0.93, 0.), (-0.3, r, 0.), (0.3, r, 0.), (0.5, r * 0.93, 0.), (0.5, 0.004, 0.)].map(|(t, r, z)| (t * thick, r, z));
    lathe(&mut m.lens, c, [axis, side], &profile, 24, |i| if i % 7 < 5 { rim } else { dimmed(tint, 0.8) })?;
    // The cut a tooth began: pale holes on the face.
    for s in BOTH {
        for i in 0..5 {
            let a = heading(i as f32 * 2.4 + s);
            let p = c + axis * (s * (thick * 0.5 + 0.002)) + (side * a.x + axis.cross(side) * a.z) * r * (0.25 + 0.12 * i as f32);
            lathe(&mut m.cloth, p, [axis * s, side], &[(0., 0.018 + 0.006 * i as f32, 0.), (0.004, 0.002, 0.)], 8, |_| dimmed(tint, 1.18))?;
        }
    }
    Ok(())
}

/// What fell through a street grate in forty years, thrown on a heap: `at`, `half`, `high`, `seed` as in [`drift`].
fn finds(k: &mut Works, m: &mut Casting, heap: (Vec3, [f32; 2], f32, u64), n: usize) -> EngineResult<()> {
    let (at, half, high, seed) = heap;
    for i in 0..n {
        let ring = 1 + (k.rng.f32().sqrt() * (DRIFT_RINGS - 2) as f32) as usize;
        let spoke = (k.rng.f32() * DRIFT_ROUND as f32) as usize % DRIFT_ROUND;
        let [here, over, side] = [[ring, spoke], [ring - 1, spoke], [ring, spoke + 1]].map(|s| drift_top(at, half, high, seed, s));
        let up = (side - here).cross(over - here).normalize();
        let up = if up.y < 0. { -up } else { up };
        let t = [k.rng.f32() * 0.9, k.rng.f32() * 0.9];
        let t = if t[0] + t[1] > 1. { [1. - t[0], 1. - t[1]] } else { t };
        let p = here + (over - here) * t[0] + (side - here) * t[1] + up * 0.012;
        let d = heading(k.rng.f32() * TAU);
        let d = (d - up * d.dot(up)).normalize();
        let metal = if i % 3 == 0 { silver() } else { brass() };
        let metal = dimmed(metal, k.rng.range([0.66, 1.05]));
        match i % 9 {
            0 | 3 | 6 => spoon(&mut m.bronze, p, d, up, metal)?,
            1 | 4 | 5 | 7 => {
                let r = k.rng.range([0.04, 0.075]);
                lathe(&mut m.bronze, p, [(up + d * 0.35).normalize(), d.cross(up).normalize()], &[(-0.005, r, 0.), (0.005, r, 0.), (0.006, 0.002, 0.)], 10, |_| metal)?;
            }
            2 => hoop(&mut m.bronze, p + up * 0.02, d, d.cross(up), k.rng.range([0.04, 0.08]), 0.014, metal)?,
            _ => {
                let glass = [rgb(84, 132, 168), rgb(168, 62, 58), rgb(96, 148, 96)][i / 9 % 3];
                rib(&mut m.lens, [(p, 0.034), (p + up * 0.05, 0.056), (p + up * 0.1, 0.02)], glass)?;
            }
        }
    }
    Ok(())
}

/// A street lamp that did not go out when they rolled it away. It lies where they left it.
fn stolen_lamp(k: &mut Works, m: &mut Casting, room: &Room, foot: Vec3) -> EngineResult<()> {
    let foot = down(room, foot).ok_or_else(|| bad("a stolen lamp of the rats needs a floor"))?;
    let p = foot + Y * 0.26;
    caged_flame(m, p)?;
    let ring = p + Y * 0.42;
    m.chain(ring, ring + Vec3::new(0.16, -0.7, 0.1), 0.1, old_iron())?;
    bricks(k, room, m, foot, 0.7, 5)?;
    Ok(())
}

/// Where they come out: the hole beside the sluices, and the top of the way to the court.
fn gnawed(k: &mut Works) -> EngineResult<()> {
    for (id, spots) in [("sluices", vec![(-1539.6, 3512.4, 1.7)]), ("court", vec![(-1486., 3522.4, 1.6)])] {
        let room = k.room(id)?;
        let mut m = Casting::default();
        for (x, z, reach) in spots {
            let c = spot(&room, x, z);
            bricks(k, &room, &mut m, c, reach, 26)?;
            litter(k, &room, &mut m.cloth, c, reach * 1.3, 60)?;
            for i in 0..3 {
                let d = heading(i as f32 * 2.1 + x);
                if let Some(p) = down(&room, c + d * (0.5 + 0.3 * i as f32)) {
                    spoon(&mut m.bronze, p + Y * 0.012, d.cross(Y), Y, brass())?;
                }
            }
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

/// Cora Cork's cheese, mostly.
fn larder(k: &mut Works) -> EngineResult<()> {
    let room = k.room("king_larder")?;
    let mut m = Casting::default();
    // A leaning row along the south wall, a stack in the corner, and one that got away.
    for (x, z, look) in [(-1529.3, 3514.6, -X), (-1520.3, 3508.6, X)] {
        let Some(foot) = foot_along(&room, spot(&room, x, z) + Y * 0.8, look, 0.3) else { continue };
        let side = Y.cross(foot.out);
        for i in 0..5 {
            let r = k.rng.range([0.36, 0.5]);
            let c = foot.at + side * (0.34 * i as f32 - 0.34) + foot.out * (0.06 * i as f32) + Y * (r - 0.02);
            wheel(&mut m, c, foot.out + side * 0.5 + Y * 0.3, r, 0.17, dimmed(cheese(), k.rng.range([0.8, 1.05])))?;
        }
        m.stops.push((foot.at + Y * 0.4, Vec3::new(0.5, 0.4, 0.5)));
    }
    let stack = spot(&room, -1520.6, 3513.4);
    for i in 0..4 {
        let c = stack + Vec3::new(0.05 * (i % 2) as f32, 0.09 + 0.175 * i as f32, 0.04 * i as f32);
        wheel(&mut m, c, Y, 0.4 - 0.02 * i as f32, 0.17, dimmed(cheese(), 0.8 + 0.07 * i as f32))?;
    }
    m.stops.push((stack + Y * 0.35, Vec3::new(0.36, 0.35, 0.36)));
    let floor = spot(&room, -1525., 3511.4);
    let over = filth(k, &room)?;
    litter_on(k, &room, &mut m.cloth, &over, floor, 4.8, 700)?;
    bones(k, &room, &mut m, &over, floor, 4.6, 60)?;
    let lamp = spot(&room, -1527.6, 3515.6);
    stolen_lamp(k, &mut m, &room, lamp)?;
    k.lay(m, vec![room.place()])
}

/// Small bones, gnawed at both ends.
fn bones(k: &mut Works, room: &Room, m: &mut Casting, over: &impl Fn(Vec3) -> f32, c: Vec3, reach: f32, n: usize) -> EngineResult<()> {
    for _ in 0..n {
        let p = c + heading(k.rng.f32() * TAU) * reach * k.rng.f32().sqrt();
        let Some(p) = down(room, p).map(|p| p.with_y(p.y.max(over(p)) + 0.004)) else { continue };
        let d = heading(k.rng.f32() * TAU) * k.rng.range([0.05, 0.13]);
        let tint = dimmed(rgb(206, 194, 164), k.rng.range([0.7, 1.]));
        rib(&mut m.stone, [(p - d, 0.02), (p - d * 0.7, 0.012), (p + d * 0.7, 0.012), (p + d, 0.02)], tint)?;
    }
    Ok(())
}

/// Straw to the knee, trodden into hollows round the nests.
fn nursery(k: &mut Works) -> EngineResult<()> {
    let room = k.room("king_brood")?;
    let mut beds = Mesh::new();
    for (i, (x, z, r, h)) in [(-1523.4, 3489.4, 2.1, 0.34), (-1516.4, 3489.4, 1.9, 0.32), (-1520., 3488.4, 2.3, 0.5), (-1524.6, 3493.6, 1.5, 0.3), (-1520.4, 3491.8, 2., 0.16)].into_iter().enumerate() {
        drift(&mut beds, spot(&room, x, z), [r, r * 0.8], h, 611 + i as u64, straw())?;
    }
    finish::cloth()?.apply_triplanar(&mut beds)?;
    k.show(beds, vec![room.place()]);
    let mut m = Casting::default();
    let mid = spot(&room, -1520., 3491.);
    let over = filth(k, &room)?;
    litter_on(k, &room, &mut m.cloth, &over, mid, 5.6, 900)?;
    bones(k, &room, &mut m, &over, mid, 4.6, 14)?;
    // Rags, each a different town's washing.
    for i in 0..9 {
        let p = mid + heading(k.rng.f32() * TAU) * k.rng.range([1.6, 4.8]);
        let Some(p) = down(&room, p).map(|p| p + Y * 0.015) else { continue };
        let d = heading(k.rng.f32() * TAU) * 0.24;
        let tint = dimmed([rgb(142, 62, 58), rgb(72, 92, 118), rgb(172, 158, 128)][i % 3], k.rng.range([0.6, 0.95]));
        rib(&mut m.cloth, [(p - d, 0.05), (p + Y * 0.02, 0.085), (p + d, 0.04)], tint)?;
    }
    let lamp = spot(&room, -1514.7, 3490.4);
    stolen_lamp(k, &mut m, &room, lamp)?;
    k.lay(m, vec![room.place()])
}

/// The heap he lies before, and everything on it.
fn hall(k: &mut Works) -> EngineResult<()> {
    let room = k.room("king_hall")?;
    let at = spot(&room, -1497.2, 3513.3);
    let heap = (at, [3.9, 2.7], 1.5, 702);
    // Thrown down in three goes, so it slumps and does not stand to a point.
    let goes = [heap, (at + Vec3::new(0.9, 0., 0.9), [2.7, 2.2], 1.9, 703), (at + Vec3::new(-2.7, 0., 0.6), [2.6, 2.], 1.05, 704)];
    let mut hill = Mesh::new();
    for (at, half, high, seed) in goes {
        drift(&mut hill, at, half, high, seed, [rgb(150, 112, 66), rgb(84, 68, 54)])?;
    }
    finish::carved()?.apply_scaled(&mut hill, 0.9)?;
    k.show(hill, vec![room.place()]);
    let mut beds = Mesh::new();
    for (i, (x, z, r, h)) in [(-1501.6, 3511.6, 2.2, 0.26), (-1494.2, 3509.2, 1.6, 0.2), (-1505.8, 3509.8, 1.5, 0.16), (-1497.6, 3509.9, 1.9, 0.2), (-1503.8, 3502.8, 1.4, 0.18)].into_iter().enumerate() {
        drift(&mut beds, spot(&room, x, z), [r, r * 0.7], h, 641 + i as u64, straw())?;
    }
    finish::cloth()?.apply_triplanar(&mut beds)?;
    k.show(beds, vec![room.place()]);
    let mut m = Casting::default();
    for (heap, n) in goes.into_iter().zip([420, 300, 230]) {
        finds(k, &mut m, heap, n)?;
    }
    // The large pieces: cheeses, a boot, and the lamp from the corner of Copper Street.
    let on = |ring: usize, spoke: usize| drift_top(heap.0, heap.1, heap.2, heap.3, [ring, spoke]);
    for (ring, spoke, r) in [(4, 13, 0.36), (5, 16, 0.3), (3, 19, 0.33)] {
        wheel(&mut m, on(ring, spoke) + Y * 0.1, Vec3::new(0.3, 1., -0.4), r, 0.16, cheese())?;
    }
    let boot = on(4, 17) + Y * 0.06;
    let leather = rgb(74, 50, 38);
    rib(&mut m.cloth, [(boot + Vec3::new(0.24, 0.02, -0.1), 0.05), (boot + Vec3::new(0.1, 0.03, -0.04), 0.075), (boot, 0.085)], leather)?;
    rib(&mut m.cloth, [(boot, 0.085), (boot + Vec3::new(-0.05, 0.2, 0.04), 0.085), (boot + Vec3::new(-0.09, 0.4, 0.09), 0.105)], leather)?;
    let crest = on(0, 0);
    let pole = crest + Vec3::new(0.5, -0.5, 0.2);
    let tip = crest + Vec3::new(-0.35, 1.5, -0.35);
    beam(&mut m.bronze, pole, tip, 0.08, old_iron())?;
    beam(&mut m.bronze, tip, tip + Vec3::new(-0.35, 0.03, -0.3), 0.05, old_iron())?;
    caged_flame(&mut m, tip + Vec3::new(-0.35, -0.42, -0.3))?;
    m.lamps.push((crest + Vec3::new(-1.2, 1.4, -2.4), rgb(255, 196, 120), 4.6, 13.));
    // Bent spoons stand round its foot like a fence, bowls up.
    for i in 0..34 {
        let a = TAU * i as f32 / 34.;
        let d = heading(a);
        let p = at + Vec3::new(d.x * heap.1[0], 0., d.z * heap.1[1]) * 1.16;
        let Some(p) = room.floor(p) else { continue };
        let lean = d * k.rng.range([0.05, 0.16]) + d.cross(Y) * k.rng.range([-0.08, 0.08]);
        let top = p + Y * k.rng.range([0.4, 0.66]) + lean;
        beam(&mut m.bronze, p - Y * 0.03, top, 0.022, dimmed(brass(), 0.8))?;
        rib(&mut m.bronze, [(top - Y * 0.01, 0.016), (top + Y * 0.07, 0.046), (top + Y * 0.14, 0.016)], if i % 3 == 0 { silver() } else { brass() })?;
    }
    let mid = spot(&room, -1500., 3507.);
    let over = filth(k, &room)?;
    litter_on(k, &room, &mut m.cloth, &over, mid, 8.2, 1300)?;
    bones(k, &room, &mut m, &over, mid, 7., 60)?;
    let lamp = spot(&room, -1507.4, 3505.4);
    stolen_lamp(k, &mut m, &room, lamp)?;
    k.lay(m, vec![room.place()])
}

/// The bottom of the market's oldest drain. Bars far up, a pale light, and what fell this week.
fn sump(k: &mut Works) -> EngineResult<()> {
    let (room, shaft) = (k.room("king_sump")?, k.room("king_grate")?);
    let foot = spot(&room, shaft.mid.x, shaft.mid.z);
    let heap = (foot, [2.3, 2.], 0.75, 731);
    let mut hill = Mesh::new();
    drift(&mut hill, foot, heap.1, heap.2, heap.3, [rgb(116, 96, 62), rgb(72, 66, 54)])?;
    finish::carved()?.apply_scaled(&mut hill, 0.9)?;
    k.show(hill, vec![room.place()]);
    let mut m = Casting::default();
    finds(k, &mut m, heap, 210)?;
    let high = shaft.size.y - 1.2;
    for i in 0..5 {
        let off = -1. + 0.5 * i as f32;
        beam(&mut m.bronze, foot + Vec3::new(off, high, -1.5), foot + Vec3::new(off, high, 1.5), 0.09, old_iron())?;
    }
    for z in BOTH {
        beam(&mut m.bronze, foot + Vec3::new(-1.5, high - 0.06, z * 0.7), foot + Vec3::new(1.5, high - 0.06, z * 0.7), 0.08, old_iron())?;
    }
    add_turned_box(&mut m.light, foot + Y * (high + 0.5), [X, Y, Z], Vec3::new(1.2, 0.04, 1.2), day())?;
    for (y, power, reach) in [(high - 2.5, 5., 11.), (4.6, 6., 11.), (1.9, 2.6, 7.)] {
        m.lamps.push((foot + Y * y, day(), power, reach));
    }
    // A run of water keeps the walls dark, all but the patch in the east (`king_clean_wall`).
    let mid = spot(&room, -1497., 3478.6);
    let over = filth(k, &room)?;
    litter_on(k, &room, &mut m.cloth, &over, mid, 4.4, 90)?;
    bricks(k, &room, &mut m, mid, 4.4, 18)?;
    k.lay(m, vec![room.place()])
}

/// Somebody lived here before the rats grew: a shelf of sorted finds, a sieve, a lamp.
fn mudlark(k: &mut Works) -> EngineResult<()> {
    let room = k.room("king_mudlark")?;
    let mut m = Casting::default();
    if let Some(foot) = foot_along(&room, spot(&room, -1481., 3477.) + Y * 1.3, -Z, 0.24) {
        for (row, y) in [0.95f32, 1.5].into_iter().enumerate() {
            decking(&mut m.enamel, foot.at + Vec3::new(-1.3, y, 0.), foot.at + Vec3::new(1.3, y, 0.), 0.36, 0., oak(), &mut k.rng)?;
            for i in 0..6 {
                let p = foot.at + Vec3::new(-1.05 + 0.42 * i as f32, y + 0.05, 0.02 * (i % 3) as f32);
                let tint = [rgb(150, 168, 160), rgb(196, 132, 92), rgb(222, 206, 172)][(i + 2 * row) % 3];
                jar(&mut m.stone, p, 0.2 + 0.04 * ((i * 3 + row) % 4) as f32, false, tint)?;
            }
        }
        for s in BOTH {
            let p = foot.at + X * (s * 1.2);
            beam(&mut m.enamel, p - Y * 0.02, p + Y * 1.62, 0.09, dimmed(oak(), 0.7))?;
        }
        m.stops.push((foot.at + Y * 0.8, Vec3::new(1.35, 0.8, 0.2)));
    }
    // The sieve that fed a family, on its hook of an evening.
    let from = spot(&room, -1482.6, 3478.) + Y * 1.5;
    if let Some(hit) = room.wall(from, Z, 9.) {
        let c = hit - Z * 0.07 + X * 1.6;
        hoop(&mut m.enamel, c, X, Y, 0.34, 0.09, oak())?;
        for i in 0..6 {
            let t = -0.25 + 0.1 * i as f32;
            let half = (0.34f32 * 0.34 - t * t).sqrt();
            beam(&mut m.bronze, c + Vec3::new(t, -half, 0.), c + Vec3::new(t, half, 0.), 0.008, old_iron())?;
            beam(&mut m.bronze, c + Vec3::new(-half, t, 0.01), c + Vec3::new(half, t, 0.01), 0.008, old_iron())?;
        }
    }
    let lamp = spot(&room, -1483.4, 3476.2);
    caged_flame(&mut m, down(&room, lamp).unwrap_or(lamp) + Y * 0.26)?;
    k.lay(m, vec![room.place()])
}
