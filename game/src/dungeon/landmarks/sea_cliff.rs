//! The Sea-Cliff Roosts: driftwood nests on ledges of chalk, the ropes and
//! baskets of the egg-gatherers, and what the harpies took off passing ships.
use super::forms::dimmed;
use super::hewn::{axes, block, SPLIT};
use super::room::Room;
use super::ship::rag;
use super::wild::{egg, feather, nest};
use super::works::{decking, foot_along, jar, rope, wooden, Foot, Works};
use super::*;
use solvane_areas::noise::Rng;

fn chalk() -> [Color; 2] {
    [rgb(255, 255, 250), rgb(228, 230, 226)]
}
/// Wood the sea has had for years.
fn driftwood() -> Color {
    rgb(206, 196, 178)
}
fn tarry() -> Color {
    rgb(96, 82, 68)
}
fn wicker() -> Color {
    rgb(186, 146, 92)
}
fn shell() -> Color {
    rgb(196, 222, 214)
}
/// What the surf throws up on a cave's roof.
const SURF: [u8; 3] = [112, 198, 232];

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    k.bleached = true;
    mouths(&mut k)?;
    landing(&mut k)?;
    for (id, n, r) in [("window_gallery", 9, 1.05), ("great_roost", 11, 1.7), ("matriarchs_bowl", 11, 1.35)] {
        nests(&mut k, id, n, r)?;
    }
    shelves(&mut k)?;
    ropes(&mut k)?;
    capstan(&mut k)?;
    bowl(&mut k)?;
    logs(&mut k)?;
    surf_light(&mut k)?;
    moult(&mut k)?;
    handrail(&mut k)?;
    ledge(&mut k)?;
    counting_room(&mut k)?;
    hideout(&mut k)?;
    Ok(k.art)
}

/// A basket of split willow, its bail up.
fn basket(m: &mut Mesh, foot: Vec3, r: f32) -> EngineResult<()> {
    let tall = r * 1.35;
    turned(
        m,
        foot,
        [
            (0., r * 0.7, 0.),
            (tall * 0.12, r * 0.84, 0.02),
            (tall * 0.5, r * 0.98, 0.02),
            (tall * 0.88, r, 0.02),
            (tall, r * 1.05, 0.),
            (tall * 0.97, r * 0.9, 0.),
            (tall * 0.45, r * 0.85, 0.),
            (tall * 0.42, r * 0.1, 0.),
        ],
        18,
        wicker(),
    )?;
    for t in [0.2, 0.42, 0.64, 0.86] {
        hoop(m, foot + Y * tall * t, X, Z, r * (0.9 + 0.13 * t), 0.045, dimmed(wicker(), 0.82))?;
    }
    let ear = |s: f32| foot + Y * tall * 0.95 + X * s * r * 0.95;
    root(m, [(ear(-1.), 0.025), (foot + Y * tall * 1.9 - X * r * 0.5, 0.025), (foot + Y * tall * 1.9 + X * r * 0.5, 0.025), (ear(1.), 0.025)], 0.2, wicker())
}

/// Up on the cliff the gatherers' sheer-legs, down on the beach the ribs of a
/// lugger that did not get round the point.
fn mouths(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    for (i, place) in places.into_iter().enumerate() {
        let mut m = Casting::default();
        if i == 0 {
            let top = Vec3::new(0.25, 6.4, 2.4);
            for side in BOTH {
                let foot = Vec3::new(side * 3.9, -0.4, 2.2);
                beam(&mut m.enamel, foot, top + X * side * -0.25 + Y * 0.4, 0.3, tarry())?;
                m.stops.push((foot + Y * 1.5, Vec3::new(0.35, 1.5, 0.35)));
                rope(&mut m.enamel, top, Vec3::new(side * 6., 0.1, 5.), 0.25, 0.035)?;
            }
            for j in 0..6 {
                hoop(&mut m.enamel, top - Y * (0.16 + 0.08 * j as f32), X, Z, 0.4 + 0.03 * j as f32, 0.07, wicker())?;
            }
            boss(&mut m.bronze, top - Y * 0.75, 0.2, iron())?;
            rope(&mut m.enamel, top - Y * 0.75, top - Y * 2.1, 0., 0.03)?;
            basket(&mut m.enamel, top - Y * 3.35, 0.46)?;
            basket(&mut m.enamel, Vec3::new(-4.4, -0.05, 3.6), 0.5)?;
            basket(&mut m.enamel, Vec3::new(-5.2, -0.05, 2.8), 0.42)?;
        } else {
            for (z, lean) in [(1.6, 0.25), (3.3, -0.1), (5.1, 0.35)] {
                for side in BOTH {
                    let high = if z > 5. && side > 0. { 0.6 } else { 1. };
                    let rib = [
                        (Vec3::new(side * 2.9, -0.5, z), 0.24),
                        (Vec3::new(side * 3.9, 1.7 * high, z + lean * 0.4), 0.22),
                        (Vec3::new(side * 3.6, 3.7 * high, z + lean * 0.8), 0.19),
                        (Vec3::new(side * 2.5, 5.3 * high, z + lean), 0.12),
                    ];
                    root(&mut m.enamel, rib, 0.45, dimmed(driftwood(), 0.8))?;
                    m.stops.push((Vec3::new(side * 3.6, 1.2, z), Vec3::new(0.5, 1.2, 0.3)));
                }
            }
            for (y, x) in [(1.3, 3.86), (2.2, 3.96), (3.1, 3.84)] {
                beam(&mut m.enamel, Vec3::new(-x, y, 1.), Vec3::new(-x - 0.1, y - 0.1, 5.6), 0.16, dimmed(driftwood(), 0.9))?;
            }
        }
        k.lay(m, vec![place])?;
    }
    Ok(())
}

