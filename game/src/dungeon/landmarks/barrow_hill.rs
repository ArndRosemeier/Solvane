//! Barrow-Hill: houses of bog oak for the dead, their log boats, the wagon
//! they were brought on, the oak that grew down through the roof, and the
//! green lights that have burned since. The lids of the boats that somebody
//! gets out of are creatures (`barrow_boat`), so they move and break.
use super::forms::dimmed;
use super::hewn::{axes, block, posed, SPLIT};
use super::room::Room;
use super::works::{decking, foot_along, jar, roof_over, rope, Foot, Works};
use super::*;
use solvane_areas::dungeon::Fitting;
use solvane_areas::noise::Rng;

/// Oak a thousand years in the bog.
fn bog_oak() -> Color {
    rgb(112, 98, 90)
}
fn pale_root() -> Color {
    rgb(226, 190, 146)
}
fn withy() -> Color {
    rgb(186, 150, 108)
}
fn field_stone() -> [Color; 2] {
    [rgb(204, 208, 196), rgb(160, 168, 156)]
}
/// Bronze that lay in peat.
fn green_bronze() -> Color {
    rgb(118, 148, 112)
}
/// What burns in the dead's bowls.
const CORPSE_LIGHT: [u8; 3] = [92, 255, 176];

/// A boat in the world: its room, x and z, and the way it lies. The lid goes to its +x side.
type Berth = (&'static str, [f32; 2], f32);
/// The boats that somebody gets out of (`nests` of `data/encounters/barrow_hill.json`).
const BOATS: [Berth; 12] = [
    ("offering_house", [-283.6, -1049.], -50.),
    ("long_house", [-314., -1060.1], 60.),
    ("long_house", [-329., -1049.6], -90.),
    ("long_house", [-337.5, -1060.8], 100.),
    ("long_house", [-320.5, -1050.4], -80.),
    ("cart_house", [-312.5, -1101.5], 40.),
    ("yoke_house", [-350., -1112.5], -180.),
    ("yoke_house", [-344., -1115.5], 70.),
    ("bog_eye", [-370.5, -1089.], -140.),
    ("chiefs_house", [-416.5, -1056.2], -60.),
    ("chiefs_house", [-414.5, -1071.6], 60.),
    ("chiefs_house", [-428., -1056.5], -120.),
];
/// Those who sleep on, under no lid at all.
const ASLEEP: [Berth; 2] = [("long_house", [-337., -1051.], -110.), ("chiefs_house", [-431.5, -1070.], 130.)];
/// The wagon of the Seated Wife.
const WAGON: Berth = ("cart_house", [-319., -1105.], -100.);
/// How much room a boat, its lid and whoever gets out of it need all round, m.
const BOAT_M: f32 = 3.1;

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    mouth(&mut k)?;
    let houses = [("offering_house", 4.2), ("long_house", 4.4), ("cart_house", 4.6), ("yoke_house", 4.8), ("bog_eye", 4.6), ("chiefs_house", 4.8)];
    for (id, every) in houses {
        bents(&mut k, id, every)?;
    }
    boats(&mut k)?;
    let lit = [("offering_house", 5), ("long_house", 9), ("cart_house", 6), ("yoke_house", 5), ("root_hall", 7), ("bog_eye", 5), ("chiefs_house", 9)];
    for (id, n) in lit {
        bowls(&mut k, id, n)?;
    }
    offerings(&mut k)?;
    yokes(&mut k)?;
    tally(&mut k)?;
    guests(&mut k)?;
    wagon(&mut k)?;
    oak(&mut k)?;
    idols(&mut k)?;
    chief(&mut k)?;
    // The flames in the bowls have a colour of their own and no coals.
    k.art.pale = std::mem::take(&mut k.art.beds).into_iter().map(|bed| (bed, CORPSE_LIGHT)).collect();
    Ok(k.art)
}

/// Two leaning trunks with a third across, bound with withies.
fn mouth(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    let mut m = Casting::default();
    for side in BOTH {
        for (i, z) in [2.2, 3.5].into_iter().enumerate() {
            let foot = Vec3::new(side * (3.7 + 0.15 * i as f32), -0.5, z);
            let top = Vec3::new(side * 3.05, 5.35 + 0.1 * i as f32, z + 0.1);
            trunk(&mut m.enamel, foot, top, 0.4, bog_oak())?;
            m.stops.push((foot + Y * 1.8, Vec3::new(0.42, 1.8, 0.42)));
        }
    }
    for (z, y) in [(2.3, 5.5), (3.6, 5.66)] {
        trunk(&mut m.enamel, Vec3::new(-4.7, y, z), Vec3::new(4.7, y + 0.16, z), 0.36, dimmed(bog_oak(), 1.2))?;
        for side in BOTH {
            for j in 0..4 {
                hoop(&mut m.enamel, Vec3::new(side * (2.7 + 0.12 * j as f32), y + 0.04 * side, z), Y, Z, 0.4, 0.07, withy())?;
            }
        }
    }
    k.lay(m, places)
}

/// A rough trunk: thicker at its foot, furrowed.
fn trunk(m: &mut Mesh, foot: Vec3, top: Vec3, r: f32, tint: Color) -> EngineResult<()> {
    let bend = (top - foot).cross(X + Z * 0.7).normalize() * r * 0.22;
    let path = [
        (foot, r * 1.12),
        (foot.lerp(top, 0.33) + bend, r),
        (foot.lerp(top, 0.7) - bend * 0.6, r * 0.93),
        (top, r * 0.9),
    ];
    root(m, path, 0.55, tint)
}

