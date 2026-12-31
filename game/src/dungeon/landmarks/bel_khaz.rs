//! The Sunken Forge of Bel-Khaz: what its smiths kept behind the walls. The
//! drum the dead still wind, the twelve lamps, the water they washed their
//! hands in, a chair for a customer nobody ever saw, and beside all that a
//! goblin's share and a desk for the names of the dead. (The furnaces and the
//! anvil are forms of their own.)
use super::croc::hoard;
use super::forms::{dimmed, lathe};
use super::hewn::{axes, block, SPLIT};
use super::low_shift::{coil, hung, lamp};
use super::works::{cord, drift, roof_over, Works};
use super::*;
use crate::dungeon::tide::Wheel;
use crate::dungeon::weather;
use solvane_areas::noise::Rng;

/// The dead go round once in so many seconds.
const TURN_S: f32 = 11.;
/// The drum's axle over the floor: a dwarf's shoulder.
const AXLE_M: f32 = 1.55;

fn oak() -> Color {
    rgb(142, 108, 76)
}

fn brass() -> Color {
    rgb(214, 150, 72)
}

fn basalt() -> Color {
    rgb(150, 142, 138)
}

fn gas() -> Color {
    rgb(136, 199, 255)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    winders(&mut k)?;
    twelve_lamps(&mut k)?;
    skim(&mut k)?;
    cooling(&mut k)?;
    customer(&mut k)?;
    names(&mut k)?;
    Ok(k.art)
}

/// A dwarf's bench: two slabs of stone and three planks, its top 0.8 m over `at`.
pub(super) fn bench(m: &mut Casting, at: Vec3, along: Vec3, half: [f32; 2], rng: &mut Rng) -> EngineResult<()> {
    let deep = along.cross(Y);
    for s in BOTH {
        block(&mut m.stone, at + along * s * half[0] * 0.72 + Y * 0.34, [along, Y, along.cross(Y)], Vec3::new(0.13, 0.42, half[1] * 0.86), basalt(), SPLIT, rng)?;
    }
    for i in 0..3 {
        let c = at + Y * 0.77 + deep * (i as f32 - 1.) * half[1] * 0.67;
        add_turned_box(&mut m.enamel, c, [along, Y, along.cross(Y)], Vec3::new(half[0], 0.032, half[1] * 0.32), dimmed(oak(), rng.range([0.8, 1.05])))?;
    }
    m.stops.push((at + Y * 0.4, Vec3::new(half[0].max(half[1]) * 0.8, 0.4, half[0].max(half[1]) * 0.8)));
    Ok(())
}

