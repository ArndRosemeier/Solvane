//! Blackwater, the drowned fishery of the Underways (docs/dungeons/underways_blackwater.md): the
//! net menders' hut on the jetty, the shingle where the efts leave their spawn, the lair that is
//! full of what was ever pulled under, and the rooms behind the three secret walls. Whole props
//! stand by one table; nets, ribs and planks are made here.
use super::cooper_den::{oak, old_iron};
use super::drowned::Glow;
use super::forms::{beam, boss, dimmed, hoop, root, turned};
use super::hewn::{axes, block, SAWN};
use super::room::Room;
use super::works::{cord, roof_over, Works};
use super::*;
use crate::dungeon::{Dress, Dressing};
use solvane_areas::noise::Rng;

/// What stands in a room: its prop, where (m from the room's middle along the map's x and z), how
/// high over the floor, its size, the way it looks and how far it lies on its side.
type Stand = (&'static str, [f32; 2], f32, f32, f32, f32);

const BOAT: &str = "fisher_boat";
const ANCHOR: &str = "fisher_anchor";
const LOG: &str = "fisher_driftwood";
const BONES: &str = "fisher_bones";
const HAMMOCK: &str = "fisher_hammock";
const CHAIR: &str = "fisher_chair";
const CUPBOARD: &str = "fisher_cupboard";
const GOODS: &str = "fisher_goods";

const ROOMS: &[(&str, &[Stand])] = &[
    ("float_house", &[("den_table", [6.2, -4.6], 0., 1., 60., 0.), ("den_rope", [4.6, 5.6], 0., 1.3, 20., 0.), ("cask", [6.6, 4.2], 0., 1., 0., 0.)]),
    (
        "salt_hook",
        &[
            (ANCHOR, [-7.4, -5.2], -0.12, 1., 35., 8.),
            (ANCHOR, [-5.0, 11.5], -0.5, 0.9, 250., 24.),
            (BOAT, [-8.0, 5.6], 0.62, 1.05, 20., 72.),
            (BOAT, [6.4, -8.6], -0.1, 1., 115., 14.),
            (LOG, [8.4, -1.2], 0., 1.1, 70., 0.),
            (BONES, [-3.6, -7.4], 0., 1.5, 10., 0.),
            (BONES, [6.4, 4.4], 0., 1.3, 130., 0.),
            (BONES, [-5.6, 1.4], 0., 1.1, 220., 0.),
        ],
    ),
    (
        "brood_shore",
        &[
            (BOAT, [-2.6, -6.0], 0.58, 1., 100., 68.),
            (LOG, [2.8, 7.4], 0., 1.2, 95., 0.),
            (BONES, [5.4, 6.2], 0., 1., 40., 0.),
        ],
    ),
    (
        "bait_house",
        &[
            ("den_table", [6.6, -6.4], 0., 1., 0., 0.),
            ("cask", [8.6, -4.8], 0., 1., 0., 0.),
            ("cask", [8.8, 4.6], 0., 1.1, 0., 0.),
            ("crate_prop", [7.4, 6.6], 0., 1., 30., 0.),
            (BONES, [-3.8, 6.8], 0., 1.2, 70., 0.),
            ("den_rope", [-2.2, 7.4], 0., 1.2, 140., 0.),
        ],
    ),
    ("net_loft", &[(HAMMOCK, [0.0, -5.9], 0., 1.2, 90., 0.), (CHAIR, [2.6, 3.4], 0., 1., 50., 0.), ("den_rope", [-3.8, 2.6], 0., 1.2, 70., 0.), (GOODS, [-4.4, -3.6], 0., 0.9, 40., 0.), ("cask", [4.6, 2.0], 0., 1., 0., 0.), ("cask", [4.9, 0.9], 0., 0.8, 40., 0.)]),
    ("divers_cave", &[
            ("den_bedroll", [2.6, -2.7], 0., 1., 60., 0.),
            ("den_rope", [-3.9, 1.4], 0., 1., 30., 0.),
            ("cask", [-1.6, -3.9], 0., 0.9, 20., 0.),
            (GOODS, [-0.4, 4.2], 0., 0.8, 190., 0.),
            (BONES, [3.9, 0.6], 0., 0.8, 80., 0.),
        ]),
    (
        "toll_room",
        &[("market_desk", [-0.6, 2.9], 0., 0.8, 180., 0.), (CHAIR, [3.7, -2.9], 0., 1., 320., 0.), (CUPBOARD, [-4.4, 1.2], 0., 1., 90., 0.), (CUPBOARD, [-4.4, 2.4], 0., 0.92, 84., 0.), ("cask", [-4.0, -3.4], 0., 1., 0., 0.), ("den_rope", [1.6, -4.1], 0., 1.1, 10., 0.)],
    ),
    ("last_ferry", &[(BOAT, [-7.2, -6.6], 0., 1.2, 40., 0.), ("den_bench", [7.6, -5.4], 0., 1., 50., 0.), ("den_bench", [8.2, 5.2], 0., 1., 130., 0.)]),
    ("drowned_net", &[(BONES, [-7.6, 6.8], 0., 1.2, 10., 0.), (LOG, [7.4, 7.6], 0., 1., 60., 0.)]),
];

/// The boats that still lie on the lake: where on the map, and the way they look.
const AFLOAT: [([f32; 2], f32); 2] = [([-1749.4, 3471.0], 80.), ([-1725.6, 3488.2], 12.)];
const LAKE: &str = "blackwater_lake";
/// What stands about on the jetty, at the edge of the planks: where on the map, scale and yaw.
const ON_DECK: [(&str, [f32; 2], f32, f32); 9] = [
    ("cask", [-1725.4, 3476.6], 0.95, 0.),
    ("cask", [-1726.3, 3476.5], 0.8, 50.),
    ("den_rope", [-1737.6, 3479.4], 0.9, 20.),
    ("crate_prop", [-1746.0, 3481.6], 1., 15.),
    ("crate_prop", [-1746.9, 3481.8], 0.85, 70.),
    ("cask", [-1746.2, 3474.3], 1., 0.),
    ("den_rope", [-1748.0, 3474.5], 1.1, 80.),
    ("cask", [-1768.4, 3473.8], 0.95, 0.),
    ("den_rope", [-1777.6, 3474.0], 0.9, 130.),
];
/// How far the planks stand over the water: what stands on them is laid down like a boat, that high.
const OUT_OF_THE_WATER_M: f32 = 0.65;
/// The top of the jetty's planks.
const DECK_Y: f32 = -97.9;

fn amber() -> Color {
    rgb(255, 180, 96)
}
fn lamplight() -> Glow {
    Glow { pane: rgb(255, 168, 74), flame: rgb(255, 178, 88), window: rgb(255, 172, 92), lantern: amber() }
}
fn twine() -> Color {
    rgb(150, 138, 108)
}
fn bone() -> Color {
    rgb(204, 196, 172)
}

/// Puts the table's props among those the place's looks name.
pub(crate) fn dress(w: &Warren, d: &mut Dressing) {
    let mut stand = |room: &Room, id: &str, [x, z]: [f32; 2], stand: Stand, draught_m: Option<f32>| {
        let (prop, _, up_m, scale, yaw_deg, roll_deg) = stand;
        d.places.push(Dress {
            chamber: Some(id.into()),
            prop: prop.into(),
            at: [x / room.size.x, z / room.size.z],
            yaw_deg,
            scale,
            draught_m,
            up_m,
            pitch_deg: 0.,
            hung: false,
            roll_deg,
        });
    };
    for (id, stands) in ROOMS {
        let Ok(room) = Room::of(w, id) else { continue };
        for s in *stands {
            stand(&room, id, s.1, *s, None);
        }
    }
    if let Ok(room) = Room::of(w, LAKE) {
        for (at, yaw) in AFLOAT {
            stand(&room, LAKE, [at[0] - room.mid.x, at[1] - room.mid.z], (BOAT, at, 0., 1., yaw, 0.), Some(0.27));
        }
        for (prop, at, scale, yaw) in ON_DECK {
            stand(&room, LAKE, [at[0] - room.mid.x, at[1] - room.mid.z], (prop, at, 0., scale, yaw, 0.), Some(-OUT_OF_THE_WATER_M));
        }
    }
}

/// How many props [`dress`] adds: their places are tested here.
#[cfg(test)]
pub(crate) fn stands() -> usize {
    ROOMS.iter().map(|(_, s)| s.len()).sum::<usize>() + AFLOAT.len() + ON_DECK.len()
}

pub(super) fn furnish(k: &mut Works) -> EngineResult<()> {
    float_house(k)?;
    fishery(k)?;
    lake(k)?;
    brood(k)?;
    bait_house(k)?;
    lair(k)?;
    behind_the_walls(k)
}

/// The floor of a room under a spot of the map's metres from its middle.
fn foot(room: &Room, x: f32, z: f32) -> EngineResult<Vec3> {
    room.floor(Vec3::new(x, 0., z)).ok_or_else(|| bad(format!("Blackwater needs a floor at {x}, {z} of the room at {}", room.mid)))
}

/// A net between four corners (two above, the two under them), hanging out by `belly`: knotted
/// in diamonds, torn open in one place.
fn net(m: &mut Mesh, c: [Vec3; 4], belly: Vec3, rng: &mut Rng) -> EngineResult<()> {
    const MESH_M: f32 = 0.34;
    let n = [(c[0].distance(c[1]) / MESH_M).ceil().max(4.) as usize, (c[0].distance(c[3]) / MESH_M).ceil().max(3.) as usize];
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f32 / n[0] as f32, j as f32 / n[1] as f32);
        c[0].lerp(c[1], u).lerp(c[3].lerp(c[2], u), v) + belly * (PI * u).sin() * (0.25 + 0.75 * (PI * v * 0.8).sin()) - Y * 0.1 * (PI * u).sin()
    };
    let hole = Vec2::new(rng.range([0.3, 0.7]) * n[0] as f32, rng.range([0.45, 0.8]) * n[1] as f32);
    for i in 0..n[0] {
        for j in 0..n[1] {
            if Vec2::new(i as f32, j as f32).distance(hole) < 1.6 {
                continue;
            }
            let (a, b) = if (i + j) % 2 == 0 { (at(i, j), at(i + 1, j + 1)) } else { (at(i + 1, j), at(i, j + 1)) };
            beam(m, a, b, 0.02, dimmed(twine(), rng.range([0.7, 1.05])))?;
        }
    }
    for i in 0..n[0] {
        beam(m, at(i, 0), at(i + 1, 0), 0.045, twine())?;
    }
    Ok(())
}