/// The house's frames: a post at each wall, rafters to the ridge, wattle
/// between two posts wherever no way goes through.
fn bents(k: &mut Works, id: &str, every: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Casting::default();
    let n = (room.size.z * 2. / every).round().max(2.) as usize;
    // The post last set on either side, for the wattle to run from.
    let mut last: [Option<Vec3>; 2] = [None; 2];
    for i in 0..n {
        let z = -room.size.z + room.size.z * 2. * (i as f32 + 0.5) / n as f32;
        let from = Vec3::new(0., 1.4, z);
        if room.air(from) < 1.5 {
            last = [None; 2];
            continue;
        }
        let ridge = Vec3::new(0., roof_over(&room, 0., z) + 0.1, z);
        for (s, side) in BOTH.into_iter().enumerate() {
            let Some(hit) = room.wall(from, X * side, 30.) else {
                last[s] = None;
                continue;
            };
            let x = hit.x - side * 0.36;
            let eave = roof_over(&room, x - side * 0.5, z).min(room.size.y * 0.62);
            let foot = Vec3::new(x, 0., z);
            let top = foot + Y * (eave + 0.25);
            trunk(&mut m.enamel, top - Vec3::new(side * -0.5, 0.35, 0.), ridge + X * side * 0.35, 0.21, dimmed(bog_oak(), 1.15))?;
            if room.on_a_way(foot, 3.3) {
                last[s] = None;
                continue;
            }
            trunk(&mut m.enamel, foot - Y * 0.4, top, 0.33, bog_oak())?;
            trunk(&mut m.enamel, foot + Vec3::new(side * 0.05, -0.4, 0.62), top + Vec3::new(0., -0.6, 0.6), 0.24, dimmed(bog_oak(), 0.86))?;
            m.stops.push((foot + Y * eave * 0.5 + Z * 0.25, Vec3::new(0.34, eave * 0.5, 0.62)));
            if let Some(was) = last[s].filter(|was| was.distance(foot) < every * 1.4) {
                wattle(&mut m, was + X * side * 0.2 + Z * 0.95, foot + Vec3::new(side * 0.2, 0., -0.34), eave * 0.7, &mut k.rng)?;
            }
            last[s] = Some(foot);
        }
    }
    beam(
        &mut m.enamel,
        Vec3::new(0., roof_over(&room, 0., -room.size.z * 0.7) - 0.3, -room.size.z * 0.78),
        Vec3::new(0., roof_over(&room, 0., room.size.z * 0.7) - 0.3, room.size.z * 0.78),
        0.36,
        bog_oak(),
    )?;
    k.lay(m, vec![room.place()])
}

/// Withies woven round stakes from `a` to `b`, `high` metres up; the top is
/// ragged.
fn wattle(m: &mut Casting, a: Vec3, b: Vec3, high: f32, rng: &mut Rng) -> EngineResult<()> {
    const STAKES: usize = 7;
    let run = b - a;
    let side = run.cross(Y).normalize();
    for i in 0..STAKES {
        let p = a + run * (i as f32 / (STAKES - 1) as f32);
        beam(&mut m.enamel, p - Y * 0.2, p + Y * high * rng.range([0.85, 1.08]), 0.065, dimmed(withy(), 0.7))?;
    }
    let rows = (high / 0.115) as usize;
    for j in 0..rows {
        let y = 0.06 + 0.115 * j as f32;
        let sway = if j % 2 == 0 { 1. } else { -1. };
        let broken = if j + 5 > rows && rng.f32() < 0.6 { rng.range([0.35, 0.8]) } else { 1. };
        let path: [(Vec3, f32); STAKES] = std::array::from_fn(|i| {
            let t = i as f32 / (STAKES - 1) as f32 * broken;
            let weave = if i % 2 == 0 { sway } else { -sway };
            (a + run * t + side * weave * 0.06 + Y * (y + 0.02 * weave), 0.05)
        });
        root(&mut m.enamel, path, 0.1, dimmed(withy(), rng.range([0.6, 1.1])))?;
    }
    // In four pieces, or one that runs askew would fill the corner before it.
    for i in 0..4 {
        let mid = a + run * ((i as f32 + 0.5) / 4.);
        m.stops.push((mid + Y * high * 0.5, Vec3::new(0.12 + run.x.abs() / 8., high * 0.5, 0.12 + run.z.abs() / 8.)));
    }
    Ok(())
}

/// A split and hollowed trunk `long` metres along z, its two ends blunt.
fn log_boat(m: &mut Mesh, long: f32) -> EngineResult<()> {
    const ALONG: usize = 12;
    const ROUND: usize = 9;
    // Out over the hull, in over the hollow: (angle, radius) of a section.
    let section = |t: f32| -> Vec<Vec3> {
        let end = (1. - (t * 2. - 1.).abs().powf(7.)).max(0.);
        let (r, z) = (0.62 * (0.72 + 0.28 * end), (t - 0.5) * long);
        let deep = 0.5 * end.powf(0.7);
        let mut ring = vec![];
        for i in 0..=ROUND {
            let a = PI * i as f32 / ROUND as f32;
            let rough = 1. + 0.05 * ((i * 7 + (t * 40.) as usize * 3) % 5) as f32 / 5.;
            ring.push(Vec3::new(-a.cos() * r * rough, 0.62 - a.sin() * r * 0.98 * rough, z));
        }
        for i in 0..=ROUND {
            let a = PI * (1. - i as f32 / ROUND as f32);
            ring.push(Vec3::new(-a.cos() * (r - 0.11), 0.61 - a.sin() * deep, z));
        }
        ring
    };
    let rows: Vec<Vec<Vec3>> = (0..=ALONG).map(|i| section(i as f32 / ALONG as f32)).collect();
    let n = rows[0].len();
    for (row, pair) in rows.windows(2).enumerate() {
        for i in 0..n {
            let j = (i + 1) % n;
            let hollow = i > ROUND && i < n - 1;
            let shade = if hollow { 0.75 } else { 1.05 } + 0.12 * ((row * 5 + i * 3) % 4) as f32 / 4.;
            let quad = [pair[0][i], pair[0][j], pair[1][j], pair[1][i]];
            let ids = quad.map(|p| {
                let id = m.add_point(p)?;
                m.set_point_color(id, dimmed(bog_oak(), shade * 1.25))?;
                Ok::<_, EngineError>(id)
            });
            let [a, b, c, d] = ids;
            m.add_quad(a?, b?, c?, d?)?;
        }
    }
    for (row, turn) in [(&rows[0], false), (&rows[ALONG], true)] {
        // The butt: from the hull's half ring to its own middle.
        for i in 1..ROUND {
            let tri = if turn { [row[0], row[i], row[i + 1]] } else { [row[0], row[i + 1], row[i]] };
            let ids = tri.map(|p| {
                let id = m.add_point(p)?;
                m.set_point_color(id, dimmed(bog_oak(), 1.5))?;
                Ok::<_, EngineError>(id)
            });
            let [a, b, c] = ids;
            m.add_triangle(a?, b?, c?)?;
        }
    }
    Ok(())
}

