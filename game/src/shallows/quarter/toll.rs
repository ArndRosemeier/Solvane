//! The toll line of Lower Copper Street, 26 m east of the bell: a gate that
//! broke when the street sank, its bar down in the sand, the box the coppers
//! went into and the price cut in the pier. Whoever still collects here
//! (Mister Exact or a drowned tollkeeper) stands on the lane before it.
//! See toll_gate_front.webp of outer_isle/concept. Everything is measured
//! from the collector's feet: +X leads away from the bell, through the gate.
use super::ruins::{self, dye, lay_wall, wall_boxes, Growing, Land, Prop, Wall};
use super::*;
use crate::dungeon::delves::treasure::{Cache, CacheLook, Fixed};
use crate::dungeon::landmarks::hewn::{SAWN, SPLIT};
use crate::towns::landmarks::span;
use solvane_areas::continent::Continent;
use solvane_base::flat;
use solvane_rules::Rules;

/// From the bell to the toll line, as the quest tells it.
const EAST_M: f32 = 26.;
/// The room the gate takes on the floor: its middle and its reach.
const MIDDLE: [f32; 2] = [1.6, 0.];
pub(crate) const REACH_M: f32 = 7.2;

/// The line of the gate, half the width of the lane, half a pier.
const GATE_X: f32 = 2.6;
const LANE: f32 = 1.9;
const PIER: Vec3 = Vec3::new(0.62, 0., 0.72);
const COURSE: f32 = 0.38;
/// How deep the masonry goes under the sand.
const SUNK: f32 = 0.42;
/// Where the arch springs, over the sand.
const SPRING: f32 = 2.24;
/// The arch: the radius of the middle of its ring and where its centre lies.
const RING: f32 = 2.96;
const RING_Y: f32 = 0.36;
/// Half a stone of the arch: along the ring, through it, along the lane.
const VOUSSOIR: Vec3 = Vec3::new(0.25, 0.2, 0.47);

/// The walls that ran off to both sides.
const WALLS: [Wall; 2] = [
    Wall { from: [GATE_X + 0.03, LANE + 1.38], down: true, long: 3.4, crest: &[1.8, 1.6, 1.15, 0.8, 0.3], holes: &[] },
    Wall { from: [GATE_X - 0.03, -LANE - 4.4], down: true, long: 3.05, crest: &[0.3, 0.5, 0.95, 0.8], holes: &[] },
];

/// Stones of the arch where they fell: where, their turn and their tilt.
const FALLEN: [([f32; 2], f32, f32); 6] = [
    ([4.1, -1.35], 0.5, 0.35),
    ([5.4, 1.5], 2.1, -0.5),
    ([1.15, -2.35], 1.2, 0.3),
    ([0.2, -3.5], 2.7, -0.25),
    ([3.9, 1.3], 0.2, 0.6),
    ([6.1, -0.9], 1.7, 0.2),
];

/// The collector's stand and what lies on it.
const STAND: [f32; 2] = [0.95, 2.95];
const STAND_TOP: f32 = 0.6;
const BOX_SCALE: f32 = 1.08;
/// The lid of the box over its foot, before it is scaled.
const LID: f32 = 0.455;

/// The bar, from its short end by the pier to the end in the sand: across the
/// lane and over the sand.
const BAR: [[f32; 2]; 2] = [[2.36, 1.04], [-1.2, 0.03]];
const BAR_X: f32 = GATE_X - PIER.x - 0.19;

/// The price on the pier: how high its middle is, and its half sizes.
const SIGN_Y: f32 = 1.75;
const SIGN: Vec3 = Vec3::new(0.05, 0.36, 0.6);

/// Where the collector stands, in the world.
pub(crate) fn at(bell: [f32; 2]) -> [f32; 2] {
    [bell[0] + EAST_M, bell[1]]
}

/// The collector's feet, on the sand.
pub(in crate::shallows) fn bed(c: &Continent, bell: [f32; 2]) -> Vec3 {
    let [x, z] = at(bell);
    Vec3::new(x, c.drawn_height(x, z), z)
}