/// The hoist's drum, on trestles a dwarf could reach over, and the two cranks.
fn winders(k: &mut Works) -> EngineResult<()> {
    let room = k.room("winders_room")?;
    let hub = room.floor(Vec3::new(3.4, 0., 4.7)).ok_or_else(|| bad("the winders have no floor"))? + Y * AXLE_M;
    let mut drum = Mesh::new();
    let round = [(-1.5, 1.12, 0.), (-1.42, 1.18, 0.), (-1.3, 1.18, 0.), (-1.26, 0.78, 0.), (1.26, 0.78, 0.), (1.3, 1.18, 0.), (1.42, 1.18, 0.), (1.5, 1.12, 0.)];
    lathe(&mut drum, Vec3::ZERO, [X, Y], &round, 28, |i| dimmed(brass(), if i % 7 == 0 { 0.55 } else { 0.8 }))?;
    for s in BOTH {
        turned_cap(&mut drum, X * s * 1.5, X * s)?;
        // Six spokes to a flange, so that one sees it turn.
        for i in 0..6 {
            let a = TAU * i as f32 / 6.;
            let out = Vec3::new(0., a.cos(), a.sin());
            add_turned_box(&mut drum, X * s * 1.53 + out * 0.62, [out, X, out.cross(X)], Vec3::new(0.46, 0.05, 0.07), dimmed(iron(), 1.5))?;
        }
    }
    // The rope of wire, laid on in eleven turns.
    for i in 0..11 {
        hoop(&mut drum, X * (i as f32 - 5.) * 0.22, Y, Z, 0.84, 0.13, dimmed(rgb(122, 118, 116), 0.86 + 0.14 * (i % 2) as f32))?;
    }
    beam(&mut drum, -X * 2.35, X * 2.35, 0.16, iron())?;
    for (s, way) in [(-1., Y), (1., -Y)] {
        let end = X * s * 2.3;
        beam(&mut drum, end - way * 0.12, end + way * 0.62, 0.1, iron())?;
        beam(&mut drum, end + way * 0.56, end + way * 0.56 + X * s * 0.62, 0.08, dimmed(oak(), 1.1))?;
    }
    weather::metal().apply_scaled(&mut drum, 1.6)?;
    let mut at = room.place();
    at.position = at.to_matrix().transform_point3(hub);
    k.art.rotors.push(Wheel::rolling(drum.prepare(), at, TURN_S));

    let mut m = Casting::default();
    for s in BOTH {
        let top = hub + X * s * 1.92;
        for t in BOTH {
            beam(&mut m.enamel, top - Y * (AXLE_M + 0.05) + Z * t * 0.8, top + Y * 0.16 + Z * t * 0.05, 0.2, oak())?;
        }
        beam(&mut m.enamel, top - Y * 1.05 - Z * 0.56, top - Y * 1.05 + Z * 0.56, 0.14, dimmed(oak(), 0.8))?;
        hoop(&mut m.bronze, top, Y, Z, 0.15, 0.08, brass())?;
        m.stops.push((top - Y * AXLE_M * 0.5, Vec3::new(0.15, AXLE_M * 0.5, 0.7)));
    }
    beam(&mut m.enamel, hub - X * 2.1 + Y * 1.5, hub + X * 2.1 + Y * 1.5, 0.2, dimmed(oak(), 0.9))?;
    for s in BOTH {
        beam(&mut m.enamel, hub + X * s * 1.92 + Y * 0.12, hub + X * s * 1.92 + Y * 1.42, 0.17, oak())?;
    }
    // The wire goes up through the roof, to where the hoist hangs.
    let roof = roof_over(&room, hub.x, hub.z + 0.84);
    cord(&mut m.cloth, hub + Z * 0.86, Vec3::new(hub.x + 0.3, roof + 0.4, hub.z + 0.86), [0., 0.055], rgb(92, 88, 88))?;
    // Ash trodden into two rings, one for each of them.
    for s in BOTH {
        let mid = hub + X * s * 2.75 - Z * 0.9 - Y * AXLE_M;
        drift(&mut m.cloth, mid - Y * 0.03, [0.7, 0.85], 0.07, 71, [rgb(158, 148, 140), rgb(104, 96, 92)])?;
    }
    if let Some(foot) = room.floor(Vec3::new(-5.6, 0., 4.8)) {
        coil(&mut m, foot, 0.7, 5)?;
        coil(&mut m, foot + X * 1.7 - Z * 0.4, 0.5, 3)?;
    }
    let hook = hub.with_y(roof_over(&room, hub.x - 1.4, hub.z - 1.9) + 0.1) - X * 1.4 - Z * 1.9;
    hung(&mut m, hook, (hook.y - 3.4).max(0.2), (12., 11.))?;
    k.lay(m, vec![room.place()])
}

/// The end of a drum, `p` its middle, seen from `out`.
fn turned_cap(m: &mut Mesh, p: Vec3, out: Vec3) -> EngineResult<()> {
    lathe(m, p, [out, Y], &[(0., 1.12, 0.), (0.02, 0.4, 0.), (0.09, 0.2, 0.), (0.1, 0.01, 0.)], 28, |_| dimmed(brass(), 0.5))
}