/// The dead themselves: one of the bog's skeletons, laid on its back.
fn dead(clip: &str, at_s: f32) -> EngineResult<Mesh> {
    let root = crate::game_root();
    let file = root.join("assets/creatures/creature_risen_skeleton_bog.glb");
    let mut m = posed((&file, &root), clip, at_s, 1., rgb(186, 130, 88))?;
    finish::old_bone()?.apply_scaled(&mut m, 1.1)?;
    Ok(m)
}

/// The hulls, and the dead who sleep on in two of them, head to the far end.
fn boats(k: &mut Works) -> EngineResult<()> {
    let mut hull = Casting::default();
    log_boat(&mut hull.enamel, 3.)?;
    for z in [-0.9, 0.9] {
        trunk(&mut hull.enamel, Vec3::new(-0.62, 0.02, z), Vec3::new(0.62, 0.02, z), 0.12, bog_oak())?;
    }
    // What they lay on: a mat of withies, and a block under the head.
    for i in 0..7 {
        let x = -0.3 + 0.1 * i as f32;
        let y = 0.17 + x * x * 0.6;
        beam(&mut hull.enamel, Vec3::new(x, y, -1.15), Vec3::new(x * 0.9, y + 0.02, 1.2), 0.07, dimmed(withy(), 0.6 + 0.07 * (i % 3) as f32))?;
    }
    beam(&mut hull.enamel, Vec3::new(-0.28, 0.26, -1.1), Vec3::new(0.28, 0.26, -1.1), 0.15, dimmed(bog_oak(), 1.7))?;
    hull.stops.push((Y * 0.36, Vec3::new(0.62, 0.36, 1.5)));
    let mut places = vec![];
    for berth in BOATS.iter().chain(&ASLEEP) {
        places.push(berth_place(k, berth)?);
    }
    let rest = dead("Idle", 0.4)?;
    let tall = rest.bounds().map_or(1.8, |(lo, hi)| hi.y - lo.y);
    let lying = (places[BOATS.len()..].iter())
        .map(|p| {
            // Backwards off its feet: up becomes along the boat.
            let foot = Vec3::new(0., 0.36, tall * 0.5);
            let mut q = p.with_pitch_deg(-90.);
            q.position = p.to_matrix().transform_point3(foot);
            q
        })
        .collect();
    k.show(rest, lying);
    k.lay(hull, places)
}

fn berth_place(k: &Works, (id, [x, z], yaw): &Berth) -> EngineResult<Place> {
    Ok(Place::new(*x, k.room(id)?.mid.y, *z).with_yaw_deg(*yaw))
}

/// Spots at the walls where nothing stands in the way of a boat, its lid or the wagon.
fn free_feet(k: &Works, room: &Room, n: usize, inset: f32, berth: f32, wide: f32) -> Vec<Foot> {
    let to_world = room.place().to_matrix();
    let taken: Vec<([f32; 2], f32)> = (BOATS.iter().chain(&ASLEEP).map(|b| (b.1, BOAT_M)))
        .chain([(WAGON.1, 3.4)])
        .chain(k.w.file().fittings.iter().filter_map(|f| match f {
            Fitting::Cache { at, .. } | Fitting::Mark { at, .. } => Some(([at[0], at[2]], 1.6)),
            _ => None,
        }))
        .collect();
    let mut feet = k.feet(room, n, inset, berth);
    feet.retain(|f| {
        let p = to_world.transform_point3(f.at);
        // A look down a doorway meets the wall of the room behind it.
        let at_home = f.at.x.abs() < room.size.x + 1. && f.at.z.abs() < room.size.z + 1.;
        at_home && taken.iter().all(|(at, r)| flat::dist(p, *at) > r + wide)
    });
    feet
}

/// A bowl of light on a stack of field stones.
fn bowls(k: &mut Works, id: &str, n: usize) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Casting::default();
    let mut y = -0.12;
    for i in 0..4 {
        let half = Vec3::new(0.46 - 0.045 * i as f32, 0.135, 0.4 - 0.035 * i as f32);
        y += half.y;
        block(&mut m.stone, Y * y, axes(23. * i as f32), half, field_stone()[i % 2], SPLIT, &mut k.rng)?;
        y += half.y - 0.01;
    }
    turned(
        &mut m.bronze,
        Y * (y - 0.02),
        [(0., 0.13, 0.), (0.04, 0.2, 0.), (0.13, 0.31, 0.), (0.18, 0.33, 0.), (0.17, 0.28, 0.), (0.08, 0.2, 0.), (0.07, 0.02, 0.)],
        16,
        green_bronze(),
    )?;
    m.beds.push((Y * (y + 0.12), 0.17));
    m.stops.push((Y * 0.5, Vec3::new(0.42, 0.5, 0.38)));
    let places = free_feet(k, &room, n * 2, 1.15, 3.3, 0.3).into_iter().step_by(2).map(|f| f.place(&room)).collect();
    k.lay(m, places)
}

