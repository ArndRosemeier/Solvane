//! The Quarry of Ur-Korrath: the giants' last stone on its rollers, the cut
//! faces of the benches, the orcs' derricks and saw, the giants' own stair,
//! and those the basilisk looked at. All of it stands where the warren's data
//! puts the pit, its block and its pieces.
use super::super::weather;
use super::hewn::{axes, block, petrified, stone_of, Hall, SAWN, SPLIT};
use super::*;
use solvane_areas::dungeon::{Mouth, Pit};
use solvane_areas::noise::Rng;

const STONE: &str = "korrath_wall";
const TILE_M: f32 = 4.2;

fn timber() -> Color {
    rgb(226, 194, 158)
}
fn rope() -> Color {
    rgb(170, 138, 94)
}
/// What a chisel left in the shade.
fn cut_dark() -> Color {
    rgb(74, 52, 45)
}
fn tone(rng: &mut Rng) -> Color {
    let tones = [
        rgb(252, 238, 228),
        rgb(236, 214, 200),
        rgb(214, 190, 178),
        rgb(255, 246, 232),
        rgb(226, 196, 176),
    ];
    tones[(rng.f32() * 4.99) as usize]
}

/// The bed a stone was cut from, by its height in the world: rust, rose and
/// cream lie on one another down the whole pit. The stone is red by itself, and
/// a tint multiplies it: these stay near white, or the faces leave their rock.
fn bed(y: f32, rng: &mut Rng) -> Color {
    let beds = [
        rgb(246, 233, 229),
        rgb(255, 248, 245),
        rgb(232, 212, 206),
        rgb(255, 251, 248),
        rgb(240, 223, 217),
        rgb(252, 241, 236),
        rgb(224, 202, 195),
    ];
    let at = (y + rng.range([-0.35, 0.35])) / 2.6;
    beds[at.floor().rem_euclid(beds.len() as f32) as usize]
}

type Out<'a> = (&'a mut Batch, &'a mut Vec<Lamp>, &'a mut Stops);