/// Eleven lamps for a nursery, lit; the hook of the twelfth is empty.
fn twelve_lamps(k: &mut Works) -> EngineResult<()> {
    let room = k.room("lamp_room")?;
    let mut m = Casting::default();
    let mid = room.floor(Vec3::new(0.4, 0., 5.)).ok_or_else(|| bad("the lamps have no floor"))?;
    let rail = mid + Y * 1.95;
    for s in BOTH {
        beam(&mut m.enamel, mid + X * s * 2.95 - Y * 0.1, rail + X * s * 2.95 + Y * 0.2, 0.17, oak())?;
        m.stops.push((mid + X * s * 2.95 + Y, Vec3::new(0.12, 1., 0.12)));
    }
    beam(&mut m.enamel, rail - X * 3.1, rail + X * 3.1, 0.13, dimmed(oak(), 0.9))?;
    for i in 0..12 {
        let hook = rail + X * (i as f32 - 5.5) * 0.47 - Y * 0.06;
        // Not all on one height: each was hung by who made it.
        let drop = 0.16 + 0.05 * ((i * 5) % 4) as f32;
        beam(&mut m.bronze, hook, hook - Y * drop, 0.022, iron())?;
        if i != 8 {
            lamp(&mut m, hook - Y * (drop + 0.385), true)?;
        }
    }
    for x in [-1.7, 1.5] {
        m.lamps.push((rail + X * x - Y * 0.5 - Z * 0.5, rgb(255, 206, 140), 11., 10.));
    }
    // Where they were made: the book of them, and one more that has no light yet.
    let at = room.floor(Vec3::new(4.9, 0., -0.6)).ok_or_else(|| bad("the bench has no floor"))?;
    bench(&mut m, at, Z, [1.3, 0.42], &mut k.rng)?;
    lamp(&mut m, at + Y * 0.8 + Z * 0.7, false)?;
    for (i, z) in [-0.75, -0.2, 0.2].into_iter().enumerate() {
        turned(&mut m.bronze, at + Y * 0.8 + Z * z - X * 0.08 * i as f32, [(0., 0.085, 0.), (0.06, 0.1, 0.), (0.07, 0.07, 0.), (0.03, 0.05, 0.)], 12, dimmed(brass(), 0.8 + 0.1 * i as f32))?;
    }
    k.lay(m, vec![room.place()])
}

/// One in twenty of everything: what the foreman keeps where the crew does
/// not count.
fn skim(k: &mut Works) -> EngineResult<()> {
    let room = k.room("skim")?;
    let mut m = Casting::default();
    let heaps = [
        (-3.4, 1.7, [1.5, 1.2], 0.85, [rgb(255, 176, 96), rgb(190, 110, 62)]),
        (-2.9, -2.4, [1.1, 1.], 0.55, [rgb(226, 230, 232), rgb(150, 154, 160)]),
        (0.2, 3.9, [0.8, 0.7], 0.36, [rgb(255, 214, 110), rgb(196, 142, 60)]),
    ];
    for (x, z, half, high, tints) in heaps {
        let p = Vec3::new(x, 0., z);
        if room.on_a_way(p, 1.6) {
            continue;
        }
        if let Some(at) = room.floor(p) {
            hoard(&mut m, at, half, high, tints, &mut k.rng)?;
        }
    }
    let hook = Vec3::new(-2.2, 0., 0.2);
    let roof = roof_over(&room, hook.x, hook.z);
    hung(&mut m, hook.with_y(roof + 0.1), (roof - 2.5).max(0.1), (11., 10.))?;
    k.lay(m, vec![room.place()])
}