/// Where the eggs were packed: tables of planks, trays, baskets, and the pot
/// the gatherers were paid from.
fn landing(k: &mut Works) -> EngineResult<()> {
    let room = k.room("egg_landing")?;
    let mut m = Casting::default();
    decking(&mut m.enamel, Vec3::new(-1.5, 0.86, 0.), Vec3::new(1.5, 0.86, 0.), 1., 0.08, driftwood(), &mut k.rng)?;
    for x in BOTH {
        for z in BOTH {
            beam(&mut m.enamel, Vec3::new(x * 1.45, -0.1, z * 0.52), Vec3::new(x * 1.25, 0.8, z * 0.32), 0.12, tarry())?;
        }
    }
    for (i, x) in [-1.05, -0.35, 0.4, 1.1].into_iter().enumerate() {
        for j in 0..3 {
            let p = Vec3::new(x + 0.13 * (j % 2) as f32, 0.9, -0.26 + 0.24 * j as f32);
            egg(&mut m.stone, p, 0.25, (i + j) % 4 == 1, dimmed(shell(), k.rng.range([0.85, 1.05])))?;
        }
    }
    basket(&mut m.enamel, Vec3::new(2.3, 0., 0.3), 0.46)?;
    basket(&mut m.enamel, Vec3::new(2.95, 0., -0.35), 0.38)?;
    jar(&mut m.stone, Vec3::new(-2.2, 0., 0.1), 0.95, true, rgb(196, 148, 118))?;
    m.stops.push((Y * 0.45, Vec3::new(1.5, 0.45, 0.5)));
    m.stops.push((Vec3::new(2.4, 0.4, 0.), Vec3::new(0.5, 0.4, 0.5)));
    let places = k.feet(&room, 12, 1.1, 3.9).into_iter().step_by(4).map(|f| f.place(&room)).collect();
    k.lay(m, places)
}

/// Nests along a room's walls, three sorts, some with eggs and some past it.
fn nests(k: &mut Works, id: &str, n: usize, r: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let feet = k.feet(&room, n, r * 1.25, r + 3.1);
    for kind in 0..3 {
        let places: Vec<Place> = feet.iter().skip(kind).step_by(3).map(|f| f.place(&room)).collect();
        let mut m = Casting::default();
        let r = r * [1., 0.78, 1.16][kind];
        let high = r * [0.75, 0.95, 0.62][kind];
        nest(&mut m, Vec3::ZERO, r, high, driftwood(), &mut k.rng)?;
        for j in 0..[3, 2, 4][kind] {
            let a = 2.2 * j as f32 + kind as f32;
            let p = Vec3::new(a.sin(), 0., a.cos()) * r * 0.38 + Y * high * 0.47;
            egg(&mut m.stone, p, 0.4, kind == 1 || j == 3, shell())?;
        }
        k.lay(m, places)?;
    }
    Ok(())
}

/// The lower ledge of the great roost, over its floor: people walk it from the
/// windows round by the north to the net.
const LEDGE_M: f32 = 7.;

/// Whether a spot of the ledge lies on the way round to the net.
fn walked(room: &Room, p: Vec3) -> bool {
    room.place().to_matrix().transform_vector3(p.with_y(0.)).z < 9.
}