pub(super) fn prepare(
    w: &Warren,
    land: &dyn Fn(f32, f32) -> f32,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<()> {
    let pit = (w.file().pit.as_ref()).ok_or_else(|| bad("a quarry needs its pit"))?;
    let mut rng = Rng::new(w.file().seed);
    let mut out: Out = (batches, lamps, solids);
    faces(w, pit, land, &mut rng, &mut out)?;
    monolith(pit, &mut rng, &mut out)?;
    gate(w, &mut rng, &mut out)?;
    stacks(w, pit, &mut rng, &mut out)?;
    engines(w, pit, &mut rng, &mut out)?;
    giants_stair(w, &mut rng, &mut out)?;
    halls(w, &mut rng, &mut out)?;
    saw(w, &mut rng, &mut out)?;
    looked_at(w, &mut out)?;
    Ok(())
}

fn finish(mut m: Casting, places: Vec<Place>, out: &mut Out) -> EngineResult<()> {
    if places.is_empty() {
        return Ok(());
    }
    stone_of(STONE, TILE_M, &mut m.stone)?;
    if m.enamel.face_count() > 0 {
        weather::wood().apply_scaled(&mut m.enamel, 2.2)?;
    }
    m.publish(places, out.0, out.1, out.2)
}

/// Where the ground of the pit lies, in the world.
fn ground(pit: &Pit, [x, z]: [f32; 2]) -> f32 {
    pit.height(x, z, f32::MAX)
}

/// A place on the floor of the pit or of a bench, given in the pit's frame.
fn on_ground(pit: &Pit, at: [f32; 2], yaw_deg: f32) -> Place {
    let p = pit.frame().to_world(at);
    Place::new(p[0], ground(pit, p), p[1]).with_yaw_deg(pit.yaw_deg + yaw_deg)
}

/// The walls between the benches as they were cut: courses of blocks, some
/// gone, some half freed. The last face runs up to the open `land`. Left out
/// where a road, a passage or a mouth goes through.
fn faces(
    w: &Warren,
    pit: &Pit,
    land: &dyn Fn(f32, f32) -> f32,
    rng: &mut Rng,
    out: &mut Out,
) -> EngineResult<()> {
    /// How far a bench's own lip stands over its level ground.
    const LIP_M: f32 = 0.09;
    let frame = pit.frame();
    let home = Place::new(pit.at[0], pit.at[1], pit.at[2]).with_yaw_deg(pit.yaw_deg);
    let (mut foot, mut base) = (0., 0.);
    let steps = (pit.benches.iter()).map(|b| (b.rise_m, b.tread_m, 3, false));
    for (rise, tread, rows, last) in steps.chain([(30., 0., 10, true)]) {
        let mut m = Casting::default();
        let h = rise / rows as f32;
        for (side, along, half, end) in [
            (X, Z, pit.half_m[0], pit.half_m[1]),
            (-X, Z, pit.half_m[0], pit.half_m[1]),
            (Z, X, pit.half_m[1], pit.half_m[0]),
            (-Z, X, pit.half_m[1], pit.half_m[0]),
        ] {
            for row in 0..rows {
                let end = end + foot + 1.;
                let mut a = -end;
                while a < end - 0.5 {
                    let long = rng.range([3.2, 7.4]).min(end - a);
                    let mid = a + long * 0.5;
                    a += long;
                    let gone = row > 0 && rng.f32() < 0.12;
                    let over = if last {
                        // Under the drawn edge, which sags where the voxels round it.
                        let low = [0.8, 2.2, 3.8].map(|back| {
                            let q = side * (half + foot + back) + along * mid;
                            let p = frame.to_world([q.x, q.z]);
                            land(p[0], p[1])
                        });
                        low.into_iter().fold(f32::MAX, f32::min)
                            - 0.3
                            - pit.at[1]
                            - base
                            - h * row as f32
                    } else {
                        h
                    };
                    let h = if over < h { over - 0.25 } else { h };
                    if h < 0.8 {
                        continue;
                    }
                    let lip = row + 1 == rows && !last;
                    // Two sides cross at every corner: one lies 3 cm lower.
                    let y = base + rise / rows as f32 * row as f32 + h * 0.5 - 0.03 * side.x.abs()
                        + if lip { LIP_M } else { 0. };
                    // Each stands a little before or behind the next.
                    let proud =
                        (rng.range([-0.9, 0.75]) / 0.07).round() * 0.07 - 0.011 * row as f32;
                    let freed = rng.f32() < 0.05;
                    let front = half + foot - proud - if freed { 0.9 } else { 0. };
                    let deep = if lip { 1.45 } else { 1.9 };
                    let c = side * (front + deep) + along * mid + Y * y;
                    if gone || !clear(w, pit, &frame, [c, side, along], [long, h, deep]) {
                        continue;
                    }
                    let x = along.cross(Y);
                    let lengths =
                        Vec3::new(deep, h * 0.5 - 0.02, long * 0.5 - rng.range([0.02, 0.07]));
                    let dress = if rng.f32() < 0.3 { SPLIT } else { SAWN };
                    let face = [x, Y, along];
                    block(
                        &mut m.stone,
                        c,
                        face,
                        lengths,
                        bed(pit.at[1] + y, rng),
                        dress,
                        rng,
                    )?;
                    m.stops
                        .push((c, (x * deep + Y * h * 0.5 + along * long * 0.5).abs()));
                    if rng.f32() < 0.34 || freed {
                        drilled(&mut m, c - side * deep, side, along, [long, h], rng)?;
                    }
                }
            }
        }
        finish(m, vec![home], out)?;
        foot += tread;
        base += rise;
    }
    Ok(())
}

/// Nothing goes through where a block of a face would lie: no road over it
/// lower than its top, no passage or doorway behind it.
fn clear(
    w: &Warren,
    pit: &Pit,
    frame: &flat::Frame<f32>,
    [c, side, along]: [Vec3; 3],
    [long, h, deep]: [f32; 3],
) -> bool {
    let top = pit.at[1] + c.y + h * 0.5;
    for u in [-0.5, 0., 0.5] {
        for v in [-1.4, -0.4, 0.6, 1.6] {
            let q = c + along * (long * u) + side * (deep * v);
            let p = frame.to_world([q.x, q.z]);
            if pit.lane(p[0], p[1]) && ground(pit, p) < top - 0.3 {
                return false;
            }
            if w.open([p[0], pit.at[1] + c.y, p[1]]) > -0.6 && v > -0.5 {
                return false;
            }
        }
    }
    true
}

/// The half holes of the drills down the face of a block, and a wedge or two
/// left in the seam over it.
fn drilled(
    m: &mut Casting,
    face: Vec3,
    side: Vec3,
    along: Vec3,
    [long, h]: [f32; 2],
    rng: &mut Rng,
) -> EngineResult<()> {
    let n = (long / 0.42) as usize;
    for i in 1..n {
        if rng.f32() < 0.12 {
            continue;
        }
        let p = face + along * ((i as f32 / n as f32 - 0.5) * long) + Y * (h * 0.47);
        let down = h * rng.range([0.2, 0.62]);
        let x = Y.cross(along);
        add_turned_box(
            &mut m.stone,
            p - Y * down * 0.5 + side * 0.016,
            [x, Y, along],
            Vec3::new(0.034, down * 0.5, 0.045),
            rgb(128, 88, 74),
        )?;
        if rng.f32() < 0.12 {
            let head = p - side * 0.09 + Y * 0.05;
            beam(&mut m.bronze, head - Y * 0.3, head + Y * 0.24, 0.11, gold())?;
        }
    }
    Ok(())
}

/// One sign of the giants' script in a square of `size`, struck into the face
/// whose axes are `u` (along the writing), `v` (up) and `n` (out). In a
/// `filled` one the bronze still lies in most of the strokes.
fn carved(
    m: &mut Casting,
    c: Vec3,
    [u, v, n]: [Vec3; 3],
    size: f32,
    filled: bool,
    rng: &mut Rng,
) -> EngineResult<()> {
    let spots = [-0.36, 0., 0.36];
    let mut spot = || {
        let pick = |r: f32| spots[(r * 2.99) as usize];
        u * (pick(rng.f32()) * size) + v * (pick(rng.f32()) * size)
    };
    // A stem, then two or three strokes that start from it.
    let stem = u * (spots[(size * 7.) as usize % 3] * size);
    let mut strokes = vec![(stem - v * 0.42 * size, stem + v * 0.42 * size)];
    for _ in 0..4 {
        let (a, b) = (stem + spot().dot(v) * v, spot());
        if a.distance(b) > size * 0.3 {
            strokes.push((a, b));
        }
    }
    for (i, (a, b)) in strokes.into_iter().enumerate() {
        let d = (b - a).normalize();
        let half = Vec3::new(size * 0.055, (b - a).length() * 0.5, 0.05);
        // Strokes cross: each lies half a finger over the one before.
        let mid = c + (a + b) * 0.5 + n * (0.008 * i as f32 - 0.03);
        add_turned_box(&mut m.stone, mid, [d.cross(n), d, n], half, cut_dark())?;
        if filled && rng.f32() < 0.75 {
            let left = Vec3::new(half.x * 0.62, half.y * rng.range([0.6, 0.93]), half.z);
            add_turned_box(
                &mut m.bronze,
                mid + n * 0.028,
                [d.cross(n), d, n],
                left,
                gold(),
            )?;
        }
    }
    Ok(())
}

/// The last stone of the First Sculpting on its rollers, its script still
/// half filled with bronze, and the line of wedges the orcs are splitting it
/// along.
fn monolith(pit: &Pit, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let Some(b) = pit.blocks.first() else {
        return Err(bad("the quarry has no last stone"));
    };
    let mut m = Casting::default();
    let h = b.top_y - pit.at[1] + 0.5;
    let half = Vec3::new(b.half_m[0] + 1.3, h * 0.5, b.half_m[1] + 1.3);
    let split = half.x * 0.42;
    // Two stones already, though nobody has said so to the overseer.
    let pale = rgb(255, 244, 232);
    for (from, to, tilt) in [(-half.x, split - 0.12, 0.), (split + 0.12, half.x, 1.3_f32)] {
        let c = Vec3::new((from + to) * 0.5, half.y, 0.);
        let turn = Place::new(0., 0., 0.).with_roll_deg(tilt).to_matrix();
        let ax = [X, Y, Z].map(|a| turn.transform_vector3(a));
        let size = Vec3::new((to - from) * 0.5, half.y, half.z);
        block(&mut m.stone, c, ax, size, pale, SPLIT, rng)?;
    }
    m.stops.push((Y * half.y, half));
    for k in BOTH {
        let n = Z * k;
        let u = X * k;
        for i in 0..9 {
            let x = (i as f32 - 4.) * (half.x * 0.2);
            if (x - split).abs() < 1.4 {
                continue;
            }
            let c = X * x + Y * half.y * 1.06 + n * (half.z + 0.01);
            carved(&mut m, c, [u, Y, n], 3.1, rng.f32() < 0.4, rng)?;
        }
        // A moulding above and below the script.
        for y in [0.42, 1.72] {
            let at = Y * half.y * y + n * half.z;
            let bar = Vec3::new(half.x * 0.985, 0.13, 0.09);
            add_turned_box(&mut m.stone, at, [u, Y, n], bar, rgb(222, 196, 180))?;
        }
    }
    for i in 0..11 {
        let z = (i as f32 / 10. - 0.5) * half.z * 1.8;
        let p = Vec3::new(split, half.y * 2., z);
        beam(&mut m.bronze, p - Y * 0.5, p + Y * 0.42, 0.24, gold())?;
    }
    for i in 0..10 {
        let x = (i as f32 / 9. - 0.5) * half.x * 1.9;
        let long = half.z + rng.range([0.7, 1.9]);
        let skew = X * rng.range([-0.3, 0.3]);
        let (a, z) = (X * x + Y * 0.32 - skew, Z * long);
        beam(&mut m.enamel, a - z, a + z + skew * 2., 0.95, timber())?;
    }
    let mut at = on_ground(pit, b.at, b.yaw_deg);
    at.position.y = pit.at[1];
    finish(m, vec![at], out)
}

/// The way in as the giants left it: two standing stones and a lintel no
/// orc could have lifted.
fn gate(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let mut m = Casting::default();
    let pale = rgb(255, 240, 226);
    for k in BOTH {
        let c = X * (k * 7.1) + Y * 4.6;
        block(
            &mut m.stone,
            c,
            axes(k * 1.5),
            Vec3::new(1.5, 5.1, 1.7),
            pale,
            SPLIT,
            rng,
        )?;
        m.stops.push((c, Vec3::new(1.6, 5.1, 1.8)));
        for i in 0..3 {
            let at = c + Y * (2.7 - 2.3 * i as f32) + Z * 1.75;
            carved(&mut m, at, [X, Y, Z], 1.7, false, rng)?;
        }
    }
    let lintel = Y * 11.1 + Z * 0.15;
    block(
        &mut m.stone,
        lintel,
        axes(0.6),
        Vec3::new(10., 1.5, 2.),
        pale,
        SPLIT,
        rng,
    )?;
    for i in 0..5 {
        let at = lintel + X * ((i as f32 - 2.) * 3.4) + Z * 2.06;
        carved(&mut m, at, [X, Y, Z], 2., i % 2 == 0, rng)?;
    }
    let mouth = w
        .mouths()
        .next()
        .ok_or_else(|| bad("the quarry has no way in"))?;
    let p = mouth.at;
    // (The gate's front looks out, against the way in.)
    finish(
        m,
        vec![Place::new(p[0], p[1], p[2]).with_yaw_deg(mouth.yaw() + 180.)],
        out,
    )
}

/// Cut blocks waiting to be hauled, in stacks of one to five.
fn stacks(w: &Warren, pit: &Pit, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let mut places: [Vec<Place>; 4] = Default::default();
    // On the floor and along the benches, clear of every road and mouth.
    let r = pit.reach();
    for _ in 0..240 {
        let at = [rng.range([-r[0], r[0]]), rng.range([-r[1], r[1]])];
        let p = pit.frame().to_world(at);
        // Drawn before anything is refused, so one stack less moves no other.
        let [turn, askew, kind] = [rng.f32(), rng.range([-14., 14.]), rng.f32()];
        let level = |dx: f32, dz: f32| ground(pit, [p[0] + dx, p[1] + dz]);
        let y = level(0., 0.);
        let flat = [(-3.4, 0.), (3.4, 0.), (0., -3.4), (0., 3.4)];
        if flat
            .iter()
            .any(|&(a, b)| (level(a, b) - y).abs() > 0.3 || pit.lane(p[0] + a, p[1] + b))
        {
            continue;
        }
        // The way up to a gate stays open as far as one sees it.
        let before_a_gate = |m: Mouth| {
            let out = Vec3::from_array(m.at) - Vec3::new(m.axis[0], 0., m.axis[1]) * 14.;
            flat::dist(m.at, [p[0], y, p[1]]) < 17. || flat::dist(out, [p[0], y, p[1]]) < 17.
        };
        if w.mouths().any(before_a_gate) {
            continue;
        }
        let near = |q: &Place| flat::dist(q.position, [p[0], y, p[1]]) < 8.;
        if places.iter().flatten().any(near) {
            continue;
        }
        let yaw = (turn * 4.).floor() * 90. + askew;
        places[(kind * 3.99) as usize].push(Place::new(p[0], y, p[1]).with_yaw_deg(yaw));
    }
    for (kind, spots) in places.into_iter().enumerate() {
        finish(stack(kind, rng)?, spots, out)?;
    }
    Ok(())
}

fn stack(kind: usize, rng: &mut Rng) -> EngineResult<Casting> {
    let mut m = Casting::default();
    let mut lay = |m: &mut Casting, c: Vec3, h: Vec3, yaw: f32| {
        // Skids under every stone, or nobody gets a rope round it.
        for k in BOTH {
            let along = axes(yaw)[2] * (h.z * 1.12);
            let p = c - Y * (h.y + 0.09) + axes(yaw)[0] * (k * h.x * 0.62);
            beam(&mut m.enamel, p - along, p + along, 0.2, timber())?;
        }
        block(&mut m.stone, c, axes(yaw), h, tone(rng), SPLIT, rng)?;
        m.turned
            .push((Place::new(c.x, c.y, c.z).with_yaw_deg(yaw), h));
        EngineResult::Ok(())
    };
    match kind {
        0 => lay(&mut m, Y * 1.05, Vec3::new(2.4, 0.95, 1.15), 0.)?,
        1 => {
            lay(
                &mut m,
                Vec3::new(-0.2, 0.9, -1.1),
                Vec3::new(1.7, 0.8, 0.95),
                3.,
            )?;
            lay(
                &mut m,
                Vec3::new(0.1, 0.9, 1.15),
                Vec3::new(1.8, 0.8, 0.9),
                -4.,
            )?;
            lay(
                &mut m,
                Vec3::new(0.2, 2.5, 0.1),
                Vec3::new(1.6, 0.7, 1.1),
                9.,
            )?;
        }
        2 => {
            for i in 0..3 {
                let y = 0.6 + 1.1 * i as f32;
                let h = Vec3::new(1.9 - 0.15 * i as f32, 0.45, 1.3);
                lay(
                    &mut m,
                    Vec3::new(0.12 * i as f32, y, 0.),
                    h,
                    5. * i as f32 - 4.,
                )?;
            }
        }
        _ => {
            lay(&mut m, Vec3::new(0., 1.5, 0.), Vec3::new(1.4, 1.4, 1.3), 0.)?;
            // One that broke on the way: it lies where it fell.
            for (p, h, yaw) in [
                (Vec3::new(2.6, 0.4, 0.4), Vec3::new(0.7, 0.5, 0.8), 31.),
                (Vec3::new(2.2, 0.22, -1.2), Vec3::new(0.45, 0.32, 0.4), -20.),
                (Vec3::new(3.4, 0.15, -0.6), Vec3::new(0.3, 0.25, 0.3), 58.),
            ] {
                block(&mut m.stone, p, axes(yaw), h, tone(rng), SPLIT, rng)?;
            }
        }
    }
    Ok(m)
}

/// The orcs' derricks, ladders and sledges.
fn engines(w: &Warren, pit: &Pit, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let r = pit.half_m;
    let tread = pit.benches.first().map_or(0., |b| b.tread_m);
    let derricks = [
        // Beside the gallery mouth, never before it.
        ([r[0] * 0.34, -r[1] * 0.58], 215.),
        ([-r[0] * 0.55, r[1] * 0.62], 20.),
        ([-r[0] - tread * 0.55, -r[1] * 0.3], 90.),
        ([r[0] * 0.3, r[1] + tread * 1.55], 180.),
    ];
    let spots = (derricks.iter())
        .map(|&(at, yaw)| on_ground(pit, at, yaw))
        .collect();
    finish(derrick(rng)?, spots, out)?;
    // Ladders lean on the cut faces, one to a bench.
    let mut ladders = vec![];
    let (mut foot, mut base) = (0., pit.at[1]);
    for (k, bench) in pit.benches.iter().enumerate() {
        for i in 0..14 {
            let u = (i as f32 / 13. - 0.5) * 1.6 * (r[0] + foot) + 3. * k as f32;
            let side = if k % 2 == 0 { 1. } else { -1. };
            let v = side * (r[1] + foot - 1.4);
            let toe = pit.frame().to_world([u, v]);
            let head = pit.frame().to_world([u, v + side * 5.]);
            let whole = (ground(pit, toe) - base).abs() < 0.2
                && (ground(pit, head) - base - bench.rise_m).abs() < 0.2
                && w.open([toe[0], base + 2., toe[1] + side * 4.]) < -1.;
            if whole {
                let yaw = if side > 0. { 0. } else { 180. };
                ladders.push(on_ground(pit, [u, v], yaw));
                break;
            }
        }
        foot += bench.tread_m;
        base += bench.rise_m;
    }
    let rise = pit.benches.first().map_or(9., |b| b.rise_m);
    finish(ladder(rise)?, ladders, out)
}

/// A mast on stays, a boom, and a stone in the air.
fn derrick(rng: &mut Rng) -> EngineResult<Casting> {
    let mut m = Casting::default();
    let wood = &mut m.enamel;
    let top = Y * 15.;
    beam(wood, -Y * 0.4, top, 0.62, timber())?;
    let (heel, tip) = (Y * 1.7 + Z * 0.3, Vec3::new(0., 12.2, 9.4));
    beam(wood, heel, tip, 0.42, timber())?;
    // The foot: two crossed sleepers, wedged with rubble.
    beam(
        wood,
        Vec3::new(-2.6, 0.1, 0.),
        Vec3::new(2.6, 0.1, 0.),
        0.5,
        timber(),
    )?;
    beam(
        wood,
        Vec3::new(0., 0.34, -2.6),
        Vec3::new(0., 0.34, 2.6),
        0.46,
        timber(),
    )?;
    for (a, b) in [(X, 1.), (-X, 1.), (Z, 0.92), (-Z, 0.92)] {
        beam(wood, a * 2.1 + Y * 0.3, Y * 3.1 * b, 0.24, timber())?;
    }
    // The windlass between its cheeks, behind the mast.
    let drum = Vec3::new(0., 1.35, -1.9);
    for k in BOTH {
        let foot = drum + X * k * 1.25;
        beam(
            wood,
            foot - Y * 1.4 - Z * 0.6,
            foot + Y * 0.35,
            0.24,
            timber(),
        )?;
        beam(
            wood,
            foot - Y * 1.4 + Z * 0.6,
            foot + Y * 0.33,
            0.22,
            timber(),
        )?;
        for i in 0..4 {
            let a = PI * (i as f32 * 0.5 + 0.2);
            let d = Y * a.sin() + Z * a.cos();
            beam(
                wood,
                drum + X * k * 1.55,
                drum + X * k * 1.55 + d * 1.05,
                0.12,
                timber(),
            )?;
        }
    }
    beam(wood, drum - X * 1.7, drum + X * 1.7, 0.5, timber())?;
    for i in 0..9 {
        hoop(
            &mut m.cloth,
            drum + X * (i as f32 * 0.13 - 0.52),
            Y,
            Z,
            0.31,
            0.11,
            rope(),
        )?;
    }
    for i in 0..5 {
        let y = 3.4 + 0.11 * i as f32;
        hoop(&mut m.cloth, Y * y, X, Z, 0.38, 0.1, rope())?;
    }
    let line = &mut m.cloth;
    beam(line, drum + Y * 0.3, top - Y * 0.6 - Z * 0.3, 0.065, rope())?;
    beam(line, top - Y * 0.5, tip, 0.066, rope())?;
    for (x, z) in [(8.5, -6.), (-8.5, -6.), (0., -11.)] {
        let stake = Vec3::new(x, 0., z);
        beam(line, top - Y * 0.2, stake + Y * 0.5, 0.06, rope())?;
        beam(
            &mut m.enamel,
            stake - Y * 0.4 + stake * 0.04,
            stake + Y * 0.9 - stake * 0.02,
            0.2,
            timber(),
        )?;
    }
    // The stone, its rope basket and the hook block.
    let load = Vec3::new(0., 5.2, 9.4);
    let h = Vec3::new(1.5, 0.75, 0.85);
    block(&mut m.stone, load, axes(17.), h, tone(rng), SPLIT, rng)?;
    let hook = load + Y * 2.5;
    beam(&mut m.cloth, hook, tip - Y * 0.15, 0.07, rope())?;
    beam(&mut m.bronze, hook - Y * 0.28, hook + Y * 0.3, 0.34, iron())?;
    let [x, _, z] = axes(17.);
    for (a, b) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
        let rim = load + x * (a * 0.95) + z * (b * 0.89);
        beam(&mut m.cloth, hook - Y * 0.25, rim + Y * 0.78, 0.062, rope())?;
        beam(&mut m.cloth, rim + Y * 0.78, rim - Y * 0.8, 0.062, rope())?;
    }
    m.stops.push((Y * 3., Vec3::new(0.7, 3., 0.7)));
    m.stops.push((drum - Y * 0.4, Vec3::new(1.7, 1., 0.8)));
    Ok(m)
}