/// The middle of what the gate takes of the sea floor, [`REACH_M`] wide.
pub(crate) fn middle(bell: [f32; 2]) -> [f32; 2] {
    let [x, z] = at(bell);
    [x + MIDDLE[0], z + MIDDLE[1]]
}

fn sand(land: Land, bed: Vec3, off: [f32; 2]) -> f32 {
    ruins::stand(land, bed, off, 0.).y - bed.y
}

/// The lane, the collector's place on it and the way to the box: nothing
/// stands or lies there.
fn on_the_way([x, z]: [f32; 2], radius: f32) -> bool {
    let lane = z.abs() < 1.5 + radius && x > -4. - radius && x < GATE_X + 0.6;
    lane || flat::dist([x, z], [0., 0.]) < 1.7 + radius || flat::dist([x, z], STAND) < 1.1 + radius
}

/// The gate's masonry and bronze, round the collector's feet at `bed`.
pub(in crate::shallows) fn gate(land: Land, bed: Vec3) -> EngineResult<Mesh> {
    let mut m = Mason::default();
    let mut rng = Rng::new(0x1C0_99E2);
    paving(&mut m.blocks, land, bed, &mut rng)?;
    whole_pier(&mut m.blocks, land, bed, &mut rng)?;
    broken_pier(&mut m.blocks, land, bed, &mut rng)?;
    for w in &WALLS {
        lay_wall(&mut m.blocks, land, bed, w, &mut rng)?;
    }
    fallen(&mut m.blocks, land, bed, &mut rng)?;
    stand(&mut m.blocks, land, bed, &mut rng)?;
    bar_of_bronze(&mut m.trim, land, bed)?;
    coins(&mut m.trim, land, bed, &mut rng)?;
    straps(&mut m.trim, land, bed)?;
    m.finish()
}

/// Paving that the sand has mostly taken back.
fn paving(m: &mut Mesh, land: Land, bed: Vec3, rng: &mut Rng) -> EngineResult<()> {
    for row in 0..13 {
        for col in 0..4 {
            let off = [-3.7 + 0.8 * row as f32, -1.17 + 0.78 * col as f32 + 0.1 * (row % 2) as f32];
            let gone = 0.12 + 0.5 * ((off[0] - 0.8).abs() / 5.).powi(2);
            // The collector stands on the sand.
            if rng.chance(gone) || flat::dist(off, [0., 0.]) < 0.95 {
                continue;
            }
            let y = |dx: f32, dz: f32| sand(land, bed, [off[0] + dx, off[1] + dz]);
            let up = Vec3::new(y(-0.3, 0.) - y(0.3, 0.), 0.6, y(0., -0.3) - y(0., 0.3)).normalize();
            let lean = Quat::from_rotation_arc(Y, up) * Quat::from_rotation_y(rng.range([-0.04, 0.04]));
            // Worn slabs of uneven size, close together, that just break the
            // sand: a deeper one would be gone.
            let half = Vec3::new(rng.range([0.35, 0.398]), 0.1, rng.range([0.34, 0.388]));
            let c = Vec3::new(off[0], y(0., 0.) - half.y + rng.range([0.006, 0.035]), off[1]);
            hewn::block(m, c, [lean * X, lean * Y, lean * Z], half, dye(rng), SPLIT, rng)?;
        }
    }
    Ok(())
}

/// Two stones side by side that fill a course of a pier, parted along the
/// gate or along the lane.
fn course(m: &mut Mesh, mid: Vec3, half: Vec3, along_lane: bool, rng: &mut Rng) -> EngineResult<()> {
    let split = rng.range([-0.2, 0.2]);
    for s in [-1., 1.] {
        let (axis, long) = if along_lane { (X, half.x) } else { (Z, half.z) };
        let part = long * (1. + s * split) * 0.5;
        let c = mid + axis * s * (long - part);
        let give = Vec3::new(rng.range([-0.014, 0.014]), 0., rng.range([-0.014, 0.014]));
        let h = if along_lane { Vec3::new(part, half.y, half.z) } else { Vec3::new(half.x, half.y, part) };
        hewn::block(m, c, [X, Y, Z], h - Vec3::new(0.004, 0.006, 0.004) + give, dye(rng), SAWN, rng)?;
    }
    Ok(())
}

