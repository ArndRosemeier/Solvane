//! The four rooms behind the walls of the Cinderwick Under-Vaults (docs/dungeons/cinderwick.md):
//! the stolen lamp oil, the lights that called ships onto the reef, the horn that listens to the
//! deep, and the dry room that was sold twice. In front of the walls: what the corsairs work with,
//! herring racks, winches and their lanterns. Beds, crates and chairs are props in the looks file.
use super::cooper_den::{lantern, oak, old_iron, spot, tun};
use super::forms::{dimmed, hoop, lathe, root};
use super::room::Room;
use super::works::{roof_over, rope, Foot, Works};
use super::wreckers;
use super::*;

pub(super) const ID: &str = "cinderwick_under_vaults";

fn brass() -> Color {
    rgb(214, 164, 84)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    lamp_oil(&mut k)?;
    reef_lights(&mut k)?;
    horn(&mut k)?;
    dry_supper(&mut k)?;
    corsair_lamps(&mut k)?;
    herrings(&mut k)?;
    for (id, r) in [("winch", 0.62), ("drum", 0.85)] {
        windlass(&mut k, id, r)?;
    }
    Ok(k.art)
}

/// The floor under a spot, wherever the voxels drew it.
fn ground(room: &Room, what: &str, p: Vec3) -> EngineResult<Vec3> {
    let found = [0., 0.4, -0.4].into_iter().find_map(|y| room.floor(p.with_y(y)));
    found.ok_or_else(|| bad(format!("{what} has no floor at {p}")))
}

/// Six weeks of the harbour lights' oil in casks along both walls, tapped and tallied.
fn lamp_oil(k: &mut Works) -> EngineResult<()> {
    let room = k.room("lamp_room")?;
    let mut m = Casting::default();
    for (x, side, r) in [(-1., -1., 0.8), (1.6, -1., 0.86), (-0.4, 1., 0.84), (2.4, 1., 0.78)] {
        let Some(wall) = room.wall(Vec3::new(x, 1.2, 0.), Z * side, 8.) else {
            return Err(bad("the lamp oil has no wall behind it"));
        };
        let p = ground(&room, "a cask of oil", Vec3::new(x, 0., wall.z - side * 1.15))?;
        tun(k, &mut m, p, Z * -side, [r, 1.5], side < 0. && x > 0.)?;
    }
    let foot = ground(&room, "the lamp", Vec3::new(0.6, 0., 0.))?;
    lantern(&mut m, &room, foot, 2.7)?;
    m.lamps.push((foot + Y * 2.5, warm(), 9., 13.));
    k.lay(m, vec![room.place()])
}

/// A ship's lantern as big as a barrel, hung from `from`, its flame at `c`.
fn reef_lantern(m: &mut Casting, from: Vec3, c: Vec3) -> EngineResult<()> {
    m.chain(from, c + Y * 0.62, 0.07, old_iron())?;
    turned(&mut m.bronze, c, [(-0.42, 0.2, 0.), (-0.4, 0.33, 0.), (-0.3, 0.34, 0.), (-0.27, 0.27, 0.)], 16, brass())?;
    turned(&mut m.bronze, c, [(0.27, 0.32, 0.), (0.33, 0.34, 0.), (0.5, 0.15, 0.), (0.56, 0.1, 0.), (0.64, 0.06, 0.)], 16, brass())?;
    for i in 0..6 {
        let a = TAU * i as f32 / 6.;
        let d = Vec3::new(a.cos(), 0., a.sin()) * 0.29;
        beam(&mut m.bronze, c + d - Y * 0.32, c + d + Y * 0.3, 0.035, dimmed(brass(), 0.8))?;
    }
    hoop(&mut m.bronze, c, X, Z, 0.3, 0.03, dimmed(brass(), 0.8))?;
    turned(&mut m.light, c, [(-0.24, 0.05, 0.), (-0.08, 0.1, 0.), (0.06, 0.07, 0.), (0.2, 0.005, 0.)], 8, warm())?;
    Ok(())
}