/// A pole ladder up one face, leaning towards +z.
fn ladder(rise: f32) -> EngineResult<Casting> {
    let mut m = Casting::default();
    let (foot, head) = (Vec3::ZERO, Vec3::new(0., rise + 1.4, 2.3));
    let at = |t: f32| foot.lerp(head, t);
    for k in BOTH {
        let x = X * k * 0.52;
        beam(
            &mut m.enamel,
            foot + x * 1.15 - Y * 0.2,
            head + x * 0.9,
            0.17,
            timber(),
        )?;
    }
    let n = (rise / 0.42) as usize;
    for i in 1..=n {
        let p = at(i as f32 / (n as f32 + 1.5)) - Z * 0.06;
        beam(&mut m.enamel, p - X * 0.68, p + X * 0.68, 0.09, timber())?;
        if i % 5 == 0 {
            for k in BOTH {
                hoop(&mut m.cloth, p + X * k * 0.53, X, Y, 0.13, 0.05, rope())?;
            }
        }
    }
    Ok(m)
}

/// Steps cut for giants down one half of the way, a metre to the step. The
/// other half stays the ramp the rest of the world has to use.
fn giants_stair(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let id = "giants_stair";
    let piece =
        (w.file().pieces.iter().find(|p| p.id == id)).ok_or_else(|| bad("no giants' stair"))?;
    let PieceKind::Tunnel {
        points, width_m, ..
    } = &piece.kind
    else {
        return Err(bad("the giants' stair is a passage"));
    };
    let home = Vec3::from_array(points[0]);
    let mut m = Casting::default();
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(Vec3::from_array);
        let run = flat::dist(pair[0], pair[1]);
        let drop = a.y - b.y;
        if drop < 6. {
            continue;
        }
        let steps = drop.round().max(1.);
        let yaw = flat::yaw_of(b - a);
        let ax = axes(yaw);
        for i in 1..steps as usize {
            let t = i as f32 / steps;
            let mid = a.lerp(b, t) - home;
            // From the inner wall to well short of the middle: the ramp stays wide enough to ride.
            let half = Vec3::new(width_m * 0.2, 1.1, run / steps * 0.5 - 0.02);
            let c = mid + ax[0] * (width_m * 0.32) + Y * (0.45 - half.y + rng.range([-0.05, 0.05]));
            block(&mut m.stone, c, ax, half, tone(rng), SPLIT, rng)?;
            m.turned
                .push((Place::new(c.x, c.y, c.z).with_yaw_deg(yaw), half));
        }
    }
    finish(m, vec![Place::new(home.x, home.y, home.z)], out)
}