/// A row of cork floats along a line.
fn corks(m: &mut Mesh, a: Vec3, b: Vec3, n: usize, rng: &mut Rng) -> EngineResult<()> {
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
        boss(m, p, rng.range([0.09, 0.14]), [rgb(196, 138, 84), rgb(168, 84, 56), rgb(186, 158, 112)][i % 3])?;
    }
    Ok(())
}

/// Two poles and a bar with a net hung out to dry. `a` and `b` are the poles' feet.
fn rack(m: &mut Casting, a: Vec3, b: Vec3, high: f32, rng: &mut Rng) -> EngineResult<()> {
    let out = (b - a).cross(Y).normalize();
    let up = Y * high;
    for p in [a, b] {
        beam(&mut m.enamel, p - Y * 0.3, p + up + Y * 0.18, 0.13, dimmed(oak(), 0.8))?;
        m.stops.push((p + up * 0.5, Vec3::new(0.09, high * 0.5, 0.09)));
    }
    let over = (b - a).normalize() * 0.25;
    beam(&mut m.enamel, a + up - over, b + up + over, 0.09, dimmed(oak(), 0.7))?;
    let low = Y * high * 0.24;
    let inset = (b - a) * 0.05;
    net(&mut m.enamel, [a + up + inset, b + up - inset, b + low - inset * 2., a + low + inset], out * 0.22, rng)?;
    corks(&mut m.enamel, a + up + inset + out * 0.05, b + up - inset + out * 0.05, 7, rng)
}