/// Three of them in a row on a boom, as they were hung over the reef: red ones would warn,
/// so these are white. The pilot's coat hangs on the post.
fn reef_lights(k: &mut Works) -> EngineResult<()> {
    let room = k.room("false_light")?;
    let mut m = Casting::default();
    let x = -3.9;
    let post = |z: f32| ground(&room, "the boom", Vec3::new(x, 0., z));
    let [a, b] = [post(-3.)?, post(3.)?];
    for p in [a, b] {
        beam(&mut m.enamel, p - Y * 0.3, p + Y * 3.25, 0.24, dimmed(oak(), 0.8))?;
        for s in BOTH {
            beam(&mut m.enamel, p + X * s * 0.95 - Y * 0.1, p + X * s * 0.1 + Y * 1.5, 0.14, dimmed(oak(), 0.66))?;
        }
        m.stops.push((p + Y * 1.5, Vec3::new(0.22, 1.6, 0.22)));
        m.stops.push((p + Y * 0.45, Vec3::new(0.85, 0.5, 0.18)));
    }
    let y = Y * 3.05;
    beam(&mut m.enamel, a + y - Z * 0.5, b + y + Z * 0.5, 0.2, oak())?;
    for t in [0.2, 0.5, 0.8] {
        let from = (a + y).lerp(b + y, t) - Y * 0.08;
        let c = from - Y * 1.05;
        reef_lantern(&mut m, from, c)?;
        // A single lamp for all three casts their light: the outer ones only fill.
        m.lamps.push((c + X * 0.5, warm(), if t == 0.5 { 16. } else { 5. }, 12.));
    }
    let coat = b + Vec3::new(0.3, 0.78, 0.);
    beam(&mut m.bronze, b + Y * 1.98, coat + Y * 1.2, 0.04, old_iron())?;
    let folds = [(0., 0.27, 0.05), (0.35, 0.24, 0.05), (0.75, 0.19, 0.03), (1., 0.2, 0.02), (1.1, 0.12, 0.), (1.16, 0.08, 0.)];
    turned(&mut m.cloth, coat, folds, 22, rgb(52, 62, 84))?;
    for i in 0..5 {
        jewel(&mut m.bronze, coat + Vec3::new(0.205, 0.45 + 0.12 * i as f32, 0.05), 0.022, brass())?;
    }
    k.lay(m, vec![room.place()])
}

/// A bronze horn that comes up out of the floor and bends to the ear of whoever sits there.
fn horn(k: &mut Works) -> EngineResult<()> {
    let room = k.room("listening")?;
    let mut m = Casting::default();
    let foot = ground(&room, "the horn", Vec3::new(3.6, 0., 0.))?;
    let tint = rgb(176, 128, 72);
    turned(&mut m.bronze, foot, [(-0.1, 0.85, 0.), (0.08, 0.85, 0.), (0.14, 0.72, 0.), (0.2, 0.5, 0.), (0.5, 0.34, 0.)], 24, dimmed(tint, 0.7))?;
    for i in 0..10 {
        let a = TAU * i as f32 / 10.;
        jewel(&mut m.bronze, foot + Vec3::new(a.cos() * 0.74, 0.11, a.sin() * 0.74), 0.05, old_iron())?;
    }
    let neck = foot + Vec3::new(-0.75, 1.98, 0.);
    let bend = [(foot + Y * 0.3, 0.27), (foot + Y * 1.3, 0.21), (foot + Vec3::new(-0.12, 1.85, 0.), 0.18), (neck, 0.16)];
    root(&mut m.bronze, bend, 0.05, tint)?;
    for y in [0.7, 1.1, 1.5] {
        hoop(&mut m.bronze, foot + Y * y, X, Z, 0.27 - 0.04 * y, 0.06, dimmed(brass(), 0.85))?;
    }
    // The bell opens towards the chair, a little down.
    let out = Vec3::new(-1., -0.3, 0.).normalize();
    let bell = [(-0.1, 0.15, 0.), (0.12, 0.17, 0.), (0.32, 0.24, 0.), (0.46, 0.36, 0.), (0.54, 0.52, 0.), (0.55, 0.49, 0.), (0.45, 0.32, 0.), (0.3, 0.2, 0.), (0.1, 0.12, 0.)];
    lathe(&mut m.bronze, neck, [out, Z], &bell, 28, |i| dimmed(tint, 0.9 + 0.1 * (i % 2) as f32))?;
    m.stops.push((foot + Y * 1., Vec3::new(0.6, 1.1, 0.6)));
    tally(&mut m, &room)?;
    let lamp = ground(&room, "the listener's lamp", Vec3::new(1.4, 0., 1.8))?;
    lantern(&mut m, &room, lamp, 2.7)?;
    m.lamps.push((lamp + Y * 2.5, warm(), 14., 13.));
    k.lay(m, vec![room.place()])
}