/// The cut galleries: pillars left square, bays where the next stone was half
/// freed, and shafts sunk from the steppe for light.
fn halls(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    for id in ["first_gallery", "saw_floor", "deep_pillars"] {
        let room = Hall::of(w, id)?;
        let mut kinds: [Vec<Place>; 3] = Default::default();
        for (i, p) in room.pillars.iter().enumerate() {
            kinds[(i * 2 + i / 5) % 3].push(room.place(Vec3::new(p[0], 0., p[1]), 90. * i as f32));
        }
        for spots in kinds {
            finish(pillar(room.half.y, rng)?, spots, out)?;
        }
    }
    for id in [
        "first_gallery",
        "split_hall",
        "tally_hall",
        "deep_pillars",
        "stair_foot",
    ] {
        let room = Hall::of(w, id)?;
        let mut kinds: [Vec<Place>; 3] = Default::default();
        for (i, at) in room.wall_spots(w, 7.6, 7., 0.).into_iter().enumerate() {
            if rng.f32() < 0.75 {
                kinds[i % 3].push(at);
            }
        }
        for spots in kinds {
            finish(bay(rng)?, spots, out)?;
        }
    }
    let shafts = [
        ("first_gallery", [0., 0.42]),
        ("split_hall", [0.1, -0.35]),
        ("tally_hall", [-0.2, 0.1]),
        ("deep_pillars", [0.41, 0.4]),
        ("deep_pillars", [-0.41, -0.4]),
        ("grey_court", [-0.05, 0.12]),
        ("grey_court", [0.45, -0.35]),
    ];
    for (id, [u, v]) in shafts {
        let room = Hall::of(w, id)?;
        let mut at = Vec3::new(u * room.half.x, 3., v * room.half.z);
        while w.drawn_open(room.world(at).to_array()) > 0. && at.y < room.half.y + 3. {
            at.y += 0.1;
        }
        let lit = room.world(at - Y * 0.9);
        out.1.push(Lamp::spot(
            lit,
            Vec3::new(0.16, -1., 0.1),
            34.,
            rgb(255, 246, 230),
            2600.,
            34.,
        ));
        out.1.push(Lamp::point(
            lit - Y * (at.y * 0.55),
            rgb(196, 212, 240),
            11.,
            24.,
        ));
        finish(shaft(rng)?, vec![room.place(at, 0.)], out)?;
    }
    Ok(())
}

