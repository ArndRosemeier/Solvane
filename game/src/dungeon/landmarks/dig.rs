//! Mirelle's Flooded Dig: the pit its diggers never stopped sinking, the
//! temple front they came upon lying on its side, the house behind it that
//! fell with it, and what the scholars and the diggers each kept to
//! themselves. (The shoring, the fallen columns and the mosaic of the Sea
//! Gate are [`super::graves`].)
use super::forms::{dimmed, lathe};
use super::hewn::{axes, block, SPLIT};
use super::low_shift::{coil, hung, lamp};
use super::room::Room;
use super::works::{cord, decking, drift, foot_along, jar, roof_over, rope, Works};
use super::*;
use solvane_areas::noise::Rng;

pub(super) const ID: &str = "mirelles_flooded_dig";

/// The planks the spoil goes out on, floor by floor.
const RUNWAYS: [(&str, &[[f32; 2]]); 3] = [
    ("face_head", &[[0., -7.2], [-1., -2.4], [-9.6, -4.6]]),
    ("face_bench", &[[-13.6, -2.2], [-4., 1.5], [10.6, -4.4]]),
    ("face_pit", &[[13.8, -6.4], [6., -1.5], [2.5, 6.4]]),
];

fn pine() -> Color {
    rgb(196, 160, 112)
}
fn white() -> Color {
    rgb(255, 250, 238)
}
fn clay() -> Color {
    rgb(206, 128, 84)
}
fn lamplight() -> Color {
    rgb(255, 202, 136)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    front(&mut k)?;
    house_floor(&mut k)?;
    house_ceiling(&mut k)?;
    house_sides(&mut k)?;
    house_heaps(&mut k)?;
    for id in ["face_head", "face_bench", "face_pit"] {
        bench(&mut k, id)?;
    }
    for (id, way) in RUNWAYS {
        runway(&mut k, id, way)?;
    }
    ledger(&mut k)?;
    volunteers(&mut k)?;
    kept(&mut k)?;
    for (id, at, cells) in [
        ("long_trench", [-3.4, 9.5], [2, 3]),
        ("column_hall", [-8.5, 7.], [3, 2]),
        ("face_head", [6.5, 1.], [3, 2]),
    ] {
        squares(&mut k, id, at, cells)?;
    }
    sieve(&mut k)?;
    Ok(k.art)
}

/// A mesh in the white stone of the old harbour.
fn marble(k: &mut Works, mut stone: Mesh, room: &Room) -> EngineResult<()> {
    finish::marble()?.apply_triplanar(&mut stone)?;
    k.show(stone, vec![room.place()]);
    Ok(())
}

/// A whole fluted column lying along x, from its base to its capital.
fn lying_column(m: &mut Mesh, from: Vec3, long: f32, r: f32, rng: &mut Rng) -> EngineResult<()> {
    let mut line = vec![(0., r * 1.32, 0.), (0.18, r * 1.38, 0.), (0.34, r * 1.3, 0.), (0.4, r * 1.12, 0.), (0.62, r * 1.18, 0.), (0.72, r * 1.02, 0.)];
    let drums = 4;
    for i in 0..drums {
        let at = |t: f32| 0.76 + (long - 1.7) * (i as f32 + t) / drums as f32;
        let slim = |t: f32| r * (1. - 0.13 * (i as f32 + t) / drums as f32);
        let proud = 1. + rng.range([-0.012, 0.012]);
        line.extend([(at(0.004), slim(0.) * 0.95, 0.), (at(0.02), slim(0.) * proud, r * 0.075), (at(0.98), slim(1.) * proud, r * 0.075), (at(0.996), slim(1.) * 0.95, 0.)]);
    }
    let cap = long - 0.9;
    line.extend([(cap, r * 0.94, 0.), (cap + 0.1, r * 1.02, 0.), (cap + 0.5, r * 1.36, 0.), (cap + 0.58, r * 1.46, 0.), (cap + 0.9, r * 1.46, 0.)]);
    let shades: Vec<f32> = (0..40).map(|_| rng.range([0.9, 1.])).collect();
    lathe(m, from, [-X, Y], &line, 40, |k| dimmed(white(), shades[k]))
}

