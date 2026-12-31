//! The Mist Ferry Cellars: ferries turned over, ribs and keel and old green
//! paint, winding down round the well with the bell in it to a landing with
//! one ferry still afloat.
use super::forms::dimmed;
use super::hewn::{axes, block, SPLIT};
use super::room::Room;
use super::works::{decking, jar, roof_over, rope, wooden, Works};
use super::*;

fn oak() -> Color {
    rgb(140, 118, 94)
}
fn wet() -> Color {
    rgb(98, 84, 70)
}
/// Ferry green, once a year for as long as there was a ferry.
fn paint() -> Color {
    rgb(116, 158, 138)
}
fn hemp() -> Color {
    rgb(196, 166, 118)
}
fn brass() -> Color {
    rgb(224, 176, 92)
}
/// The light that stands over the water where no lamp is.
const WISP: [u8; 3] = [126, 206, 255];

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    slip(&mut k)?;
    for id in ["fare_house", "hull_row", "rope_walk", "hands_hull", "sixth_hull"] {
        hull(&mut k, id)?;
    }
    fares(&mut k)?;
    coils(&mut k)?;
    berths(&mut k)?;
    pennies(&mut k)?;
    bell(&mut k)?;
    tackle(&mut k)?;
    landing(&mut k)?;
    Ok(k.art)
}

/// A mooring post with its turns of rope, `h` over the floor.
fn bollard(m: &mut Casting, at: Vec3, h: f32) -> EngineResult<()> {
    turned(
        &mut m.enamel,
        at - Y * 0.5,
        [(0., 0.25, 0.), (h * 0.7 + 0.5, 0.235, 0.012), (h + 0.36, 0.24, 0.), (h + 0.46, 0.27, 0.), (h + 0.5, 0.2, 0.)],
        12,
        wet(),
    )?;
    for j in 0..4 {
        let tilt = 0.06 * (j as f32 * 2.3).sin();
        let (a, b) = ((X + Y * tilt).normalize(), (Z - Y * tilt).normalize());
        hoop(&mut m.cloth, at + Y * (h * 0.45 + 0.075 * j as f32), a, b, 0.29, 0.07, dimmed(hemp(), 0.85 + 0.05 * j as f32))?;
    }
    m.stops.push((at + Y * h * 0.5, Vec3::new(0.24, h * 0.5, 0.24)));
    Ok(())
}

/// Rope as it is put away: a flat coil, every turn a little off the last.
fn coil(m: &mut Mesh, at: Vec3, r: f32, high: usize) -> EngineResult<()> {
    for i in 0..high {
        for j in 0..3 {
            let off = Vec3::new((i as f32 * 1.9).sin(), 0., (i as f32 * 2.7).cos()) * 0.03;
            let ring = r - 0.13 * j as f32 - 0.02 * (i % 2) as f32;
            hoop(m, at + off + Y * (0.05 + 0.095 * i as f32), X, Z, ring, 0.1, dimmed(hemp(), 0.78 + 0.07 * ((i + j) % 4) as f32))?;
        }
    }
    Ok(())
}

/// An oar from its grip at `a` to the tip of its blade at `b`.
fn oar(m: &mut Mesh, a: Vec3, b: Vec3) -> EngineResult<()> {
    let neck = a.lerp(b, 0.72);
    beam(m, a, neck, 0.075, oak())?;
    let dir = (b - a).normalize();
    let side = dir.cross(Y).normalize_or(X);
    let up = side.cross(dir);
    for s in BOTH {
        beam(m, neck + side * s * 0.02, b + side * s * 0.075 + up * 0.004 * s, 0.085, paint())?;
    }
    Ok(())
}