/// Half a pillar's width once it was squared up.
const PILLAR_M: f32 = 2.75;

/// A pillar of the living rock, `tall` high, sawn down in lifts.
fn pillar(tall: f32, rng: &mut Rng) -> EngineResult<Casting> {
    let mut m = Casting::default();
    let (mut y, mut row) = (-0.3, 0);
    while y < tall + 0.3 {
        let h = rng.range([1.5, 2.9]).min(tall + 0.4 - y).max(0.5);
        let out = PILLAR_M - 0.05 * (row % 2) as f32 - rng.range([0., 0.07]);
        let half = Vec3::new(out, h * 0.5 - 0.02, out - 0.02);
        let dress = if rng.f32() < 0.4 { SPLIT } else { SAWN };
        block(
            &mut m.stone,
            Y * (y + h * 0.5),
            axes(0.),
            half,
            tone(rng),
            dress,
            rng,
        )?;
        // The kerf the saw left between two lifts, no higher than the gap.
        let kerf = Vec3::new(out - 0.12, 0.02, out - 0.12);
        add_turned_box(&mut m.stone, Y * (y + h), axes(0.), kerf, cut_dark())?;
        if h > 1.8 && rng.f32() < 0.5 {
            drilled(
                &mut m,
                Y * (y + h * 0.5) + Z * (out - 0.02),
                Z,
                X,
                [out * 1.7, h],
                rng,
            )?;
        }
        y += h;
        row += 1;
    }
    m.stops
        .push((Y * tall * 0.5, Vec3::new(PILLAR_M, tall * 0.5, PILLAR_M)));
    Ok(m)
}

