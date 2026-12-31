//! Saltwick Cut: a salt mine that is propped, floored and lit with what came
//! off wrecked ships. Three lights matter: the bait that hangs where nobody
//! lives, the lamps of the quay, and the stolen lighthouse lens.
use super::forms::dimmed;
use super::works::{decking, foot_along, roof_over, rope, Works};
use super::*;

fn oak() -> Color {
    rgb(158, 130, 100)
}
fn tarred() -> Color {
    rgb(70, 58, 50)
}
fn hemp() -> Color {
    rgb(196, 166, 118)
}
fn brass() -> Color {
    rgb(226, 176, 90)
}
/// The board of the ship whose hatch is the den's door.
const LOST: &str = "Prudence";

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    ribs(&mut k)?;
    name_board(&mut k)?;
    stage(&mut k)?;
    quay_lamps(&mut k)?;
    bunk_posts(&mut k)?;
    bait(&mut k)?;
    false_light(&mut k)?;
    Ok(k.art)
}

/// A ship's lantern: its flame at `c`, hung from `from`.
pub(super) fn lantern(m: &mut Casting, from: Vec3, c: Vec3, big: f32, [strength, reach]: [f32; 2]) -> EngineResult<()> {
    rope(&mut m.bronze, from, c + Y * 0.3 * big, 0., 0.016)?;
    let rings = [(0., 0.17 * big, 0.), (0.05, 0.17 * big, 0.), (0.16 * big, 0.06, 0.), (0.2 * big, 0., 0.)];
    turned(&mut m.bronze, c + Y * 0.14 * big, rings, 12, iron())?;
    turned(&mut m.bronze, c - Y * 0.24 * big, [(0., 0.12 * big, 0.), (0.02, 0.17 * big, 0.), (0.07, 0.17 * big, 0.), (0.075, 0., 0.)], 12, iron())?;
    for i in 0..4 {
        let a = TAU * i as f32 / 4.;
        let d = Vec3::new(a.cos(), 0., a.sin()) * 0.15 * big;
        beam(&mut m.bronze, c + d - Y * 0.18 * big, c + d + Y * 0.16 * big, 0.022, brass())?;
    }
    m.beds.push((c - Y * 0.13 * big, 0.055 * big));
    m.lamps.push((c, rgb(255, 196, 118), strength, reach));
    Ok(())
}