/// Meltwater in a round basin with a rim of stone, and what the last shift
/// put down on it: tools, blades, and their gloves in pairs.
fn cooling(k: &mut Works) -> EngineResult<()> {
    let room = k.room("cooling_pool")?;
    let mut m = Casting::default();
    let mid = Vec3::new(-4., 0., 5.);
    const STONES: usize = 13;
    for i in 0..STONES {
        let a = TAU * i as f32 / STONES as f32;
        let out = Vec3::new(a.sin(), 0., a.cos());
        // One steps down to the water from the room.
        if out.dot(Vec3::new(0.62, 0., -0.78)) > 0.8 {
            continue;
        }
        let c = mid + out * 3.75 + Y * 0.16;
        let along = out.cross(Y);
        if room.air(c + Y) <= 0.2 {
            continue;
        }
        block(&mut m.stone, c, [along, Y, along.cross(Y)], Vec3::new(0.8, 0.3, 0.38), basalt(), SPLIT, &mut k.rng)?;
        m.stops.push((c, Vec3::new(0.55, 0.3, 0.55)));
        let top = c + Y * 0.32;
        match i % 3 {
            0 => {
                for s in BOTH {
                    drift(&mut m.cloth, top + along * s * 0.15 - Y * 0.02, [0.1, 0.13], 0.07, i as u64, [rgb(150, 104, 66), rgb(104, 70, 46)])?;
                }
            }
            1 => {
                // A blade nobody came back to grind.
                add_turned_box(&mut m.bronze, top + Y * 0.02 + along * 0.1, [along, Y, along.cross(Y)], Vec3::new(0.42, 0.012, 0.045), rgb(176, 184, 196))?;
                add_turned_box(&mut m.bronze, top + Y * 0.025 - along * 0.4, [along, Y, along.cross(Y)], Vec3::new(0.09, 0.016, 0.02), dimmed(iron(), 1.4))?;
            }
            _ => {}
        }
    }
    m.lamps.push((mid + Y * 1.4, rgb(132, 206, 236), 10., 12.));
    k.lay(m, vec![room.place()])
}

/// The seat of the one who paid for the Loom-Key: too tall for any dwarf, and
/// never used. The open hand stands behind it.
fn customer(k: &mut Works) -> EngineResult<()> {
    let room = k.room("customers_room")?;
    let mut m = Casting::default();
    let at = room.floor(Vec3::new(3.9, 0., 0.)).ok_or_else(|| bad("the customer has no floor"))?;
    let mut put = |c: Vec3, half: Vec3, shade: f32| block(&mut m.stone, at + c, axes(0.), half, dimmed(basalt(), shade), SPLIT, &mut k.rng);
    put(Vec3::new(0., 0.12, 0.), Vec3::new(1.15, 0.2, 1.3), 0.8)?;
    put(Vec3::new(0.12, 0.62, 0.), Vec3::new(0.58, 0.36, 0.62), 1.)?;
    put(Vec3::new(0.68, 1.75, 0.), Vec3::new(0.16, 1.5, 0.66), 0.95)?;
    for s in BOTH {
        put(Vec3::new(0.1, 1.12, s * 0.74), Vec3::new(0.6, 0.12, 0.14), 1.1)?;
        put(Vec3::new(0.1, 0.6, s * 0.74), Vec3::new(0.52, 0.42, 0.1), 0.9)?;
    }
    m.stops.push((at + Y * 0.6, Vec3::new(0.7, 0.6, 0.85)));
    m.stops.push((at + X * 0.68 + Y * 1.75, Vec3::new(0.18, 1.5, 0.66)));
    open_hand(&mut m.lens, at + Vec3::new(0.68, 3.2, 0.))?;
    // A carpet, for the feet of somebody who has never stood on it.
    for (half, up, tint) in [([1.75, 1.35], 0.012, rgb(96, 34, 34)), ([1.55, 1.15], 0.02, rgb(150, 112, 74)), ([1.45, 1.05], 0.028, rgb(112, 40, 38))] {
        add_turned_box(&mut m.cloth, at + Vec3::new(-1.35, up, -0.55), axes(0.), Vec3::new(half[0], up, half[1]), tint)?;
    }
    // Two cups on a low table. One is a dwarf's, and empty.
    let side = room.floor(Vec3::new(2.7, 0., -2.4)).ok_or_else(|| bad("the cups have no floor"))?;
    bench(&mut m, side, X, [0.62, 0.36], &mut k.rng)?;
    for (x, tint) in [(-0.3, brass()), (0.3, rgb(206, 214, 226))] {
        turned(&mut m.lens, side + Y * 0.8 + X * x, [(0., 0.07, 0.), (0.02, 0.03, 0.), (0.1, 0.03, 0.), (0.13, 0.07, 0.), (0.22, 0.085, 0.), (0.21, 0.07, 0.), (0.14, 0.03, 0.)], 16, tint)?;
    }
    turned(&mut m.stone, room.floor(Vec3::new(1.2, 0., -2.4)).unwrap_or(side), [(0., 0.24, 0.), (0.08, 0.26, 0.), (0.36, 0.2, 0.), (0.42, 0.27, 0.), (0.46, 0.24, 0.)], 12, basalt())?;
    lamp(&mut m, side + Y * 0.8 + Z * 0.18, true)?;
    m.lamps.push((side + Vec3::new(-0.3, 1.5, 0.7), rgb(255, 206, 148), 8., 8.));
    m.lamps.push((at + Vec3::new(-0.7, 2.9, 0.), gas(), 7., 7.));
    k.lay(m, vec![room.place()])
}