/// A cauldron on three legs over cold stones.
fn cauldron(m: &mut Casting, at: Vec3, rng: &mut Rng) -> EngineResult<()> {
    turned(
        &mut m.bronze,
        at + Y * 0.32,
        [
            (0., 0.16, 0.),
            (0.06, 0.52, 0.),
            (0.3, 0.84, 0.),
            (0.62, 0.92, 0.),
            (0.86, 0.8, 0.),
            (0.98, 0.9, 0.),
            (1.02, 0.86, 0.),
            (0.9, 0.74, 0.),
            (0.8, 0.74, 0.),
            (0.79, 0.02, 0.),
        ],
        24,
        green_bronze(),
    )?;
    let top = at + Y * 2.7;
    for i in 0..3 {
        let a = TAU * i as f32 / 3. + 0.3;
        let d = Vec3::new(a.cos(), 0., a.sin());
        beam(&mut m.bronze, at + d * 1.35 - Y * 0.1, top + d * 0.05, 0.075, iron())?;
        beam(&mut m.bronze, top - Y * 0.1, at + Y * 1.28 + d * 0.86, 0.035, iron())?;
        hoop(&mut m.bronze, at + d * 0.9 + Y * 1.1, Y, d, 0.13, 0.05, green_bronze())?;
    }
    for i in 0..11 {
        let a = TAU * i as f32 / 11.;
        let p = at + Vec3::new(a.cos(), 0., a.sin()) * rng.range([0.85, 1.1]) + Y * 0.08;
        let half = Vec3::new(rng.range([0.16, 0.28]), 0.15, rng.range([0.14, 0.22]));
        block(&mut m.stone, p, axes(rng.range([0., 180.])), half, dimmed(field_stone()[i % 2], 0.6), SPLIT, rng)?;
    }
    m.stops.push((at + Y * 0.7, Vec3::new(0.85, 0.7, 0.85)));
    Ok(())
}

/// The first house: whoever came left something.
fn offerings(k: &mut Works) -> EngineResult<()> {
    let room = k.room("offering_house")?;
    let feet = free_feet(k, &room, 17, 1., 3.4, 1.2);
    let mut m = Casting::default();
    decking(&mut m.enamel, Vec3::new(-1.7, 0.72, 0.), Vec3::new(1.7, 0.72, 0.), 0.95, 0.05, bog_oak(), &mut k.rng)?;
    for x in BOTH {
        beam(&mut m.enamel, Vec3::new(x * 1.35, -0.1, 0.), Vec3::new(x * 1.35, 0.68, 0.), 0.32, bog_oak())?;
    }
    for (i, (x, z, h)) in [(-1.3, 0.1, 0.42), (-0.7, -0.15, 0.6), (-0.1, 0.12, 0.34), (0.5, -0.1, 0.52), (1.2, 0.05, 0.44)].into_iter().enumerate() {
        jar(&mut m.stone, Vec3::new(x, 0.77, z), h, i % 2 == 0, rgb(168, 134, 116))?;
    }
    m.stops.push((Y * 0.4, Vec3::new(1.7, 0.4, 0.5)));
    let places = feet.into_iter().step_by(3).take(3).map(|f| f.place(&room)).collect();
    k.lay(m, places)
}

/// The wagon that brought them, four solid-hubbed wheels under a long box.
fn wagon(k: &mut Works) -> EngineResult<()> {
    let mut m = Casting::default();
    let wood = dimmed(bog_oak(), 1.55);
    for z in [-1.45, 1.45] {
        beam(&mut m.enamel, Vec3::new(-1.25, 0.72, z), Vec3::new(1.25, 0.72, z), 0.17, wood)?;
        for side in BOTH {
            let c = Vec3::new(side * 1.2, 0.72, z);
            hoop(&mut m.enamel, c, Y, Z, 0.66, 0.15, bog_oak())?;
            hoop(&mut m.bronze, c, Y, Z, 0.755, 0.05, iron())?;
            for i in 0..5 {
                let a = PI * i as f32 / 5. + side * 0.2;
                let d = Vec3::new(0., a.cos(), a.sin()) * 0.64;
                beam(&mut m.enamel, c + d, c - d, 0.062 + 0.004 * i as f32, wood)?;
            }
            m.enamel.append_translated(&Mesh::cylinder(c, X, 0.15, 0.36, 12, bog_oak())?, Vec3::ZERO)?;
        }
    }
    decking(&mut m.enamel, Vec3::new(0., 0.95, -2.2), Vec3::new(0., 0.95, 2.2), 1.7, 0.08, wood, &mut k.rng)?;
    for side in BOTH {
        for (i, y) in [1.12, 1.42].into_iter().enumerate() {
            beam(&mut m.enamel, Vec3::new(side * 0.86, y, -2.2), Vec3::new(side * 0.88, y + 0.04, 2.25), 0.2 - 0.03 * i as f32, wood)?;
        }
        for z in [-2.1, -0.7, 0.75, 2.1] {
            beam(&mut m.enamel, Vec3::new(side * 0.98, 0.85, z), Vec3::new(side * 1.02, 1.85, z), 0.09, bog_oak())?;
            boss(&mut m.bronze, Vec3::new(side * 1.02, 1.9, z), 0.08, green_bronze())?;
        }
    }
    beam(&mut m.enamel, Vec3::new(0., 0.8, 2.), Vec3::new(0.1, 0.12, 5.1), 0.14, wood)?;
    beam(&mut m.enamel, Vec3::new(-0.75, 0.17, 4.75), Vec3::new(0.95, 0.17, 4.7), 0.11, bog_oak())?;
    m.stops.push((Y * 0.95, Vec3::new(1.3, 0.95, 2.35)));
    m.lamps.push((Vec3::new(0.6, 2.8, 0.), rgb(120, 236, 180), 5., 9.));
    let place = berth_place(k, &WAGON)?;
    k.lay(m, vec![place])
}

