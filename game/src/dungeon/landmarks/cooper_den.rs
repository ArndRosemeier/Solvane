//! The den of the ale thieves under the Cinderwick inn (docs/dungeons/underways_cellars.md):
//! the great casks, the hoist through the cooperage floor, the stove they sit round, and the
//! bench where Dilly Hoop still makes barrels. The small things are props in the looks file.
use super::forms::{dimmed, hoop, lathe};
use super::room::Room;
use super::works::{foot_along, roof_over, rope, Works};
use super::*;

pub(super) fn oak() -> Color {
    rgb(146, 112, 78)
}
pub(super) fn old_iron() -> Color {
    rgb(92, 80, 72)
}
pub(super) fn ember() -> Color {
    rgb(255, 142, 58)
}
fn chalk() -> Color {
    rgb(206, 202, 190)
}

/// The top of the kerb round the hoist: too high to stumble over, low enough to look down and climb.
const KERB_M: f32 = 0.95;

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    store(&mut k)?;
    hoist(&mut k)?;
    common(&mut k)?;
    shop(&mut k)?;
    back(&mut k)?;
    super::rat_king::furnish(&mut k)?;
    super::lanterncap::furnish(&mut k)?;
    super::rustworks::furnish(&mut k)?;
    super::heart_works::furnish(&mut k)?;
    super::below_market::furnish(&mut k)?;
    super::towers::furnish(&mut k)?;
    super::blackwater::furnish(&mut k)?;
    super::canals::furnish(&mut k)?;
    Ok(k.art)
}

/// A spot on the room's floor given in the world's metres, in the room's own.
pub(super) fn spot(room: &Room, x: f32, z: f32) -> Vec3 {
    let p = room.place().to_matrix().inverse().transform_point3(Vec3::new(x, room.mid.y, z));
    p.with_y(0.)
}

/// A great cask on its cradle, its head towards `out`. The chalk on its head says how many
/// barrels were drawn from it; `marked` has a small hoop drawn beside the tap.
pub(super) fn tun(k: &mut Works, m: &mut Casting, p: Vec3, out: Vec3, [r, long]: [f32; 2], marked: bool) -> EngineResult<()> {
    let side = Y.cross(out);
    let c = p + Y * (r + 0.4);
    let back = c - out * (long * 0.5);
    let swell = |t: f32| r * (1. - 0.13 * (2. * t - 1.) * (2. * t - 1.));
    let mut profile = vec![(0.13, swell(0.) - 0.09, 0.), (0., swell(0.) - 0.07, 0.)];
    profile.extend((0..=8).map(|i| i as f32 / 8.).map(|t| (t * long, swell(t), 0.016)));
    profile.extend([(long, swell(1.) - 0.08, 0.), (long - 0.13, swell(1.) - 0.09, 0.)]);
    let tone: Vec<f32> = (0..28).map(|_| k.rng.range([0.6, 1.05])).collect();
    lathe(&mut m.enamel, back, [out, side], &profile, 28, |i| dimmed(oak(), tone[i]))?;
    for t in [0.05, 0.2, 0.34, 0.66, 0.8, 0.95] {
        hoop(&mut m.bronze, back + out * (t * long), side, Y, swell(t) + 0.004, 0.055, dimmed(old_iron(), k.rng.range([0.7, 1.])))?;
    }
    let face = c + out * (long * 0.5 - 0.1);
    beam(&mut m.enamel, face - side * r * 0.76, face + side * r * 0.76, 0.16, dimmed(oak(), 0.68))?;
    let tap = face - Y * r * 0.62;
    beam(&mut m.bronze, tap, tap + out * 0.34, 0.09, rgb(168, 126, 70))?;
    beam(&mut m.bronze, tap + out * 0.27, tap + out * 0.27 - Y * 0.16, 0.06, rgb(168, 126, 70))?;
    for i in 0..3 + (k.rng.f32() * 4.) as usize {
        let q = face + side * (0.13 * i as f32 - 0.3) + Y * r * 0.4 - out * 0.015;
        beam(&mut m.cloth, q, q + Y * 0.24 + side * 0.02, 0.026, chalk())?;
    }
    if marked {
        hoop(&mut m.cloth, face + side * 0.42 - Y * r * 0.5 - out * 0.01, side, Y, 0.1, 0.022, chalk())?;
    }
    for t in [0.2, 0.8] {
        let q = p + out * (long * (t - 0.5));
        for s in BOTH {
            beam(&mut m.enamel, q + side * (s * r * 0.92) + Y * 0.02, q + side * (s * r * 0.38) + Y * 0.6, 0.24, dimmed(oak(), 0.6))?;
        }
        beam(&mut m.enamel, q - side * r + Y * 0.14, q + side * r + Y * 0.14, 0.26, dimmed(oak(), 0.52))?;
    }
    m.turned.push((Place::new(p.x, p.y + r, p.z).with_yaw_deg(flat::yaw_of(out)), Vec3::new(r * 0.9, r + 0.25, long * 0.5)));
    // What the tap loses.
    let pail = p + out * (long * 0.5 + 0.3);
    bucket(m, pail)
}

