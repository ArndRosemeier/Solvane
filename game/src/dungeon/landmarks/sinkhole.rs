//! The Drowning Sink: water that finds its way down a shaft from ledge to
//! ledge, the room the peat-cutters hid in, the bowls they set out for the
//! Sleeper, the heap of oaks Old Swallow lies under, and the boats a troll
//! woman plaits for the jellies she calls her children. (`drowned` has the
//! black oaks, the eye of the fen and her island.)
use super::forms::dimmed;
use super::hewn::{axes, block, stone_of, SAWN, SPLIT};
use super::room::Room;
use super::works::{foot_along, rope, Onto, Stream, Works};
use super::*;
use solvane_areas::noise::Rng;

/// The ledges of the shaft over its floor, from the top (`form.ledges`).
const LEDGES: [f32; 2] = [18., 9.];

fn oak() -> Color {
    rgb(96, 84, 74)
}
fn pole() -> Color {
    rgb(150, 128, 104)
}
fn reed() -> Color {
    rgb(196, 180, 128)
}
/// The light of what drifts in the mere.
fn jelly() -> Color {
    rgb(96, 206, 255)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    shaft_falls(&mut k)?;
    cutters_store(&mut k)?;
    bowls(&mut k)?;
    oak_jam(&mut k)?;
    small_boats(&mut k)?;
    Ok(k.art)
}

/// A place in the world as the room has it.
fn within(room: &Room, x: f32, z: f32) -> Vec3 {
    let p = room.place().to_matrix().inverse().transform_point3(Vec3::new(x, room.place().position.y, z));
    p.with_y(0.)
}

/// One stream down the shaft in three steps, over a notch it has cut into each
/// ledge, and drips that fall the whole way from the hole in the roof.
fn shaft_falls(k: &mut Works) -> EngineResult<()> {
    let room = k.room("sinkhole")?;
    let mut m = Casting::default();
    let dir = -X;
    let side = Z;
    let mut from = room.wall(Y * (LEDGES[0] + 5.2), X, 40.).ok_or_else(|| bad("the shaft needs a wall to run down"))?;
    let mut wide = 0.9;
    for below in [LEDGES[0], LEDGES[1], 0.] {
        // A tongue of slate that holds the lip clear of the wall under it, between two stones.
        let c = from + dir * 0.15 - Y * 0.26;
        block(&mut m.stone, c, axes(90.), Vec3::new(wide * 0.5 + 0.5, 0.2, 1.1), rgb(196, 208, 214), SPLIT, &mut k.rng)?;
        for e in BOTH {
            let stone = c + side * e * (wide * 0.5 + 0.36) + Y * 0.34;
            block(&mut m.stone, stone, axes(90. + e * 9.), Vec3::new(0.3, 0.3, 0.9), rgb(214, 222, 226), SPLIT, &mut k.rng)?;
        }
        let lip = c + dir * 1.06 + Y * 0.24;
        let land = room.wall(lip + dir * 1.1, -Y, 14.).map_or(below, |p| p.y);
        k.pour(&room, Stream { lip, dir, width: wide, speed: 0.8, fed: true, onto: Onto::Solid(lip.y - land - 0.04) })?;
        wide += 0.35;
        if below > 0. {
            // The next lip is the edge of the ledge this one lands on.
            let mut edge = lip.with_y(below + 0.8);
            while room.wall(edge, -Y, 2.5).is_some() {
                edge += dir * 0.1;
            }
            from = edge.with_y(below + 0.02) - dir * 0.9;
        }
    }
    for (x, z) in [(3.2, 3.6), (-2.6, 1.4), (1., -4.2)] {
        let lip = Vec3::new(x, room.size.y - 1.6, z);
        let Some(land) = room.wall(lip, -Y, 40.) else { continue };
        k.pour(&room, Stream { lip, dir: X, width: 0.3, speed: 0.3, fed: false, onto: Onto::Solid(lip.y - land.y - 0.04) })?;
    }
    k.lay(m, vec![room.place()])
}