/// The front of the harbour-master's temple as the sea laid it down: its
/// steps stand up on the right, its columns lie one over the other, its
/// gable points to the left, and its door is a slot as wide as it was tall.
fn front(k: &mut Works) -> EngineResult<()> {
    let room = k.room("face_pit")?;
    let mut m = Casting::default();
    let mut s = Mesh::new();
    // The wall it leans in, and the way in through its door.
    let z = room.size.z - 0.55;
    let (tall, door) = (13.9, [4., 4.6]);
    let course = |s: &mut Mesh, x: [f32; 2], y: [f32; 2], rng: &mut Rng| -> EngineResult<()> {
        let c = Vec3::new((x[0] + x[1]) * 0.5, (y[0] + y[1]) * 0.5, z + 0.3);
        let shade = 0.84 + 0.12 * rng.f32();
        block(s, c, [X, Y, Z], Vec3::new((x[1] - x[0]) * 0.488, (y[1] - y[0]) * 0.488, 0.6), dimmed(white(), shade), SPLIT, rng)
    };
    // Standing, its courses ran level: now they stand on end, side by side.
    let mut x = -6.4;
    let mut row = 0;
    while x < 6.3 {
        let next = x + 1.28;
        let mut y = if row % 2 == 0 { 0. } else { -0.9 };
        while y < tall {
            let top = y + 1.8;
            let in_door = next > -door[0] + 0.02 && x < door[0] - 0.02 && y < door[1];
            if !in_door {
                course(&mut s, [x, next], [y, top], &mut k.rng)?;
            } else if top > door[1] {
                course(&mut s, [x, next], [door[1], top], &mut k.rng)?;
            }
            y = top;
        }
        x = next;
        row += 1;
    }
    // Its door's own frame, broad and plain.
    block(&mut s, Vec3::new(0., door[1] + 0.34, z - 0.28), [X, Y, Z], Vec3::new(4.7, 0.32, 0.32), white(), SPLIT, &mut k.rng)?;
    for side in BOTH {
        let c = Vec3::new(side * (door[0] + 0.36), door[1] * 0.5, z - 0.28);
        block(&mut s, c, [X, Y, Z], Vec3::new(0.32, door[1] * 0.5, 0.32), white(), SPLIT, &mut k.rng)?;
        m.stops.push((c, Vec3::new(0.36, door[1] * 0.5, 0.5)));
    }
    // Three columns over the door; the fourth is under the floor.
    for y in [6.5, 9.3, 12.1] {
        lying_column(&mut s, Vec3::new(6.3, y, z - 1.45), 12.6, 0.82, &mut k.rng)?;
    }
    // The three steps, on edge.
    for (i, deep) in [1.5f32, 2.1, 2.7].into_iter().enumerate() {
        let mut y = -0.6 + 0.4 * i as f32;
        while y < tall {
            let long = k.rng.range([1.9, 2.7]);
            let c = Vec3::new(6.62 + 0.56 * i as f32, y + long * 0.5, z + 0.5 - deep * 0.5);
            block(&mut s, c, [X, Y, Z], Vec3::new(0.27, long * 0.49, deep * 0.5), dimmed(white(), k.rng.range([0.86, 1.])), SPLIT, &mut k.rng)?;
            y += long;
        }
    }
    m.stops.push((Vec3::new(7.18, 2.5, z - 0.7), Vec3::new(0.86, 2.5, 1.3)));
    gable(&mut s, z, tall, &mut k.rng)?;
    m.stops.push((Vec3::new(-7.5, 2.5, z - 0.6), Vec3::new(1.15, 2.5, 1.2)));
    marble(k, s, &room)?;
    // Light on it from two poles the diggers set there: they look at nothing.
    for x in [-10.5, 9.8] {
        pole(&mut m, Vec3::new(x, 0., z - 5.2), 3.6, -Z, (26., 17.))?;
    }
    k.lay(m, vec![room.place()])
}

/// The beams over the columns and the gable, all of it standing on end.
fn gable(s: &mut Mesh, z: f32, tall: f32, rng: &mut Rng) -> EngineResult<()> {
    for (i, (x, wide, deep)) in [(-6.75, 0.42, 2.3), (-7.7, 0.48, 2.05), (-8.45, 0.26, 2.75)].into_iter().enumerate() {
        let mut y = -0.7 + 0.5 * i as f32;
        while y < tall {
            let long = rng.range([2., 3.1]);
            block(s, Vec3::new(x, y + long * 0.5, z + 0.5 - deep * 0.5), [X, Y, Z], Vec3::new(wide, long * 0.49, deep * 0.5), dimmed(white(), rng.range([0.88, 1.])), SPLIT, rng)?;
            y += long;
        }
    }
    // Small upright grooves on the middle one, three and three.
    for i in 0..9 {
        for j in 0..3 {
            let y = 0.7 + 1.5 * i as f32 + 0.22 * j as f32;
            beam(s, Vec3::new(-8.1, y, z - 1.6), Vec3::new(-7.32, y, z - 1.6), 0.11, white())?;
        }
    }
    let (mid, half, point) = (tall * 0.5, tall * 0.5 - 0.2, -14.2);
    // The field of the gable, in slabs that grow short towards its point.
    let slabs = 6;
    for i in 0..slabs {
        let (a, b) = (i as f32 / slabs as f32, (i + 1) as f32 / slabs as f32);
        let x = |t: f32| -8.7 + (point + 8.7) * t;
        let high = half * (1. - b);
        if high < 0.4 {
            continue;
        }
        let c = Vec3::new((x(a) + x(b)) * 0.5, mid, z + 0.15);
        block(s, c, [X, Y, Z], Vec3::new((x(a) - x(b)) * 0.49, high, 0.5), dimmed(white(), rng.range([0.82, 0.95])), SPLIT, rng)?;
    }
    for side in BOTH {
        let (a, b) = (Vec3::new(-8.7, mid + side * half, z - 0.75), Vec3::new(point, mid + side * 0.2, z - 0.75));
        let run = b - a;
        let n = 5;
        for i in 0..n {
            let c = a + run * ((i as f32 + 0.5) / n as f32);
            let along = run.normalize();
            block(s, c, [along, Z.cross(along), Z], Vec3::new(run.length() / n as f32 * 0.49, 0.36, 1.1), white(), SPLIT, rng)?;
        }
    }
    // A round shield in the field, and the anchor of the harbour on it.
    let at = Vec3::new(-10.4, mid, z - 0.5);
    lathe(s, at + Z * 0.3, [-Z, Y], &[(0., 1.5, 0.), (0.35, 1.5, 0.), (0.4, 1.35, 0.), (0.3, 1.2, 0.)], 28, |_| white())?;
    beam(s, at + X * 0.9 - Z * 0.12, at - X * 0.8 - Z * 0.12, 0.2, white())?;
    beam(s, at - X * 0.45 - Y * 0.55 - Z * 0.12, at - X * 0.45 + Y * 0.55 - Z * 0.12, 0.16, white())?;
    for side in BOTH {
        beam(s, at + X * 0.85 - Z * 0.12, at + X * 0.35 + Y * side * 0.85 - Z * 0.12, 0.18, white())?;
    }
    Ok(())
}