fn bucket(m: &mut Casting, p: Vec3) -> EngineResult<()> {
    turned(&mut m.enamel, p, [(0., 0.15, 0.), (0.02, 0.17, 0.), (0.32, 0.2, 0.), (0.32, 0.17, 0.), (0.2, 0.15, 0.)], 12, dimmed(oak(), 0.74))?;
    for y in [0.07, 0.25] {
        hoop(&mut m.bronze, p + Y * y, X, Z, 0.17 + 0.09 * y, 0.028, old_iron())?;
    }
    Ok(())
}

/// Three tuns along the north wall. The middle one has the thieves' hoop on it.
fn store(k: &mut Works) -> EngineResult<()> {
    let room = k.room("den_store")?;
    let mut m = Casting::default();
    for (x, r, marked) in [(-1495.4, 1.2, false), (-1492., 1.28, true), (-1488.7, 1.15, false)] {
        tun(k, &mut m, spot(&room, x, 3547.4), Z, [r, 2.3], marked)?;
    }
    lantern(&mut m, &room, spot(&room, -1492., 3551.6), 2.35)?;
    k.lay(m, vec![room.place()])
}

/// A lantern on a chain from the vault, its flame `y` over the floor.
pub(super) fn lantern(m: &mut Casting, room: &Room, foot: Vec3, y: f32) -> EngineResult<()> {
    let p = foot + Y * y;
    m.chain(foot + Y * (roof_over(room, foot.x, foot.z) + 0.1), p + Y * 0.4, 0.1, old_iron())?;
    caged_flame(m, p)
}

/// A candle at `p` in a cage of iron, which hangs 0.42 m over it.
pub(super) fn caged_flame(m: &mut Casting, p: Vec3) -> EngineResult<()> {
    for dy in [-0.24, 0.18] {
        hoop(&mut m.bronze, p + Y * dy, X, Z, 0.15, 0.045, old_iron())?;
    }
    for i in 0..5 {
        let a = TAU * i as f32 / 5.;
        let q = p + Vec3::new(a.cos(), 0., a.sin()) * 0.15;
        beam(&mut m.bronze, q - Y * 0.25, q + Y * 0.2, 0.024, old_iron())?;
        beam(&mut m.bronze, q + Y * 0.18, p + Y * 0.42, 0.024, old_iron())?;
    }
    turned(&mut m.bronze, p, [(-0.28, 0.16, 0.), (-0.24, 0.16, 0.), (-0.22, 0.04, 0.)], 8, old_iron())?;
    rib(&mut m.light, [(p - Y * 0.22, 0.045), (p - Y * 0.08, 0.06), (p + Y * 0.08, 0.006)], ember())?;
    m.lamps.push((p, ember(), 3.2, 11.));
    Ok(())
}