/// A lamp on a post; its light stands clear of the post.
fn post_lamp(m: &mut Casting, foot: Vec3, out: Vec3, power: f32, reach: f32) -> EngineResult<()> {
    beam(&mut m.enamel, foot - Y * 0.35, foot + Y * 2.5, 0.15, dimmed(oak(), 0.75))?;
    let arm = foot + Y * 2.38 + out * 0.55;
    beam(&mut m.enamel, foot + Y * 2.38 - out * 0.12, arm + out * 0.06, 0.09, dimmed(oak(), 0.75))?;
    beam(&mut m.bronze, arm, arm - Y * 0.16, 0.02, old_iron())?;
    m.lantern(arm - Y * 0.5, lamplight())?;
    m.lamps.push((arm - Y * 0.62 + out * 0.3, amber(), power, reach));
    m.stops.push((foot + Y * 1.25, Vec3::new(0.1, 1.25, 0.1)));
    Ok(())
}

/// What is left of a great fish: a spine along the ground, ribs on both sides and jaws.
fn carcass(m: &mut Mesh, at: Vec3, yaw: f32, long: f32, rng: &mut Rng) -> EngineResult<()> {
    let [side, _, way] = axes(yaw);
    let spine = |t: f32| at + way * long * (t - 0.5) + side * long * 0.09 * (t * 5.).sin() + Y * (0.05 + long * 0.07 * (PI * t).sin());
    let r = long * 0.016;
    root(m, std::array::from_fn::<_, 9, _>(|i| (spine(i as f32 / 8.), r * (1.25 - 0.1 * i as f32))), 0.3, bone())?;
    let n = (long / 0.27) as usize;
    for i in 1..n {
        let t = i as f32 / n as f32;
        let size = long * 0.17 * (PI * (t * 0.85 + 0.12)).sin();
        for s in BOTH {
            if rng.f32() < 0.16 {
                continue;
            }
            let p = spine(t);
            let out = side * s;
            let tip = (p + out * size + way * size * 0.35).with_y(at.y - 0.02);
            let mid = p + out * size * 0.7 + Y * size * 0.22 + way * size * 0.12;
            root(m, [(p, r * 0.6), (mid, r * 0.5), (tip, r * 0.3)], 0.2, dimmed(bone(), rng.range([0.8, 1.05])))?;
        }
    }
    let head = spine(0.);
    for s in BOTH {
        let jaw = head + side * s * long * 0.055;
        root(m, [(head, r * 1.6), (jaw - way * long * 0.07 + Y * 0.04, r * 1.4), (head - way * long * 0.17 + side * s * long * 0.012, r * 0.7)], 0.2, bone())?;
    }
    Ok(())
}

/// An eel pot: a long basket on its side with a mouth that lets nothing out.
fn eel_pot(m: &mut Mesh, foot: Vec3, yaw: f32, long: f32, rng: &mut Rng) -> EngineResult<()> {
    let [side, _, way] = axes(yaw);
    let r = |t: f32| long * (0.1 + 0.13 * (PI * (t * 0.8 + 0.16)).sin());
    let mid = |t: f32| foot + Y * (long * 0.225) + way * long * (t - 0.5);
    let tint = rgb(152, 120, 78);
    for i in 0..=6 {
        let t = i as f32 / 6.;
        hoop(m, mid(t), side, Y, r(t), 0.026, dimmed(tint, rng.range([0.75, 1.05])))?;
    }
    for i in 0..14 {
        let a = TAU * i as f32 / 14.;
        let on = |t: f32| mid(t) + (side * a.cos() + Y * a.sin()) * r(t);
        for j in 0..6 {
            beam(m, on(j as f32 / 6.), on((j + 1) as f32 / 6.), 0.026, dimmed(tint, 0.85))?;
        }
    }
    Ok(())
}

