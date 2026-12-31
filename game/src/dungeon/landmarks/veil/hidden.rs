//! What stands under the roofs of the Veil of Flame (docs/dungeons/veil_of_flame.md): the pegs on
//! which the Conclave hung its cloaks, the sheet from the throne that nobody ever sat in, the bells
//! of the mould house and the spare links that cool in the quench house. Tanks, cranes, lamps and
//! the throne itself are props in the looks file.
use super::super::forms::hoop;
use super::super::room::Room;
use super::super::works::{Foot, Works};
use super::*;

pub(super) fn furnish(mut k: Works) -> EngineResult<Art> {
    cloaks(&mut k)?;
    dust_sheet(&mut k)?;
    moulds(&mut k)?;
    spare_links(&mut k)?;
    Ok(k.art)
}

fn iron() -> Color {
    rgb(92, 84, 82)
}

fn bell_bronze() -> Color {
    rgb(150, 106, 52)
}

/// The rock behind a spot, or why the game cannot start.
fn wall(room: &Room, what: &str, from: Vec3, dir: Vec3) -> EngineResult<Vec3> {
    room.wall(from, dir, 12.).ok_or_else(|| bad(format!("{what} has no wall at {from}")))
}

fn ground(room: &Room, what: &str, p: Vec3) -> EngineResult<Vec3> {
    let found = [0., 0.4, -0.4].into_iter().find_map(|y| room.floor(p.with_y(y)));
    found.ok_or_else(|| bad(format!("{what} has no floor at {p}")))
}

/// Cloth that hangs from `peg` in folds, `long` metres down.
fn hangs(m: &mut Casting, peg: Vec3, long: f32, wide: f32, color: Color) -> EngineResult<()> {
    let folds = [(-long, wide, 0.05), (-long * 0.7, wide * 0.92, 0.05), (-long * 0.35, wide * 0.72, 0.035), (-0.16, wide * 0.6, 0.02), (-0.04, wide * 0.36, 0.), (0.02, wide * 0.12, 0.)];
    turned(&mut m.cloth, peg, folds, 26, color)
}

/// Twelve pegs, eleven cloaks and the boots that belong to them. The empty one is Ysmere's: she
/// stands outside and has hers on.
fn cloaks(k: &mut Works) -> EngineResult<()> {
    const HERS: usize = 7;
    let room = k.room("cloakroom")?;
    let mut m = Casting::default();
    let dyes = [rgb(70, 60, 92), rgb(50, 66, 88), rgb(96, 52, 50), rgb(62, 78, 62), rgb(88, 80, 66), rgb(46, 46, 58)];
    let mut board = vec![];
    for i in 0..12 {
        let z = -5.5 + i as f32;
        let hit = wall(&room, "a peg", Vec3::new(3., 2.15, z), X)?;
        let peg = Vec3::new(hit.x - 0.34, 2.12, z);
        board.push(hit.x);
        beam(&mut m.bronze, hit + X * 0.2, peg + Y * 0.02, 0.05, iron())?;
        beam(&mut m.bronze, peg, peg + Y * 0.09, 0.05, iron())?;
        if i == HERS {
            continue;
        }
        let long = k.rng.range([1.3, 1.62]);
        let dye = dimmed(dyes[i % dyes.len()], k.rng.range([0.8, 1.1]));
        hangs(&mut m, peg, long, k.rng.range([0.24, 0.29]), dye)?;
        jewel(&mut m.bronze, peg + Vec3::new(-0.13, -0.2, 0.), 0.035, rgb(196, 200, 214))?;
        for s in BOTH {
            let foot = ground(&room, "a boot", Vec3::new(hit.x - 0.85, 0., z + s * 0.13))?;
            let shaft = [(-0.02, 0.055, 0.), (0.1, 0.06, 0.), (0.3, 0.075, 0.), (0.32, 0.06, 0.)];
            turned(&mut m.cloth, foot + X * 0.07, shaft, 10, dimmed(rgb(84, 62, 46), k.rng.range([0.7, 1.])))?;
            beam(&mut m.cloth, foot + Vec3::new(0.12, 0.045, 0.), foot + Vec3::new(-0.16, 0.035, 0.), 0.09, rgb(70, 52, 40))?;
        }
    }
    // The board the pegs are let into. It lies on the deepest of the wall.
    let back = board.iter().copied().fold(f32::MIN, f32::max);
    beam(&mut m.enamel, Vec3::new(back - 0.02, 2.15, -6.), Vec3::new(back - 0.02, 2.15, 6.), 0.2, rgb(120, 92, 64))?;
    let lamp = ground(&room, "the Conclave's lamp", Vec3::new(-4.6, 0., -4.4))?;
    m.lamps.push((lamp + Y * 2.4 + X * 0.6, rgb(150, 190, 255), 26., 15.));
    k.lay(m, vec![room.place()])
}