/// An ox yoke: a bowed beam with a neck bow under either half.
fn yoke(m: &mut Mesh, at: Vec3, along: Vec3, down: Vec3) -> EngineResult<()> {
    let wood = dimmed(bog_oak(), 1.6);
    let path: [(Vec3, f32); 9] = std::array::from_fn(|i| {
        let t = i as f32 / 4. - 1.;
        (at + along * t * 1.05 + down * 0.13 * (t * PI * 1.5).cos(), 0.085 + 0.03 * (t * PI * 2.).cos().abs())
    });
    root(m, path, 0.25, wood)?;
    for side in BOTH {
        let mid = at + along * side * 0.56;
        let bow: [(Vec3, f32); 9] = std::array::from_fn(|i| {
            let a = PI * i as f32 / 8.;
            (mid + along * 0.2 * a.cos() + down * (0.05 + 0.5 * a.sin().max(0.).powf(0.6)), 0.026)
        });
        root(m, bow, 0.15, dimmed(withy(), 0.9))?;
    }
    hoop(m, at + down * 0.12, along, down, 0.09, 0.04, dimmed(withy(), 0.6))
}

/// The drovers' house: a rack of yokes, a manger, and the horns of the four who pulled.
fn yokes(k: &mut Works) -> EngineResult<()> {
    let room = k.room("yoke_house")?;
    let feet = free_feet(k, &room, 21, 0.75, 3.2, 1.1);
    let mut rack = Casting::default();
    for x in [-1.35, 1.35] {
        trunk(&mut rack.enamel, Vec3::new(x, -0.3, 0.), Vec3::new(x, 2.5, -0.1), 0.12, bog_oak())?;
    }
    for (i, y) in [0.75, 1.5, 2.25].into_iter().enumerate() {
        beam(&mut rack.enamel, Vec3::new(-1.6, y, 0.), Vec3::new(1.6, y + 0.03, 0.), 0.11, dimmed(bog_oak(), 1.2))?;
        yoke(&mut rack.enamel, Vec3::new(0.06 * i as f32, y + 0.08, 0.2), X, (-Y + Z * 0.25).normalize())?;
    }
    rack.stops.push((Vec3::new(0., 1.25, 0.05), Vec3::new(1.5, 1.25, 0.3)));
    let mut manger = Casting::default();
    let wood = dimmed(bog_oak(), 1.35);
    decking(&mut manger.enamel, Vec3::new(-1.5, 0.5, 0.), Vec3::new(1.5, 0.5, 0.), 0.55, 0., wood, &mut k.rng)?;
    for z in [-0.34, 0.34] {
        beam(&mut manger.enamel, Vec3::new(-1.55, 0.72, z), Vec3::new(1.55, 0.74, z), 0.3 - 0.1 * z, wood)?;
    }
    for x in [-1.4, 0., 1.4] {
        beam(&mut manger.enamel, Vec3::new(x, -0.1, -0.3), Vec3::new(x, 0.6, 0.3), 0.12, bog_oak())?;
        beam(&mut manger.enamel, Vec3::new(x, -0.1, 0.3), Vec3::new(x, 0.6, -0.3), 0.12, bog_oak())?;
    }
    for i in 0..34 {
        // Hay that nobody ate: reeds, brown as tea.
        let a = Vec3::new(k.rng.range([-1.4, 1.2]), 0.62 + 0.012 * i as f32 % 0.22, k.rng.range([-0.24, 0.24]));
        let b = a + Vec3::new(k.rng.range([0.2, 0.5]), k.rng.range([0.02, 0.16]), k.rng.range([-0.16, 0.16]));
        beam(&mut manger.enamel, a, b, 0.018, dimmed(withy(), k.rng.range([0.5, 1.])))?;
    }
    manger.stops.push((Y * 0.42, Vec3::new(1.5, 0.42, 0.36)));
    // Horns on a post, one pair for each beast.
    let mut horns = Casting::default();
    trunk(&mut horns.enamel, -Y * 0.3, Y * 2.7, 0.15, bog_oak())?;
    for y in [1.35, 2.2] {
        for side in BOTH {
            let from = Vec3::new(side * 0.1, y, 0.12);
            let path = [
                (from, 0.075),
                (from + Vec3::new(side * 0.3, 0.02, 0.1), 0.066),
                (from + Vec3::new(side * 0.52, 0.2, 0.16), 0.045),
                (from + Vec3::new(side * 0.56, 0.45, 0.1), 0.012),
            ];
            root(&mut horns.stone, path, 0.2, rgb(214, 196, 160))?;
        }
        boss(&mut horns.stone, Vec3::new(0., y, 0.13), 0.13, rgb(226, 210, 176))?;
    }
    horns.stops.push((Y * 1.3, Vec3::new(0.25, 1.3, 0.25)));
    let mut sets = [rack, manger, horns].into_iter();
    // Well apart, each to a wall of its own.
    let mut used: Vec<Vec3> = vec![];
    for foot in feet {
        if used.iter().any(|p| p.distance(foot.at) < 3.2) {
            continue;
        }
        let Some(m) = sets.next() else { break };
        used.push(foot.at);
        k.lay(m, vec![foot.place(&room)])?;
    }
    Ok(())
}

/// A clay tablet with lines pressed into it.
fn tablet(m: &mut Mesh, at: Vec3, turn: [Vec3; 3], half: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let clay = dimmed(rgb(178, 128, 96), rng.range([0.75, 1.1]));
    block(m, at, turn, half, clay, SPLIT, rng)?;
    let [x, y, z] = turn;
    for i in 0..4 {
        let v = half.y * (0.55 - 0.36 * i as f32);
        let long = half.x * rng.range([0.5, 0.8]);
        let from = at + z * half.z * 1.02 + y * v - x * half.x * 0.78;
        beam(m, from, from + x * long * 1.9, 0.014, dimmed(clay, 0.45))?;
    }
    Ok(())
}