/// A pole with a lantern on its arm.
fn pole(m: &mut Casting, foot: Vec3, high: f32, arm: Vec3, light: (f32, f32)) -> EngineResult<()> {
    let top = foot + Y * high;
    beam(&mut m.enamel, foot - Y * 0.4, top + Y * 0.15, 0.13, pine())?;
    beam(&mut m.enamel, top - arm * 0.15, top + arm * 0.75, 0.09, pine())?;
    beam(&mut m.enamel, top - Y * 0.55, top + arm * 0.5, 0.07, dimmed(pine(), 0.85))?;
    hung(m, top + arm * 0.62 - Y * 0.03, 0.16, light)?;
    m.stops.push((foot + Y * 1.2, Vec3::new(0.12, 1.2, 0.12)));
    Ok(())
}

/// The floor of the fallen house: a wall now, laid in blue and gold.
fn house_floor(k: &mut Works) -> EngineResult<()> {
    let room = k.room("fallen_house")?;
    let mut tiles = Mesh::new();
    let x = room.size.x - 0.12;
    let blue = [rgb(38, 78, 138), rgb(54, 112, 168), rgb(30, 58, 104)];
    let (gilt, pale) = (rgb(226, 178, 82), rgb(238, 230, 210));
    const T: f32 = 0.3;
    let (n, high) = ((room.size.z * 2. / T) as i32, ((room.size.y - 0.5) / T) as i32);
    for i in 0..n {
        for j in 0..high {
            let (z, y) = (-room.size.z + T * (i as f32 + 0.5), 0.1 + T * (j as f32 + 0.5));
            // Some have dropped off in the years since.
            if fbm2_at(z, y) > 0.24 || k.rng.f32() < 0.03 {
                continue;
            }
            let (dz, dy) = (z, y - 4.7);
            let r = dz.hypot(dy);
            let rays = (dy.atan2(dz) * 8.).cos();
            let edge = (room.size.z - z.abs()).min(y).min(room.size.y - 0.5 - y);
            let tint = if edge < 0.7 {
                if (i + j) % 2 == 0 { gilt } else { blue[2] }
            } else if r < 0.7 || (r - 3.6).abs() < 0.2 {
                gilt
            } else if r < 3.4 {
                if rays > 0.35 - r * 0.12 { pale } else { blue[1] }
            } else if ((y * 1.6 + (z * 1.5).sin() * 0.7) as i32) % 2 == 0 {
                blue[0]
            } else {
                blue[1]
            };
            let c = Vec3::new(x + 0.08 + k.rng.range([-0.012, 0.012]), y, z);
            add_turned_box(&mut tiles, c, [X, Y, Z], Vec3::new(0.17, T * 0.472, T * 0.472), dimmed(tint, k.rng.range([0.78, 1.08])))?;
        }
    }
    tiles.set_surface_material(SurfaceMaterial { roughness: 0.42, ..Default::default() });
    k.show(tiles, vec![room.place()]);
    // What was let into the floor is there yet: two benches and a table.
    let mut s = Mesh::new();
    let mut m = Casting::default();
    for (z, y, long) in [(-4.9, 5.6, 1.5), (4.6, 6.6, 1.7)] {
        for e in BOTH {
            block(&mut s, Vec3::new(x - 0.32, y + e * long * 0.7, z), [X, Y, Z], Vec3::new(0.34, 0.12, 0.26), white(), SPLIT, &mut k.rng)?;
        }
        block(&mut s, Vec3::new(x - 0.72, y, z), [X, Y, Z], Vec3::new(0.08, long, 0.36), white(), SPLIT, &mut k.rng)?;
    }
    lathe(&mut s, Vec3::new(x - 0.02, 4.7, 0.), [-X, Y], &[(0., 0.42, 0.), (0.12, 0.4, 0.), (0.2, 0.2, 0.03), (0.9, 0.17, 0.03), (1., 0.36, 0.), (1.02, 1.05, 0.), (1.12, 1.08, 0.)], 24, |_| white())?;
    marble(k, s, &room)?;
    m.lamps.push((Vec3::new(x - 3.6, 3.4, 0.), rgb(150, 196, 255), 9., 9.));
    k.lay(m, vec![room.place()])
}