/// The first room: nets as walls, a lamp somebody still fills.
fn float_house(k: &mut Works) -> EngineResult<()> {
    let room = k.room("float_house")?;
    let mut m = Casting::default();
    rack(&mut m, foot(&room, -4.4, 6.4)?, foot(&room, -0.6, 7.2)?, 2.7, &mut k.rng)?;
    rack(&mut m, foot(&room, 1.0, 7.0)?, foot(&room, 4.0, 6.6)?, 2.5, &mut k.rng)?;
    rack(&mut m, foot(&room, 4.2, -6.4)?, foot(&room, 7.0, -3.0)?, 2.6, &mut k.rng)?;
    post_lamp(&mut m, foot(&room, -5.4, -5.0)?, Vec3::new(0.7, 0., 0.7).normalize(), 12., 11.)?;
    k.lay(m, vec![room.place()])
}

/// The rooms of the old works: the eel pens, the net that took a boat, the gate and the landing.
fn fishery(k: &mut Works) -> EngineResult<()> {
    let room = k.room("eel_pens")?;
    let mut m = Casting::default();
    for (x, z, yaw, long) in [(-6.8, -5.2, 20., 1.9), (-7.6, -3.2, 60., 1.7), (6.9, 5.0, 100., 2.0), (7.8, 2.9, 150., 1.6), (6.2, 7.2, 40., 1.8)] {
        eel_pot(&mut m.enamel, foot(&room, x, z)?, yaw, long, &mut k.rng)?;
    }
    rack(&mut m, foot(&room, -8.2, 3.2)?, foot(&room, -5.6, 7.0)?, 2.8, &mut k.rng)?;
    k.lay(m, vec![room.place()])?;

    let room = k.room("drowned_net")?;
    let mut m = Casting::default();
    let (x, z) = (4.8, 1.6);
    let top = Vec3::new(x, roof_over(&room, x, z) + 0.2, z);
    let mut walls = vec![];
    for yaw in [40., 130., 215.] {
        let dir = axes(yaw)[2];
        let from = Vec3::new(x, 5.4, z);
        let p = room.wall(from, dir, 24.).ok_or_else(|| bad("the drowned net needs walls"))?;
        walls.push(p + dir * 0.25);
        beam(&mut m.enamel, top, p + dir * 0.25, 0.07, twine())?;
    }
    for i in 0..3 {
        let (a, b) = (walls[i], walls[(i + 1) % 3]);
        net(&mut m.enamel, [top.lerp(a, 0.16), top.lerp(b, 0.16), top.lerp(b, 0.8), top.lerp(a, 0.8)], -Y * 0.7, &mut k.rng)?;
        corks(&mut m.enamel, top.lerp(a, 0.5), top.lerp(a, 0.9), 5, &mut k.rng)?;
    }
    // From below, so that the meshes stand out against the roof.
    post_lamp(&mut m, foot(&room, 1.5, -7.6)?, Z, 20., 17.)?;
    k.lay(m, vec![room.place()])?;

    // Two masts and a yard over the way north, hung with everybody's floats.
    let room = k.room("fisher_gate")?;
    let mut m = Casting::default();
    let feet = [foot(&room, -4.4, -6.6)?, foot(&room, 4.4, -6.6)?];
    for p in feet {
        turned(&mut m.enamel, p, [(-0.3, 0.24, 0.), (2., 0.21, 0.), (5.2, 0.16, 0.), (5.3, 0., 0.)], 12, dimmed(oak(), 0.8))?;
        m.stops.push((p + Y * 2.2, Vec3::new(0.2, 2.2, 0.2)));
    }
    let bar = [feet[0] + Y * 4.9 - X * 0.6, feet[1] + Y * 4.9 + X * 0.6];
    beam(&mut m.enamel, bar[0], bar[1], 0.18, dimmed(oak(), 0.75))?;
    for i in 0..13 {
        let p = bar[0].lerp(bar[1], (i as f32 + 0.5) / 13.);
        let low = p - Y * k.rng.range([0.5, 1.5]);
        cord(&mut m.enamel, p, low, [0., 0.014], twine())?;
        boss(&mut m.enamel, low, k.rng.range([0.1, 0.17]), [rgb(196, 138, 84), rgb(168, 84, 56), rgb(112, 130, 138)][i % 3])?;
    }
    for t in [0.27, 0.73] {
        let p = bar[0].lerp(bar[1], t);
        beam(&mut m.bronze, p, p - Y * 0.7, 0.02, old_iron())?;
        m.lantern(p - Y * 1.04, lamplight())?;
        m.lamps.push((p - Y * 1.3 + Z * 0.3, amber(), 11., 13.));
    }
    k.lay(m, vec![room.place()])?;

    // The landing of the last ferry: a bell nobody rings and the rope it was hauled by.
    let room = k.room("last_ferry")?;
    let mut m = Casting::default();
    let p = foot(&room, 6.4, -8.2)?;
    beam(&mut m.enamel, p - Y * 0.3, p + Y * 3.4, 0.2, dimmed(oak(), 0.75))?;
    beam(&mut m.enamel, p + Y * 3.2, p + Y * 3.2 - X * 1.1, 0.14, dimmed(oak(), 0.7))?;
    m.stops.push((p + Y * 1.7, Vec3::new(0.12, 1.7, 0.12)));
    let bell = p + Y * 2.5 - X * 0.9;
    beam(&mut m.bronze, bell + Y * 0.4, p + Y * 3.2 - X * 0.9, 0.05, old_iron())?;
    turned(&mut m.bronze, bell, [(0., 0.34, 0.), (0.05, 0.3, 0.), (0.24, 0.2, 0.), (0.42, 0.15, 0.), (0.48, 0., 0.)], 18, rgb(168, 128, 74))?;
    cord(&mut m.enamel, bell + Y * 0.1, bell - Y * 0.85, [0., 0.02], twine())?;
    post_lamp(&mut m, foot(&room, 8.4, -2.0)?, -X, 15., 15.)?;
    k.lay(m, vec![room.place()])
}