/// The list-keeper's house: shelves of clay lists, one bench, one lamp.
fn tally(k: &mut Works) -> EngineResult<()> {
    let room = k.room("tally_house")?;
    let feet = free_feet(k, &room, 15, 0.42, 2.4, 0.4);
    let mut used: Vec<Vec3> = vec![];
    for foot in feet {
        if used.iter().any(|p| p.distance(foot.at) < 2.1) || used.len() == 4 {
            continue;
        }
        used.push(foot.at);
        let mut m = Casting::default();
        for x in BOTH {
            beam(&mut m.enamel, Vec3::new(x * 0.85, -0.1, 0.), Vec3::new(x * 0.85, 2.35, 0.), 0.11, bog_oak())?;
        }
        for (row, y) in [0.32, 0.92, 1.52, 2.1].into_iter().enumerate() {
            decking(&mut m.enamel, Vec3::new(-0.95, y, 0.02), Vec3::new(0.95, y, 0.02), 0.42, 0., dimmed(bog_oak(), 1.3), &mut k.rng)?;
            let mut x = -0.74;
            while x < 0.7 {
                // Some lean, some lie, and there is one gap.
                let half = Vec3::new(k.rng.range([0.08, 0.13]), k.rng.range([0.13, 0.2]), 0.03);
                if k.rng.f32() > 0.13 {
                    let lean = [X, (Y - Z * 0.24).normalize(), (Z + Y * 0.24).normalize()];
                    tablet(&mut m.stone, Vec3::new(x, y + 0.05 + half.y, 0.04 + 0.02 * (row % 2) as f32), lean, half, &mut k.rng)?;
                }
                x += half.x * 2. + 0.03;
            }
        }
        for i in 0..5 {
            let half = Vec3::new(0.15, 0.11, 0.03);
            let turn = k.rng.range([0., 360.]);
            let [a, _, c] = axes(turn);
            let at = Vec3::new(k.rng.range([-0.7, 0.7]), 0.03 + 0.055 * (i % 2) as f32, k.rng.range([0.4, 0.62]));
            tablet(&mut m.stone, at, [a, c, Y], half, &mut k.rng)?;
        }
        m.stops.push((Vec3::new(0., 1.15, 0.05), Vec3::new(0.95, 1.15, 0.26)));
        k.lay(m, vec![foot.place(&room)])?;
    }
    k.light(Lamp::point(room.place().to_matrix().transform_point3(Y * 2.6), rgb(150, 240, 176), 5., 7.));
    Ok(())
}

/// A house for the neighbours, at the neighbours' size: a laid table, stools, two short beds.
/// Nobody has ever come.
fn guests(k: &mut Works) -> EngineResult<()> {
    let room = k.room("guest_house")?;
    let wood = dimmed(bog_oak(), 1.7);
    let mut m = Casting::default();
    // Off the way in from the chief's house.
    let table = Vec3::new(1.2, 0., -1.9);
    decking(&mut m.enamel, table + Vec3::new(-0.95, 0.5, 0.), table + Vec3::new(0.95, 0.5, 0.), 0.95, 0., wood, &mut k.rng)?;
    for (x, z) in [(-0.8, -0.35), (0.8, -0.35), (-0.8, 0.35), (0.8, 0.35)] {
        beam(&mut m.enamel, table + Vec3::new(x, -0.05, z), table + Vec3::new(x, 0.48, z), 0.09, bog_oak())?;
    }
    m.stops.push((table + Y * 0.27, Vec3::new(0.95, 0.27, 0.48)));
    for (i, (x, z)) in [(-0.55, -0.24), (0.5, -0.22), (-0.45, 0.24), (0.55, 0.25)].into_iter().enumerate() {
        let bowl = table + Vec3::new(x, 0.53, z);
        turned(
            &mut m.stone,
            bowl,
            [(0., 0.05, 0.), (0.02, 0.09, 0.), (0.08, 0.13, 0.), (0.075, 0.11, 0.), (0.05, 0.02, 0.)],
            14,
            rgb(170, 132, 108),
        )?;
        // The spoon lies ready beside it.
        let spoon = bowl + Vec3::new(0.2, 0.012, 0.02);
        beam(&mut m.bronze, spoon - Z * 0.09, spoon + Z * 0.06, 0.014, green_bronze())?;
        boss(&mut m.bronze, spoon + Z * 0.08, 0.024, green_bronze())?;
        let stool = table + Vec3::new(x * 1.1, 0., z.signum() * (0.85 + 0.05 * i as f32));
        m.enamel.append_translated(&Mesh::cylinder(stool + Y * 0.27, Y, 0.18, 0.07, 14, wood)?, Vec3::ZERO)?;
        for j in 0..3 {
            let a = TAU * j as f32 / 3. + i as f32;
            let d = Vec3::new(a.cos(), 0., a.sin());
            beam(&mut m.enamel, stool + d * 0.16, stool + d * 0.09 + Y * 0.25, 0.05, bog_oak())?;
        }
    }
    k.lay(m, vec![room.place()])?;
    let mut bed = Casting::default();
    for x in BOTH {
        beam(&mut bed.enamel, Vec3::new(x * 0.42, 0.26, -0.7), Vec3::new(x * 0.42, 0.26, 0.72), 0.14, wood)?;
        for z in [-0.68, 0.7] {
            beam(&mut bed.enamel, Vec3::new(x * 0.42, -0.05, z), Vec3::new(x * 0.42, if z < 0. { 0.72 } else { 0.45 }, z), 0.11, bog_oak())?;
        }
    }
    beam(&mut bed.enamel, Vec3::new(-0.42, 0.6, -0.68), Vec3::new(0.42, 0.6, -0.68), 0.16, wood)?;
    for i in 0..9 {
        let z = -0.6 + 0.15 * i as f32;
        beam(&mut bed.enamel, Vec3::new(-0.4, 0.29, z), Vec3::new(0.4, 0.3, z), 0.1, dimmed(withy(), 0.8 + 0.06 * (i % 3) as f32))?;
    }
    beam(&mut bed.enamel, Vec3::new(-0.24, 0.38, -0.5), Vec3::new(0.24, 0.38, -0.5), 0.13, dimmed(withy(), 1.1))?;
    bed.stops.push((Y * 0.25, Vec3::new(0.46, 0.25, 0.75)));
    let mut beds: Vec<Foot> = vec![];
    for foot in free_feet(k, &room, 19, 1.1, 2.6, 0.7) {
        if beds.len() < 2 && foot.at.distance(table) > 2.4 && beds.iter().all(|b| b.at.distance(foot.at) > 1.9) {
            beds.push(foot);
        }
    }
    let beds = beds.into_iter().map(|f| f.place(&room)).collect();
    k.lay(bed, beds)?;
    bowls(k, "guest_house", 3)?;
    k.light(Lamp::point(room.place().to_matrix().transform_point3(table + Y * 2.2), rgb(255, 214, 150), 6., 7.));
    Ok(())
}