/// The pier that held: plinth, courses, cornice and the first stones of the
/// arch, with the price let into its face.
fn whole_pier(m: &mut Mesh, land: Land, bed: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let z = LANE + PIER.z;
    let foot = Vec3::new(GATE_X, sand(land, bed, [GATE_X, z]), z);
    let plinth = Vec3::new(PIER.x + 0.11, (SUNK + 0.24) * 0.5, PIER.z + 0.1);
    hewn::block(m, foot + Y * (0.24 - plinth.y), [X, Y, Z], plinth, dye(rng), SAWN, rng)?;
    let courses = 5;
    let high = (SPRING - 0.24) / courses as f32;
    for i in 0..courses {
        let mid = foot + Y * (0.24 + (i as f32 + 0.5) * high);
        course(m, mid, PIER.with_y(high * 0.5), i % 2 == 0, rng)?;
    }
    let cornice = Vec3::new(PIER.x + 0.13, 0.1, PIER.z + 0.12);
    hewn::block(m, foot + Y * (SPRING + 0.1), [X, Y, Z], cornice, dye(rng), SAWN, rng)?;
    // What still loads the arch from behind.
    for (i, (half, out)) in [(0.58, 0.14), (0.4, 0.3)].into_iter().enumerate() {
        let mid = foot + Vec3::new(0., SPRING + 0.2 + COURSE * (i as f32 + 0.5), out);
        course(m, mid, Vec3::new(0.5 - 0.03 * i as f32, COURSE * 0.5, half), i % 2 == 1, rng)?;
    }
    for k in 0..3 {
        let a = (37.5 - 9.9 * k as f32).to_radians();
        let c = Vec3::new(GATE_X, foot.y + RING_Y + RING * a.cos(), RING * a.sin());
        voussoir(m, c, Quat::from_rotation_x(a), rng)?;
    }
    let c = foot + Vec3::new(-PIER.x - SIGN.x + 0.03, SIGN_Y, 0.);
    hewn::block(m, c, [X, Y, Z], SIGN, rgb(188, 194, 172), SAWN, rng)?;
    // A moulding round it, proud of the face.
    let edge = 0.035;
    for s in [-1., 1.] {
        let face = c - X * (SIGN.x + 0.004);
        let across = Vec3::new(0.02, edge, SIGN.z - 0.03);
        hewn::block(m, face + Y * s * (SIGN.y - edge - 0.012), [X, Y, Z], across, dye(rng), SAWN, rng)?;
        let down = Vec3::new(0.013, SIGN.y - 2. * edge - 0.014, edge);
        hewn::block(m, face + Z * s * (SIGN.z - edge - 0.03), [X, Y, Z], down, dye(rng), SAWN, rng)?;
    }
    Ok(())
}

fn voussoir(m: &mut Mesh, c: Vec3, turn: Quat, rng: &mut Rng) -> EngineResult<()> {
    let half = VOUSSOIR + Vec3::new(rng.range([-0.02, 0.]), rng.range([-0.015, 0.015]), rng.range([-0.02, 0.02]));
    hewn::block(m, c, [turn * Z, turn * Y, turn * -X], half, dye(rng), SAWN, rng)
}

/// How high the broken pier still stands `z` metres across the lane.
fn stump(z: f32) -> f32 {
    let out = ((-z - LANE) / (2. * PIER.z)).clamp(0., 1.);
    0.62 + 1.05 * out
}