/// An open hand of brass on top of the chair's back, its palm to -x.
fn open_hand(m: &mut Mesh, wrist: Vec3) -> EngineResult<()> {
    let mut lay = |a: [f32; 2], b: [f32; 2], wide: f32| {
        let at = |p: [f32; 2]| wrist + Vec3::new(0., p[1], p[0]);
        beam(m, at(a), at(b), wide, brass())
    };
    lay([0., 0.], [0., 0.3], 0.13)?;
    for s in BOTH {
        lay([s * 0.09, 0.03], [s * 0.1, 0.3], 0.11)?;
    }
    for (z, high) in [(-0.135, 0.52), (-0.045, 0.6), (0.045, 0.58), (0.135, 0.47)] {
        lay([z * 0.9, 0.28], [z * 1.5, high], 0.066)?;
    }
    lay([0.13, 0.08], [0.3, 0.27], 0.07)
}

/// The desk of the one who writes down the names of the dead: slates, a
/// lamp, and a stone with more names on it than room.
fn names(k: &mut Works) -> EngineResult<()> {
    let room = k.room("refuge")?;
    let home = room.place().to_matrix().inverse();
    let here = |x: f32, z: f32| {
        let p = home.transform_point3(Vec3::new(x, 104., z));
        room.floor(p.with_y(0.)).ok_or_else(|| bad("the names have no floor"))
    };
    let along = home.transform_vector3(Z);
    let deep = along.cross(Y);
    let mut m = Casting::default();
    let at = here(9736.6, -51.6)?;
    bench(&mut m, at, along, [1.05, 0.38], &mut k.rng)?;
    let top = at + Y * 0.8;
    for i in 0..6 {
        let turn = 0.12 * (i as f32 * 1.9).sin();
        let side = (along + deep * turn).normalize();
        add_turned_box(&mut m.stone, top + along * 0.55 + Y * (0.018 + 0.034 * i as f32), [side, Y, side.cross(Y)], Vec3::new(0.2, 0.015, 0.14), dimmed(rgb(118, 124, 136), 0.85 + 0.05 * i as f32))?;
    }
    add_turned_box(&mut m.cloth, top - along * 0.05 + Y * 0.012, [along, Y, along.cross(Y)], Vec3::new(0.24, 0.01, 0.17), rgb(226, 212, 178))?;
    lamp(&mut m, top - along * 0.72, true)?;
    m.lamps.push((top + Y * 0.8 - along * 0.4, rgb(255, 204, 140), 7., 7.));
    k.lay(m, vec![room.place()])
}