/// Sods stacked to dry that never dried, a bunk, and the long spades.
fn cutters_store(k: &mut Works) -> EngineResult<()> {
    let room = k.room("cutters_store")?;
    let chest = within(&room, 1398.6, 2140.6);
    let mut feet = k.feet_in(&room, 16, 0.75, 2.5);
    feet.retain(|f| f.at.distance(chest) > 1.9);
    // Nothing of it stands in anything else of it.
    let mut kept: Vec<super::works::Foot> = vec![];
    for f in feet {
        if kept.iter().all(|o| o.at.distance(f.at) > 2.1) {
            kept.push(f);
        }
    }
    if kept.len() < 3 {
        return Err(bad("the peat-cutters' room has no walls to stack against"));
    }
    let mut sods = Mesh::new();
    for (i, f) in kept.iter().enumerate() {
        let out = f.out;
        let along = Y.cross(out);
        let yaw = flat::yaw_of(out);
        match i {
            0 => bunk(k, &room, f.at + out * 0.25, yaw)?,
            1 => spades(k, &room, f.at - out * 0.3, yaw)?,
            _ => {
                let mut m = Casting::default();
                let rows = 3 + i % 3;
                for row in 0..rows {
                    for n in 0..4 {
                        let shift = if row % 2 == 0 { 0.12 } else { -0.1 };
                        let c = f.at + along * ((n as f32 - 1.5) * 0.42 + shift) + Y * (0.1 + 0.2 * row as f32);
                        let h = Vec3::new(0.19, 0.094, 0.3 * k.rng.range([0.88, 1.06]));
                        let tint = rgb(255, 244, 232).lerp(rgb(170, 154, 140), k.rng.f32());
                        block(&mut sods, c, axes(yaw + k.rng.range([-4., 4.])), h, tint, SPLIT, &mut k.rng)?;
                    }
                }
                m.stops.push((f.at + Y * 0.1 * rows as f32, Vec3::new(0.7, 0.1 * rows as f32, 0.7)));
                k.lay(m, vec![room.place()])?;
            }
        }
    }
    stone_of("peat_bank", 1.4, &mut sods)?;
    k.show(sods, vec![room.place()]);
    let mut m = Casting::default();
    m.lamps.push((Vec3::new(0.4, 2.4, 0.), rgb(255, 184, 110), 1.1, 7.));
    k.lay(m, vec![room.place()])
}

/// Poles on forked sticks with rushes over them, slept in for a season.
fn bunk(k: &mut Works, room: &Room, at: Vec3, yaw: f32) -> EngineResult<()> {
    let mut m = Casting::default();
    let [side, _, out] = axes(yaw);
    for (x, z) in [(-0.95, -0.36), (0.95, -0.36), (-0.95, 0.36), (0.95, 0.36)] {
        let foot = at + side * x + out * z;
        root(&mut m.enamel, [(foot - Y * 0.1, 0.05), (foot + Y * 0.28, 0.045), (foot + Y * 0.52, 0.04)], 0.4, pole())?;
    }
    for z in [-0.36, 0.36] {
        let c = at + out * z + Y * 0.42;
        root(&mut m.enamel, [(c - side * 1.12, 0.04), (c, 0.045), (c + side * 1.1, 0.035)], 0.3, pole())?;
    }
    for i in 0..46 {
        let x = -0.98 + 1.96 * i as f32 / 45.;
        let c = at + side * x + Y * (0.49 + k.rng.range([0., 0.05]));
        let skew = side * k.rng.range([-0.09, 0.09]);
        let l = k.rng.range([0.42, 0.55]);
        root(&mut m.enamel, [(c - out * l - skew, 0.02), (c + Y * 0.02, 0.027), (c + out * l + skew - Y * 0.05, 0.014)], 0.2, dimmed(reed(), k.rng.range([0.6, 1.])))?;
    }
    m.turned.push((Place::new(at.x, 0.28, at.z).with_yaw_deg(yaw), Vec3::new(1.05, 0.28, 0.45)));
    k.lay(m, vec![room.place()])
}