/// The net menders' hut on the platform in the middle of the jetty, its lamps, and the cold
/// light over the water.
fn lake(k: &mut Works) -> EngineResult<()> {
    let room = k.room(LAKE)?;
    let on = |x: f32, z: f32| Vec3::new(x, DECK_Y, z) - room.mid;
    let mut m = Casting::default();
    let tint = rgb(146, 128, 104);
    // Back wall to the water, one end wall, the other end and the front open.
    let walls = [(on(-1755.9, 3482.0), on(-1749.7, 3482.0), 2.5), (on(-1755.9, 3479.0), on(-1755.9, 3481.8), 2.7)];
    for (a, b, high) in walls {
        let n = (a.distance(b) / 0.3).round() as usize;
        let way = (b - a).normalize();
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
            let h = (high + k.rng.range([-0.12, 0.16])) * 0.5;
            let lean = (Y + way * k.rng.range([-0.02, 0.02])).normalize();
            block(&mut m.enamel, p + Y * (h - 0.08), [way, lean, way.cross(lean)], Vec3::new(0.137, h, 0.035), dimmed(tint, k.rng.range([0.6, 1.])), SAWN, &mut k.rng)?;
        }
        let half = (b - a).abs() * 0.5 + Vec3::new(0.08, high * 0.5, 0.08);
        m.stops.push((a.lerp(b, 0.5) + Y * high * 0.5, half));
    }
    for (x, z, high) in [(-1755.8, 3479.0, 3.1), (-1749.8, 3479.0, 3.1), (-1749.8, 3481.9, 2.6)] {
        let p = on(x, z);
        beam(&mut m.enamel, p - Y * 0.3, p + Y * high, 0.17, dimmed(oak(), 0.8))?;
        m.stops.push((p + Y * high * 0.5, Vec3::new(0.1, high * 0.5, 0.1)));
    }
    beam(&mut m.enamel, on(-1756.3, 3479.0) + Y * 3.02, on(-1749.3, 3479.0) + Y * 3.02, 0.16, dimmed(oak(), 0.75))?;
    beam(&mut m.enamel, on(-1756.3, 3481.9) + Y * 2.52, on(-1749.3, 3481.9) + Y * 2.52, 0.16, dimmed(oak(), 0.75))?;
    roof(&mut m.enamel, on(-1756.5, 3478.4) + Y * 3.24, on(-1749.1, 3478.4) + Y * 3.24, Vec3::new(0., -0.68, 4.0), &mut k.rng)?;
    let hang = on(-1752.6, 3479.0) + Y * 2.94;
    beam(&mut m.bronze, hang, hang - Y * 0.2, 0.02, old_iron())?;
    m.lantern(hang - Y * 0.54, lamplight())?;
    m.lamps.push((hang - Y * 0.8, amber(), 16., 14.));
    // Nets beside it, and one half mended over the back wall.
    rack(&mut m, on(-1757.6, 3479.5), on(-1757.6, 3481.9), 2.4, &mut k.rng)?;
    let [a, b] = [on(-1754.6, 3481.95), on(-1750.4, 3481.95)];
    net(&mut m.enamel, [a + Y * 2.2, b + Y * 2.3, b + Y * 0.7, a + Y * 0.9], -Z * 0.12, &mut k.rng)?;
    // One lamp on each walk, so that both ends are seen from the pier.
    post_lamp(&mut m, on(-1733.0, 3476.3), Z, 9., 11.)?;
    post_lamp(&mut m, on(-1773.6, 3475.5), Vec3::new(0.27, 0., -0.96), 9., 11.)?;
    along_the_jetty(&mut m, &on, &mut k.rng)?;
    rocks(&mut m, &room, &mut k.rng)?;
    k.lay(m, vec![room.place()])?;
    for ([x, y, z], power, reach) in [([-1762., -90., 3492.], 46., 36.), ([-1742., -90., 3462.], 46., 34.)] {
        k.light(Lamp::point(Vec3::new(x, y, z), rgb(118, 158, 190), power, reach).shadows(false));
    }
    Ok(())
}