fn fbm2_at(a: f32, b: f32) -> f32 {
    solvane_areas::noise::fbm2(2110, a * 0.55, b * 0.55, 3)
}

/// The ceiling of the fallen house, across from its floor: coffers, and the
/// lamp that still hangs from it, down along the wall.
fn house_ceiling(k: &mut Works) -> EngineResult<()> {
    let room = k.room("fallen_house")?;
    let x = 0.18 - room.size.x;
    let mut s = Mesh::new();
    let mut m = Casting::default();
    const STEP: f32 = 1.85;
    // The volunteers' hole comes in through one of them.
    let hole = |y: f32, z: f32| y < 5.1 && (z + 1.6).abs() < 2.7;
    for i in 0..=8 {
        let z = -room.size.z + 0.15 + STEP * i as f32;
        for j in 0..5 {
            let y = 0.92 + STEP * j as f32;
            if z.abs() < room.size.z && !hole(y - 0.5, z) {
                block(&mut s, Vec3::new(x, y, z), [X, Y, Z], Vec3::new(0.24, STEP * 0.49, 0.17), white(), SPLIT, &mut k.rng)?;
            }
            let (mid, up) = (z + STEP * 0.5, y + STEP * 0.5);
            if mid.abs() < room.size.z - 0.5 && up < room.size.y - 0.4 && !hole(up - 0.4, mid) {
                block(&mut s, Vec3::new(x, up, mid), [X, Y, Z], Vec3::new(0.24, 0.17, STEP * 0.4), white(), SPLIT, &mut k.rng)?;
                if k.rng.f32() < 0.8 {
                    lathe(&mut m.lens, Vec3::new(x + 0.2, up, mid), [X, Y], &[(0., 0.3, 0.05), (0.07, 0.27, 0.05), (0.12, 0.1, 0.), (0.18, 0.05, 0.)], 16, |_| gold())?;
                }
            }
        }
    }
    marble(k, s, &room)?;
    // It hung in the middle of the room. Down is another way now.
    let ring = Vec3::new(x + 0.75, 5.2, 3.4);
    let hook = Vec3::new(x + 0.2, 7.9, 3.4);
    cord(&mut m.bronze, hook, ring + Y * 0.9, [0., 0.03], iron())?;
    for e in 0..3 {
        let a = TAU * e as f32 / 3.;
        cord(&mut m.bronze, ring + Y * 0.9, ring + (X * a.sin() + Z * a.cos()) * 0.62, [0., 0.018], iron())?;
    }
    hoop(&mut m.lens, ring, X, Z, 0.64, 0.07, gold())?;
    for e in 0..6 {
        let a = TAU * (e as f32 + 0.5) / 6.;
        let c = ring + (X * a.sin() + Z * a.cos()) * 0.64;
        turned(&mut m.lens, c, [(0.02, 0.05, 0.), (0.06, 0.09, 0.), (0.1, 0.06, 0.)], 10, gold())?;
        turned(&mut m.light, c, [(0.1, 0.03, 0.), (0.17, 0.035, 0.), (0.26, 0.008, 0.)], 8, lamplight())?;
    }
    m.lamps.push((ring + X * 0.9 - Y * 0.3, lamplight(), 22., 12.));
    k.lay(m, vec![room.place()])
}