/// The pier that broke: higher on its outer side, its break a slant.
fn broken_pier(m: &mut Mesh, land: Land, bed: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let z = -LANE - PIER.z;
    let foot = Vec3::new(GATE_X, sand(land, bed, [GATE_X, z]), z);
    let plinth = Vec3::new(PIER.x + 0.1, (SUNK + 0.22) * 0.5, PIER.z + 0.11);
    hewn::block(m, foot + Y * (0.22 - plinth.y), [X, Y, Z], plinth, dye(rng), SAWN, rng)?;
    for row in 0..4 {
        let y = 0.22 + COURSE * (row as f32 + 0.5);
        let mut near = -PIER.z;
        let first = if row % 2 == 0 { 0.62 } else { 0.4 };
        for part in [first, 0.46, 1.] {
            let far = (near + part).min(PIER.z);
            let (mid, half) = ((near + far) * 0.5, (far - near) * 0.5);
            near = far;
            if half < 0.05 || y - COURSE * 0.3 > stump(z + mid) {
                continue;
            }
            // What lies on top was shaken loose.
            let loose = y + COURSE * 0.8 > stump(z + mid);
            let tilt = if loose { [rng.range([-0.12, 0.12]), rng.range([0., 0.1])] } else { [0.; 2] };
            let lean = Quat::from_rotation_y(tilt[0]) * Quat::from_rotation_x(tilt[1]);
            let h = Vec3::new(PIER.x + rng.range([-0.02, 0.02]), COURSE * 0.5 - 0.006, half - 0.004);
            let dress = if loose { SPLIT } else { SAWN };
            hewn::block(m, foot + Vec3::new(0., y, mid), [lean * X, lean * Y, lean * Z], h, dye(rng), dress, rng)?;
        }
    }
    Ok(())
}

/// Where a stone of the arch lies, and how it is turned.
fn lying(land: Land, bed: Vec3, (off, turn, tilt): ([f32; 2], f32, f32)) -> (Vec3, Quat) {
    let c = Vec3::new(off[0], sand(land, bed, off) + 0.07, off[1]);
    (c, Quat::from_rotation_y(turn) * Quat::from_rotation_x(tilt))
}

/// The rest of the arch in the sand, and rubble along the walls.
fn fallen(m: &mut Mesh, land: Land, bed: Vec3, rng: &mut Rng) -> EngineResult<()> {
    for stone in FALLEN {
        let (c, turn) = lying(land, bed, stone);
        voussoir(m, c, turn, rng)?;
    }
    for _ in 0..34 {
        let side = if rng.chance(0.5) { 1. } else { -1. };
        let off = [GATE_X + rng.range([-1.7, 1.9]), side * rng.range([1.7, 6.6])];
        let in_wall = (off[0] - GATE_X).abs() < 0.4;
        if in_wall || on_the_way(off, 0.25) {
            continue;
        }
        let h = Vec3::new(rng.range([0.1, 0.24]), rng.range([0.07, 0.13]), rng.range([0.09, 0.18]));
        let turn = Quat::from_rotation_y(rng.range([0., TAU])) * Quat::from_rotation_x(rng.range([-0.4, 0.4]));
        let c = Vec3::new(off[0], sand(land, bed, off) + rng.range([-0.04, 0.05]), off[1]);
        hewn::block(m, c, [turn * X, turn * Y, turn * Z], h, dye(rng), SPLIT, rng)?;
    }
    Ok(())
}

/// The stone the box stands on.
fn stand(m: &mut Mesh, land: Land, bed: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let foot = Vec3::new(STAND[0], sand(land, bed, STAND), STAND[1]);
    let half = Vec3::new(0.34, (STAND_TOP - 0.13 + SUNK) * 0.5, 0.56);
    hewn::block(m, foot + Y * (STAND_TOP - 0.13 - half.y), [X, Y, Z], half, dye(rng), SAWN, rng)?;
    let slab = Vec3::new(0.43, 0.07, 0.68);
    hewn::block(m, foot + Y * (STAND_TOP - slab.y), [X, Y, Z], slab, dye(rng), SAWN, rng)
}

/// The two ends of the bar's middle line.
fn bar_ends(land: Land, bed: Vec3) -> [Vec3; 2] {
    let foot = sand(land, bed, [GATE_X, LANE + PIER.z]);
    let [[z, up], [far, low]] = BAR;
    [Vec3::new(BAR_X, foot + up, z), Vec3::new(BAR_X, sand(land, bed, [BAR_X, far]) + low, far)]
}