/// Nets hung out along both walks, on poles lashed to the outside of the planks, clear of
/// where the water swells.
fn along_the_jetty(m: &mut Casting, on: &impl Fn(f32, f32) -> Vec3, rng: &mut Rng) -> EngineResult<()> {
    let way = Vec3::new(-28., 0., -8.).normalize();
    let far = |t: f32, side: f32| on(-1759., 3478.) + way * t + Y.cross(way) * side;
    let racks = [
        (on(-1727.2, 3475.88), on(-1731.0, 3475.88), 2.5),
        (on(-1743.6, 3480.12), on(-1739.8, 3480.12), 2.3),
        (far(5.0, 2.12), far(1.6, 2.12), 2.4),
        (far(19.6, -2.12), far(23.4, -2.12), 2.6),
    ];
    for (a, b, high) in racks {
        rack(m, a, b, high, rng)?;
        for p in [a, b] {
            // Down into the water, with a turn of rope where it meets the planks.
            beam(&mut m.enamel, p - Y * 2.2, p, 0.14, dimmed(oak(), 0.6))?;
            for k in 0..3 {
                hoop(&mut m.enamel, p - Y * (0.1 + 0.05 * k as f32), X, Z, 0.11, 0.024, twine())?;
            }
        }
    }
    Ok(())
}

/// Needles of rock that stand in the lake, and those that hang over it: where from its middle,
/// how high the tip is (over the water, or how far it hangs down) and how thick the root.
fn rocks(m: &mut Casting, room: &Room, rng: &mut Rng) -> EngineResult<()> {
    let water = -98.55 - room.mid.y;
    for (x, z, high, r) in [(18., -19., 5.5, 2.6), (15., -22., 2.6, 1.9), (-4., -23., 7.5, 3.0), (-8.4, -21.6, 3.2, 1.8), (-18., 11., 6.2, 2.6), (-7., 20., 4.2, 2.2), (17., 20., 6.8, 2.9), (21., 17., 2.4, 1.7)] {
        let tip = Vec3::new(x + rng.range([-0.6, 0.6]), water + high, z + rng.range([-0.6, 0.6]));
        needle(&mut m.stone, Vec3::new(x, -1.5, z), tip, r, rng)?;
        // Two boxes: the broad foot and what stands over the water.
        for (y, half, by) in [(water * 0.5, water * 0.5 + 0.4, 0.72), (water + high * 0.35, high * 0.35, 0.42)] {
            m.stops.push((Vec3::new(x, y, z), Vec3::new(r * by, half, r * by)));
        }
    }
    for (x, z, down, r) in [
        (6., 9., 6.5, 1.5), (9., 12., 3.4, 0.9), (-6., 11., 5., 1.2), (-12., -8., 6., 1.4), (-14.5, -5.5, 2.8, 0.8), (3., -12., 7., 1.6),
        (6.4, -14.5, 3.6, 1.), (17., 4., 4.4, 1.1), (15., -8., 5.2, 1.2), (-19., 4., 3.8, 1.), (-2., 3., 3., 0.8), (0.5, 21., 4.6, 1.2),
    ] {
        let top = Vec3::new(x, roof_over(room, x, z), z);
        needle(&mut m.stone, top + Y * 1.2, top - Y * down, r, rng)?;
    }
    Ok(())
}

/// Rock that weather broke to a point: flat faces, ledges where a bed came off, no two alike.
fn needle(m: &mut Mesh, foot: Vec3, tip: Vec3, r: f32, rng: &mut Rng) -> EngineResult<()> {
    const SIDES: usize = 7;
    let along = (tip - foot).normalize();
    let side = along.any_orthonormal_vector();
    let other = along.cross(side);
    let long = foot.distance(tip);
    let reach: [f32; SIDES] = std::array::from_fn(|_| rng.range([0.72, 1.12]));
    let ring = |t: f32, by: f32, off: Vec3| -> [Vec3; SIDES] {
        std::array::from_fn(|k| {
            let a = TAU * (k as f32 + 0.35 * (reach[k] - 0.9)) / SIDES as f32;
            foot + along * long * t + off + (side * a.cos() + other * a.sin()) * r * by * reach[k]
        })
    };
    let mut face = |a: Vec3, b: Vec3, c: Vec3, d: Option<Vec3>, shade: f32| -> EngineResult<()> {
        let tint = dimmed(rgb(112, 120, 124), shade);
        let ids = [a, b, c].map(|p| m.add_point(p));
        let [a, b, c] = ids;
        let (a, b, c) = (a?, b?, c?);
        for id in [a, b, c] {
            m.set_point_color(id, tint)?;
        }
        if let Some(d) = d {
            let d = m.add_point(d)?;
            m.set_point_color(d, tint)?;
            m.add_quad(a, b, c, d)?;
        } else {
            m.add_triangle(a, b, c)?;
        }
        Ok(())
    };
    let steps = ((long / 1.1).round() as usize).clamp(4, 14);
    let mut below = ring(0., 1.15, Vec3::ZERO);
    for i in 1..=steps {
        let t = i as f32 / (steps + 1) as f32;
        let by = 1.15 * (1. - t).powf(0.85);
        let off = (side * rng.range([-1., 1.]) + other * rng.range([-1., 1.])) * r * 0.07;
        // The bed under it stands out a little: a ledge.
        let out = ring(t, by * rng.range([1.04, 1.16]), off);
        let up = ring(t + 0.012, by, off);
        for k in 0..SIDES {
            let n = (k + 1) % SIDES;
            face(below[k], below[n], out[n], Some(out[k]), rng.range([0.78, 1.]))?;
            face(out[k], out[n], up[n], Some(up[k]), 1.05)?;
        }
        below = up;
    }
    for k in 0..SIDES {
        face(below[k], below[(k + 1) % SIDES], tip, None, rng.range([0.75, 1.05]))?;
    }
    Ok(())
}