/// All the household lies where it slid to: against what was a side wall.
fn house_heaps(k: &mut Works) -> EngineResult<()> {
    let room = k.room("fallen_house")?;
    let mut m = Casting::default();
    let mut heap = |m: &mut Casting, x: f32, z: f32, [w, d]: [f32; 2], seed: u64| -> EngineResult<()> {
        let at = room.floor(Vec3::new(x, 0., z)).ok_or_else(|| bad("the fallen house has no floor there"))?;
        drift(&mut m.cloth, at - Y * 0.03, [w, d], 0.42, seed, [rgb(182, 168, 138), rgb(118, 104, 84)])?;
        m.stops.push((at + Y * 0.3, Vec3::new(w * 0.55, 0.3, d * 0.55)));
        for i in 0..5 {
            let turn = axes(k.rng.range([0., 360.]));
            let p = at + Vec3::new(k.rng.range([-0.45, 0.45]) * w, 0.09 + 0.03 * i as f32, k.rng.range([-0.45, 0.45]) * d);
            let lean = (turn[0] + Y * k.rng.range([0.25, 0.7])).normalize();
            let long = k.rng.range([0.5, 1.1]);
            beam(&mut m.enamel, p - lean * long * 0.65, p + lean * long * 0.55, k.rng.range([0.06, 0.11]), dimmed(pine(), k.rng.range([0.4, 0.7])))?;
        }
        Ok(())
    };
    heap(&mut m, 8.6, -5.2, [1.7, 1.3], 71)?;
    heap(&mut m, 3.2, 5.4, [2., 1.2], 72)?;
    heap(&mut m, -8.6, 5.2, [1.5, 1.3], 73)?;
    // A table on its side, and jars that rolled as far as they could.
    let at = room.floor(Vec3::new(5.4, 0., 4.9)).ok_or_else(|| bad("the table has no floor"))?;
    let lean = (X * 0.3 + Y).normalize();
    let side = Z.cross(lean);
    add_turned_box(&mut m.enamel, at + lean * 0.72, [side, lean, Z], Vec3::new(0.045, 0.74, 1.15), dimmed(pine(), 0.62))?;
    for e in BOTH {
        for up in [0.2, 1.2] {
            let p = at + lean * up + Z * e * 0.95;
            beam(&mut m.enamel, p, p + side * -0.8, 0.08, dimmed(pine(), 0.55))?;
        }
    }
    m.stops.push((at + Y * 0.6, Vec3::new(0.55, 0.6, 1.15)));
    for (x, z, h, broken) in [(9.9, -2.6, 0.95, false), (9.4, 2.4, 0.8, true), (-9.6, -5.9, 0.9, true), (-3.4, 6.2, 0.75, false), (7.1, 6.3, 0.6, true)] {
        let Some(foot) = room.floor(Vec3::new(x, 0., z)) else { continue };
        jar(&mut m.stone, foot, h, broken, dimmed(clay(), k.rng.range([0.75, 1.05])))?;
        m.stops.push((foot + Y * h * 0.5, Vec3::new(h * 0.32, h * 0.5, h * 0.32)));
    }
    k.lay(m, vec![room.place()])
}

/// A floor of the pit: spoil at its walls, a pole with a light, and a rope
/// along the edge where the next floor begins.
fn bench(k: &mut Works, id: &str) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Casting::default();
    let earth = [rgb(156, 116, 78), rgb(108, 82, 60)];
    let feet = k.feet_in(&room, 22, 1.3, 3.2);
    let mut heaps = 0;
    for (i, f) in feet.iter().enumerate().step_by(2) {
        // The front stands in the south of the pit, the head's edge is a drop.
        if (id == "face_pit" && f.at.z > 6.) || heaps == 8 {
            continue;
        }
        let (w, h) = (k.rng.range([1.7, 2.9]), k.rng.range([0.9, 1.8]));
        if room.on_a_way(f.at, 3.4 + w) {
            continue;
        }
        drift(&mut m.cloth, f.at - Y * 0.04, [w, w * 0.8], h, 300 + i as u64, earth)?;
        m.stops.push((f.at + Y * h * 0.3, Vec3::new(w * 0.45, h * 0.3, w * 0.4)));
        heaps += 1;
    }
    let (edge, poles): (f32, &[[f32; 2]]) = match id {
        "face_head" => (6.2, &[[-3.5, 5.6], [15.5, -3.]]),
        "face_bench" => (6.6, &[[5.5, 6.], [-16.4, 5.2]]),
        _ => (0., &[[-15.5, -5.], [16.5, 2.]]),
    };
    for &[x, z] in poles {
        if let Some(foot) = room.floor(Vec3::new(x, 0., z)) {
            pole(&mut m, foot, 3.3, if x < 0. { X } else { -X }, (20., 15.))?;
        }
    }
    if edge > 0. {
        let mut last: Option<Vec3> = None;
        for i in 0..=8 {
            let p = Vec3::new(-10. + 2.6 * i as f32, 0., edge);
            let Some(foot) = room.floor(p).filter(|_| !room.on_a_way(p, 3.3)) else {
                last = None;
                continue;
            };
            let top = foot + Y * 1.05 + X * k.rng.range([-0.06, 0.06]);
            beam(&mut m.enamel, foot - Y * 0.4, top + Y * 0.08, 0.08, pine())?;
            if let Some(from) = last {
                rope(&mut m.cloth, from, top, 0.12, 0.018)?;
            }
            m.stops.push((foot + Y * 0.5, Vec3::new(0.08, 0.5, 0.08)));
            last = Some(top);
        }
    }
    k.lay(m, vec![room.place()])
}