/// The old slip: the posts the cable ran between, and a prow with nothing
/// behind it leaning on the bank.
fn slip(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    let mut m = Casting::default();
    for side in BOTH {
        let foot = Vec3::new(side * 4., -0.6, 2.2);
        let head = foot + Vec3::new(-side * 0.25, 5.2, 0.);
        beam(&mut m.enamel, foot, head, 0.46, wet())?;
        beam(&mut m.enamel, head - Y * 1.4, head + Vec3::new(side * 1.5, -4.2, 1.6), 0.24, wet())?;
        m.stops.push((foot + Y * 2., Vec3::new(0.3, 2., 0.3)));
        for j in 0..5 {
            hoop(&mut m.cloth, head - Y * (0.5 + 0.09 * j as f32), X, Z, 0.36, 0.08, dimmed(hemp(), 0.9))?;
        }
    }
    let [a, b] = [-1., 1.].map(|s: f32| Vec3::new(s * 3.8, 3.95, 2.2));
    rope(&mut m.cloth, a, b, 0.55, 0.055)?;
    // The drum the cable was wound on.
    for x in [-1., 1.] {
        hoop(&mut m.enamel, Vec3::new(-5.6 + x * 0.62, 0.7, 4.6), Y, Z, 0.72, 0.13, oak())?;
        for i in 0..3 {
            let a = PI * i as f32 / 3.;
            let d = Vec3::new(0., a.sin(), a.cos()) * 0.7;
            let c = Vec3::new(-5.6 + x * 0.62, 0.7, 4.6);
            beam(&mut m.enamel, c - d, c + d, 0.11, wet())?;
        }
    }
    for j in 0..9 {
        hoop(&mut m.cloth, Vec3::new(-6.02 + 0.105 * j as f32, 0.7, 4.6), Y, Z, 0.42, 0.1, dimmed(hemp(), 0.8 + 0.05 * (j % 3) as f32))?;
    }
    beam(&mut m.enamel, Vec3::new(-6.5, 0.7, 4.6), Vec3::new(-4.7, 0.7, 4.6), 0.2, wet())?;
    m.stops.push((Vec3::new(-5.6, 0.7, 4.6), Vec3::new(0.8, 0.7, 0.7)));
    k.lay(m, places)
}

/// The ribs, the stringers and the keel of the boat that is this room's roof.
fn hull(k: &mut Works, id: &str) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Casting::default();
    let every = 2.3;
    let n = ((room.size.z * 2. - 2.4) / every) as usize;
    let mut crown: Option<Vec3> = None;
    let mut lines: [[Option<Vec3>; 2]; 2] = [[None; 2]; 2];
    for i in 0..=n {
        let z = -room.size.z + 1.2 + every * i as f32;
        let from = Vec3::new(0., 0.6, z);
        if room.air(from) <= 0. {
            continue;
        }
        let top = Vec3::new(0., roof_over(&room, 0., z), z);
        if let Some(last) = crown {
            // The keel hangs clear of the ribs' heads, false keel under it.
            beam(&mut m.enamel, last - Y * 0.3, top - Y * 0.3, 0.46, wet())?;
        }
        crown = Some(top);
        for (s, side) in BOTH.into_iter().enumerate() {
            let hit = |y: f32| room.wall(Vec3::new(0., y, z), X * side, 20.).map(|p| p - X * side * 0.12);
            let high = [0.3f32, 0.34, 0.58, 0.8].map(|t| if t == 0.3 { 0.2 } else { top.y * t });
            let [Some(a), Some(b), Some(c), Some(d)] = high.map(hit) else {
                continue;
            };
            let clear = !room.on_a_way(a, 3.2);
            // A futtock sawn off over the way, lashed to the next.
            let foot = if clear { a - Y * 0.5 } else { b.lerp(c, 0.55) };
            let head = top - Y * 0.24 + X * side * 0.12;
            let thick = 0.17 * k.rng.range([0.88, 1.14]);
            let tint = dimmed(oak(), k.rng.range([0.72, 1.08]));
            if clear {
                root(&mut m.enamel, [(foot, thick * 1.2), (b, thick * 1.1), (c, thick), (d, thick * 0.9), (head, thick * 0.8)], 0.35, tint)?;
                m.stops.push((a + Y * 1.2 - X * side * 0.1, Vec3::new(0.2, 1.2, 0.2)));
            } else {
                root(&mut m.enamel, [(foot, thick), (c, thick), (d, thick * 0.9), (head, thick * 0.8)], 0.35, tint)?;
            }
            for (j, p) in [c, d].into_iter().enumerate() {
                let p = p - X * side * 0.26;
                if let Some(last) = lines[s][j].replace(p) {
                    beam(&mut m.enamel, last, p, 0.17, dimmed(oak(), 0.82 + 0.1 * j as f32))?;
                }
            }
            if i % 3 == 1 {
                for j in 0..4 {
                    hoop(&mut m.cloth, c - X * side * 0.12 + Y * 0.09 * (j as f32 - 1.5), X, Z, 0.32, 0.055, dimmed(hemp(), 0.7))?;
                }
            }
        }
        // A thwart across, a lantern on some.
        if i % 3 == 1 {
            let y = top.y * 0.6;
            if let [Some(a), Some(b)] = [-X, X].map(|d| room.wall(Vec3::new(0., y, z + 0.5), d, 20.)) {
                beam(&mut m.enamel, a - X * 0.3, b + X * 0.3, 0.2, dimmed(paint(), 0.8))?;
                let hang = Vec3::new(a.x * 0.35, y, z + 0.5);
                lantern(&mut m, hang, 0.85)?;
            }
        }
    }
    k.lay(m, vec![room.place()])
}