/// The sheet that keeps the dust off a throne, on its hook while somebody polishes.
fn dust_sheet(k: &mut Works) -> EngineResult<()> {
    let room = k.room("kings_room")?;
    let mut m = Casting::default();
    let hit = wall(&room, "the dust sheet", Vec3::new(1.5, 2.5, 3.), Z)?;
    let peg = hit - Z * 0.42;
    beam(&mut m.bronze, hit + Z * 0.2, peg, 0.06, iron())?;
    hangs(&mut m, peg, 2.2, 0.36, rgb(222, 214, 196))?;
    k.lay(m, vec![room.place()])
}

/// A bell, its mouth down at `at`, `up` its axis, `r` half across the mouth.
fn bell(m: &mut Mesh, at: Vec3, up: Vec3, r: f32, tint: Color) -> EngineResult<()> {
    let side = up.any_orthonormal_vector();
    let shape = [(0.05, 0.86), (0., 0.98), (0.04, 1.), (0.2, 0.86), (0.6, 0.66), (1.05, 0.57), (1.3, 0.5), (1.42, 0.3), (1.46, 0.02)].map(|(y, x)| (y * r, x * r, 0.));
    super::super::forms::lathe(m, at, [up, side], &shape, 28, |i| dimmed(tint, 0.88 + 0.12 * (i % 2) as f32))?;
    // Seen from under it, it is hollow.
    let inside = [(1.2, 0.05), (1.15, 0.42), (0.6, 0.56), (0.2, 0.76), (0.05, 0.86)].map(|(y, x)| (y * r, x * r, 0.));
    super::super::forms::lathe(m, at, [up, side], &inside, 28, |_| dimmed(tint, 0.35))?;
    for y in [0.24, 1.0] {
        hoop(m, at + up * y * r, side, up.cross(side), r * (0.86 - 0.27 * y), r * 0.045, dimmed(tint, 1.1))?;
    }
    hoop(m, at + up * r * 1.6, side, up, r * 0.17, r * 0.07, dimmed(tint, 0.8))
}