/// Planks end to end over the mud, a stretch at a time, so that they lie on it.
fn runway(k: &mut Works, id: &str, way: &[[f32; 2]]) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Casting::default();
    for leg in way.windows(2) {
        let [a, b] = [leg[0], leg[1]].map(|[x, z]| Vec3::new(x, 0., z));
        let n = (a.distance(b) / 1.7).ceil();
        for i in 0..n as usize {
            let ends = [i as f32, i as f32 + 0.97].map(|t| room.floor(a.lerp(b, t / n)));
            if let [Some(from), Some(to)] = ends {
                decking(&mut m.enamel, from + Y * 0.03, to + Y * 0.03, 1.5, 0.08, dimmed(pine(), 0.72), &mut k.rng)?;
            }
        }
    }
    k.lay(m, vec![room.place()])
}

/// What were the side walls: roof and floor of the house now. Half columns
/// lie along them, and where the plaster came off the courses stand on end.
fn house_sides(k: &mut Works) -> EngineResult<()> {
    let room = k.room("fallen_house")?;
    let mut s = Mesh::new();
    let long = room.size.x * 2. - 1.1;
    for (z, y) in [(1f32, 2.9), (1., 7.1), (-1., 7.1)] {
        lying_column(&mut s, Vec3::new(room.size.x - 0.35, y, z * room.size.z), long, 0.5, &mut k.rng)?;
    }
    for z in BOTH {
        let mut x = 0.9 - room.size.x;
        while x < room.size.x - 0.9 {
            for j in 0..6 {
                let y = 0.55 + 1.5 * j as f32 + if (x * 2.) as i32 % 2 == 0 { 0. } else { 0.7 };
                let bare = solvane_areas::noise::fbm2(77 + z as i64 as u64 % 5, x * 0.24, y * 0.24, 3) > 0.06;
                let door = z < 0. && x.abs() < 4.9 && y < 5.6;
                if bare && !door && y < room.size.y - 1. {
                    let c = Vec3::new(x + 0.4, y + 0.7, z * (room.size.z + 0.08));
                    block(&mut s, c, [X, Y, Z], Vec3::new(0.385, 0.72, 0.17), dimmed(white(), k.rng.range([0.7, 0.92])), SPLIT, &mut k.rng)?;
                }
            }
            x += 0.8;
        }
    }
    marble(k, s, &room)
}

/// Where Foreman 211 writes down what he was told: a board of days, all
/// alike, and none of them crossed out.
fn ledger(k: &mut Works) -> EngineResult<()> {
    let room = k.room("face_pit")?;
    let Some(foot) = foot_along(&room, Vec3::new(9., 1.4, 0.), X, 0.4) else {
        return Err(bad("the foreman's ledger has no wall"));
    };
    let mut m = Casting::default();
    for i in 0..5 {
        add_turned_box(&mut m.enamel, Y * (0.9 + 0.44 * i as f32), [X, Y, Z], Vec3::new(2.3, 0.205, 0.05), dimmed(pine(), k.rng.range([0.6, 0.85])))?;
    }
    for x in [-2.1, 2.1] {
        beam(&mut m.enamel, Vec3::new(x, -0.2, -0.1), Vec3::new(x, 3.1, -0.1), 0.14, dimmed(pine(), 0.7))?;
    }
    // Four strokes and one across, forty-eight times.
    for row in 0..5 {
        for col in 0..10 {
            if row == 4 && col > 7 {
                continue;
            }
            let c = Vec3::new(-2. + 0.42 * col as f32, 2.66 - 0.44 * row as f32, 0.055);
            for i in 0..4 {
                let p = c + X * 0.065 * i as f32;
                beam(&mut m.stone, p - Y * 0.12, p + Y * k.rng.range([0.1, 0.14]), 0.022, white())?;
            }
            beam(&mut m.stone, c - X * 0.05 - Y * 0.08, c + X * 0.25 + Y * 0.08, 0.022, white())?;
        }
    }
    m.stops.push((Y * 1.5, Vec3::new(2.35, 1.5, 0.16)));
    m.lamps.push((Vec3::new(0., 2.9, 1.7), lamplight(), 9., 7.));
    k.lay(m, vec![foot.place(&room)])
}