/// Kerb, posts and pulley over the hole in the cooperage floor, and the rope that hangs
/// through it to a man's height over the floor of the common room.
fn hoist(k: &mut Works) -> EngineResult<()> {
    let (up, down) = (k.room("cooperage")?, k.room("den_hoist")?);
    let c = spot(&up, down.mid.x, down.mid.z);
    let r = down.size.x + 0.16;
    let mut m = Casting::default();
    for (i, d) in [X, Z, -X, -Z].into_iter().enumerate() {
        let side = Y.cross(d);
        for course in 0..3 {
            // Corners lap: every other side of a course runs through.
            let long = r + if (i + course) % 2 == 0 { 0.16 } else { -0.16 };
            let h = KERB_M / 3.;
            let mid = c + d * r + Y * (h * (course as f32 + 0.5) - 0.04);
            let half = Vec3::new(long, h * 0.5 - 0.006, 0.15 + 0.008 * (course % 2) as f32);
            add_turned_box(&mut m.enamel, mid, [side, Y, side.cross(Y)], half, dimmed(oak(), 0.85 + 0.12 * ((i * 2 + course) % 4) as f32))?;
        }
        let at = c + d * r + Y * (KERB_M * 0.5);
        m.turned.push((Place::new(at.x, at.y, at.z).with_yaw_deg(flat::yaw_of(d)), Vec3::new(r + 0.16, KERB_M * 0.5, 0.16)));
    }
    let head = 3.1;
    for s in BOTH {
        let post = c + X * (s * (r + 0.32));
        beam(&mut m.enamel, post - Y * 0.1, post + Y * (head + 0.14), 0.24, dimmed(oak(), 0.7))?;
        beam(&mut m.enamel, post + Y * (head - 0.8), post - X * (s * 0.75) + Y * (head + 0.02), 0.14, dimmed(oak(), 0.62))?;
        m.stops.push((post + Y * 1.5, Vec3::new(0.13, 1.5, 0.13)));
    }
    beam(&mut m.enamel, c + Y * head - X * (r + 0.7), c + Y * head + X * (r + 0.7), 0.27, dimmed(oak(), 0.8))?;
    // The pulley, and both falls of its rope.
    let wheel = c + Y * (head - 0.46);
    beam(&mut m.bronze, c + Y * (head - 0.1), wheel, 0.05, old_iron())?;
    hoop(&mut m.enamel, wheel, X, Y, 0.17, 0.07, dimmed(oak(), 0.9))?;
    beam(&mut m.enamel, wheel - X * 0.17, wheel + X * 0.17, 0.05, oak())?;
    let drop = down.mid.y - up.mid.y + 2.6;
    rope(&mut m.cloth, wheel + X * 0.18, c + X * 0.18 + Y * drop, 0., 0.022)?;
    rope(&mut m.cloth, wheel - X * 0.18, c - X * (r - 0.05) + Y * (KERB_M + 0.03), 0., 0.022)?;
    let hook = c + X * 0.18 + Y * drop;
    hoop(&mut m.bronze, hook - Y * 0.1, X, Y, 0.1, 0.04, old_iron())?;
    // A lantern on the end of the beam, and the light of the den coming up the shaft.
    let arm = c + Y * head - X * (r + 0.6) - Z * 0.02;
    beam(&mut m.bronze, arm, arm - Y * 0.34, 0.03, old_iron())?;
    caged_flame(&mut m, arm - Y * 0.74)?;
    m.lamps.push((c - Y * 1.4, ember(), 4.2, 9.));
    // Two boards of the old lid, pushed aside.
    for i in 0..2 {
        let z = Z * (r - 0.34 - 0.33 * i as f32);
        let half = Vec3::new(r + 0.22 - 0.1 * i as f32, 0.028, 0.15);
        add_turned_box(&mut m.enamel, c + z + Y * (KERB_M + 0.025), [X, Y, Z], half, dimmed(oak(), 0.8 + 0.12 * i as f32))?;
    }
    // One more before the thieves' door.
    lantern(&mut m, &up, spot(&up, -1465.2, 3562.), 2.6)?;
    k.lay(m, vec![up.place()])
}