/// What the listener counted, in fives across the wall behind the chair. The last row stops in the middle.
fn tally(m: &mut Casting, room: &Room) -> EngineResult<()> {
    let chalk = rgb(214, 208, 192);
    for row in 0..4 {
        for i in 0..if row == 3 { 13 } else { 25 } {
            let from = Vec3::new(-1.6 + 0.13 * i as f32 + 0.1 * (i / 5) as f32, 2.1 - 0.36 * row as f32, 0.);
            let Some(hit) = room.wall(from, Z, 9.) else {
                return Err(bad("the listener's tally has no wall"));
            };
            let p = hit - Z * 0.02;
            let lean = if i % 5 == 4 { X * -0.42 } else { X * 0.02 };
            beam(&mut m.cloth, p, p + lean + Y * 0.22, 0.03, chalk)?;
        }
    }
    Ok(())
}

/// The table in the dry room, laid for eight who paid for it. Nobody ever came.
fn dry_supper(k: &mut Works) -> EngineResult<()> {
    let room = k.room("dry_room")?;
    let mut m = Casting::default();
    let at = ground(&room, "the governor's table", Vec3::new(0., 0., 1.4))?;
    const TOP: f32 = 0.84;
    for i in 0..5 {
        let x = -0.52 + 0.26 * i as f32;
        let tint = dimmed(oak(), k.rng.range([0.7, 0.95]));
        add_turned_box(&mut m.enamel, at + Vec3::new(x, TOP - 0.035, 0.), [X, Y, Z], Vec3::new(0.126, 0.035, 1.9), tint)?;
    }
    for z in [-1.45, 1.45] {
        for s in BOTH {
            beam(&mut m.enamel, at + Vec3::new(s * 0.55, -0.08, z), at + Vec3::new(s * 0.3, TOP - 0.07, z), 0.12, dimmed(oak(), 0.6))?;
        }
        beam(&mut m.enamel, at + Vec3::new(-0.6, TOP - 0.12, z), at + Vec3::new(0.6, TOP - 0.12, z), 0.1, dimmed(oak(), 0.6))?;
    }
    m.stops.push((at + Y * TOP * 0.5, Vec3::new(0.65, TOP * 0.5, 1.9)));
    let pewter = rgb(150, 148, 142);
    for i in 0..8 {
        let s = if i % 2 == 0 { -1. } else { 1. };
        let p = at + Vec3::new(s * 0.4, TOP, -1.35 + 0.9 * (i / 2) as f32);
        let tint = dimmed(pewter, k.rng.range([0.7, 1.]));
        turned(&mut m.bronze, p, [(-0.01, 0.08, 0.), (0.004, 0.09, 0.), (0.022, 0.15, 0.), (0.026, 0.145, 0.), (0.012, 0.09, 0.), (0.011, 0.005, 0.)], 14, tint)?;
        // The cups stand upside down, as they do before a feast.
        let cup = p + Vec3::new(-s * 0.13, 0., 0.24);
        turned(&mut m.bronze, cup, [(-0.01, 0.045, 0.), (0.08, 0.034, 0.), (0.1, 0.02, 0.), (0.11, 0.036, 0.), (0.12, 0.036, 0.)], 10, dimmed(tint, 0.9))?;
    }
    let lamp = spot(&room, room.mid.x, room.mid.z + 1.4);
    lantern(&mut m, &room, lamp, 2.6)?;
    for z in [-0.75, 0.6] {
        candle(&mut m, at + Vec3::new(0.02, TOP, z))?;
    }
    k.lay(m, vec![room.place()])
}