/// The hole where the volunteers slept, and hoped he would not dig there.
fn volunteers(k: &mut Works) -> EngineResult<()> {
    let room = k.room("volunteers_hole")?;
    let mut m = Casting::default();
    for z in BOTH {
        let Some(foot) = foot_along(&room, Vec3::new(-0.4, 1.2, 0.), Z * z, 0.62) else { continue };
        let along = foot.out.cross(Y);
        for (i, up) in [0.42, 1.62].into_iter().enumerate() {
            let c = foot.at + Y * up;
            for j in 0..4 {
                add_turned_box(&mut m.enamel, c + foot.out * (j as f32 - 1.5) * 0.24, [along, Y, along.cross(Y)], Vec3::new(1.05, 0.03, 0.11), dimmed(pine(), k.rng.range([0.6, 0.9])))?;
            }
            drift(&mut m.cloth, c + Y * 0.03, [0.92, 0.38], 0.14, 40 + i as u64, [rgb(126, 128, 120), rgb(84, 92, 96)])?;
        }
        for a in BOTH {
            for d in [-0.5, 0.5] {
                let p = foot.at + along * a * 1.08 + foot.out * d;
                beam(&mut m.enamel, p - Y * 0.2, p + Y * 1.95, 0.08, pine())?;
            }
        }
        m.stops.push((foot.at + Y * 0.9, Vec3::new(1.12, 0.9, 0.55)));
    }
    // Coats on their nails over the head of each bunk; nobody took them along.
    for (i, z) in [-1.7f32, -0.9, 0.9, 1.7].into_iter().enumerate() {
        let Some(foot) = foot_along(&room, Vec3::new(1., 1.4, z), X, 0.1) else { continue };
        let (at, along) = (foot.at + Y * 1.95, foot.out.cross(Y));
        beam(&mut m.bronze, at - foot.out * 0.15, at + foot.out * 0.1, 0.025, iron())?;
        let tint = [rgb(92, 78, 60), rgb(70, 84, 96), rgb(116, 96, 66), rgb(88, 62, 54)][i];
        for (up, wide, deep) in [(-0.12f32, 0.16, 0.07), (-0.42, 0.24, 0.09), (-0.78, 0.27, 0.075), (-1.1, 0.3, 0.06)] {
            let lean = (Y + along * k.rng.range([-0.06, 0.06])).normalize();
            add_turned_box(&mut m.cloth, at + Y * up + foot.out * 0.05, [foot.out.cross(lean).normalize(), lean, foot.out], Vec3::new(wide, 0.2, deep), dimmed(tint, k.rng.range([0.8, 1.])))?;
        }
    }
    // A kettle on three stones, long cold, and the one lamp they left lit.
    let hearth = room.floor(Vec3::new(1.5, 0., 0.9)).ok_or_else(|| bad("the volunteers have no floor"))?;
    for i in 0..3 {
        let a = TAU * i as f32 / 3.;
        block(&mut m.stone, hearth + (X * a.sin() + Z * a.cos()) * 0.24 + Y * 0.07, axes(50. * i as f32), Vec3::new(0.12, 0.1, 0.1), rgb(168, 158, 144), SPLIT, &mut k.rng)?;
    }
    turned(&mut m.bronze, hearth + Y * 0.17, [(0., 0.15, 0.), (0.12, 0.2, 0.), (0.24, 0.14, 0.), (0.26, 0.15, 0.), (0.3, 0.03, 0.)], 14, iron())?;
    let roof = roof_over(&room, -0.6, 0.);
    hung(&mut m, Vec3::new(-0.6, roof + 0.1, 0.), (roof - 2.7).max(0.1), (11., 9.))?;
    k.lay(m, vec![room.place()])
}

/// What the diggers found pretty: laid out in rows by size, each on its own
/// plank, and dusted.
fn kept(k: &mut Works) -> EngineResult<()> {
    let room = k.room("kept_things")?;
    let mut m = Casting::default();
    let glass = [rgb(80, 170, 190), rgb(230, 190, 90), rgb(200, 90, 74), rgb(230, 226, 214), rgb(96, 128, 190)];
    for (row, z) in [-2.5, -1.45, 1.45, 2.5].into_iter().enumerate() {
        let Some(at) = room.floor(Vec3::new(0.3, 0., z)) else { continue };
        add_turned_box(&mut m.enamel, at + Y * 0.06, [X, Y, Z], Vec3::new(2.5, 0.06, 0.32), dimmed(pine(), 0.8))?;
        for i in 0..9 {
            let size = 0.32 - 0.026 * i as f32;
            let p = at + Vec3::new(-2.2 + 0.54 * i as f32, 0.12, 0.);
            let tint = glass[(i + row) % glass.len()];
            match row {
                0 => jar(&mut m.stone, p, size * 1.5, i % 4 == 3, dimmed(clay(), 0.8 + 0.03 * i as f32))?,
                1 => block(&mut m.lens, p + Y * size * 0.4, axes(20. * i as f32), Vec3::new(size * 0.45, size * 0.4, size * 0.3), tint, SPLIT, &mut k.rng)?,
                2 => turned(&mut m.stone, p, [(0., size * 0.3, 0.), (size * 0.2, size * 0.5, 0.03), (size * 0.6, size * 0.34, 0.03), (size, 0.012, 0.)], 14, rgb(240, 214, 192))?,
                _ => turned(&mut m.lens, p, [(0., size * 0.2, 0.), (size * 0.1, size * 0.45, 0.), (size * 0.22, size * 0.5, 0.), (size * 0.2, size * 0.4, 0.), (size * 0.08, 0.02, 0.)], 14, tint)?,
            }
        }
        m.stops.push((at + Y * 0.12, Vec3::new(2.5, 0.12, 0.34)));
    }
    let shelf = room.floor(Vec3::new(3.1, 0., -0.9)).ok_or_else(|| bad("the kept things have no floor"))?;
    lamp(&mut m, shelf, true)?;
    m.lamps.push((Vec3::new(0.4, 2.1, 0.), rgb(255, 210, 150), 13., 9.));
    k.lay(m, vec![room.place()])
}