/// The bar that once swung up for a copper: hinged on the pier, a weight on
/// its short end, the long one down in the sand.
fn bar_of_bronze(m: &mut Mesh, land: Land, bed: Vec3) -> EngineResult<()> {
    let [a, b] = bar_ends(land, bed);
    let frame = span(a, b, 0.);
    let axes = [X, Y, Z].map(|v| frame.to_matrix().transform_vector3(v));
    let long = a.distance(b);
    crate::dungeon::add_turned_box(m, frame.position, axes, Vec3::new(0.055, 0.075, long * 0.5), worn_copper(1))?;
    // Collars where the wood of its handle and its lamp were bolted on.
    for (i, t) in [0.3, 0.52, 0.55, 0.8].into_iter().enumerate() {
        let c = a.lerp(b, t);
        crate::dungeon::add_turned_box(m, c, axes, Vec3::new(0.072, 0.093, 0.035), worn_copper(i * 2))?;
    }
    let pin = a.lerp(b, 0.12);
    let wall = GATE_X - PIER.x;
    // The hinge: a plate on the stone, two cheeks and the pin through them.
    m.add_box(Vec3::new(wall - 0.01, pin.y, pin.z), Vec3::new(0.06, 0.42, 0.34), oxide())?;
    bar(m, Vec3::new(wall, pin.y, pin.z), Vec3::new(BAR_X - 0.12, pin.y, pin.z), 0.05, bronze())?;
    for (y, z) in [(-0.16, -0.12), (-0.16, 0.12), (0.16, -0.12), (0.16, 0.12)] {
        let at = Vec3::new(wall - 0.03, pin.y + y, pin.z + z);
        bar(m, at, at - X * 0.035, 0.026, bronze())?;
    }
    bar(m, a - X * 0.085, a + X * 0.085, 0.21, worn_copper(3))?;
    bar(m, a - X * 0.1, a + X * 0.1, 0.075, bronze())
}

/// Coppers that never went into the box, and the slot for those that did.
fn coins(m: &mut Mesh, land: Land, bed: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let floor = sand(land, bed, STAND);
    let top = floor + STAND_TOP;
    let coin = |m: &mut Mesh, at: Vec3, rng: &mut Rng| {
        let dye = [rgb(196, 112, 62), rgb(168, 96, 54), rgb(84, 142, 116), rgb(208, 140, 72)][rng.count([0, 3]) as usize];
        let up = Vec3::new(rng.range([-0.2, 0.2]), 1., rng.range([-0.2, 0.2])).normalize();
        let disc = Mesh::cylinder(at, up, rng.range([0.026, 0.036]), 0.009, 10, dye)?;
        m.append_translated(&disc, Vec3::ZERO)
    };
    // Along the front of the stand, on it and under it.
    for i in 0..15 {
        let at = Vec3::new(STAND[0] - rng.range([0.3, 0.4]), top + 0.006, STAND[1] + (i as f32 - 7.) * 0.085);
        coin(m, at, rng)?;
    }
    for _ in 0..42 {
        let (a, r) = (rng.range([0., TAU]), 0.75 * rng.f32().sqrt());
        let off = [STAND[0] - 0.72 + r * 0.6 * a.sin(), STAND[1] - 0.15 + r * 1.2 * a.cos()];
        if off[0] > STAND[0] - 0.36 {
            continue;
        }
        coin(m, Vec3::new(off[0], sand(land, bed, off) + 0.012, off[1]), rng)?;
    }
    let lid = Vec3::new(STAND[0], top + LID * BOX_SCALE, STAND[1]);
    m.add_box(lid + Y * 0.004, Vec3::new(0.11, 0.02, 0.26), bronze())?;
    m.add_box(lid + Y * 0.0125, Vec3::new(0.022, 0.021, 0.13), rgb(14, 16, 16))
}