/// The great roost goes up in ledges: nests on both, whitewashed below. The
/// lower one keeps clear where people walk.
fn shelves(k: &mut Works) -> EngineResult<()> {
    let room = k.room("great_roost")?;
    let mut m = Casting::default();
    for (level, y) in [LEDGE_M, 13.].into_iter().enumerate() {
        for i in 0..9 {
            let a = TAU * (i as f32 + 0.5 * level as f32) / 9.;
            let look = Vec3::new(a.sin(), 0., a.cos());
            let Some(hit) = room.wall(Y * (y + 1.3), look, 40.) else { continue };
            let mut p = hit - look * 1.35;
            while p.y > 0. && room.air(p) > 0.05 {
                p.y -= 0.1;
            }
            // Only where there is a ledge under it.
            if (p.y - y).abs() > 1.4 || (level == 0 && walked(&room, p)) {
                continue;
            }
            let r = k.rng.range([0.85, 1.2]);
            nest(&mut m, p, r, r * 0.8, dimmed(driftwood(), 0.92), &mut k.rng)?;
            for j in 0..3 {
                let b = 2.1 * j as f32;
                egg(&mut m.stone, p + Vec3::new(b.sin(), 0., b.cos()) * 0.3 + Y * r * 0.39, 0.36, j == 2, shell())?;
            }
        }
    }
    k.lay(m, vec![room.place()])
}

/// The gatherers' handrail along the ledge: driftwood posts and a rope, gone
/// wherever a harpy had somebody against it.
fn handrail(k: &mut Works) -> EngineResult<()> {
    const STEPS: usize = 40;
    let room = k.room("great_roost")?;
    let mut m = Casting::default();
    let mut last: Option<Vec3> = None;
    for i in 0..STEPS {
        let a = TAU * i as f32 / STEPS as f32;
        let look = Vec3::new(a.sin(), 0., a.cos());
        let kept = room.wall(Y * (LEDGE_M + 1.3), look, 40.).and_then(|hit| {
            // Inwards from the wall to the last spot that still carries.
            let mut edge = None;
            for step in 2..30 {
                let p = hit - look * 0.2 * step as f32;
                if room.air(p.with_y(LEDGE_M - 0.7)) > 0. {
                    break;
                }
                edge = Some((p, step));
            }
            let (p, wide) = edge?;
            (wide >= 8 && walked(&room, p) && i % 7 != 5).then(|| (p + look * 0.3).with_y(LEDGE_M))
        });
        // Where a way comes in or goes on there is nothing to hold on to.
        let Some(foot) = kept.filter(|p| !room.on_a_way(*p, 2.6)) else {
            last = None;
            continue;
        };
        let foot = floor_by(&room, foot).unwrap_or(foot);
        let lean = Vec3::new(k.rng.range([-0.12, 0.12]), k.rng.range([0.95, 1.15]), k.rng.range([-0.12, 0.12]));
        root(&mut m.enamel, [(foot - Y * 0.5, 0.085), (foot + lean * 0.5, 0.07), (foot + lean, 0.055)], 0.35, driftwood())?;
        let tied = foot + lean * 0.86;
        hoop(&mut m.enamel, tied, X, Z, 0.085, 0.035, wicker())?;
        if let Some(from) = last {
            rope(&mut m.enamel, from, tied, 0.22, 0.026)?;
        }
        last = Some(tied);
    }
    k.lay(m, vec![room.place()])
}