/// The stove with its pipe, and the lantern over the long table.
fn common(k: &mut Works) -> EngineResult<()> {
    let room = k.room("den_common")?;
    let mut m = Casting::default();
    let from = spot(&room, -1458., 3561.);
    let Some(foot) = foot_along(&room, from + Y * 1.2, Z, 0.85) else {
        return Err(bad("the stove of the den needs the common room's south wall"));
    };
    let p = foot.at;
    let (out, side) = (-Z, X);
    for (x, z) in [(-0.26, -0.24), (0.26, -0.24), (-0.26, 0.24), (0.26, 0.24)] {
        beam(&mut m.bronze, p + Vec3::new(x, -0.02, z), p + Vec3::new(x, 0.3, z), 0.06, iron())?;
    }
    let body = [(0.26, 0.36, 0.), (0.3, 0.42, 0.), (0.34, 0.4, 0.), (0.98, 0.37, 0.), (1.02, 0.43, 0.), (1.07, 0.41, 0.), (1.14, 0.14, 0.)];
    turned(&mut m.bronze, p, body, 14, iron())?;
    let top = roof_over(&room, p.x, p.z) + 0.2;
    turned(&mut m.bronze, p, [(1.1, 0.1, 0.), (top, 0.1, 0.), (top + 0.02, 0.02, 0.)], 10, dimmed(iron(), 1.15))?;
    hoop(&mut m.bronze, p + Y * 1.9, X, Z, 0.108, 0.05, old_iron())?;
    // Its open door, and the fire in it.
    let mouth = p + out * 0.385 + Y * 0.6;
    add_turned_box(&mut m.light, mouth, [side, Y, out], Vec3::new(0.12, 0.09, 0.02), ember())?;
    for (i, x) in [-0.15, 0.15].into_iter().enumerate() {
        beam(&mut m.bronze, mouth + side * x - Y * 0.13, mouth + side * x + Y * 0.13, 0.045 + 0.004 * i as f32, iron())?;
    }
    m.lamps.push((mouth + out * 0.7 + Y * 0.5, ember(), 3.4, 11.));
    m.stops.push((p + Y * 0.55, Vec3::new(0.36, 0.55, 0.36)));
    lantern(&mut m, &room, spot(&room, -1460.2, 3554.6), 2.3)?;
    k.lay(m, vec![room.place()])
}

/// A barrel half raised over its cresset, the shaving horse, staves along the wall, and hoops
/// on their pegs.
fn shop(k: &mut Works) -> EngineResult<()> {
    let room = k.room("den_shop")?;
    let mut m = Casting::default();
    raised_barrel(k, &mut m, spot(&room, -1438.4, 3541.4))?;
    let horse = spot(&room, -1441.3, 3541.6);
    let along = Vec3::new(0.35, 0., 1.).normalize();
    let across = Y.cross(along);
    let seat = [horse - along * 0.85 + Y * 0.46, horse + along * 0.85 + Y * 0.56];
    add_turned_box(&mut m.enamel, (seat[0] + seat[1]) * 0.5, [across, Y, across.cross(Y)], Vec3::new(0.14, 0.05, 0.9), oak())?;
    for end in [-0.7, 0.7] {
        for s in BOTH {
            beam(&mut m.enamel, horse + along * end + across * (s * 0.3) - Y * 0.02, horse + along * end * 0.92 + across * (s * 0.08) + Y * 0.5, 0.08, dimmed(oak(), 0.7))?;
        }
    }
    let arm = horse + along * 0.35;
    beam(&mut m.enamel, arm + Y * 0.14, arm + Y * 1.02 + along * 0.12, 0.07, dimmed(oak(), 0.84))?;
    beam(&mut m.enamel, arm + Y * 0.98 + along * 0.12 - across * 0.17, arm + Y * 0.98 + along * 0.12 + across * 0.17, 0.12, dimmed(oak(), 0.9))?;
    beam(&mut m.enamel, arm + Y * 0.72 - along * 0.75, arm + Y * 0.8 + along * 0.3, 0.075, rgb(196, 160, 112))?;
    m.turned.push((Place::new(horse.x, 0.45, horse.z).with_yaw_deg(flat::yaw_of(along)), Vec3::new(0.26, 0.45, 0.88)));

    // Staves lean along the north wall, new ones pale and old ones dark.
    if let Some(foot) = foot_along(&room, spot(&room, -1435.2, 3543.) + Y * 0.9, -Z, 0.62) {
        for i in 0..15 {
            let x = -1.5 + 0.21 * i as f32 + k.rng.range([-0.03, 0.03]);
            let long = k.rng.range([0.95, 1.3]);
            let a = foot.at + X * x;
            let bow = Vec3::new(k.rng.range([-0.1, 0.1]), long, -0.46);
            let tint = if i % 4 == 0 { dimmed(oak(), 0.66) } else { dimmed(rgb(198, 162, 114), k.rng.range([0.72, 1.])) };
            beam(&mut m.enamel, a - Y * 0.02, a + bow, 0.088, tint)?;
        }
        m.stops.push((foot.at + Vec3::new(0., 0.5, -0.24), Vec3::new(1.6, 0.5, 0.3)));
    }
    // Hoops on pegs, biggest first.
    let wall = spot(&room, -1440.8, 3543.) + Y * 1.35;
    for i in 0..5 {
        let from = wall + X * (0.62 * i as f32 - 0.7);
        let Some(hit) = room.wall(from, -Z, 9.) else { continue };
        let peg = hit + Y * 0.36;
        beam(&mut m.enamel, peg - Z * 0.12, peg + Z * 0.14, 0.05, dimmed(oak(), 0.7))?;
        for j in 0..1 + i % 3 {
            let r = 0.27 - 0.03 * j as f32 - 0.012 * i as f32;
            hoop(&mut m.bronze, peg + Z * (0.045 + 0.035 * j as f32) - Y * (r - 0.03), X, Y, r, 0.028, dimmed(old_iron(), 0.8 + 0.1 * j as f32))?;
        }
    }
    shavings(k, &mut m, [horse + along * 0.4, spot(&room, -1438.4, 3541.4)])?;
    lantern(&mut m, &room, spot(&room, -1439.6, 3545.2), 2.3)?;
    k.lay(m, vec![room.place()])
}