/// A roof of long boards from one eave (`a` to `b`) down by `fall`, a little ragged at its foot.
fn roof(m: &mut Mesh, a: Vec3, b: Vec3, fall: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let n = (a.distance(b) / 0.32).round() as usize;
    let way = (b - a).normalize();
    let down = fall.normalize();
    for i in 0..n {
        let long = fall.length() * rng.range([0.93, 1.04]);
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + down * long * 0.5 + down.cross(way) * 0.012 * (i % 2) as f32;
        block(m, p, [way, down.cross(way), -down], Vec3::new(0.15, 0.03, long * 0.5), dimmed(rgb(128, 118, 102), rng.range([0.55, 1.])), SAWN, rng)?;
    }
    Ok(())
}

/// The shingle where the efts leave their spawn. Somebody hung a lamp there to watch it.
fn brood(k: &mut Works) -> EngineResult<()> {
    let room = k.room("brood_shore")?;
    let mut m = Casting::default();
    for (x, z, out) in [(0.6, 6.9, -Z), (-9.4, 5.4, X)] {
        post_lamp(&mut m, foot(&room, x, z)?, out, 11., 11.)?;
    }
    rack(&mut m, foot(&room, 6.6, 6.8)?, foot(&room, 9.6, 5.2)?, 2.3, &mut k.rng)?;
    carcass(&mut m.stone, foot(&room, 3.8, -5.2)?, 60., 2.8, &mut k.rng)?;
    corks(&mut m.enamel, foot(&room, -3.8, 3.6)? + Y * 0.06, foot(&room, -1.6, 7.0)? + Y * 0.06, 6, &mut k.rng)?;
    let bones = std::mem::take(&mut m.stone);
    k.lay(m, vec![room.place()])?;
    white(k, bones, &room)
}

/// Bones in their own stuff, not in the stone of the walls.
fn white(k: &mut Works, mut bones: Mesh, room: &Room) -> EngineResult<()> {
    super::finish::old_bone()?.apply_scaled(&mut bones, 1.2)?;
    k.show(bones, vec![room.place()]);
    Ok(())
}

/// Hooks as long as an arm on a tie beam, and what hangs on them.
fn bait_house(k: &mut Works) -> EngineResult<()> {
    let room = k.room("bait_house")?;
    let mut m = Casting::default();
    for z in [-4.6, 4.4] {
        let ends = BOTH.map(|s| room.wall(Vec3::new(0., 4.3, z), X * s, 14.).map(|p| p + X * s * 0.3));
        let [Some(b), Some(a)] = ends else { return Err(bad("the bait house needs walls for its beams")) };
        beam(&mut m.enamel, a, b, 0.28, dimmed(oak(), 0.8))?;
        for i in 0..6 {
            let p = a.lerp(b, (i as f32 + 1.) / 7.) - Y * 0.14;
            let low = p - Y * k.rng.range([0.7, 1.3]);
            beam(&mut m.bronze, p, low, 0.03, old_iron())?;
            let turn = axes(k.rng.range([0., 360.]))[0];
            root(&mut m.bronze, [(low, 0.028), (low - Y * 0.26, 0.028), (low - Y * 0.38 + turn * 0.13, 0.026), (low - Y * 0.26 + turn * 0.25, 0.018), (low - Y * 0.1 + turn * 0.23, 0.006)], 0.2, old_iron())?;
            if i % 2 == 0 {
                // Something that was a fish.
                let c = low - Y * 0.42 + turn * 0.1;
                turned(&mut m.stone, c, [(-0.55, 0.02, 0.), (-0.42, 0.09, 0.), (-0.1, 0.14, 0.), (0.12, 0.08, 0.), (0.2, 0., 0.)], 9, rgb(150, 150, 146))?;
            }
        }
    }
    // The trough the spawn lies in.
    let p = foot(&room, -6., -5.5)?;
    for s in BOTH {
        let (c, half) = (p + Vec3::new(s * 1.0, 0.18, 0.), Vec3::new(0.06, 0.24, 1.2));
        block(&mut m.enamel, c, [X, Y, Z], half, dimmed(oak(), 0.7), SAWN, &mut k.rng)?;
        block(&mut m.enamel, p + Vec3::new(0., 0.17, s * 1.24), [X, Y, Z], Vec3::new(1.0, 0.22, 0.05), dimmed(oak(), 0.6), SAWN, &mut k.rng)?;
    }
    carcass(&mut m.stone, foot(&room, 0.8, 6.4)?, 95., 2.3, &mut k.rng)?;
    post_lamp(&mut m, foot(&room, 4.4, -6.9)?, Z, 13., 12.)?;
    let pale = std::mem::take(&mut m.stone);
    k.lay(m, vec![room.place()])?;
    white(k, pale, &room)
}