/// Three spades as long as a man, their blades narrow and winged, against the wall.
fn spades(k: &mut Works, room: &Room, wall: Vec3, yaw: f32) -> EngineResult<()> {
    let mut m = Casting::default();
    let [side, _, out] = axes(yaw);
    for i in 0..3 {
        let foot = wall + out * k.rng.range([0.55, 0.75]) + side * (i as f32 - 1.) * 0.4;
        // Its blade stands in the earth, wherever that is.
        let foot = room.wall(foot + Y, -Y, 2.).unwrap_or(foot) - Y * 0.09;
        let head = foot - out * 0.42 + Y * 1.95 + side * k.rng.range([-0.12, 0.12]);
        let run = (head - foot).normalize();
        root(&mut m.enamel, [(foot + run * 0.42, 0.028), (foot + run * 1.2, 0.026), (head, 0.024)], 0.15, pole())?;
        beam(&mut m.enamel, head - side * 0.12, head + side * 0.12, 0.05, pole())?;
        let flat = side.cross(run);
        block(&mut m.bronze, foot + run * 0.22, [side, run, flat], Vec3::new(0.075, 0.23, 0.012), rgb(120, 104, 92), SAWN, &mut k.rng)?;
        block(&mut m.bronze, foot + run * 0.24 + side * 0.09 + flat * 0.06, [flat, run, side], Vec3::new(0.05, 0.2, 0.011), rgb(110, 96, 86), SAWN, &mut k.rng)?;
    }
    m.stops.push((wall + out * 0.4 + Y * 0.9, Vec3::new(0.5, 0.9, 0.5)));
    k.lay(m, vec![room.place()])
}

/// Eight bowls on stones round the altar, scraped out, and a ninth before the
/// wall that nobody could reach.
fn bowls(k: &mut Works) -> EngineResult<()> {
    let room = k.room("asking_room")?;
    let mut m = Casting::default();
    let mid = within(&room, 1467.4, 2072.6);
    let mut spots: Vec<(Vec3, bool)> = (0..8)
        .map(|i| {
            let a = (82. + 35.5 * i as f32).to_radians();
            (mid + Vec3::new(a.sin(), 0., a.cos()) * 2.5, false)
        })
        .collect();
    let back = foot_along(&room, Y * 1.2, Vec3::new(-0.45, 0., -1.).normalize(), 0.7)
        .ok_or_else(|| bad("the ninth bowl needs its wall"))?;
    spots.push((back.at, true));
    for (at, full) in spots {
        let floor = room.wall(at + Y * 1.4, -Y, 2.5).map_or(0., |p| p.y);
        let at = at.with_y(floor);
        let high = if full { 0.62 } else { k.rng.range([0.24, 0.36]) };
        let wide = if full { 0.52 } else { 0.34 };
        let yaw = flat::yaw_of(mid - at) + k.rng.range([-9., 9.]);
        let h = Vec3::new(wide, high * 0.5 + 0.06, wide * 0.8);
        block(&mut m.stone, at + Y * (high * 0.5 - 0.06), axes(yaw), h, rgb(206, 214, 216), SPLIT, &mut k.rng)?;
        m.stops.push((at + Y * high * 0.6, Vec3::new(wide * 0.8, high * 0.6 + 0.1, wide * 0.8)));
        let clay = rgb(150, 92, 66).lerp(rgb(96, 70, 58), k.rng.f32());
        let foot = at + Y * (high - 0.004);
        turned(
            &mut m.enamel,
            foot,
            [(0., 0.09, 0.), (0.02, 0.1, 0.), (0.07, 0.17, 0.), (0.15, 0.225, 0.), (0.16, 0.215, 0.), (0.15, 0.2, 0.), (0.07, 0.14, 0.), (0.035, 0.02, 0.)],
            18,
            clay,
        )?;
        if full {
            turned(&mut m.enamel, foot + Y * 0.02, [(0.05, 0.16, 0.), (0.12, 0.185, 0.), (0.16, 0.1, 0.), (0.175, 0.01, 0.)], 14, rgb(66, 54, 40))?;
            m.lamps.push((at + Y * 1.7 + back.out * 0.8, rgb(255, 190, 120), 1.6, 6.));
        } else {
            // What was in it lies black about it.
            for _ in 0..7 {
                let a = k.rng.range([0., TAU]);
                let p = foot + Vec3::new(a.sin(), 0., a.cos()) * k.rng.range([0.05, 0.12]) + Y * 0.05;
                boss(&mut m.enamel, p, 0.014, rgb(48, 40, 32))?;
            }
        }
    }
    k.lay(m, vec![room.place()])
}