/// A ferry lantern on `drop` metres of chain, lit.
fn lantern(m: &mut Casting, from: Vec3, drop: f32) -> EngineResult<()> {
    let c = from - Y * drop;
    rope(&mut m.bronze, from, c + Y * 0.24, 0., 0.016)?;
    turned(&mut m.bronze, c + Y * 0.12, [(0., 0.15, 0.), (0.05, 0.15, 0.), (0.15, 0.05, 0.), (0.17, 0., 0.)], 10, iron())?;
    turned(&mut m.bronze, c - Y * 0.2, [(0., 0.1, 0.), (0.02, 0.14, 0.), (0.06, 0.14, 0.), (0.065, 0., 0.)], 10, iron())?;
    for i in 0..4 {
        let a = TAU * i as f32 / 4.;
        let d = Vec3::new(a.cos(), 0., a.sin()) * 0.125;
        beam(&mut m.bronze, c + d - Y * 0.16, c + d + Y * 0.14, 0.018, iron())?;
    }
    m.beds.push((c - Y * 0.11, 0.05));
    m.lamps.push((c, rgb(255, 196, 118), 7.5, 11.));
    Ok(())
}

/// Where the fares were taken: a counter made of a rudder, the rates board
/// over it, a stool nobody has moved.
fn fares(k: &mut Works) -> EngineResult<()> {
    let room = k.room("fare_house")?;
    let mut m = Casting::default();
    decking(&mut m.enamel, Vec3::new(-1.7, 1.06, 0.), Vec3::new(1.7, 1.06, 0.), 0.9, 0., paint(), &mut k.rng)?;
    for x in [-1.4, 1.4] {
        beam(&mut m.enamel, Vec3::new(x, -0.1, 0.), Vec3::new(x, 1., 0.), 0.3, wet())?;
        beam(&mut m.enamel, Vec3::new(x, 0.98, -0.44), Vec3::new(x, 0.98, 0.44), 0.14, wet())?;
    }
    for (i, x) in [-1.1, -0.9, -0.55, 0.3, 0.42].into_iter().enumerate() {
        let p = Vec3::new(x, 1.12, 0.1 - 0.09 * (i % 3) as f32);
        turned(&mut m.bronze, p, [(0., 0.05, 0.), (0.02 + 0.02 * (i % 2) as f32, 0.05, 0.), (0.025 + 0.02 * (i % 2) as f32, 0., 0.)], 8, brass())?;
    }
    turned(&mut m.enamel, Vec3::new(0.2, 0., -1.1), [(-0.05, 0.16, 0.), (0.42, 0.13, 0.), (0.46, 0.24, 0.), (0.54, 0.24, 0.), (0.55, 0., 0.)], 12, oak())?;
    m.stops.push((Y * 0.55, Vec3::new(1.75, 0.55, 0.48)));
    oar(&mut m.enamel, Vec3::new(2.3, 0., -1.2), Vec3::new(2.5, 3.1, -1.5))?;
    oar(&mut m.enamel, Vec3::new(2.62, 0., -1.15), Vec3::new(2.95, 3.0, -1.5))?;
    let places = k.feet(&room, 10, 1.9, 3.6).first().map(|f| f.place(&room));
    k.lay(m, places.into_iter().collect())
}