/// Netbreaker's shore: carcasses, and nets it tore from every pier on the lake.
fn lair(k: &mut Works) -> EngineResult<()> {
    let room = k.room("salt_hook")?;
    let mut m = Casting::default();
    let mut bones = Mesh::new();
    for (x, z, yaw, long) in [(-5.2, -10.4, 40., 3.8), (3.2, 10.6, 110., 3.2), (-9.4, 0.8, 170., 3.), (6.4, -4.2, 15., 2.6)] {
        carcass(&mut bones, foot(&room, x, z)?, yaw, long, &mut k.rng)?;
    }
    // Hung from the roof to the floor on both sides, corks and all.
    for (a, b, down) in [([-9.8, -7.6], [-10.6, -2.4], [-7.2, -6.6]), ([-10.2, 5.0], [-7.6, 9.6], [-6.8, 5.4])] {
        let tops = [a, b].map(|[x, z]| Vec3::new(x, roof_over(&room, x, z) + 0.15, z));
        let to = foot(&room, down[0], down[1])?;
        let low = [to - Vec3::new(0.7, 0.03, 0.9), to + Vec3::new(0.7, -0.03, 0.9)];
        net(&mut m.enamel, [tops[0], tops[1], low[1], low[0]], -Y * 0.5, &mut k.rng)?;
        corks(&mut m.enamel, low[0] + Y * 0.06, low[1] + Y * 0.06, 5, &mut k.rng)?;
    }
    // The lamp of the last boat it took still burns.
    let p = foot(&room, 4.6, -6.6)?;
    m.lantern(p + Y * 0.22, lamplight())?;
    m.lamps.push((p + Y * 0.7, amber(), 13., 13.));
    k.lay(m, vec![room.place()])?;
    white(k, bones, &room)?;
    for (x, y, z, power) in [(-3., 7.5, 2., 40.), (4., 7., -9., 26.)] {
        k.light(Lamp::point(room.mid + Vec3::new(x, y, z), rgb(126, 166, 190), power, 24.).shadows(false));
    }
    // The net over the painted boards: it hides their top edge from the passage.
    let mut m = Casting::default();
    let [a, b] = [3441.9, 3438.1].map(|z| room.wall(Vec3::new(-1796., -94.6, z) - room.mid, X, 8.));
    let (Some(a), Some(b)) = (a, b) else { return Err(bad("the net before the loft needs its wall")) };
    let [a, b] = [a, b].map(|p| p + X * 0.06);
    net(&mut m.enamel, [a, b, b - Y * 1.1 - X * 0.2, a - Y * 1.3 - X * 0.2], -X * 0.12, &mut k.rng)?;
    k.lay(m, vec![room.place()])
}

/// The loft over the lake, the diver's cave and the toll keeper's room.
fn behind_the_walls(k: &mut Works) -> EngineResult<()> {
    for (id, x, z, out, power) in [("net_loft", -3.9, 5.2, X, 12.), ("divers_cave", -3.6, -2.6, X, 8.), ("toll_room", 3.6, 3.4, -X, 11.)] {
        let room = k.room(id)?;
        let mut m = Casting::default();
        post_lamp(&mut m, foot(&room, x, z)?, out, power, 11.)?;
        if id == "net_loft" {
            rack(&mut m, foot(&room, 4.7, -4.4)?, foot(&room, 4.7, -1.2)?, 2.3, &mut k.rng)?;
            eel_pot(&mut m.enamel, foot(&room, 1.2, 4.9)?, 80., 1.6, &mut k.rng)?;
            corks(&mut m.enamel, foot(&room, -1.6, 1.8)? + Y * 0.06, foot(&room, 0.6, 3.0)? + Y * 0.06, 7, &mut k.rng)?;
        }
        if id == "divers_cave" {
            for (x, z, yaw) in [(1.2, -4.1, 100.), (4.2, 2.6, 20.)] {
                eel_pot(&mut m.enamel, foot(&room, x, z)?, yaw, 1.5, &mut k.rng)?;
            }
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn underways() -> Warren {
        Warren::load(&solvane_base::repo::data().join("dungeons"), "underways").unwrap()
    }

    #[test]
    fn what_stands_in_blackwater_keeps_off_the_ways() {
        let w = underways();
        let mut wrong = vec![];
        for (id, stands) in ROOMS {
            let room = Room::of(&w, id).unwrap();
            for &(prop, [x, z], _, scale, ..) in *stands {
                let berth = if [BOAT, ANCHOR].contains(&prop) { 1.4 * scale } else { 0.5 };
                if x.abs() > room.size.x || z.abs() > room.size.z || room.on_a_way(Vec3::new(x, 0., z), berth) {
                    wrong.push(format!("{prop} at {x}, {z} in {id}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Whatever finds no wall or floor to stand at stops the whole place from loading.
    #[test]
    #[ignore = "slow: makes every net and all the boards of Blackwater"]
    fn blackwater_can_be_built() {
        let w = underways();
        let (mut batches, mut lamps, mut solids) = Default::default();
        furnish(&mut Works::new(&w, "rubble", 3., &mut batches, &mut lamps, &mut solids)).unwrap();
        assert!(!lamps.is_empty());
    }
}