/// The black oaks the water brought down and left across the end of the room.
fn oak_jam(k: &mut Works) -> EngineResult<()> {
    let room = k.room("log_jam")?;
    let look = (within(&room, 1536.2, 2127.) - within(&room, 1534., 2118.)).normalize();
    let foot = foot_along(&room, Y * 1.2, look, 1.3).ok_or_else(|| bad("the oaks need a wall to lie at"))?;
    let along = Y.cross(foot.out);
    let mut m = Casting::default();
    let mut log = |k: &mut Works, c: Vec3, way: Vec3, long: f32, r: f32| {
        let tint = dimmed(oak(), k.rng.range([0.6, 1.15]));
        let bend = Y * k.rng.range([-0.05, 0.08]);
        root(&mut m.enamel, [(c - way * long * 0.5, r * 1.1), (c - way * long * 0.1 + bend, r), (c + way * long * 0.5, r * 0.72)], 0.6, tint)?;
        for _ in 0..3 {
            let from = c + way * long * k.rng.range([-0.35, 0.45]);
            let turn = k.rng.range([0., TAU]);
            let arm = (foot.out * turn.cos() + Y * turn.sin().abs() + way * 0.5).normalize();
            let l = k.rng.range([0.5, 1.3]);
            root(&mut m.enamel, [(from, r * 0.34), (from + arm * l * 0.5, r * 0.22), (from + arm * l + Y * 0.08, r * 0.05)], 0.5, tint)?;
        }
        Ok::<_, EngineError>(())
    };
    let r = 0.36;
    for (row, n) in [3, 2, 1].into_iter().enumerate() {
        for i in 0..n {
            let out = foot.out * ((i as f32 - (n - 1) as f32 * 0.5) * r * 2.05);
            let skew = k.rng.range([-0.13, 0.13]);
            let way = (along + foot.out * skew + Y * k.rng.range([-0.02, 0.05])).normalize();
            let c = foot.at + out + Y * (r * 0.8 + row as f32 * r * 1.7) + along * k.rng.range([-0.5, 0.5]);
            let long = k.rng.range([4.2, 5.8]);
            let thick = r * k.rng.range([0.82, 1.]);
            log(k, c, way, long, thick)?;
        }
    }
    // Two that came down end on and lean on the heap.
    for e in BOTH {
        let way = (Y * 0.8 + along * e * 0.55 - foot.out * 0.35).normalize();
        log(k, foot.at + along * e * 1.2 + foot.out * 0.75 + Y * 1.2, way, 4.4, 0.24)?;
    }
    let yaw = flat::yaw_of(foot.out);
    m.turned.push((Place::new(foot.at.x, 0.9, foot.at.z).with_yaw_deg(yaw), Vec3::new(2.5, 0.9, 1.05)));
    k.lay(m, vec![room.place()])
}