/// One of the living oak's roots, from the roof at `from` to the floor at
/// `to`, with its own small ones.
fn great_root(m: &mut Mesh, from: Vec3, to: Vec3, r: f32, rng: &mut Rng) -> EngineResult<()> {
    let sway = (to - from).cross(Y).normalize_or(X) * rng.range([-0.9, 0.9]);
    let out = (to - from).with_y(0.);
    let path = [
        (from + Y * 0.9, r * 1.1),
        (from.lerp(to, 0.25) - out * 0.1 + sway * 0.6, r),
        (from.lerp(to, 0.55) - out * 0.12 - sway * 0.5, r * 0.82),
        (from.lerp(to, 0.86) - out * 0.03 + sway * 0.2, r * 0.8),
        (to + Y * 0.12, r * 0.72),
        (to + out.normalize_or(Z) * 1.3 - Y * 0.25, r * 0.4),
    ];
    root(m, path, 1., pale_root())?;
    for i in 0..4 {
        // Feet that spread over the floor, and hairs in the air.
        let a = TAU * (i as f32 + rng.f32()) / 4.;
        let d = Vec3::new(a.cos(), 0., a.sin());
        let long = rng.range([1.2, 2.4]);
        root(
            m,
            [(to + Y * 1.3, r * 0.4), (to + d * long * 0.4 + Y * 0.32, r * 0.36), (to + d * long - Y * 0.14, r * 0.12)],
            0.8,
            dimmed(pale_root(), 0.9),
        )?;
        let start = path[[1, 1, 2, 3][i]].0;
        let hang = rng.range([1., 2.6]);
        root(
            m,
            [(start, r * 0.26), (start + d * 0.7 - Y * 0.3 * hang, 0.06), (start + d * 0.85 - Y * hang, 0.02)],
            0.6,
            pale_root(),
        )?;
    }
    Ok(())
}

/// The oak over the barrow has come down through its roof.
fn oak(k: &mut Works) -> EngineResult<()> {
    for (id, n, r) in [("root_hall", 9, 0.52), ("chiefs_house", 8, 0.4), ("long_house", 4, 0.28)] {
        let room = k.room(id)?;
        let feet = free_feet(k, &room, n * 2, 1.9, 3.9, 0.5).into_iter().step_by(2);
        let mut m = Casting::default();
        for foot in feet {
            let top = foot.at * 0.3;
            let from = Vec3::new(top.x, roof_over(&room, top.x, top.z), top.z);
            great_root(&mut m.cloth, from, foot.at, r * k.rng.range([0.75, 1.2]), &mut k.rng)?;
            m.stops.push((foot.at + Y * 1.4, Vec3::new(r, 1.4, r)));
        }
        let mut roots = std::mem::take(&mut m.cloth);
        if roots.face_count() > 0 {
            // Bare living root, pale against the black timber.
            finish::old_bone()?.apply_scaled(&mut roots, 1.6)?;
        }
        k.show(roots, vec![room.place()]);
        k.lay(m, vec![room.place()])?;
    }
    let room = k.room("root_hall")?;
    let mut m = Casting::default();
    if let Some(foot) = free_feet(k, &room, 13, 3.1, 4.4, 1.2).into_iter().next_back() {
        cauldron(&mut m, foot.at, &mut k.rng)?;
    }
    k.lay(m, vec![room.place()])?;
    // Daylight where the roots broke the ridge, green through the leaves.
    let top = roof_over(&room, 0., 0.);
    let lit = room.place().to_matrix().transform_point3(Y * (top - 0.4));
    k.light(Lamp::spot(lit, -Y, 30., rgb(190, 236, 160), 460., 32.));
    Ok(())
}

/// Forked posts with a face cut in them, quartz for eyes, at the bog's edge.
fn idols(k: &mut Works) -> EngineResult<()> {
    let room = k.room("bog_eye")?;
    let mut m = Casting::default();
    trunk(&mut m.enamel, -Y * 0.4, Y * 2.3, 0.27, dimmed(bog_oak(), 1.5))?;
    for side in BOTH {
        root(
            &mut m.enamel,
            [(Vec3::new(side * 0.02, 0.9, 0.), 0.17), (Vec3::new(side * 0.3, 0.45, 0.), 0.16), (Vec3::new(side * 0.42, -0.2, 0.02), 0.14)],
            0.5,
            dimmed(bog_oak(), 1.35),
        )?;
        boss(&mut m.lens, Vec3::new(side * 0.095, 2.02, 0.235), 0.05, rgb(236, 240, 232))?;
    }
    beam(&mut m.enamel, Vec3::new(0., 1.98, 0.24), Vec3::new(0., 1.78, 0.29), 0.075, dimmed(bog_oak(), 1.9))?;
    beam(&mut m.enamel, Vec3::new(-0.1, 1.68, 0.24), Vec3::new(0.1, 1.68, 0.24), 0.035, dimmed(bog_oak(), 0.4))?;
    m.stops.push((Y * 1.1, Vec3::new(0.34, 1.1, 0.26)));
    let feet = free_feet(k, &room, 17, 1.3, 3.2, 0.3);
    let places = feet.into_iter().step_by(2).take(4).map(|f| f.place(&room)).collect();
    k.lay(m, places)
}