/// A stretch of floor staked out in squares, some of them dug.
fn squares(k: &mut Works, id: &str, [x, z]: [f32; 2], [nx, nz]: [usize; 2]) -> EngineResult<()> {
    const SIDE: f32 = 1.6;
    let room = k.room(id)?;
    let mut m = Casting::default();
    let spot = |i: usize, j: usize| Vec3::new(x + SIDE * i as f32, 0., z + SIDE * j as f32);
    let mut tops = std::collections::BTreeMap::new();
    for i in 0..=nx {
        for j in 0..=nz {
            let p = spot(i, j);
            let Some(foot) = room.floor(p).filter(|_| !room.on_a_way(p, 2.2)) else { continue };
            let top = foot + Y * 0.3 + X * k.rng.range([-0.03, 0.03]);
            beam(&mut m.enamel, foot - Y * 0.25, top + Y * 0.05, 0.05, pine())?;
            tops.insert((i, j), top);
        }
    }
    for (&(i, j), &a) in &tops {
        for next in [(i + 1, j), (i, j + 1)] {
            if let Some(&b) = tops.get(&next) {
                cord(&mut m.cloth, a, b, [0.015, 0.009], rgb(244, 236, 214))?;
            }
        }
        // What came out of the square lies beside it in a tray.
        if (i + 2 * j) % 3 == 0 && tops.contains_key(&(i + 1, j + 1)) {
            let c = a.lerp(tops[&(i + 1, j + 1)], 0.5) - Y * 0.3;
            for (off, half) in [(Y * 0.03, Vec3::new(0.42, 0.025, 0.3)), (Y * 0.07 + Z * 0.3, Vec3::new(0.44, 0.07, 0.02)), (Y * 0.07 - Z * 0.3, Vec3::new(0.44, 0.07, 0.02))] {
                add_turned_box(&mut m.enamel, c + off, [X, Y, Z], half, dimmed(pine(), 0.85))?;
            }
            for s in 0..6 {
                let p = c + Vec3::new(-0.3 + 0.12 * s as f32, 0.08, k.rng.range([-0.16, 0.16]));
                block(&mut m.stone, p, axes(k.rng.range([0., 360.])), Vec3::new(0.05, 0.025, 0.04), if s % 2 == 0 { clay() } else { white() }, SPLIT, &mut k.rng)?;
            }
        }
    }
    k.lay(m, vec![room.place()])
}

/// The sieve on its three legs, with a day's earth under it.
fn sieve(k: &mut Works) -> EngineResult<()> {
    let room = k.room("column_hall")?;
    let feet = k.feet_in(&room, 18, 2.2, 3.6);
    let Some(foot) = feet.iter().find(|f| f.at.x > 0.) else { return Err(bad("the sieve has no place")) };
    let mut m = Casting::default();
    let at = foot.at;
    drift(&mut m.cloth, at - Y * 0.03, [0.95, 0.8], 0.4, 55, [rgb(176, 138, 96), rgb(134, 104, 76)])?;
    let head = at + Y * 2.4;
    for i in 0..3 {
        let a = TAU * i as f32 / 3. + 0.4;
        let leg = at + (X * a.sin() + Z * a.cos()) * 1.15;
        beam(&mut m.enamel, leg - Y * 0.2, head + (at - leg) * 0.06, 0.075, pine())?;
    }
    let pan = at + Y * 1.15;
    for e in BOTH {
        add_turned_box(&mut m.enamel, pan + X * e * 0.5, [X, Y, Z], Vec3::new(0.025, 0.09, 0.42), pine())?;
        add_turned_box(&mut m.enamel, pan + Z * e * 0.4, [X, Y, Z], Vec3::new(0.5, 0.09, 0.025), dimmed(pine(), 0.9))?;
        cord(&mut m.cloth, head, pan + X * e * 0.5 + Y * 0.08, [0., 0.014], rgb(196, 166, 116))?;
    }
    for i in 0..9 {
        let x = -0.44 + 0.11 * i as f32;
        beam(&mut m.bronze, pan + Vec3::new(x, -0.05, -0.4), pan + Vec3::new(x, -0.05, 0.4), 0.014, iron())?;
    }
    coil(&mut m, at + foot.out * 1.35, 0.26, 3)?;
    m.stops.push((at + Y * 0.8, Vec3::new(0.7, 0.8, 0.7)));
    k.lay(m, vec![room.place()])
}