/// Boats plaited of reeds, the smallest as long as an arm, the last one large
/// enough for a child. In each lies a light.
fn small_boats(k: &mut Works) -> EngineResult<()> {
    const BOATS: usize = 7;
    let room = k.room("nursery")?;
    let taken = [within(&room, 1646.4, 2142.4), within(&room, 1647.6, 2147.)];
    let door = within(&room, 1628., 2149.).normalize();
    let start = flat::yaw_of(taken[0]);
    let mut m = Casting::default();
    let mut laid: Vec<(Vec3, f32)> = vec![];
    for step in 0..120 {
        if laid.len() == BOATS {
            break;
        }
        let long = 0.62 + 0.24 * laid.len() as f32;
        let yaw = start + 3. * step as f32;
        let [_, _, look] = axes(yaw);
        if look.dot(door) > 0.72 {
            continue;
        }
        let Some(foot) = foot_along(&room, Y * 0.9, look, 0.45 + long * 0.28) else { continue };
        let free = laid.iter().all(|(p, l)| p.distance(foot.at) > (l + long) * 0.42 + 0.25);
        if !free || taken.iter().any(|t| t.distance(foot.at) < 0.75 + long * 0.5) {
            continue;
        }
        let Some(floor) = room.wall(foot.at + Y, -Y, 2.) else { continue };
        let at = foot.at.with_y(floor.y);
        // Their bows look at the middle of the room, where she sits.
        reed_boat(&mut m, at, flat::yaw_of(foot.out) + k.rng.range([-16., 16.]), long, &mut k.rng)?;
        laid.push((foot.at, long));
    }
    if laid.len() < BOATS {
        return Err(bad(format!("the nursery holds {} boats of {BOATS}", laid.len())));
    }
    // A string of shells and glass from wall to wall over them.
    let across = axes(flat::yaw_of(door))[0];
    if let (Some(a), Some(b)) = (room.wall(Y * 3.1, across, 12.), room.wall(Y * 3.1, -across, 12.)) {
        rope(&mut m.enamel, a + across * 0.2, b - across * 0.2, 0.5, 0.012)?;
        for i in 1..12 {
            let t = i as f32 / 12.;
            let p = a.lerp(b, t) - Y * 0.5 * 4. * t * (1. - t);
            let l = k.rng.range([0.15, 0.4]);
            rope(&mut m.enamel, p, p - Y * l, 0., 0.006)?;
            let tint = [rgb(214, 206, 190), rgb(120, 170, 160), rgb(190, 160, 150)][i % 3];
            turned(&mut m.lens, p - Y * (l + 0.1), [(0., 0.004, 0.), (0.03, 0.04, 0.), (0.07, 0.035, 0.), (0.11, 0.008, 0.)], 8, tint)?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// A hull of bundles of reed bound with cord, open above, a jelly's light in it.
fn reed_boat(m: &mut Casting, at: Vec3, yaw: f32, long: f32, rng: &mut Rng) -> EngineResult<()> {
    let [side, _, ahead] = axes(yaw);
    let half = long * 0.5;
    let [wide, deep] = [long * 0.2, long * 0.19];
    let r = long * 0.032;
    // Its ends draw in and rise.
    let spot = |t: f32, u: f32| {
        let w = wide * (1. - t * t).max(0.).sqrt();
        let a = u * PI * 0.5;
        at + ahead * t * half + side * w * a.sin() + Y * (r + deep * (1. - a.cos()) + long * 0.16 * t.abs().powi(3))
    };
    const BUNDLES: i32 = 5;
    for i in -BUNDLES..=BUNDLES {
        let u = i as f32 / BUNDLES as f32;
        let path = [-1., -0.72, -0.36, 0., 0.36, 0.72, 1.].map(|t: f32| (spot(t, u), r * (1.25 - 0.75 * t.abs().powi(4))));
        root(&mut m.enamel, path, 0.12, dimmed(reed(), rng.range([0.62, 1.02])))?;
    }
    for t in [-0.7, -0.35, 0., 0.35, 0.7] {
        let band = [-1.04, -0.6, -0.2, 0.2, 0.6, 1.04].map(|u: f32| {
            let p = spot(t, u);
            let away = side * u * r * 0.9 - Y * r * 0.9 * (1. - u.abs());
            (p + away, r * 0.42)
        });
        root(&mut m.enamel, band, 0., rgb(104, 84, 60))?;
    }
    // High enough to be seen over its side.
    let bed = at + Y * (r * 2. + deep * 0.5);
    let g = long * 0.075;
    turned(&mut m.light, bed, [(0., g * 0.6, 0.), (g * 0.5, g * 1.2, 0.), (g * 1.1, g, 0.), (g * 1.5, g * 0.4, 0.), (g * 1.6, 0.002, 0.)], 12, dimmed(jelly(), 0.55))?;
    m.lamps.push((bed + Y * (0.25 + long * 0.2), jelly(), 0.35 + 0.4 * long, 2.2 + long));
    m.turned.push((Place::new(at.x, at.y + deep * 0.6, at.z).with_yaw_deg(yaw), Vec3::new(wide * 0.8, deep * 0.6 + 0.02, half * 0.72)));
    Ok(())
}