/// What lies on the ledge against its wall: feathers by the armful, coils and
/// baskets of the gatherers, and the hat one of them left there.
fn ledge(k: &mut Works) -> EngineResult<()> {
    const SPOTS: usize = 34;
    let room = k.room("great_roost")?;
    let mut m = Casting::default();
    let mut plumes = Mesh::new();
    let tints = [rgb(238, 232, 220), rgb(120, 112, 108)];
    let mut hat = false;
    for i in 0..SPOTS {
        let a = TAU * (i as f32 + 0.5) / SPOTS as f32;
        let look = Vec3::new(a.sin(), 0., a.cos());
        let Some(hit) = room.wall(Y * (LEDGE_M + 0.8), look, 40.) else { continue };
        let at = (hit - look * 0.55).with_y(LEDGE_M);
        if !walked(&room, at) || room.on_a_way(at, 2.4) {
            continue;
        }
        let Some(foot) = floor_by(&room, at) else { continue };
        for _ in 0..3 {
            let out = foot - look * k.rng.range([0., 1.5]) + look.cross(Y) * k.rng.range([-0.8, 0.8]);
            let Some(on) = floor_by(&room, out) else { continue };
            let b = k.rng.range([0., TAU]);
            feather(&mut plumes, on - Y * 0.03, [Vec3::new(b.sin(), 0., b.cos()), Y], k.rng.range([0.35, 0.8]), tints)?;
        }
        match i % 5 {
            1 => basket(&mut m.enamel, foot - Y * 0.04, 0.3)?,
            3 => {
                for j in 0..5 {
                    hoop(&mut m.enamel, foot + Y * (0.03 + 0.055 * j as f32), X, Z, 0.34 - 0.025 * j as f32, 0.055, wicker())?;
                }
            }
            4 if !hat => {
                hat = true;
                let straw = rgb(214, 182, 112);
                let felt = [(0., 0.36, 0.), (0.03, 0.37, 0.), (0.05, 0.17, 0.), (0.17, 0.15, 0.), (0.21, 0.08, 0.)];
                nest(&mut m, foot, 0.5, 0.34, dimmed(driftwood(), 0.92), &mut k.rng)?;
                turned(&mut m.enamel, foot + Y * 0.2, felt, 18, straw)?;
            }
            _ => {}
        }
    }
    wooden(&mut plumes)?;
    k.show(plumes, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// The floor of the ledge under a spot, as it is drawn.
fn floor_by(room: &Room, p: Vec3) -> Option<Vec3> {
    [0., 0.5, -0.5].into_iter().find_map(|d| room.floor(p + Y * d))
}

/// The spot at a wall's foot nearest to a place given in world metres.
fn foot_by(k: &Works, room: &Room, [x, z]: [f32; 2], [inset, berth]: [f32; 2]) -> EngineResult<Foot> {
    let at = room.place().to_matrix();
    (k.feet(room, 24, inset, berth).into_iter())
        .min_by_key(|f| (engine::flat::dist(at.transform_point3(f.at), Vec3::new(x, 0., z)) * 100.) as i32)
        .ok_or_else(|| bad(format!("no wall of the room is free near {x}, {z}")))
}

/// Strokes scratched in fives on the wall over `foot`, from `y` metres up:
/// `rows` of `n`.
fn strokes(m: &mut Mesh, room: &Room, foot: Foot, y: f32, [rows, n]: [usize; 2], rng: &mut Rng) -> EngineResult<()> {
    let side = foot.out.cross(Y);
    for (row, i) in (0..rows).flat_map(|row| (0..n).map(move |i| (row, i))) {
        let x = (i as f32 - n as f32 * 0.5) * 0.085 + (i / 5) as f32 * 0.09;
        let from = foot.at + side * x + Y * (y + 0.3 * row as f32 + rng.range([-0.015, 0.015]));
        let Some(hit) = room.wall(from, -foot.out, 3.) else { continue };
        let (a, b) = if i % 5 == 4 {
            (side * -0.36 - Y * 0.05, side * 0.02 + Y * 0.07)
        } else {
            (Y * -0.085, side * rng.range([-0.015, 0.015]) + Y * 0.085)
        };
        beam(m, hit + a, hit + b, 0.022, rgb(66, 62, 60))?;
    }
    Ok(())
}

/// Behind the turning slab: where the gatherers counted what they took and
/// what they left, the trays still out.
fn counting_room(k: &mut Works) -> EngineResult<()> {
    let room = k.room("counting_room")?;
    let table = foot_by(k, &room, [-535.5, 1746.], [0.95, 2.4])?;
    let mut m = Casting::default();
    decking(&mut m.enamel, Vec3::new(-1.35, 0.86, 0.), Vec3::new(1.35, 0.86, 0.), 1.05, 0., driftwood(), &mut k.rng)?;
    for x in BOTH {
        for z in BOTH {
            beam(&mut m.enamel, Vec3::new(x * 1.25, -0.1, z * 0.42), Vec3::new(x * 1.2, 0.83, z * 0.4), 0.1, tarry())?;
        }
    }
    // A tray of three rows of six, and two hollows with nothing in.
    for z in [-0.4, 0.3] {
        beam(&mut m.enamel, Vec3::new(-1.1, 0.93, z), Vec3::new(0.45, 0.93, z), 0.05, tarry())?;
    }
    for (i, j) in (0..6).flat_map(|i| (0..3).map(move |j| (i, j))) {
        if [(4, 1), (5, 2)].contains(&(i, j)) {
            continue;
        }
        let p = Vec3::new(-0.98 + 0.26 * i as f32, 0.91, -0.27 + 0.22 * j as f32);
        egg(&mut m.stone, p, 0.24, false, dimmed(shell(), k.rng.range([0.88, 1.05])))?;
    }
    m.stops.push((Y * 0.45, Vec3::new(1.4, 0.45, 0.55)));
    m.lamps.push((Vec3::new(0.95, 1.7, 0.35), rgb(255, 206, 140), 5., 9.));
    k.lay(m, vec![table.place(&room)])?;

    let mut wall = Casting::default();
    strokes(&mut wall.stone, &room, table, 1.45, [4, 25], &mut k.rng)?;
    // Pegs, and what the last ones to leave did not come back for.
    let pegs = foot_by(k, &room, [-546., 1743.], [0.1, 1.6])?;
    let side = pegs.out.cross(Y);
    for i in 0..5 {
        let from = pegs.at + side * (0.62 * (i as f32 - 2.)) + Y * 1.95;
        let Some(hit) = room.wall(from, -pegs.out, 3.) else { continue };
        let tip = hit + pegs.out * 0.24 + Y * 0.05;
        beam(&mut wall.enamel, hit - pegs.out * 0.25, tip, 0.05, tarry())?;
        if i % 2 == 1 {
            for j in 0..4 {
                hoop(&mut wall.enamel, tip - Y * 0.3 - pegs.out * (0.03 * j as f32), side, Y, 0.27 - 0.02 * j as f32, 0.045, wicker())?;
            }
        } else {
            basket(&mut wall.enamel, tip - Y * 0.66 - pegs.out * 0.02, 0.21)?;
        }
    }
    k.lay(wall, vec![room.place()])?;

    let mut full = Casting::default();
    for (x, r) in [(-0.6, 0.44), (0.45, 0.36)] {
        let foot = Vec3::new(x, -0.03, 0.2 * x);
        basket(&mut full.enamel, foot, r)?;
        for i in 0..4 {
            let a = 1.7 * i as f32 + x;
            egg(&mut full.stone, foot + Vec3::new(a.sin(), 0., a.cos()) * r * 0.42 + Y * r * 0.62, 0.25, false, shell())?;
        }
    }
    full.stops.push((Y * 0.35, Vec3::new(1.05, 0.35, 0.5)));
    let by = foot_by(k, &room, [-534.5, 1752.], [0.75, 2.2])?;
    k.lay(full, vec![by.place(&room)])
}

/// Where the eleventh man lay for eight days and came to like her: a hammock
/// of sail, a lugger's hatch cover for a wall, his button on a string.
fn hideout(k: &mut Works) -> EngineResult<()> {
    let room = k.room("eleventh_hide")?;
    let mut m = Casting::default();
    let bed = foot_by(k, &room, [-632., 1806.], [1.15, 2.])?;
    let side = bed.out.cross(Y);
    let mut ends = [Vec3::ZERO; 2];
    for (end, s) in ends.iter_mut().zip(BOTH) {
        let from = bed.at + Y * 1.7;
        let hit = if let Some(hit) = room.wall(from, side * s, 2.6) {
            beam(&mut m.bronze, hit + side * s * 0.25, hit - side * s * 0.12, 0.05, iron())?;
            hit
        } else {
            // Open rock there: an oar of the lugger's, stood in a crack.
            let foot = bed.at + side * s * 1.9;
            beam(&mut m.enamel, foot - Y * 0.4, foot + Y * 2.1, 0.13, tarry())?;
            m.stops.push((foot + Y, Vec3::new(0.12, 1., 0.12)));
            foot + Y * 1.7
        };
        *end = from + side * s * 1.05 - Y * 0.45;
        rope(&mut m.enamel, hit - side * s * 0.1, *end, 0., 0.028)?;
    }
    hammock(&mut m.cloth, ends, bed.out * 0.42)?;
    strokes(&mut m.stone, &room, bed, 2.35, [1, 8], &mut k.rng)?;
    k.lay(m, vec![room.place()])?;

    let mut plank = Casting::default();
    for i in 0..6 {
        let x = -0.85 + 0.34 * i as f32;
        beam(&mut plank.enamel, Vec3::new(x, -0.12, 0.32), Vec3::new(x + 0.01, 1.95, -0.22), 0.31, dimmed(driftwood(), k.rng.range([0.72, 0.9])))?;
    }
    for (y, z) in [(0.45, 0.33), (1.5, 0.05)] {
        beam(&mut plank.enamel, Vec3::new(-1.02, y, z), Vec3::new(1.02, y, z), 0.13, tarry())?;
    }
    // One button, brass, on a bit of twine.
    rope(&mut plank.enamel, Vec3::new(0.35, 1.5, 0.14), Vec3::new(0.35, 1.02, 0.36), 0., 0.012)?;
    turned(&mut plank.bronze, Vec3::new(0.35, 0.98, 0.36), [(0., 0.05, 0.), (0.02, 0.07, 0.), (0.04, 0.05, 0.)], 14, rgb(226, 178, 84))?;
    plank.stops.push((Y * 0.9, Vec3::new(1., 0.9, 0.35)));
    plank.lamps.push((Vec3::new(-0.4, 1.5, 1.1), rgb(255, 196, 124), 4.5, 8.));
    let hatch = foot_by(k, &room, [-640., 1801.], [0.35, 2.])?;
    k.lay(plank, vec![hatch.place(&room)])
}

/// A bed of sailcloth slung between two points, `half` its width either way.
pub(super) fn hammock(m: &mut Mesh, [a, b]: [Vec3; 2], half: Vec3) -> EngineResult<()> {
    const LONG: usize = 16;
    const WIDE: usize = 6;
    let spot = |i: usize, j: usize| {
        let (u, v) = (i as f32 / LONG as f32, j as f32 / WIDE as f32 * 2. - 1.);
        let open = (u * PI).sin().max(0.06);
        a.lerp(b, u) + half * v * open - Y * (open * (0.62 - 0.3 * v * v) + 0.02 * (u * 31. + v * 5.).sin() * open)
    };
    for back in [false, true] {
        let mut ids = vec![];
        for (i, j) in (0..=LONG).flat_map(|i| (0..=WIDE).map(move |j| (i, j))) {
            let id = m.add_point(spot(i, j))?;
            let worn = 0.5 + 0.5 * ((i * 7 + j * 3) as f32).sin();
            m.set_point_color(id, rgb(176, 166, 142).lerp(rgb(122, 116, 98), worn * 0.6))?;
            m.set_point_uv(id, [i as f32 * 0.16, j as f32 * 0.16])?;
            ids.push(id);
        }
        for (i, j) in (0..LONG).flat_map(|i| (0..WIDE).map(move |j| (i, j))) {
            let n = i * (WIDE + 1) + j;
            let q = [ids[n], ids[n + WIDE + 1], ids[n + WIDE + 2], ids[n + 1]];
            if back {
                m.add_quad(q[3], q[2], q[1], q[0])?;
            } else {
                m.add_quad(q[0], q[1], q[2], q[3])?;
            }
        }
    }
    Ok(())
}

/// The gatherers' lines, still made fast, out of every window and down every
/// drop, a basket on the longest.
fn ropes(k: &mut Works) -> EngineResult<()> {
    for (id, n) in [("window_gallery", 5), ("great_roost", 7), ("matriarchs_bowl", 5)] {
        let room = k.room(id)?;
        let mut m = Casting::default();
        for i in 0..n {
            let a = TAU * (i as f32 + 0.35) / n as f32;
            let up = room.size.y * k.rng.range([0.42, 0.62]);
            let Some(foot) = foot_along(&room, Y * up, Vec3::new(a.sin(), 0., a.cos()), 0.) else { continue };
            let pin = foot.at + Y * up;
            let tip = pin + foot.out * 0.55 + Y * 0.12;
            beam(&mut m.bronze, pin - foot.out * 0.3, tip, 0.07, iron())?;
            hoop(&mut m.bronze, tip - Y * 0.14, Y, foot.out, 0.13, 0.04, iron())?;
            let foot_at = Vec3::new(tip.x, 0., tip.z) + foot.out * 0.4;
            if room.on_a_way(foot_at, 2.) || room.air(foot_at + Y) < 0.2 {
                continue;
            }
            let end = if i % 2 == 0 { up * 0.46 } else { 0.1 };
            rope(&mut m.enamel, tip - Y * 0.26, foot_at.with_y(end + 0.9), 0., 0.032)?;
            if i % 2 == 0 {
                basket(&mut m.enamel, foot_at.with_y(end - 0.05), 0.34)?;
            } else {
                for j in 0..4 {
                    hoop(&mut m.enamel, foot_at + Y * (0.05 + 0.06 * j as f32), X, Z, 0.36 - 0.03 * j as f32, 0.055, wicker())?;
                }
            }
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

/// The capstan the gatherers warped their boats up with, and its rope through
/// the roof.
fn capstan(k: &mut Works) -> EngineResult<()> {
    let room = k.room("tide_cave")?;
    let feet = k.feet(&room, 14, 2.5, 4.6);
    let Some(foot) = feet.first() else {
        return Err(bad("the capstan finds no room in the tide cave"));
    };
    let mut m = Casting::default();
    let wood = dimmed(driftwood(), 0.8);
    decking(&mut m.enamel, Vec3::new(0., 0.1, -1.3), Vec3::new(0., 0.1, 1.3), 2.6, 0.05, wood, &mut k.rng)?;
    turned(
        &mut m.enamel,
        Y * 0.12,
        [(0., 0.72, 0.), (0.18, 0.7, 0.), (0.24, 0.42, 0.05), (0.8, 0.34, 0.05), (1.14, 0.5, 0.), (1.2, 0.62, 0.), (1.46, 0.6, 0.), (1.54, 0.44, 0.)],
        16,
        tarry(),
    )?;
    for i in 0..5 {
        hoop(&mut m.enamel, Y * (0.46 + 0.085 * i as f32), X, Z, 0.42, 0.075, wicker())?;
    }
    for i in 0..4 {
        let a = TAU * i as f32 / 4. + 0.4;
        let d = Vec3::new(a.cos(), 0., a.sin());
        beam(&mut m.enamel, d * 0.4 + Y * 1.47, d * 1.75 + Y * 1.5, 0.11, wood)?;
    }
    rope(&mut m.enamel, Vec3::new(0.42, 0.6, 0.), Vec3::new(0.7, 7.2, -1.9), 0.05, 0.04)?;
    m.stops.push((Y * 0.8, Vec3::new(1.05, 0.8, 1.05)));
    k.lay(m, vec![foot.place(&room)])
}

/// The matriarch's nest: a ship's worth of timber on a stack of chalk, her
/// figurehead over it, and a sail for an awning.
fn bowl(k: &mut Works) -> EngineResult<()> {
    let room = k.room("matriarchs_bowl")?;
    let feet = k.feet(&room, 16, 3.6, 6.2);
    let Some(foot) = feet.iter().min_by(|a, b| a.at.z.total_cmp(&b.at.z)) else {
        return Err(bad("the matriarch finds no wall to build against"));
    };
    let mut m = Casting::default();
    for i in 0..13 {
        let a = TAU * i as f32 / 13.;
        let d = Vec3::new(a.sin(), 0., a.cos());
        for (j, r) in [3., 2.75].into_iter().enumerate() {
            let half = Vec3::new(0.76, 0.42, 0.7);
            let yaw = a.to_degrees() + 8. * j as f32 + k.rng.range([-5., 5.]);
            block(&mut m.stone, d * r + Y * (0.32 + 0.82 * j as f32 + 0.007 * i as f32), axes(yaw), half, chalk()[(i + j) % 2], SPLIT, &mut k.rng)?;
        }
    }
    block(&mut m.stone, Y * 0.62, axes(20.), Vec3::new(2.4, 0.6, 2.4), chalk()[1], SPLIT, &mut k.rng)?;
    m.stops.push((Y * 0.75, Vec3::new(3., 0.75, 3.)));
    nest(&mut m, Y * 1.4, 2.7, 1.5, driftwood(), &mut k.rng)?;
    for i in 0..5 {
        let a = 1.25 * i as f32;
        egg(&mut m.stone, Vec3::new(a.sin(), 0., a.cos()) * 1.1 + Y * 2.12, 0.55, i == 3, rgb(212, 232, 220))?;
    }
    // The ship: three ribs and a bowsprit with a rag of sail.
    for (x, h) in [(-2.3, 6.2), (0.1, 7.2), (2.5, 5.4)] {
        let rib = [
            (Vec3::new(x, 0.6, -2.3), 0.27),
            (Vec3::new(x * 1.15, h * 0.4, -2.9), 0.24),
            (Vec3::new(x * 1.1, h * 0.75, -2.4), 0.2),
            (Vec3::new(x * 0.9, h, -1.2), 0.12),
        ];
        root(&mut m.enamel, rib, 0.4, tarry())?;
    }
    let (a, b) = (Vec3::new(-2.2, 5.6, -1.6), Vec3::new(2.35, 5.2, -1.6));
    beam(&mut m.enamel, a - X * 0.9, b + X * 0.7, 0.17, dimmed(driftwood(), 0.85))?;
    rag(&mut m.cloth, a, b, 2.7, 511)?;
    beam(&mut m.enamel, Vec3::new(0.2, 3., -2.7), Vec3::new(-0.5, 6.4, 3.4), 0.32, tarry())?;
    m.lamps.push((Vec3::new(0., 4.6, 3.6), rgb(255, 238, 206), 8., 12.));
    k.lay(m, vec![foot.place(&room)])
}

/// Trunks the storms threw in at the windows, barkless and white.
fn logs(k: &mut Works) -> EngineResult<()> {
    for (id, n) in [("great_roost", 7), ("tide_cave", 9), ("window_gallery", 5), ("matriarchs_bowl", 5), ("eleventh_hide", 7)] {
        let room = k.room(id)?;
        let feet = k.feet(&room, n, 0.7, if id == "eleventh_hide" { 2.2 } else { 3.3 });
        let mut m = Casting::default();
        for foot in feet {
            let side = foot.out.cross(Y);
            let long = k.rng.range([1.3, 2.6]);
            let r = k.rng.range([0.14, 0.27]);
            let c = foot.at + foot.out * 0.25 - Y * 0.12;
            root(
                &mut m.enamel,
                [
                    (c - side * long + Y * r * 0.7, r),
                    (c - side * long * 0.3 + Y * r * 1.1 + foot.out * 0.15, r * 0.9),
                    (c + side * long * 0.4 + Y * r * 0.8, r * 0.75),
                    (c + side * long + Y * (r + 0.35), r * 0.3),
                ],
                0.4,
                driftwood(),
            )?;
            root(
                &mut m.enamel,
                [(c + side * long * 0.2, r * 0.5), (c + side * long * 0.4 + foot.out * 0.3 + Y * 0.6, r * 0.35), (c + side * long * 0.45 + foot.out * 0.7 + Y * 1.1, r * 0.1)],
                0.3,
                driftwood(),
            )?;
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

/// The sea's light comes in low and lies on the roofs.
fn surf_light(k: &mut Works) -> EngineResult<()> {
    let [r, g, b] = SURF;
    for (id, spots, power) in [("tide_cave", 3, 260.), ("great_roost", 3, 420.), ("window_gallery", 2, 160.)] {
        let room = k.room(id)?;
        let at = room.place().to_matrix();
        for i in 0..spots {
            let t = i as f32 - (spots - 1) as f32 * 0.5;
            let from = Vec3::new(t * room.size.x * 0.42, 0.7, room.size.z * 0.35);
            if room.air(from) <= 0. {
                continue;
            }
            let dir = Vec3::new(-t * 0.25, 1., -0.35).normalize();
            // High up, so that it lies on the roof and no beam hangs in the air.
            let from = from + dir * room.size.y * 0.5;
            if room.air(from) > 0.5 {
                k.light(Lamp::point(at.transform_point3(from), rgb(r, g, b), power * 0.045, room.size.y * 0.8));
            }
        }
    }
    Ok(())
}

fn moult(k: &mut Works) -> EngineResult<()> {
    let tints = [rgb(238, 232, 220), rgb(120, 112, 108)];
    for (id, n) in [("window_gallery", 12), ("great_roost", 26), ("matriarchs_bowl", 22), ("counting_room", 14), ("eleventh_hide", 12)] {
        let room = k.room(id)?;
        let mut m = Mesh::new();
        scatter(k, &room, n, &mut m, [0.4, 0.85], tints)?;
        wooden(&mut m)?;
        k.show(m, vec![room.place()]);
    }
    Ok(())
}

/// Feathers over a room's floor, most of them towards its walls.
pub(super) fn scatter(
    k: &mut Works,
    room: &Room,
    n: usize,
    m: &mut Mesh,
    long: [f32; 2],
    tints: [Color; 2],
) -> EngineResult<()> {
    for _ in 0..n {
        let a = k.rng.range([0., TAU]);
        let t = k.rng.f32().sqrt() * 0.9;
        let p = Vec3::new(a.sin() * room.size.x, 0., a.cos() * room.size.z) * t;
        if room.air(p + Y * 0.6) < 0.55 {
            continue;
        }
        let Some(floor) = room.floor(p) else { continue };
        let b = k.rng.range([0., TAU]);
        let long = k.rng.range(long);
        // Bedded a little, for the ground is never quite level.
        feather(m, floor - Y * 0.05, [Vec3::new(b.sin(), 0., b.cos()), Y], long, tints)?;
    }
    Ok(())
}