/// Two straps of rusted iron over the lid and down the front of the box.
fn straps(m: &mut Mesh, land: Land, bed: Vec3) -> EngineResult<()> {
    let foot = Vec3::new(STAND[0], sand(land, bed, STAND) + STAND_TOP, STAND[1]);
    let iron = rgb(96, 66, 48);
    for z in [-0.27, 0.27] {
        m.add_box(foot + Vec3::new(-0.267, 0.247, z), Vec3::new(0.022, 0.446, 0.066), iron)?;
        m.add_box(foot + Vec3::new(-0.007, 0.485, z), Vec3::new(0.542, 0.03, 0.07), iron)?;
        for y in [0.07, 0.25, 0.43] {
            let at = foot + Vec3::new(-0.276, y, z);
            bar(m, at, at - X * 0.012, 0.015, bronze())?;
        }
    }
    Ok(())
}

/// The lettering of the price: each line and where it stands.
pub(in crate::shallows) fn price(land: Land, bed: Vec3) -> EngineResult<Vec<(Mesh, Place)>> {
    let foot = sand(land, bed, [GATE_X, LANE + PIER.z]);
    let face = GATE_X - PIER.x - 2. * SIGN.x + 0.03;
    // Dark with the dirt of the sea, as cut letters are, not lit.
    let dirt = rgb(38, 46, 42);
    [("TOLL", 0.6, 0.2, 0.17), ("ONE COPPER", 0.98, 0.15, -0.02), ("EXACT CHANGE ONLY", 0.9, 0.1, -0.19)]
        .into_iter()
        .map(|(text, wide, high, up)| {
            let line = Inscription::new(SignFont::Roman, wide, high).raised(text, 0.006, dirt)?;
            let at = bed + Vec3::new(face - 0.001, foot + SIGN_Y + up, LANE + PIER.z);
            Ok((line, Place::new(at.x, at.y, at.z).with_yaw_deg(270.)))
        })
        .collect()
}

/// The box itself.
pub(in crate::shallows) fn strongbox(land: Land, bed: Vec3) -> Prop {
    let p = ruins::stand(land, bed, STAND, STAND_TOP - 0.004);
    Prop {
        file: "sovereign/prop_sea_chest.glb",
        place: Place::new(p.x, p.y, p.z).with_yaw_deg(270.).with_scale(BOX_SCALE),
        range: 60.,
        solid: Some([Vec3::new(0.46, 0.23, 0.25), Y * 0.23]),
    }
}

/// What is in the box. The street draws it, so nothing of it moves.
pub(in crate::shallows) fn takings(c: &Continent, bell: [f32; 2], rules: &Rules) -> Result<Cache, String> {
    let land = |x, z| c.drawn_height(x, z);
    let stands = strongbox(&land, bed(c, bell)).place;
    let chest = Fixed {
        id: "coast_toll_box",
        at: stands.position.to_array(),
        yaw_deg: stands.yaw_degrees,
        level: 7,
        look: CacheLook::Drawn,
        salt: 0x54_4f_4c_4c,
    };
    chest.fill(c, rules)
}