/// Staves held in a truss hoop, still open at the foot, over a small fire that bends them.
fn raised_barrel(k: &mut Works, m: &mut Casting, p: Vec3) -> EngineResult<()> {
    const STAVES: usize = 18;
    for i in 0..STAVES {
        let a = TAU * i as f32 / STAVES as f32;
        let d = Vec3::new(a.cos(), 0., a.sin());
        let tint = dimmed(rgb(198, 162, 114), k.rng.range([0.68, 1.]));
        let (foot, waist, head) = (p + d * 0.62 + Y * 0.12, p + d * 0.5 + Y * 0.62, p + d * 0.4 + Y * 1.1);
        beam(&mut m.enamel, foot, waist, 0.1, tint)?;
        beam(&mut m.enamel, waist - (waist - foot) * 0.02, head, 0.094, tint)?;
    }
    for (y, r) in [(1.02, 0.47), (0.72, 0.54)] {
        hoop(&mut m.bronze, p + Y * y, X, Z, r, 0.05, old_iron())?;
    }
    // The cresset under it.
    for i in 0..3 {
        let a = TAU * i as f32 / 3.;
        let d = Vec3::new(a.cos(), 0., a.sin());
        beam(&mut m.bronze, p + d * 0.34 - Y * 0.02, p + d * 0.22 + Y * 0.3, 0.045, iron())?;
    }
    hoop(&mut m.bronze, p + Y * 0.28, X, Z, 0.24, 0.05, iron())?;
    m.beds.push((p + Y * 0.32, 0.2));
    m.lamps.push((p + Y * 1.5, ember(), 3., 10.));
    m.stops.push((p + Y * 0.55, Vec3::new(0.52, 0.55, 0.52)));
    Ok(())
}

/// Curls of pale wood where the knife was at work.
fn shavings(k: &mut Works, m: &mut Casting, round: [Vec3; 2]) -> EngineResult<()> {
    for c in round {
        for _ in 0..26 {
            let a = k.rng.f32() * TAU;
            let p = c + Vec3::new(a.cos(), 0., a.sin()) * k.rng.range([0.45, 1.3]) + Y * 0.024;
            let turn = k.rng.f32() * TAU;
            let d = Vec3::new(turn.cos(), 0., turn.sin());
            let size = k.rng.range([0.035, 0.075]);
            let tint = dimmed(rgb(220, 188, 140), k.rng.range([0.7, 1.]));
            rib(&mut m.cloth, [(p - d * size, 0.007), (p + Y * size * 0.7, 0.012), (p + d * size, 0.006)], tint)?;
        }
    }
    Ok(())
}

/// Two tuns nobody upstairs knows of, and light over the goods.
fn back(k: &mut Works) -> EngineResult<()> {
    let room = k.room("den_back")?;
    let mut m = Casting::default();
    tun(k, &mut m, spot(&room, -1482., 3584.2), -Z, [0.95, 1.9], false)?;
    lantern(&mut m, &room, spot(&room, -1478., 3583.), 2.3)?;
    k.lay(m, vec![room.place()])
}