/// Frames of a hull, set up against the walls of the quay under the roof
/// that would come down without them.
fn ribs(k: &mut Works) -> EngineResult<()> {
    let room = k.room("quay")?;
    let mut m = Casting::default();
    for i in 0..5 {
        let z = room.size.z * (-0.72 + 0.36 * i as f32);
        let hit = |y: f32| room.wall(Vec3::new(2., y, z), X, 20.).map(|p| p - X * 0.2);
        let top = roof_over(&room, room.size.x - 3.2, z);
        let [Some(a), Some(b)] = [0.4, top * 0.62].map(hit) else { continue };
        // No timber stands in a way, and none hangs over the spy's window.
        if room.on_a_way(a, 3.4) || room.air(a + X * 1.2 + Y * 5.) > 0. {
            continue;
        }
        let thick = 0.2 * k.rng.range([0.9, 1.2]);
        let tint = dimmed(rgb(186, 156, 122), k.rng.range([0.8, 1.05]));
        let head = Vec3::new(b.x - 3.4, top - 0.15, z);
        let turn = Vec3::new(b.x - 0.7, top * 0.84, z);
        root(&mut m.enamel, [(a - Y * 0.7, thick * 1.2), (b, thick * 1.1), (turn, thick), (head, thick * 0.85)], 0.3, tint)?;
        m.stops.push((a.with_y(1.2), Vec3::new(0.24, 1.2, 0.24)));
        for j in 0..4 {
            hoop(&mut m.cloth, b - Y * (0.8 + 0.09 * j as f32), X, Z, thick + 0.1, 0.055, dimmed(hemp(), 0.75))?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// The name of the ship over the way to the den, in the first room one sees.
fn name_board(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_0")?;
    let mut m = Casting::default();
    let from = Vec3::new(-5., 6.55, 0.);
    let Some(wall) = room.wall(from, Z, 14.) else {
        return Err(bad("the Prudence's board needs the wall over the haul way"));
    };
    // Made facing +z, as lettering is, and turned round to face the room.
    add_turned_box(&mut m.enamel, Vec3::ZERO, [X, Y, Z], Vec3::new(1.9, 0.33, 0.07), rgb(64, 78, 92))?;
    for s in BOTH {
        let rim = Y * s * 0.33 + Z * 0.04;
        beam(&mut m.enamel, rim - X * 1.92, rim + X * 1.92, 0.07, dimmed(brass(), 0.8))?;
        // Its spikes go into the salt.
        beam(&mut m.bronze, X * s * 1.6 + Z * 0.12, X * s * 1.6 - Z * 0.5, 0.06, iron())?;
    }
    let name = Inscription::new(SignFont::Noble, 3.3, 0.36).raised(LOST, 0.025, brass())?;
    m.bronze.append_translated(&name, Z * 0.075)?;
    // A lantern on a spike beside the hatch: the den's door is meant to be seen.
    let hook = Vec3::new(1.9, -2.7, 0.55);
    beam(&mut m.bronze, hook.with_z(-0.5), hook, 0.05, iron())?;
    beam(&mut m.bronze, hook - Y * 0.5 - Z * 0.75, hook - Z * 0.15, 0.035, iron())?;
    lantern(&mut m, hook, hook - Y * 0.6, 1.1, [7., 9.])?;
    let mut at = room.place();
    at.position = at.to_matrix().transform_point3(wall - Z * 0.24);
    let yaw = at.yaw_degrees + 180.;
    k.lay(m, vec![at.with_yaw_deg(yaw)])
}

/// Deck planks from the quay's edge out over the water, on posts.
fn stage(k: &mut Works) -> EngineResult<()> {
    let room = k.room("quay")?;
    let basin = k.room("quay_basin")?;
    let c = room.place().to_matrix().inverse().transform_point3(basin.mid);
    let mut m = Casting::default();
    let z = 6.;
    let (from, to) = (Vec3::new(c.x + 9.4, 0.12, z), Vec3::new(c.x + 2.6, 0.12, z));
    decking(&mut m.enamel, from, to, 2.4, 0.04, oak(), &mut k.rng)?;
    for s in BOTH {
        beam(&mut m.enamel, from + Vec3::new(0., -0.16, s * 0.9), to + Vec3::new(0., -0.16, s * 0.9), 0.2, tarred())?;
        for x in [from.x - 2.1, to.x + 0.35] {
            let p = Vec3::new(x, 0., z + s * 1.42);
            turned(
                &mut m.enamel,
                p - Y * 4.6,
                [(0., 0.2, 0.), (4.6, 0.19, 0.015), (5.5, 0.17, 0.), (5.58, 0.2, 0.), (5.64, 0.1, 0.)],
                11,
                tarred(),
            )?;
            m.stops.push((p + Y * 0.45, Vec3::new(0.2, 0.55, 0.2)));
            for j in 0..3 {
                hoop(&mut m.cloth, p + Y * (0.4 + 0.085 * j as f32), X, Z, 0.235, 0.065, dimmed(hemp(), 0.9))?;
            }
        }
    }
    m.stops.push(((from + to) * 0.5 - Y * 0.06, Vec3::new((from.x - to.x) * 0.5, 0.12, 1.2)));
    // The guide rope: from the stage's last post into the dark, along the
    // flooded level where the first miners went.
    let post = Vec3::new(to.x + 0.35, 0.55, z + 1.42);
    let level = k.w.file().pools.first().map(|p| p.level - room.mid.y).ok_or_else(|| bad("the quay has no water"))?;
    let far = Vec3::new(c.x - 6.6, level - 0.1, z + 1.6);
    rope(&mut m.cloth, post, far, 0.45, 0.035)?;
    k.lay(m, vec![room.place()])
}

/// The quay's lamps: two hang from the roof over the floor, one on a bracket
/// where the stage begins.
fn quay_lamps(k: &mut Works) -> EngineResult<()> {
    let room = k.room("quay")?;
    let mut m = Casting::default();
    for (x, z, drop) in [(3.2, 2.2, 6.4), (-4.4, 7.4, 6.9)] {
        let top = Vec3::new(x, roof_over(&room, x, z) + 0.1, z);
        lantern(&mut m, top, top - Y * drop, 1.15, [9., 14.])?;
    }
    k.lay(m, vec![room.place()])
}

/// The spars their hammocks are slung between. The hammocks are dressing (`quay` in the
/// place's looks): two lengthwise by the back wall.
fn bunk_posts(k: &mut Works) -> EngineResult<()> {
    let room = k.room("quay")?;
    let mut m = Casting::default();
    for (x, z) in [(0.02, 0.88), (0.66, 0.88)] {
        let c = Vec3::new(room.size.x * x, 0., room.size.z * z);
        for s in BOTH {
            let foot = Vec3::new(c.x + s * 1.62, 0., c.z);
            let lean = X * s * 0.12;
            beam(&mut m.enamel, foot - Y * 0.4 + lean, foot + Y * 2.45 - lean, 0.15, oak())?;
            rope(&mut m.cloth, foot + Y * 2.05 - lean, Vec3::new(c.x + s * 1.1, 1.8, c.z), 0.03, 0.028)?;
            for j in 0..3 {
                hoop(&mut m.cloth, foot + Y * (2.0 + 0.055 * j as f32) - lean, X, Z, 0.115, 0.045, dimmed(hemp(), 0.85))?;
            }
            m.stops.push((foot + Y * 1.1, Vec3::new(0.14, 1.2, 0.14)));
        }
    }
    k.lay(m, vec![room.place()])
}

/// The light that is hung out for visitors: a big lantern on a boat hook over
/// a chest, in a hall where nobody lives.
fn bait(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_1")?;
    let mut m = Casting::default();
    // The hook leans out of a cairn of salt blocks.
    let foot = Vec3::new(2.2, -0.2, 1.1);
    let head = Vec3::new(1.55, 3.05, 0.35);
    beam(&mut m.enamel, foot, head, 0.09, oak())?;
    let tip = head + Vec3::new(-0.42, 0.02, -0.42);
    beam(&mut m.bronze, head - Y * 0.12, tip, 0.045, iron())?;
    for i in 0..7 {
        let a = TAU * i as f32 / 7.;
        let r = 0.42 + 0.07 * (i % 3) as f32;
        let h = Vec3::new(0.2, 0.17 + 0.05 * (i % 2) as f32, 0.17);
        let p = foot.with_y(h.y - 0.04) + Vec3::new(a.sin(), 0., a.cos()) * r;
        hewn::block(&mut m.stone, p, hewn::axes(a.to_degrees()), h, rgb(236, 206, 196), hewn::SPLIT, &mut k.rng)?;
    }
    m.stops.push((foot.with_y(0.4), Vec3::new(0.55, 0.45, 0.55)));
    lantern(&mut m, tip, tip - Y * 0.75, 1.5, [22., 17.])?;
    k.lay(m, vec![room.place()])
}

/// The heart of the place: the lens out of a lighthouse on three spars, a
/// lamp behind it, looking up at the crack in the rock.
fn false_light(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut m = Casting::default();
    // Where the lens stands: against the far wall of the side bay.
    let Some(foot) = foot_along(&room, Vec3::new(13., 1.2, 1.), X, 1.9) else {
        return Err(bad("the false light needs the wall of its bay"));
    };
    let place = foot.place(&room);
    let hub = Y * 2.35;
    for (x, z) in [(-1.05, 0.55), (1.05, 0.55), (0., -1.05)] {
        let toe = Vec3::new(x, -0.25, z);
        beam(&mut m.enamel, toe, hub + (hub - toe) * 0.16 - Y * 0.55, 0.15, oak())?;
        m.stops.push((toe.with_y(0.8) * Vec3::new(0.8, 1., 0.8), Vec3::new(0.16, 0.9, 0.16)));
    }
    for j in 0..4 {
        hoop(&mut m.cloth, hub - Y * (0.5 + 0.07 * j as f32), X, Z, 0.24, 0.05, dimmed(hemp(), 0.85))?;
    }
    // It looks up and out: a disc of rings, each a little farther forward.
    let look = Vec3::new(0., 0.36, 1.).normalize();
    let up = look.cross(X);
    let c = hub + Y * 0.5 + look * 0.28;
    for (i, r) in [0.92f32, 0.76, 0.6, 0.44, 0.28].into_iter().enumerate() {
        hoop(&mut m.lens, c + look * (0.05 * i as f32), X, up, r, 0.085, rgb(196, 232, 226))?;
    }
    hoop(&mut m.bronze, c - look * 0.02, X, up, 1.04, 0.13, brass())?;
    for i in 0..3 {
        let a = PI * i as f32 / 3.;
        let d = (X * a.cos() + up * a.sin()) * 1.02;
        beam(&mut m.bronze, c - d - look * 0.07, c + d - look * 0.07, 0.045, brass())?;
    }
    boss(&mut m.light, c + look * 0.14, 0.17, rgb(255, 226, 170))?;
    // The can the lamp drinks from.
    let can = c - look * 0.5 - Y * 0.35;
    turned(&mut m.bronze, can - Y * 0.24, [(0., 0.2, 0.), (0.36, 0.2, 0.), (0.44, 0.07, 0.), (0.6, 0.06, 0.), (0.61, 0., 0.)], 14, dimmed(brass(), 0.8))?;
    m.beds.push((can + Y * 0.42, 0.07));
    m.lamps.push((c + look * 0.7, rgb(255, 224, 168), 30., 19.));
    k.lay(m, vec![place])
}