/// The boxes that stop walkers and swimmers.
pub(in crate::shallows) fn solids(land: Land, bed: Vec3) -> Vec<(Place, Vec3)> {
    let mut out = vec![];
    let mut upright = |mid: [f32; 2], [low, high]: [f32; 2], half: [f32; 2]| {
        let at = bed + Vec3::new(mid[0], (low + high) * 0.5, mid[1]);
        out.push((Place::new(at.x, at.y, at.z), Vec3::new(half[0], (high - low) * 0.5, half[1])));
    };
    let z = LANE + PIER.z;
    let foot = sand(land, bed, [GATE_X, z]);
    upright([GATE_X, z], [foot - SUNK, foot + SPRING + 0.2], [PIER.x + 0.03, PIER.z + 0.02]);
    upright([GATE_X, z + 0.18], [foot + SPRING + 0.2, foot + SPRING + 0.2 + 2. * COURSE], [0.5, 0.55]);
    let foot = sand(land, bed, [GATE_X, -z]);
    for s in [-1., 1.] {
        let mid = -z + s * PIER.z * 0.5;
        upright([GATE_X, mid], [foot - SUNK, foot + stump(mid) + 0.1], [PIER.x + 0.03, PIER.z * 0.5 + 0.02]);
    }
    let foot = sand(land, bed, STAND);
    upright(STAND, [foot - SUNK, foot + STAND_TOP], [0.41, 0.66]);
    // The arch that hangs on, stone by stone: the host's boxes nod but
    // never roll, so they are turned to have the ring in their pitch.
    let foot = sand(land, bed, [GATE_X, z]);
    for k in 0..3 {
        let a: f32 = 37.5 - 9.9 * k as f32;
        let (s, c) = a.to_radians().sin_cos();
        let at = bed + Vec3::new(GATE_X, foot + RING_Y + RING * c, RING * s);
        let half = Vec3::new(VOUSSOIR.z, VOUSSOIR.y, VOUSSOIR.x);
        out.push((Place::new(at.x, at.y, at.z).with_pitch_deg(a), half));
    }
    let [a, b] = bar_ends(land, bed);
    let frame = span(a, b, 0.);
    let at = bed + frame.position;
    out.push((Place { position: at, ..frame }, Vec3::new(0.08, 0.09, a.distance(b) * 0.5)));
    for stone in FALLEN {
        let (c, _) = lying(land, bed, stone);
        let at = bed + c;
        // Its long side is the one along the lane when it stood.
        let place = Place::new(at.x, at.y, at.z).with_yaw_deg(stone.1.to_degrees());
        out.push((place, Vec3::new(VOUSSOIR.z, VOUSSOIR.y, VOUSSOIR.x)));
    }
    for w in &WALLS {
        wall_boxes(land, bed, w, &mut out);
    }
    out.extend(strongbox(land, bed).stops());
    out
}