/// The end of the last house: a high seat of split oak under antlers, two
/// hangings, and the chief's own cauldron.
fn chief(k: &mut Works) -> EngineResult<()> {
    let room = k.room("chiefs_house")?;
    let Some(end) = far_end(&room) else {
        return Err(bad("the chief's house has no far wall"));
    };
    let mut m = Casting::default();
    let oak = dimmed(bog_oak(), 1.25);
    decking(&mut m.enamel, Vec3::new(0., 0.24, 0.1), Vec3::new(0., 0.24, 3.1), 5., 0.04, oak, &mut k.rng)?;
    for x in [-2.2, 0., 2.2] {
        trunk(&mut m.enamel, Vec3::new(x, 0.02, 0.1), Vec3::new(x, 0.02, 3.1), 0.17, bog_oak())?;
    }
    m.stops.push((Vec3::new(0., 0.1, 1.6), Vec3::new(2.5, 0.18, 1.55)));
    let seat = Vec3::new(0., 0.28, 0.95);
    m.enamel.add_box(seat + Y * 0.42, Vec3::new(1.5, 0.84, 0.95), oak)?;
    for i in 0..5 {
        let x = -0.68 + 0.34 * i as f32;
        let high = [2.5, 3.1, 3.5, 3., 2.6][i];
        beam(&mut m.enamel, seat + Vec3::new(x, 0., -0.5), seat + Vec3::new(x * 1.2, high, -0.72), 0.32, dimmed(oak, 0.8 + 0.1 * (i % 3) as f32))?;
    }
    m.stops.push((seat + Vec3::new(0., 1.2, -0.1), Vec3::new(0.85, 1.2, 0.65)));
    for side in BOTH {
        beam(&mut m.enamel, seat + Vec3::new(side * 0.82, 1.22, -0.5), seat + Vec3::new(side * 0.86, 1.18, 0.55), 0.18, oak)?;
        beam(&mut m.enamel, seat + Vec3::new(side * 0.84, 0., 0.42), seat + Vec3::new(side * 0.84, 1.2, 0.42), 0.17, oak)?;
        antler(&mut m.stone, seat + Vec3::new(side * 0.42, 3.05, -0.62), side)?;
        let (a, b) = (Vec3::new(side * 2.6, 4.7, 0.5), Vec3::new(side * 4.6, 4.5, 0.9));
        beam(&mut m.enamel, a - X * side * 0.3 + Y * 0.05, b + X * side * 0.3 + Y * 0.05, 0.12, oak)?;
        for p in [a, b] {
            rope(&mut m.enamel, p + Y * 0.05, p + Y * 5., 0., 0.03)?;
        }
        ship::rag(&mut m.cloth, a, b, 2.9, if side > 0. { 71 } else { 72 })?;
    }
    m.lamps.push((Vec3::new(0., 3.6, 3.4), rgb(120, 255, 190), 12., 13.));
    let place = end.place(&room);
    k.lay(m, vec![place])?;
    let mut pot = Casting::default();
    if let Some(foot) = free_feet(k, &room, 21, 3.4, 4.4, 1.2).into_iter().max_by(|a, b| a.at.distance(end.at).total_cmp(&b.at.distance(end.at))) {
        cauldron(&mut pot, foot.at, &mut k.rng)?;
    }
    k.lay(pot, vec![room.place()])
}

/// The end wall that no way comes through.
fn far_end(room: &Room) -> Option<super::works::Foot> {
    [Z, -Z].into_iter().find_map(|d| {
        let foot = foot_along(room, Y * 1.4, d, 0.5)?;
        (!room.on_a_way(foot.at, 3.)).then_some(foot)
    })
}

fn antler(m: &mut Mesh, foot: Vec3, side: f32) -> EngineResult<()> {
    let bone = rgb(236, 220, 188);
    let main = [
        (foot, 0.07),
        (foot + Vec3::new(side * 0.5, 0.35, 0.1), 0.06),
        (foot + Vec3::new(side * 0.95, 0.95, 0.2), 0.045),
        (foot + Vec3::new(side * 0.85, 1.55, 0.35), 0.015),
    ];
    root(m, main, 0.3, bone)?;
    for (i, t) in [(1, 0.4), (2, 0.55)] {
        let p = main[i].0;
        root(m, [(p, 0.045), (p + Vec3::new(side * 0.1, 0.25, 0.25) * t * 2., 0.03), (p + Vec3::new(side * 0.02, 0.75, 0.42) * t * 1.6, 0.01)], 0.2, bone)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lid with no boat under it hangs in the air, and a boat laid elsewhere has no lid.
    #[test]
    fn every_lid_lies_on_its_boat() {
        let file = solvane_base::repo::data().join("encounters/barrow_hill.json");
        let people: serde_json::Value = solvane_base::files::read_json(&file).unwrap();
        let mut lids: Vec<([f32; 2], f32)> = (people["nests"].as_array().unwrap().iter())
            .map(|n| {
                let v = |v: &serde_json::Value| v.as_f64().unwrap() as f32;
                ([v(&n["at"][0]), v(&n["at"][2])], v(&n["yaw_deg"]))
            })
            .collect();
        for (_, at, yaw) in &BOATS {
            let i = lids.iter().position(|(lid, turn)| flat::dist(*lid, *at) < 0.01 && turn == yaw);
            lids.remove(i.unwrap_or_else(|| panic!("the boat at {at:?} has no lid in {}", file.display())));
        }
        assert!(lids.is_empty(), "no boat lies under {lids:?}");
    }
}