/// The next stones of a wall, drilled along their tops and never taken: the
/// wall's foot is the origin and +z the room.
fn bay(rng: &mut Rng) -> EngineResult<Casting> {
    let mut m = Casting::default();
    let mut y = -0.1;
    for row in 0..3 {
        let h = rng.range([1.2, 2.1]);
        let mut x = -3.3;
        while x < 3. {
            let long = rng.range([1.7, 3.6]).min(3.3 - x);
            let front = rng.range([0.35, 1.3]) - 0.28 * row as f32;
            let c = Vec3::new(x + long * 0.5, y + h * 0.5, front - 1.);
            x += long;
            if row > 0 && rng.f32() < 0.3 {
                continue;
            }
            let half = Vec3::new(long * 0.5 - 0.04, h * 0.5 - 0.03, 1.);
            block(&mut m.stone, c, axes(0.), half, tone(rng), SAWN, rng)?;
            m.stops.push((c, half));
            if rng.f32() < 0.5 {
                drilled(&mut m, c + Z, Z, X, [long, h], rng)?;
            }
        }
        y += h;
    }
    Ok(m)
}

/// The foot of a light shaft in a ceiling, and the sky at the top of it.
fn shaft(rng: &mut Rng) -> EngineResult<Casting> {
    const HALF_M: f32 = 2.2;
    let mut m = Casting::default();
    for k in BOTH {
        for (a, long, y) in [(X, HALF_M, 0.), (Z, HALF_M + 0.9, 0.03)] {
            let b = Y.cross(a);
            let c = a * (k * (HALF_M + 0.45)) + Y * y;
            block(
                &mut m.stone,
                c,
                [a, Y, a.cross(Y)],
                Vec3::new(0.45, 0.6, long),
                tone(rng),
                SPLIT,
                rng,
            )?;
            // The rope that let the first cutters down still hangs there.
            if a == X && k > 0. {
                let p = b * 0.7 + X * (HALF_M - 0.3);
                beam(&mut m.cloth, p + Y * 0.3, p - Y * 7.5, 0.06, rope())?;
            }
        }
    }
    let sky = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .iter()
        .map(|&(x, z)| {
            let id = m
                .light
                .add_point(Vec3::new(x, -0.35, z) * Vec3::new(HALF_M + 0.1, 1., HALF_M + 0.1))?;
            m.light.set_point_color(id, rgb(255, 240, 214))?;
            Ok(id)
        })
        .collect::<EngineResult<Vec<_>>>()?;
    m.light.add_triangle(sky[0], sky[1], sky[2])?;
    m.light.add_triangle(sky[0], sky[2], sky[3])?;
    Ok(m)
}