/// Four clay moulds as high as a smith along the wall, a finished bell on its gallows, and two
/// that rang false and were thrown aside.
fn moulds(k: &mut Works) -> EngineResult<()> {
    let room = k.room("mould_house")?;
    let mut m = Casting::default();
    let clay = rgb(150, 112, 84);
    for (x, r) in [(-7.6, 1.25), (-4.1, 1.05), (4.1, 1.05), (7.6, 1.25)] {
        let hit = wall(&room, "a bell mould", Vec3::new(x, 1.4, -6.), -Z)?;
        let foot = ground(&room, "a bell mould", Vec3::new(x, 0., hit.z + r + 0.55))?;
        let tall = r * 1.9;
        let jacket = [(-0.2, r * 1.1, 0.), (0.12, r * 1.1, 0.), (0.2, r, 0.02), (tall * 0.5, r * 0.86, 0.02), (tall * 0.86, r * 0.7, 0.02), (tall, r * 0.45, 0.)];
        turned(&mut m.stone, foot, jacket, 18, dimmed(clay, k.rng.range([0.75, 1.])))?;
        for y in [0.28, 0.56, 0.82] {
            hoop(&mut m.bronze, foot + Y * tall * y, X, Z, r * (1.06 - 0.36 * y), 0.075, iron())?;
        }
        // What was poured in last still glows in the gate.
        turned(&mut m.stone, foot + Y * tall, [(-0.02, r * 0.3, 0.), (0.2, r * 0.36, 0.), (0.2, r * 0.27, 0.), (0.08, r * 0.24, 0.)], 14, dimmed(clay, 0.7))?;
        turned(&mut m.light, foot + Y * tall, [(0.06, r * 0.25, 0.), (0.12, r * 0.24, 0.), (0.13, 0.01, 0.)], 14, rgb(255, 150, 60))?;
        m.lamps.push((foot + Y * (tall + 0.7), stages::lit(), 5., 7.));
        m.stops.push((foot + Y * tall * 0.5, Vec3::new(r * 0.9, tall * 0.5, r * 0.9)));
    }
    // The gallows and the bell in it.
    let foot = ground(&room, "the bell's gallows", Vec3::new(-9.4, 0., 0.2 + 8.))?;
    for s in BOTH {
        for z in [-0.7, 0.7] {
            beam(&mut m.enamel, foot + Vec3::new(s * 1.7, -0.2, z), foot + Vec3::new(s * 1.45, 3.1, 0.), 0.2, rgb(104, 78, 54))?;
        }
        m.stops.push((foot + Vec3::new(s * 1.6, 1.5, 0.), Vec3::new(0.25, 1.6, 0.8)));
    }
    beam(&mut m.enamel, foot + Vec3::new(-1.9, 3.15, 0.), foot + Vec3::new(1.9, 3.15, 0.), 0.28, rgb(112, 84, 58))?;
    bell(&mut m.bronze, foot + Y * 1.05, Y, 1.05, bell_bronze())?;
    m.chain(foot + Y * 3.05, foot + Y * 2.74, 0.1, iron())?;
    m.stops.push((foot + Y * 1.7, Vec3::new(0.75, 0.8, 0.75)));
    // Thrown aside on their sides, mouths to the room.
    for (x, z, turn, r) in [(9.6, 8.6, 205f32, 0.85), (11.2, 6.2, 250., 0.6)] {
        let foot = ground(&room, "a false bell", Vec3::new(x, 0., z))?;
        let (sin, cos) = turn.to_radians().sin_cos();
        let up = Vec3::new(-sin, 0.24, -cos).normalize();
        bell(&mut m.bronze, foot + Y * r * 0.84, up, r, dimmed(bell_bronze(), 0.62))?;
        m.stops.push((foot + Y * r * 0.8 + up * r * 0.7, Vec3::splat(r * 0.75)));
    }
    k.lay(m, vec![room.place()])
}

/// Links as large as a door, made for the first chain and never needed: they lean on the wall.
fn spare_links(k: &mut Works) -> EngineResult<()> {
    let room = k.room("quench_house")?;
    let mut feet: Vec<Foot> = k.feet_in(&room, 24, 0.5, 5.5);
    // Off the wall that somebody has dusted, and off the door.
    let hidden = Vec3::new(-12.5, 0., 2.);
    feet.sort_by(|a, b| flat::dist(b.at, hidden).total_cmp(&flat::dist(a.at, hidden)));
    let mut stands: Vec<Foot> = vec![];
    for f in feet {
        if stands.len() < 3 && stands.iter().all(|s| flat::dist(s.at, f.at) > 3.4) {
            stands.push(f);
        }
    }
    if stands.len() < 3 {
        return Err(bad("the quench house has no wall for its spare links"));
    }
    for foot in stands {
        let mut m = Casting::default();
        let half = k.rng.range([1.15, 1.4]);
        let run = Vec3::new(0., 1., -0.22).normalize();
        let mut one = Mesh::new();
        link(&mut one, Vec3::new(0., half * 0.95, 0.42), [run, X], half, 1.)?;
        one.paint_all(rgb(196, 150, 70));
        m.bronze.append_translated(&one, Vec3::ZERO)?;
        m.stops.push((Vec3::new(0., half, 0.4), Vec3::new(half * 0.55, half, 0.4)));
        k.lay(m, vec![foot.place(&room)])?;
    }
    Ok(())
}