/// A candle on a brass stick, burning.
fn candle(m: &mut Casting, p: Vec3) -> EngineResult<()> {
    turned(&mut m.bronze, p, [(-0.01, 0.09, 0.), (0.015, 0.085, 0.), (0.03, 0.025, 0.), (0.17, 0.02, 0.), (0.18, 0.05, 0.), (0.19, 0.045, 0.), (0.19, 0.002, 0.)], 12, brass())?;
    turned(&mut m.lens, p + Y * 0.18, [(0., 0.024, 0.), (0.13, 0.02, 0.), (0.132, 0.002, 0.)], 8, rgb(226, 214, 184))?;
    turned(&mut m.light, p + Y * 0.32, [(0., 0.005, 0.), (0.025, 0.016, 0.), (0.085, 0.002, 0.)], 6, warm())?;
    m.lamps.push((p + Y * 0.6, warm(), 7., 11.));
    Ok(())
}

/// Ship's lanterns where the corsairs work: they burn oil that was meant for the harbour lights.
fn corsair_lamps(k: &mut Works) -> EngineResult<()> {
    for (id, spots) in [
        ("counting", vec![(3.2, -1.2)]),
        ("smokehouse", vec![(1.5, -4.), (-2., 4.5)]),
        ("customs", vec![(2.5, -6.), (-3., 6.5)]),
        ("winch", vec![(1.5, -3.5), (-3., 3.5)]),
        ("drum", vec![(-1.5, -3.), (2.5, 3.5)]),
        ("bow", vec![(2.5, -4.5), (-3., 5.)]),
    ] {
        let room = k.room(id)?;
        let mut m = Casting::default();
        for (x, z) in spots {
            let top = Vec3::new(x, roof_over(&room, x, z) + 0.1, z);
            wreckers::lantern(&mut m, top, top.with_y(3.3), 1.3, [17., 15.])?;
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

/// The clear feet of a room's walls, the ones farthest from `off` first.
fn clear_feet(k: &Works, room: &Room, inset: f32, berth: f32, off: &[Vec3]) -> Vec<Foot> {
    let mut feet = k.feet_in(room, 20, inset, berth);
    let far = |f: &Foot| off.iter().map(|p| flat::dist(*p, f.at)).fold(f32::MAX, f32::min);
    feet.sort_by(|a, b| far(b).total_cmp(&far(a)));
    feet
}

/// Two racks of herrings over cold ash. Behind one of them is the way to the reef lights.
fn herrings(k: &mut Works) -> EngineResult<()> {
    let room = k.room("smokehouse")?;
    let taken = [Vec3::new(4., 0., 3.), Vec3::new(2., 0., -3.)];
    let feet = clear_feet(k, &room, 1.3, 5.2, &taken);
    let first = *feet.first().ok_or_else(|| bad("the herring racks have no wall"))?;
    let second = feet.iter().find(|f| flat::dist(f.at, first.at) > 5.);
    for foot in [Some(&first), second].into_iter().flatten() {
        let mut m = Casting::default();
        for x in [-1.5, 1.5] {
            for s in BOTH {
                beam(&mut m.enamel, Vec3::new(x, -0.2, s * 0.6), Vec3::new(x, 2.45, s * 0.06), 0.1, dimmed(oak(), 0.7))?;
            }
        }
        for (y, z) in [(2.3, 0.), (1.7, 0.24), (1.7, -0.24)] {
            beam(&mut m.enamel, Vec3::new(-1.7, y, z), Vec3::new(1.7, y, z), 0.07, dimmed(oak(), 0.85))?;
            for i in 0..11 {
                let p = Vec3::new(-1.3 + 0.26 * i as f32 + k.rng.range([-0.04, 0.04]), y - 0.06, z);
                let long = k.rng.range([0.34, 0.42]);
                let side = Vec3::new(k.rng.range([-0.4, 0.4]), 0., 1.).normalize();
                let fish = [(0., 0.055, 0.), (0.05, 0.02, 0.), (0.12, 0.045, 0.), (long * 0.6, 0.058, 0.), (long * 0.9, 0.035, 0.), (long, 0.006, 0.)];
                lathe(&mut m.cloth, p, [-Y, side], &fish, 8, |i| dimmed(if i < 4 { rgb(196, 160, 96) } else { rgb(120, 98, 70) }, 0.95))?;
            }
        }
        m.stops.push((Y * 1.2, Vec3::new(1.65, 1.25, 0.6)));
        k.lay(m, vec![foot.place(&room)])?;
    }
    Ok(())
}

/// A hand winch as long as a man, its cable up through the roof.
fn windlass(k: &mut Works, id: &str, r: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let taken = [Vec3::new(-5., 0., -3.), Vec3::new(-1., 0., 4.5)];
    let foot = *clear_feet(k, &room, 1.9, 5.4, &taken).first().ok_or_else(|| bad(format!("{id} has no wall for its winch")))?;
    let mut m = Casting::default();
    let hub = Y * (r + 0.75);
    for s in BOTH {
        for z in [-0.95, 0.95] {
            beam(&mut m.enamel, Vec3::new(s * 1.35, -0.2, z), hub + X * s * 1.35 + Y * 0.12, 0.2, dimmed(oak(), 0.62))?;
        }
        beam(&mut m.enamel, Vec3::new(s * 1.35, 0.1, -1.15), Vec3::new(s * 1.35, 0.1, 1.15), 0.22, dimmed(oak(), 0.5))?;
        // A spoked wheel to turn it by.
        let c = hub + X * s * 1.62;
        hoop(&mut m.bronze, c, Y, Z, r * 1.05, 0.07, old_iron())?;
        for i in 0..4 {
            let d = Vec3::new(0., (PI * i as f32 / 4.).cos(), (PI * i as f32 / 4.).sin()) * r * 1.25;
            beam(&mut m.enamel, c - d, c + d, 0.055, dimmed(oak(), 0.9))?;
        }
    }
    beam(&mut m.bronze, hub - X * 1.75, hub + X * 1.75, 0.12, old_iron())?;
    let drum = [(0., r, 0.), (0.09, r, 0.), (0.1, r * 0.66, 0.012), (2.1, r * 0.66, 0.012), (2.11, r, 0.), (2.2, r, 0.)];
    lathe(&mut m.enamel, hub - X * 1.1, [X, Y], &drum, 24, |i| dimmed(oak(), 0.7 + 0.12 * (i % 3) as f32))?;
    let hemp = rgb(176, 146, 100);
    for i in 0..15 {
        hoop(&mut m.cloth, hub + X * (-0.86 + 0.082 * i as f32), Y, Z, r * 0.66 + 0.04, 0.078, dimmed(hemp, k.rng.range([0.75, 1.])))?;
    }
    let up = hub + Vec3::new(0.3, 0., r * 0.66 + 0.04);
    let turn = foot.place(&room).to_matrix();
    let at = room.place().to_matrix().inverse().transform_point3(turn.transform_point3(up));
    rope(&mut m.cloth, up, up.with_y(roof_over(&room, at.x, at.z) + 0.3), 0., 0.04)?;
    m.stops.push((hub * 0.62, Vec3::new(1.75, hub.y * 0.62 + r * 0.3, 1.05)));
    k.lay(m, vec![foot.place(&room)])
}