/// The long saw in its frame, halfway through a block.
fn saw(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let mut m = Casting::default();
    let bed = Vec3::new(3.1, 1.15, 1.7);
    let c = Y * (bed.y + 0.35);
    let deep = 0.62;
    // The slot is the gap between two halves that still share a foot.
    let foot = bed.y * (1. - deep);
    block(
        &mut m.stone,
        Y * (0.35 + foot),
        axes(0.),
        Vec3::new(bed.x, foot, bed.z),
        tone(rng),
        SAWN,
        rng,
    )?;
    let upper = bed.y - foot;
    for k in BOTH {
        let z = bed.z * 0.5 + 0.03;
        let h = Vec3::new(bed.x * 0.995, upper, bed.z * 0.5 - 0.03);
        let at = c + Y * foot + Z * k * z;
        block(&mut m.stone, at, axes(0.), h, tone(rng), SAWN, rng)?;
    }
    m.stops.push((c, bed));
    for x in [-2.3, 0., 2.3] {
        beam(
            &mut m.enamel,
            Vec3::new(x, 0.17, -2.5),
            Vec3::new(x, 0.17, 2.5),
            0.36,
            timber(),
        )?;
    }
    let blade = 0.35 + foot * 2. + 0.35;
    let reach = 5.2;
    add_turned_box(
        &mut m.bronze,
        Y * blade,
        axes(0.),
        Vec3::new(reach, 0.3, 0.018),
        rgb(150, 136, 124),
    )?;
    for i in 0..52 {
        let x = (i as f32 / 51. - 0.5) * reach * 1.94;
        let tooth = Vec3::new(x, blade - 0.3, 0.);
        beam(
            &mut m.bronze,
            tooth - Y * 0.08,
            tooth + Y * 0.05,
            0.06,
            rgb(176, 160, 146),
        )?;
    }
    // The frame it swings in, with its stretcher rope twisted tight.
    for k in BOTH {
        let x = X * k * reach;
        beam(
            &mut m.enamel,
            x + Y * (blade - 0.6),
            x + Y * (blade + 2.4),
            0.26,
            timber(),
        )?;
        for s in BOTH {
            let post = X * k * 4.2 + Z * s * 2.6;
            beam(
                &mut m.enamel,
                post - Y * 0.3,
                X * k * 4.2 + Z * s * 0.55 + Y * 6.6,
                0.34,
                timber(),
            )?;
        }
        beam(
            &mut m.cloth,
            x * 0.98 + Y * (blade + 1.4),
            X * k * 4.2 + Y * 6.4,
            0.07,
            rope(),
        )?;
    }
    let mid = Y * (blade + 1.2);
    beam(
        &mut m.enamel,
        mid - X * reach,
        mid + X * reach,
        0.24,
        timber(),
    )?;
    beam(
        &mut m.cloth,
        mid + Y * 1.05 - X * reach,
        mid + Y * 1.05 + X * reach,
        0.075,
        rope(),
    )?;
    beam(
        &mut m.enamel,
        Y * 6.7 - X * 5.3,
        Y * 6.7 + X * 5.3,
        0.4,
        timber(),
    )?;
    // In the corner no way through the room crosses.
    let (p, yaw) = w.chamber_spot("saw_floor", [0.45, -0.42]).map_err(bad)?;
    finish(
        m,
        vec![Place::new(p[0], p[1], p[2]).with_yaw_deg(yaw + 24.)],
        out,
    )
}