/// What grows on the gate and about it: the kind, a number to vary it, and
/// where, in the world.
pub(crate) fn growth(land: Land, bed: Vec3) -> Vec<(Growing, u64, Place)> {
    use Growing::*;
    let mut rng = Rng::new(0x70_11);
    let mut out = vec![];
    let mut put = |rng: &mut Rng, kind, at: Vec3, size: [f32; 2]| {
        let turn = if matches!(kind, Meadow | Kelp | Grass) { 28. } else { 180. };
        let place = Place::new(at.x, at.y, at.z).with_yaw_deg(rng.range([-turn, turn])).with_scale(rng.range(size));
        out.push((kind, rng.next_u64(), place));
    };
    // On what still stands.
    let whole = ruins::stand(land, bed, [GATE_X, LANE + PIER.z], SPRING + 0.2 + 2. * COURSE - 0.04);
    for (kind, x, z) in [(Head, 0.12, 0.35), (Grass, -0.2, 0.1), (Grass, 0.22, 0.05)] {
        put(&mut rng, kind, whole + Vec3::new(x, 0., z), [0.45, 0.62]);
    }
    for w in &WALLS {
        let foot = w.sand(land, bed);
        let mut t = 0.5;
        while t < w.long - 0.2 {
            let [x, z] = w.at(t, 0.);
            let kind = [Head, Grass, Head][rng.count([0, 2]) as usize];
            put(&mut rng, kind, Vec3::new(bed.x + x, foot + w.top(t) - 0.04, bed.z + z), [0.45, 0.7]);
            t += rng.range([0.6, 1.2]);
        }
    }
    // Thick along both feet of the gate, thinner over the ground about.
    for i in 0..120 {
        let close = i < 62;
        let off = if close {
            let side = if rng.chance(0.5) { 1. } else { -1. };
            let out = if rng.chance(0.5) { 1. } else { -1. };
            [GATE_X + out * rng.range([0.72, 1.35]), side * rng.range([1.7, 6.7])]
        } else {
            [MIDDLE[0] + rng.range([-REACH_M, REACH_M]), rng.range([-REACH_M, REACH_M])]
        };
        let in_wall = (off[0] - GATE_X).abs() < 0.7 && off[1].abs() < 6.6;
        if in_wall || on_the_way(off, 0.4) || flat::dist(off, MIDDLE) > REACH_M {
            continue;
        }
        let kind = if close {
            [Grass, Grass, Fan, Head, Head, Plates, Rubble][rng.count([0, 6]) as usize]
        } else {
            [Meadow, Meadow, Head, Shells, Rubble, Fan][rng.count([0, 5]) as usize]
        };
        put(&mut rng, kind, ruins::stand(land, bed, off, -0.03), [0.6, 1.2]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sand as it rises to the east.
    fn slope(x: f32, z: f32) -> f32 {
        -4.8 + 0.09 * x - 0.04 * z
    }

    const BED: Vec3 = Vec3::new(0., -4.8, 0.);

    /// How far `at` is from the nearest box.
    fn room(at: Vec3) -> f32 {
        let far = |(place, half): &(Place, Vec3)| {
            let own = place.to_matrix().inverse().transform_point3(at);
            (own.abs() - *half).max(Vec3::ZERO).length()
        };
        solids(&slope, BED).iter().map(far).fold(f32::MAX, f32::min)
    }

    #[test]
    fn the_gate_stands_where_the_collector_does() {
        let bell = solvane_rules::quests::dives::finds().iter().find(|f| f.kind == "bell").unwrap().at;
        let text = std::fs::read_to_string(solvane_base::repo::data().join("encounters/suncoast_patch.json")).unwrap();
        let [x, z] = at(bell);
        assert!(text.contains(&format!("\"name\": \"Drowned Quarter · the toll line\", \"at\": [{x}, {z}]")));
    }

    #[test]
    fn one_cannot_swim_through_the_gate_but_between_its_piers() {
        for side in [-1., 1.] {
            let z = side * (LANE + PIER.z);
            assert_eq!(room(Vec3::new(GATE_X, slope(GATE_X, z) + 0.5, z)), 0., "pier {side}");
        }
        assert_eq!(room(Vec3::new(STAND[0], slope(STAND[0], STAND[1]) + 0.8, STAND[1])), 0., "the box");
        let [a, b] = bar_ends(&slope, BED);
        assert_eq!(room(BED + a.lerp(b, 0.4)), 0., "the bar");
        // A swimmer passes over the bar, and the collector has his room.
        for i in 0..=20 {
            let x = -4. + 0.5 * i as f32;
            assert!(room(Vec3::new(x, slope(x, -0.6) + 1.35, -0.6)) > 0.5, "the lane is shut at {x}");
        }
        assert!(room(BED + Y * 0.9) > 1., "the collector is walled in");
    }

    #[test]
    fn nothing_of_the_gate_reaches_the_surface_or_grows_in_the_lane() {
        let top = solids(&slope, BED).iter().map(|(p, h)| p.position.y + h.y).fold(f32::MIN, f32::max);
        assert!(top < -0.9, "{top}");
        for (kind, _, at) in growth(&slope, BED) {
            let p = at.position;
            let up = p.y - slope(p.x, p.z);
            assert!((-0.1..3.4).contains(&up), "{kind:?} hangs {up} m up at {p}");
            assert!(up > 0.2 || !on_the_way([p.x, p.z], 0.), "{kind:?} in the lane at {p}");
        }
    }

    #[test]
    #[ignore = "slow: paints its stone with the town's limestone"]
    fn no_face_of_the_gate_flickers_or_looks_in() {
        let gate = gate(&slope, BED).unwrap();
        let mut scan = engine::zfight::ZFightCheck::new();
        scan.add("gate", &gate, Place::new(BED.x, BED.y, BED.z));
        for (line, at) in price(&slope, BED).unwrap() {
            scan.add("price", &line, at);
        }
        scan.run().assert_clean();
        let inside = engine::inside_out::find(&gate.build());
        assert!(inside.is_empty(), "{inside:?}");
    }
}