/// Rope for a hundred years of crossings, along the walls of the walk.
fn coils(k: &mut Works) -> EngineResult<()> {
    for (id, n, berth) in [("rope_walk", 12, 2.7), ("hull_row", 9, 3.6)] {
        let room = k.room(id)?;
        for (i, foot) in k.feet(&room, n, 0.95, berth).into_iter().enumerate() {
            let mut m = Casting::default();
            let high = 3 + (i * 5) % 7;
            coil(&mut m.cloth, Vec3::ZERO, 0.62, high)?;
            m.stops.push((Y * 0.06 * high as f32, Vec3::new(0.5, 0.06 * high as f32, 0.5)));
            if i % 3 == 0 {
                bollard(&mut m, Vec3::new(1.15, 0., -0.2), 0.9)?;
            } else if i % 3 == 1 {
                oar(&mut m.enamel, Vec3::new(-1., -0.25, 0.1), Vec3::new(-1.3, 3.2, -0.72))?;
            }
            k.lay(m, vec![foot.place(&room)])?;
        }
    }
    Ok(())
}

/// Hammocks in the hull where the hands sleep, slung along its sides.
fn berths(k: &mut Works) -> EngineResult<()> {
    let room = k.room("hands_hull")?;
    let mut m = Casting::default();
    for side in BOTH {
        for (i, z) in [-7.4f32, -3.2, 3.4, 7.6].into_iter().enumerate() {
            let y = 1.35 + 0.12 * ((i * 3) % 4) as f32;
            let ends = [z - 1.25, z + 1.25].map(|z| {
                let hit = room.wall(Vec3::new(0., y, z), X * side, 20.)?;
                (!room.on_a_way(hit, 3.4)).then_some(hit - X * side * 0.95)
            });
            let [Some(a), Some(b)] = ends else { continue };
            for (end, out) in [(a, -1.), (b, 1.)] {
                let post = end + Z * out * 0.35;
                beam(&mut m.enamel, post.with_y(-0.3), post.with_y(y + 0.55), 0.15, wet())?;
                m.stops.push((post.with_y(0.8), Vec3::new(0.12, 0.8, 0.12)));
                rope(&mut m.cloth, post.with_y(y + 0.42), end.with_y(y), 0., 0.03)?;
            }
            super::sea_cliff::hammock(&mut m.cloth, [a, b], X * 0.36)?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// Three hundred years of fares, in jars: what the family did not wish to
/// discuss with a gang.
fn pennies(k: &mut Works) -> EngineResult<()> {
    let room = k.room("sixth_hull")?;
    let mut m = Casting::default();
    for (i, foot) in k.feet(&room, 26, 0.55, 2.9).into_iter().enumerate() {
        let h = [0.62, 0.8, 0.5, 0.72][i % 4];
        jar(&mut m.stone, foot.at, h, i % 7 == 3, rgb(196, 168, 138))?;
        boss(&mut m.bronze, foot.at + Y * (h * 0.88), h * 0.22, brass())?;
        for j in 0..(i * 5) % 7 {
            let a = j as f32 * 2.4 + i as f32;
            let p = foot.at + foot.out * 0.42 + Vec3::new(a.sin(), 0., a.cos()) * 0.28;
            let Some(p) = room.floor(p) else { continue };
            turned(&mut m.bronze, p, [(0., 0.055, 0.), (0.014, 0.055, 0.), (0.015, 0., 0.)], 8, dimmed(brass(), 0.8))?;
        }
        m.stops.push((foot.at + Y * h * 0.5, Vec3::new(h * 0.36, h * 0.5, h * 0.36)));
    }
    k.lay(m, vec![room.place()])
}

/// How high the walk round the well lies over its floor.
fn walk_round(k: &Works) -> EngineResult<f32> {
    let well = k.w.file().pieces.iter().find(|p| p.id == "bell_cellar");
    let walk = well.and_then(|p| p.form.as_ref()).and_then(|f| f.ledges.first());
    walk.map(|l| l.y_m).ok_or_else(|| bad("the ferry's well has no walk round it"))
}

/// What let the old boats down the well: a rope at each corner through its
/// block, and posts with a line round the walk so that nobody follows them.
fn tackle(k: &mut Works) -> EngineResult<()> {
    let room = k.room("bell_cellar")?;
    let walk = walk_round(k)?;
    let mut m = Casting::default();
    for i in 0..4 {
        let a = TAU * (i as f32 + 0.5) / 4.;
        let d = Vec3::new(a.sin(), 0., a.cos());
        let high = walk + 7.2;
        let Some(wall) = room.wall(Y * high, d, 20.) else { continue };
        let block = d * 6.4 + Y * (high - 0.2);
        beam(&mut m.enamel, wall + d * 0.5, block + Y * 0.35 - d * 0.4, 0.4, wet())?;
        for s in [-0.12, 0.12] {
            boss(&mut m.bronze, block + d.cross(Y) * s, 0.2, iron())?;
        }
        let foot = d * 6.6;
        rope(&mut m.cloth, block, foot + Y * 0.3, 0., 0.05)?;
        rope(&mut m.cloth, block, wall.with_y(walk + 1.3) - d * 0.3, 0.6, 0.05)?;
        coil(&mut m.cloth, foot, 0.62, 4)?;
        m.stops.push((foot + Y * 0.25, Vec3::new(0.5, 0.25, 0.5)));
    }
    let n = 24;
    let edge = |i: usize| -> Option<Vec3> {
        let a = TAU * i as f32 / n as f32;
        let d = Vec3::new(a.sin(), 0., a.cos());
        // Outward from the drop: where the walk's boards begin.
        let on = |r: f32| room.floor(d * r + Y * walk).is_some();
        let r = (0..70).map(|j| 6. + 0.1 * j as f32).find(|r| on(*r))?;
        Some(d * (r + 0.45) + Y * walk)
    };
    let mut last: Option<Vec3> = edge(n - 1);
    for i in 0..n {
        let here = edge(i);
        if let Some(p) = here {
            beam(&mut m.enamel, p - Y * 0.3, p + Y * 1.12, 0.17, wet())?;
            m.stops.push((p + Y * 0.55, Vec3::new(0.12, 0.55, 0.12)));
            if let Some(from) = last {
                rope(&mut m.cloth, from + Y * 1., p + Y * 1., 0.16, 0.035)?;
            }
        }
        last = here;
    }
    k.lay(m, vec![room.place()])
}

/// The ferry bell: two metres of bronze on a beam of three keels, hung in the
/// well at the height of the walk round it.
fn bell(k: &mut Works) -> EngineResult<()> {
    let room = k.room("bell_cellar")?;
    let mut m = Casting::default();
    let hang = walk_round(k)? + 3.8;
    for (y, turn) in [(hang + 0.5, 0.), (hang + 1.05, 60f32)] {
        let d = Vec3::new(turn.to_radians().cos(), 0., turn.to_radians().sin());
        let [Some(a), Some(b)] = [d, -d].map(|d| room.wall(Y * y, d, 20.)) else {
            return Err(bad("the bell's beams need the walls of their cellar"));
        };
        beam(&mut m.enamel, a + d * 0.4, b - d * 0.4, 0.62, wet())?;
    }
    for x in BOTH {
        beam(&mut m.bronze, Vec3::new(x * 0.22, hang - 0.35, 0.), Vec3::new(x * 0.22, hang + 0.8, 0.), 0.1, iron())?;
    }
    // Two lanterns on the lower beam, so that the bronze is seen from the walk.
    for x in BOTH {
        lantern(&mut m, Vec3::new(x * 2.7, hang + 0.25, 0.), 1.2)?;
    }
    let lip = hang - 3.05;
    turned(
        &mut m.bronze,
        Y * lip,
        [
            (0., 1.4, 0.),
            (0.1, 1.44, 0.),
            (0.34, 1.26, 0.),
            (0.42, 1.27, 0.),
            (0.5, 1.2, 0.),
            (1.2, 0.92, 0.),
            (1.9, 0.8, 0.),
            (1.98, 0.82, 0.),
            (2.06, 0.77, 0.),
            (2.4, 0.56, 0.),
            (2.62, 0.24, 0.),
            (2.75, 0.2, 0.),
        ],
        28,
        brass(),
    )?;
    // Its inside, and the clapper.
    turned(&mut m.bronze, Y * lip, [(2.3, 0., 0.), (2.2, 0.5, 0.), (1.2, 0.8, 0.), (0.3, 1.12, 0.), (0.012, 1.39, 0.)], 28, dimmed(brass(), 0.5))?;
    beam(&mut m.bronze, Y * (lip + 2.2), Y * (lip + 0.2), 0.09, iron())?;
    boss(&mut m.bronze, Y * (lip + 0.1), 0.24, iron())?;
    // The pull, over a block to the wall where one rings.
    let pull = k.w.fittings.fixtures.iter().find(|f| f.id == "bell_rope").map(|f| f.at);
    let pull = pull.ok_or_else(|| bad("the ferry bell has no rope to ring it"))?;
    let hand = room.place().to_matrix().inverse().transform_point3(Vec3::from_array(pull));
    let over = hand.with_y(hang - 1.2) + Z * 0.35;
    let Some(wall) = room.wall(over, -Z, 14.) else {
        return Err(bad("the bell's pull runs into no wall"));
    };
    rope(&mut m.cloth, Y * (lip + 0.05), over, 0.5, 0.03)?;
    rope(&mut m.cloth, over, hand.with_y(1.5) + Z * 0.35, 0., 0.03)?;
    for j in 0..5 {
        hoop(&mut m.cloth, hand.with_y(1.45 - 0.05 * j as f32) + Z * 0.35, X, Z, 0.05, 0.045, hemp())?;
    }
    boss(&mut m.bronze, over, 0.14, iron())?;
    beam(&mut m.enamel, over + Y * 0.2, wall + Y * 0.2 - Z * 0.4, 0.22, wet())?;
    m.lamps.push((Vec3::new(0., lip - 1.2, 0.), rgb(255, 208, 138), 9., 14.));
    k.lay(m, vec![room.place()])?;
    let mut brackets = Casting::default();
    beam(&mut brackets.enamel, Vec3::new(0., 3., -0.9), Vec3::new(0., 3., 0.35), 0.16, wet())?;
    beam(&mut brackets.enamel, Vec3::new(0., 2.2, -0.8), Vec3::new(0., 2.95, 0.05), 0.12, wet())?;
    lantern(&mut brackets, Vec3::new(0., 2.95, 0.2), 0.45)?;
    let places = k.feet(&room, 6, 0.4, 2.6).iter().step_by(2).map(|f| f.place(&room)).collect();
    k.lay(brackets, places)
}

/// A flat ferry with a ramp at either end, `long` from post to post, afloat
/// with its boards `free` over the water it sits in.
fn ferry(m: &mut Casting, long: f32, wide: f32, k: &mut Works) -> EngineResult<()> {
    let half = long * 0.5;
    decking(&mut m.enamel, Vec3::new(0., 0.24, -half), Vec3::new(0., 0.24, half), wide, 0.03, oak(), &mut k.rng)?;
    for side in BOTH {
        for j in 0..3 {
            let out = side * (wide * 0.5 + 0.05 + 0.05 * j as f32);
            let y = -0.32 + 0.31 * j as f32;
            m.enamel.add_box(Vec3::new(out, y, 0.), Vec3::new(0.09, 0.33, long - 0.24 * j as f32), dimmed(paint(), 0.75 + 0.12 * j as f32))?;
        }
        for i in 0..4 {
            let z = -half + 0.9 + (long - 1.8) * i as f32 / 3.;
            beam(&mut m.enamel, Vec3::new(side * wide * 0.5, 0.1, z), Vec3::new(side * wide * 0.52, 1.35, z), 0.13, wet())?;
        }
        beam(&mut m.enamel, Vec3::new(side * wide * 0.52, 1.34, -half + 0.7), Vec3::new(side * wide * 0.52, 1.34, half - 0.7), 0.1, oak())?;
        m.stops.push((Vec3::new(side * wide * 0.52, 0.7, 0.), Vec3::new(0.12, 0.7, half - 0.6)));
        // The ends rake up out of the water.
        for i in 0..5 {
            let x = wide * (-0.4 + 0.2 * i as f32);
            beam(&mut m.enamel, Vec3::new(x, 0.12, side * half), Vec3::new(x, 0.62, side * (half + 1.5)), 0.24, dimmed(paint(), 0.8 + 0.06 * (i % 3) as f32))?;
        }
    }
    m.stops.push((Vec3::new(0., 0., 0.), Vec3::new(wide * 0.5, 0.3, half)));
    // The sweep on its post, and the lamp that says somebody is aboard.
    beam(&mut m.enamel, Vec3::new(0.6, 0.2, half - 0.7), Vec3::new(0.6, 1.5, half - 0.7), 0.15, wet())?;
    oar(&mut m.enamel, Vec3::new(0.1, 2.3, half - 3.1), Vec3::new(1.1, -0.2, half + 2.8))?;
    beam(&mut m.enamel, Vec3::new(-0.9, 0.2, -half + 0.8), Vec3::new(-0.9, 2.9, -half + 0.8), 0.14, wet())?;
    beam(&mut m.enamel, Vec3::new(-0.9, 2.8, -half + 0.8), Vec3::new(-0.3, 2.8, -half + 0.8), 0.1, wet())?;
    let c = Vec3::new(-0.34, 2.3, -half + 0.8);
    rope(&mut m.bronze, c + Y * 0.46, c - Y * 0.1, 0., 0.016)?;
    boss(&mut m.bronze, c - Y * 0.16, 0.11, iron())?;
    m.lamps.push((c, rgb(WISP[0], WISP[1], WISP[2]), 16., 15.));
    Ok(())
}

/// The landing under the river: a stage of boards, the last ferry on black
/// water, posts that were cut for bigger boats, and the lights.
fn landing(k: &mut Works) -> EngineResult<()> {
    let room = k.room("dry_landing")?;
    let deep = k.room("landing_deep")?;
    let level = k.w.file().pools.first().map(|p| p.level - room.mid.y).ok_or_else(|| bad("the landing has no water"))?;
    let c = deep.mid - room.mid;
    let c = Vec3::new(c.x, 0., c.z);
    let mut boat = Casting::default();
    ferry(&mut boat, 8.4, 3.4, k)?;
    // Its ramp lies on the edge of the dry floor.
    let bow = room.wall(c.with_y(level - 0.4), X, 40.).ok_or_else(|| bad("the ferry finds no bank"))?;
    let mut at = room.place();
    at.position = room.place().to_matrix().transform_point3(Vec3::new(bow.x - 5.4, level + 0.12, c.z - 1.5));
    k.lay(boat, vec![at.with_yaw_deg(at.yaw_degrees + 86.)])?;
    // The stage: from the dry floor out to the ferry's ramp.
    let mut m = Casting::default();
    let (from, to) = (Vec3::new(bow.x + 5.2, 0.2, c.z - 1.5), Vec3::new(bow.x + 0.2, 0.2, c.z - 1.5));
    decking(&mut m.enamel, from, to, 2.6, 0.05, oak(), &mut k.rng)?;
    let along = (to - from).normalize();
    let side = along.cross(Y);
    for t in [0.05, 0.95] {
        for s in BOTH {
            let p = from.lerp(to, t) + side * s * 1.42;
            bollard(&mut m, p.with_y(0.), 1.15)?;
        }
    }
    coil(&mut m.cloth, from.with_y(0.) - along * 1.4 + side * 1.2, 0.68, 6)?;
    k.lay(m, vec![room.place()])?;
    posts(k, &room, c)?;
    for (x, z, high) in [(-5., -4.6, 1.1), (4.2, 5.2, 1.5), (-6.4, 2.4, 0.8), (1.5, -6.2, 1.3)] {
        let p = room.place().to_matrix().transform_point3(c + Vec3::new(x, level + high, z));
        k.light(Lamp::point(p, rgb(WISP[0], WISP[1], WISP[2]), 11., 11.));
    }
    frames(k, &room)
}

/// Tarred posts standing out of the water, rope from one to the next.
fn posts(k: &mut Works, room: &Room, c: Vec3) -> EngineResult<()> {
    let mut m = Casting::default();
    let mut last: Option<Vec3> = None;
    for i in 0..9 {
        let a = TAU * i as f32 / 9.;
        let p = c + Vec3::new(a.sin() * 10.2, 0., a.cos() * 11.);
        if room.air(p + Y * 1.2) < 0.7 || room.on_a_way(p, 2.8) {
            last = None;
            continue;
        }
        let high = [1.9, 2.7, 1.4][i % 3];
        turned(&mut m.enamel, p - Y * 5., [(0., 0.24, 0.), (5. + high * 0.8, 0.21, 0.02), (5. + high, 0.17, 0.), (5.03 + high, 0., 0.)], 10, dimmed(wet(), 0.8))?;
        m.stops.push((p + Y * high * 0.5, Vec3::new(0.24, high * 0.5, 0.24)));
        let tie = p + Y * (high - 0.35);
        for j in 0..3 {
            hoop(&mut m.cloth, tie - Y * 0.07 * j as f32, X, Z, 0.25, 0.06, hemp())?;
        }
        if let Some(from) = last.replace(tie) {
            rope(&mut m.cloth, from, tie, 0.7, 0.035)?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// The landing's own roof is a barrel of brick and boards on oak frames.
fn frames(k: &mut Works, room: &Room) -> EngineResult<()> {
    let mut m = Casting::default();
    let n = 5;
    for i in 0..n {
        let z = -room.size.z * 0.82 + room.size.z * 1.64 * i as f32 / (n - 1) as f32;
        let high = room.size.y * 0.45;
        let [Some(l), Some(r)] = [-X, X].map(|d| room.wall(Vec3::new(0., high, z), d, 40.)) else {
            continue;
        };
        let top = Vec3::new(0., roof_over(room, 0., z) - 0.2, z);
        for (hit, side) in [(l, -1.), (r, 1.)] {
            let quarter = |t: f32| {
                let x = hit.x * (1. - t);
                Vec3::new(x - side * 0.2 * (1. - t), roof_over(room, x * 0.98, z) - 0.18, z)
            };
            let foot = hit - X * side * 0.2 - Y * 1.1;
            root(&mut m.enamel, [(foot, 0.24), (hit - X * side * 0.2 + Y * 0.6, 0.23), (quarter(0.25), 0.21), (quarter(0.6), 0.2), (top, 0.2)], 0.25, dimmed(oak(), 0.8))?;
            let [x, _, z] = axes(0.);
            let corbel = foot + X * side * 0.12 - Y * 0.1;
            block(&mut m.stone, corbel, [x, Y, z], Vec3::new(0.42, 0.24, 0.36), rgb(236, 232, 222), SPLIT, &mut k.rng)?;
        }
    }
    wooden(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}