/// Those who met the thing in the grey court. Each looks where it stood.
fn looked_at(w: &Warren, out: &mut Out) -> EngineResult<()> {
    const COURT: &str = "grey_court";
    let grey = rgb(206, 200, 194);
    /// Creature, clip, moment, size, and where in the court they stand.
    type Caught = (&'static str, &'static str, f32, f32, &'static [[f32; 2]]);
    let caught: [Caught; 4] = [
        ("creature_hill_giant", "Attack", 0.45, 1.5, &[[-0.3, 0.42]]),
        (
            "creature_goblin_scavenger",
            "Run",
            0.2,
            1.05,
            &[[0.38, 0.1], [0.5, -0.22], [0.2, 0.55]],
        ),
        (
            "creature_redjaw_gnoll",
            "Attack",
            0.35,
            1.,
            &[[0.12, -0.5], [-0.5, -0.12]],
        ),
        (
            "creature_goblin_scavenger",
            "Death",
            0.3,
            1.05,
            &[[0.58, 0.18], [-0.1, 0.64]],
        ),
    ];
    for (creature, clip, at_s, scale, spots) in caught {
        let mut mesh = petrified(creature, clip, at_s, scale, grey)?;
        let half = mesh.bounds().map_or(1., |(lo, hi)| (hi.y - lo.y) * 0.5);
        stone_of("granite", 1.6, &mut mesh)?;
        let mut places = vec![];
        for (i, &at) in spots.iter().enumerate() {
            let (p, _) = w.chamber_spot(COURT, at).map_err(bad)?;
            // Turned to the middle of the court, give or take.
            let look = flat::yaw_to(p, w.chamber_spot(COURT, [0., 0.]).map_err(bad)?.0);
            let place = Place::new(p[0], p[1] - 0.04, p[2]).with_yaw_deg(look + 9. * i as f32 - 8.);
            let mut stop = place;
            stop.position.y += half;
            out.2
                .push((stop, Vec3::new(half * 0.32, half, half * 0.32)));
            places.push(place);
        }
        out.0.push((mesh.prepare(), places));
    }
    Ok(())
}
