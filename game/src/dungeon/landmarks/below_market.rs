//! The Below Market of the Underways (docs/dungeons/underways_below_market.md): the houses of
//! Halfpenny Row, whose collectors come out when their crier whistles, the weigh-house with its
//! false scales, the debtors' gate, and the homes on the pillars of the lantern bridge. The
//! fronts and rooms are built with what builds the street of Vane's Crossing (`vane`); the
//! booth, the desks and the shacks are props, and one table says where they stand.
use super::cooper_den::{old_iron, tun};
use super::drowned::{Front, Glow, Parts};
use super::forms::{beam, boss, dimmed, hoop, lathe};
use super::hewn::{block, stone_of, SAWN};
use super::room::Room;
use super::vane::{front, House};
use super::works::{cord, Works};
use super::*;
use crate::dungeon::{Dress, Dressing};
use solvane_areas::noise::Rng;
use solvane_base::rng::name_hash;

/// What stands in a room: its prop, where (m from the room's middle along the map's x and z), how
/// high over the floor, its size and the way its front looks.
type Stand = (&'static str, [f32; 2], f32, f32, f32);

const BOOTH: &str = "market_booth";
const SEIZED: &str = "market_seized";
const DESK: &str = "market_desk";
const LECTERN: &str = "market_lectern";
const STILL: &str = "market_still";
const SHACK: &str = "market_shack";

const ROOMS: &[(&str, &[Stand])] = &[
    ("toll_gate", &[(BOOTH, [3.7, -4.0], 0., 1., 315.), ("den_table", [-5.1, 1.7], 0., 1., 90.), ("crate_prop", [-2.6, 5.2], 0., 1., 20.), ("flour_sacks", [5., 0.6], 0., 0.9, 250.)]),
    (
        "halfpenny_west",
        &[
            ("crate_prop", [-7.7, -5.6], 0., 1., 20.),
            ("flour_sacks", [-6.0, -5.7], 0., 0.9, 5.),
            ("cask", [-9.2, 5.3], 0., 1., 0.),
            ("crate_prop", [5.7, 5.5], 0., 1., 190.),
            ("canvas_bundle", [4.0, 5.6], 0., 0.9, 175.),
            ("flour_sacks", [7.6, 5.7], 0., 0.9, 200.),
            ("crate_prop", [-9.3, -5.7], 0., 0.9, 75.),
        ],
    ),
    ("halfpenny_mid", &[(SEIZED, [0.1, -5.5], 0., 0.85, 10.), ("den_bench", [0.4, 5.9], 0., 1., 180.), ("cask", [-1.4, 6.0], 0., 0.9, 0.), ("cask", [2.9, -5.9], 0., 1., 40.), ("crate_prop", [2.6, 6.0], 0., 1., 185.)]),
    (
        "halfpenny_east",
        &[
            ("crate_prop", [-5.8, -5.5], 0., 1., 350.),
            ("cask", [-4.2, -5.7], 0., 1., 0.),
            ("wheelbarrow", [-4.7, 5.2], 0., 1., 200.),
            ("cask", [8.6, -5.6], 0., 1., 0.),
            ("crate_prop", [8.8, 5.4], 0., 1., 160.),
            ("den_firewood", [-8.3, -5.7], 0., 1., 0.),
            ("canvas_bundle", [-7.2, 5.6], 0., 0.9, 170.),
            ("flour_sacks", [7.0, -5.7], 0., 0.9, 10.),
        ],
    ),
    (
        "tally_house",
        &[
            (DESK, [0.6, 5.5], 0., 1., 180.),
            (SEIZED, [4.9, -4.3], 0., 0.9, 300.),
            (SEIZED, [-5.0, -3.9], 0., 0.8, 70.),
            ("crate_prop", [5.7, 5.6], 0., 1., 215.),
            ("den_bench", [-5.6, 1.2], 0., 1., 90.),
            ("cask", [-6.1, 5.9], 0., 1., 0.),
            ("flour_sacks", [6.0, 1.4], 0., 0.9, 260.),
        ],
    ),
    ("number_two", &[("den_rug", [0.2, 0.4], 0.052, 1., 80.), ("den_chair", [1.6, -2.6], 0., 1., 200.), ("cask", [-3.2, 1.7], 0., 0.9, 0.), ("crate_prop", [-3.1, 2.9], 0., 0.9, 85.), ("canvas_bundle", [2.9, -2.9], 0., 0.8, 240.)]),
    ("number_six", &[("den_rug", [0., 0.2], 0.052, 1., 10.), ("den_cupboard", [3.1, -1.6], 0., 1., 270.), ("crate_prop", [3.2, 1.7], 0., 0.9, 275.), ("cask", [-3.2, 2.9], 0., 0.9, 0.), ("flour_sacks", [2.2, -2.9], 0., 0.8, 350.)]),
    ("number_three", &[("den_rug", [-0.2, -0.2], 0.052, 1., 100.), ("cask", [3.2, -1.6], 0., 0.9, 0.), ("crate_prop", [3.1, -2.9], 0., 0.9, 265.), ("flour_sacks", [3.0, 2.9], 0., 0.8, 200.), ("crate_prop", [-0.7, 3.0], 0., 0.85, 175.)]),
    ("number_five", &[(SEIZED, [-1.7, 2.1], 0., 0.72, 170.), ("den_cupboard", [3.1, 1.2], 0., 1., 270.), ("crate_prop", [-3.2, -0.6], 0., 0.9, 95.), ("flour_sacks", [-3.1, -2.2], 0., 0.8, 80.)]),
    ("number_seven", &[("den_chair", [1.3, 1.4], 0., 1., 250.), ("den_chair", [-1.3, 1.9], 0., 1., 110.), ("den_firewood", [-3.1, -1.5], 0., 0.9, 90.), ("den_cupboard", [3.15, -0.6], 0., 1., 270.), ("cask", [3.2, 3.1], 0., 0.9, 0.), ("flour_sacks", [0.5, 3.0], 0., 0.8, 185.)]),
    (
        "false_scales",
        &[
            (DESK, [6.4, -6.8], 0., 1.12, 330.),
            (SEIZED, [-7.9, -7.6], 0., 1.05, 45.),
            (SEIZED, [9.0, 7.6], 0., 1.1, 230.),
            (SEIZED, [-8.8, 6.6], 0., 0.9, 120.),
            ("crate_prop", [9.8, -7.2], 0., 1.1, 300.),
            ("cask", [-9.8, -4.9], 0., 1., 0.),
            ("den_rug", [3.4, 0.], 0., 1.5, 90.),
            // What people brought and what they wait on.
            ("den_bench", [-7.8, -10.5], 0., 1.1, 0.),
            ("den_bench", [-5.0, -10.6], 0., 1.1, 0.),
            ("crate_prop", [8.2, -10.3], 0., 1.1, 10.),
            ("cask", [10.5, -4.6], 0., 1., 0.),
            ("cask", [10.6, -3.3], 0., 0.9, 30.),
            ("crate_prop", [-4.8, 10.4], 0., 1.1, 185.),
            ("cask", [-3.2, 10.6], 0., 1., 0.),
            ("canvas_bundle", [5.6, 10.4], 0., 1., 180.),
            ("flour_sacks", [10.5, 3.4], 0., 1., 265.),
            ("crate_prop", [-10.5, 4.6], 0., 1., 95.),
        ],
    ),
    ("pledge_store", &[(SEIZED, [3.4, -3.3], 0., 1., 320.), (SEIZED, [3.9, 3.4], 0., 0.85, 230.), (SEIZED, [-3.6, 3.7], 0., 0.8, 140.)]),
    ("oil_cellar", &[("cask", [2.9, -9.6], 0., 1., 0.), ("cask", [-3., -9.4], 0., 1., 30.), ("crate_prop", [10.6, 6.9], 0., 1., 210.)]),
    ("lamp_still", &[(STILL, [0.7, -3.0], 0., 1., 5.), ("cask", [3.7, 1.6], 0., 1., 0.), ("crate_prop", [-3.7, 1.4], 0., 1., 70.)]),
    (
        "debtors_gate",
        &[
            (LECTERN, [8.0, -5.0], 0., 1.1, 285.),
            ("den_bench", [-1.5, -6.], 0., 1.1, 90.),
            ("den_bench", [-5., -6.2], 0., 1.1, 90.),
            ("den_bench", [-1.5, 6.], 0., 1.1, 90.),
            ("den_bench", [-5., 6.2], 0., 1.1, 90.),
            (SEIZED, [-10.0, -9.2], 0., 1., 40.),
            (SEIZED, [-9.6, 9.2], 0., 0.9, 140.),
            ("crate_prop", [-7.0, -10.5], 0., 1., 5.),
            ("canvas_bundle", [-6.4, 10.4], 0., 1., 175.),
            ("cask", [2.6, 10.6], 0., 1., 0.),
        ],
    ),
    ("paid_room", &[("den_chair", [2.6, 2.4], 0., 1., 230.), ("den_table", [3.3, 0.8], 0., 1., 90.)]),
    (
        "lantern_pit",
        &[
            (SHACK, [-4.35, 0.], 7.3, 1., 90.),
            (SHACK, [4.35, 0.6], 7.75, 1., 270.),
            (SHACK, [-8.2, 3.6], 4.4, 1., 0.),
            (SHACK, [8., -3.6], 4.9, 1., 180.),
        ],
    ),
];

/// The houses one can go into, the street before them, the way out of their door along z, and
/// whether anybody lives there.
const HOUSES: [(&str, &str, f32, bool); 6] = [
    ("number_two", "halfpenny_west", 1., true),
    ("number_four", "halfpenny_mid", 1., false),
    ("number_six", "halfpenny_east", 1., true),
    ("number_three", "halfpenny_west", -1., true),
    ("number_five", "halfpenny_mid", -1., true),
    ("number_seven", "halfpenny_east", -1., true),
];
/// The fronts between them that nobody can go in at: x on the map, the way out along z, half as
/// wide as they are.
const BLIND: [(f32, f32, f32); 5] = [(-1557.6, 1., 3.2), (-1518.4, 1., 2.9), (-1546.4, -1., 3.3), (-1517.7, -1., 2.6), (-1530.9, 1., 0.)];
/// The middle of the street along z, and where lanterns and washing hang across it.
const ROW_Z: f32 = 3580.;
const STRINGS: [f32; 5] = [-1556.6, -1541.4, -1528.9, -1516.6, -1508.4];
const LINES: [(f32, f32); 4] = [(-1545.0, 5.3), (-1533.2, 5.0), (-1520.6, 5.4), (-1505.4, 5.1)];

fn oak() -> Color {
    rgb(150, 120, 92)
}
fn amber() -> Color {
    rgb(255, 186, 104)
}
fn paper(rng: &mut Rng) -> Color {
    rgb(226, 212, 176).lerp(rgb(178, 156, 116), rng.f32())
}
fn brass() -> Color {
    rgb(206, 158, 82)
}
fn lamplight() -> Glow {
    Glow { pane: rgb(255, 168, 74), flame: rgb(255, 178, 88), window: rgb(255, 172, 92), lantern: amber() }
}

/// The light of a prop at scale 1: where, how strong and how far.
fn lights(prop: &str) -> &'static [([f32; 3], f32, f32)] {
    match prop {
        BOOTH => &[([0., 2.2, 0.9], 9., 8.)],
        DESK => &[([0., 2.3, 0.7], 5., 6.5)],
        LECTERN => &[([0., 2.3, 0.7], 8., 8.)],
        STILL => &[([-0.5, 0.7, 1.4], 9., 8.)],
        SHACK => &[([0., 2.6, 1.9], 11., 11.)],
        _ => &[],
    }
}

/// Puts the table's props among those the place's looks name.
pub(crate) fn dress(w: &Warren, d: &mut Dressing) {
    for (id, stands) in ROOMS {
        let Ok(room) = Room::of(w, id) else { continue };
        let turn = room.place();
        d.places.extend(stands.iter().map(|&(prop, [x, z], up_m, scale, yaw_deg)| {
            let at = own(&room, Vec3::new(x, 0., z));
            Dress {
                chamber: Some((*id).into()),
                prop: prop.into(),
                at: [at.x / room.size.x, at.z / room.size.z],
                yaw_deg: yaw_deg - turn.yaw_degrees,
                scale,
                draught_m: None,
                up_m,
                pitch_deg: 0.,
                hung: false,
                roll_deg: 0.,
            }
        }));
    }
}

/// How many props [`dress`] adds: their places are tested here.
#[cfg(test)]
pub(crate) fn stands() -> usize {
    ROOMS.iter().map(|(_, s)| s.len()).sum()
}

/// A spot given along the map's axes from the room's middle, in the room's own frame.
fn own(room: &Room, off: Vec3) -> Vec3 {
    room.place().to_matrix().inverse().transform_vector3(off)
}

pub(super) fn furnish(k: &mut Works) -> EngineResult<()> {
    for (id, stands) in ROOMS {
        let room = k.room(id)?;
        for &(prop, [x, z], up, scale, yaw) in *stands {
            for &(off, power, reach) in lights(prop) {
                let Some(foot) = room.floor(own(&room, Vec3::new(x, 0., z))) else {
                    return Err(bad(format!("{prop} at {x}, {z} in {id} needs a floor")));
                };
                let foot = room.place().to_matrix().transform_point3(foot) + Y * up;
                let at = Place::new(foot.x, foot.y, foot.z).with_yaw_deg(yaw).to_matrix().transform_point3(Vec3::from_array(off) * scale);
                k.light(Lamp::point(at, amber(), power * scale, reach * scale).shadows(false));
            }
        }
    }
    // Houses stand in daub, everything else in the stone of the sewers.
    let sewers = std::mem::replace(&mut k.stone, ("marsh_daub", 4.4));
    for (id, street, out, lived_in) in HOUSES {
        front(k, id, street, Z * out, lived_in.then(lamplight))?;
        home(k, id, Z * out)?;
    }
    row(k)?;
    counting_houses(k)?;
    k.stone = sewers;
    barrier(k)?;
    scales(k)?;
    vats(k)?;
    gate(k)?;
    bridge(k)
}

/// A bill on a wall: `out` is the way it looks. Some have a seal.
fn bill(m: &mut Casting, p: Vec3, out: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let tip = rng.range([-0.16, 0.16]);
    let side = Y.cross(out).normalize();
    let axes = [side + Y * tip, Y - side * tip, out].map(Vec3::normalize);
    let half = Vec3::new(rng.range([0.11, 0.17]), rng.range([0.16, 0.24]), 0.006);
    block(&mut m.cloth, p + out * rng.range([0.008, 0.02]), axes, half, paper(rng), SAWN, rng)?;
    if rng.f32() < 0.4 {
        boss(&mut m.cloth, p + out * 0.024 - axes[1] * half.y * 0.6 + axes[0] * half.x * 0.4, 0.024, rgb(150, 34, 30))?;
    }
    Ok(())
}

/// `n` bills over a piece of wall: its middle, half its width and height. On bare rock
/// each one is pasted where the rock is.
fn bills(m: &mut Casting, rock: Option<&Room>, mid: Vec3, out: Vec3, [wide, high]: [f32; 2], n: usize, rng: &mut Rng) -> EngineResult<()> {
    let side = Y.cross(out).normalize();
    for i in 0..n {
        let x = ((i as f32 + rng.range([0.2, 0.8])) / n as f32 * 2. - 1.) * wide;
        let p = mid + side * x + Y * rng.range([-high, high]);
        let p = match rock {
            Some(room) => match room.wall(p + out * 0.9, -out, 1.6) {
                Some(p) => p,
                None => continue,
            },
            None => p,
        };
        bill(m, p, out, rng)?;
    }
    Ok(())
}

/// The rooms of the collectors, and the one whose people are gone.
fn home(k: &mut Works, id: &str, out: Vec3) -> EngineResult<()> {
    let mut h = House::new(k.room(id)?, out);
    h.plaster(k)?;
    h.boards(k)?;
    h.beams(k)?;
    let mut g = Rng::new(h.seed(name_hash(3, id)));
    let [l, r, d] = h.walls;
    match id {
        "number_two" => {
            h.bed(-l + 0.72, 1.6, &mut g)?;
            // The coats of the people whose boots these are.
            let rail = |s: &House, b: f32| s.on.at(r - 0.12, 2.05, b);
            let (from, to) = (rail(&h, -1.6), rail(&h, 1.9));
            h.m.joist(from, to, 0.07, oak())?;
            for (i, tint) in [rgb(92, 72, 52), rgb(112, 58, 48), rgb(66, 78, 88), rgb(120, 108, 76)].into_iter().enumerate() {
                h.hang(r - 0.24, -1.25 + i as f32 * 0.86, 2.0, [0.5, 1.15 + 0.1 * (i % 2) as f32], tint)?;
            }
            h.shelves(0.9, 0.9, 0.9, 3, &mut g)?;
        }
        "number_six" => {
            h.bed(-l + 0.72, 1.4, &mut g)?;
            let b = d - 1.0;
            h.table([0.3, b], [0.95, 0.45], 0.82, oak(), &mut g)?;
            h.stool(0.3, b - 0.9)?;
            h.bowl(0.75, 0.82, b, 0.14, rgb(150, 138, 120))?;
            let foot = h.on.at(-0.1, 0.82, b);
            balance(&mut h.m, foot, h.on.along, 0.5, 0.12)?;
        }
        "number_three" => {
            h.bed(r - 0.72, 1.4, &mut g)?;
            let b = d - 0.9;
            h.table([-1.4, b], [0.8, 0.4], 0.8, oak(), &mut g)?;
            h.stool(-1.4, b - 0.85)?;
            let (along, back) = (h.on.along, h.on.back);
            let at = [h.on.at(-0.4, 2.1, d), h.on.at(-l, 2.0, 0.6), h.on.at(r, 2.6, 0.4)];
            for (mid, look, wide) in [(at[0], -back, 2.7), (at[1], along, 2.2), (at[2], -along, 2.2)] {
                bills(&mut h.m, None, mid + look * 0.03, look, [wide, 0.75], 22, &mut g)?;
            }
        }
        "number_five" => {
            h.shelves(-1.7, 1.0, 0.8, 4, &mut g)?;
            h.stool(1.0, 0.8)?;
        }
        "number_seven" => {
            h.table([1.9, d - 0.55], [0.8, 0.3], 0.86, oak(), &mut g)?;
            let foot = h.on.at(1.9, 0.86, d - 0.55);
            for i in 0..5 {
                let p = foot + h.on.along * (i as f32 * 0.28 - 0.56);
                h.m.joist(p + Y * 0.02 - h.on.back * 0.14, p + Y * 0.02 + h.on.back * 0.16, 0.03, old_iron())?;
            }
        }
        // To let: a nail where the lamp hung, and the wide hearth that is their front door.
        _ => {
            for s in BOTH {
                h.piece([s * 2.32, 1.25, d - 0.12], [0.2, 1.25, 0.24], dimmed(oak(), 0.5), &mut g)?;
                h.stop([s * 2.32, 1.25, d - 0.12], [0.2, 1.25, 0.24]);
            }
            h.piece([0., 2.62, d - 0.12], [2.6, 0.14, 0.32], dimmed(oak(), 0.6), &mut g)?;
            bills(&mut h.m, None, h.on.at(-l, 1.9, 0.) + h.on.along * 0.03, h.on.along, [0.8, 0.3], 3, &mut g)?;
            h.m.lamps.push((h.on.at(0., 2.4, 0.4), rgb(150, 160, 176), 0.6, 8.));
        }
    }
    match id {
        "number_four" => {}
        "number_seven" => h.lamp(0., 1.65, rgb(255, 214, 160), 2.6)?,
        _ => h.lamp(0.6, 0.9, amber(), 2.3)?,
    }
    h.done(k)
}

/// The tally house, the store of what was taken, and the room of the paid.
fn counting_houses(k: &mut Works) -> EngineResult<()> {
    for (id, out) in [("tally_house", -Z), ("pledge_store", Z), ("paid_room", -X)] {
        let mut h = House::new(k.room(id)?, out);
        let mut g = Rng::new(h.seed(91 + id.len() as u64));
        let [l, r, d] = h.walls;
        h.boards(k)?;
        h.beams(k)?;
        let (a, half) = if id == "paid_room" { (-l + 1.9, 1.2) } else { (r - 1.8, 1.2) };
        if id != "tally_house" {
            let b = h.shelves(a, half, 0.5, 5, &mut g)?;
            for i in 0..5 {
                h.books([a - half + 0.1, a + half - 0.1], 0.5 + i as f32 * 0.55, b, &mut g)?;
            }
        } else {
            let look = -h.on.back;
            bills(&mut h.m, Some(&h.room), h.on.at(0., 2.5, d - 0.05), look, [4.6, 0.8], 30, &mut g)?;
        }
        h.lamp(0.4, 0.8, amber(), 2.8)?;
        h.done(k)?;
    }
    Ok(())
}

/// What stands and hangs between the houses: fronts nobody opens, washing, bills.
fn row(k: &mut Works) -> EngineResult<()> {
    let room = k.room("number_four")?;
    let at = |x: f32, y: f32, z: f32| Vec3::new(x - room.mid.x, y, z - room.mid.z);
    let mut m = Casting::default();
    let mut parts = Parts::default();
    for (x, out, half) in BLIND.into_iter().filter(|b| b.2 > 0.) {
        let out = Z * out;
        let from = at(x, 1.8, ROW_Z);
        let near = BOTH.iter().filter_map(|s| room.wall(from + X * *s * half * 0.8, -out, 20.)).map(|p| p.dot(out)).reduce(f32::max);
        let near = near.ok_or_else(|| bad(format!("no wall for a front at {x} in Halfpenny Row")))?;
        let foot = from.with_y(-0.1) + out * (near + 0.45 - from.dot(out));
        let f = Front { foot, side: Y.cross(out), up: Y, out, half, storeys: [k.rng.range([3.0, 3.3]), k.rng.range([2.5, 2.8])] };
        m.blind_front(&f, &mut parts, &mut k.rng)?;
        bills(&mut m, None, f.at(0., 1.5, 0.14), out, [half * 0.8, 0.5], 7, &mut k.rng)?;
    }
    stone_of(k.stone.0, k.stone.1, &mut parts.daub)?;
    k.show(parts.daub, vec![room.place()]);
    for (i, (x, y)) in LINES.into_iter().enumerate() {
        let ends = [-1., 1.].map(|s| room.wall(at(x, y, ROW_Z), Z * s, 14.).map(|p| p + Z * s * 0.3));
        let [Some(a), Some(b)] = ends else {
            return Err(bad(format!("no walls for the washing at {x} in Halfpenny Row")));
        };
        washing(&mut m, a, b, i, &mut k.rng)?;
    }
    for (i, x) in STRINGS.into_iter().enumerate() {
        let ends = [-1., 1.].map(|s| room.wall(at(x, 6.2, ROW_Z), Z * s, 14.).map(|p| p + Z * s * 0.3));
        let [Some(a), Some(b)] = ends else {
            return Err(bad(format!("no walls for the lanterns at {x} in Halfpenny Row")));
        };
        let middle = string(&mut m, a, b, 1.0, 6, i)?;
        m.lamps.push((middle, amber(), 16., 13.));
    }
    // Unpaid bills, most of them where the houses stand.
    let street = at(-1532., 0., ROW_Z);
    for side in BOTH {
        fallen(&mut m, &room, [street.x, street.z + side * 4.6], [26., 1.8], 70, &mut k.rng)?;
    }
    fallen(&mut m, &room, [street.x, street.z], [26., 3.], 30, &mut k.rng)?;
    k.lay(m, vec![room.place()])
}

/// A line of washing between two walls. Half of it has a ticket on it.
fn washing(m: &mut Casting, a: Vec3, b: Vec3, seed: usize, rng: &mut Rng) -> EngineResult<()> {
    const SAG_M: f32 = 0.5;
    let on = |t: f32| a.lerp(b, t) - Y * SAG_M * 4. * t * (1. - t);
    const N: usize = 14;
    for i in 0..N {
        let [t, u] = [i, i + 1].map(|i| i as f32 / N as f32);
        beam(&mut m.enamel, on(t), on(u), 0.022, rgb(150, 132, 100))?;
    }
    let way = (b - a).normalize();
    let mut t = 0.16;
    let mut i = seed;
    while t < 0.82 {
        let tint = [rgb(196, 186, 160), rgb(122, 62, 52), rgb(84, 98, 108), rgb(150, 128, 84), rgb(92, 104, 74)][i % 5];
        let (wide, long) = (rng.range([0.24, 0.42]), rng.range([0.5, 1.0]));
        let c = on(t) - Y * long * 0.5;
        let side = (way + Y.cross(way) * rng.range([-0.12, 0.12])).normalize();
        block(&mut m.cloth, c, [side, Y, side.cross(Y)], Vec3::new(wide, long * 0.5, 0.012), tint, SAWN, rng)?;
        t += (wide * 2. + rng.range([0.12, 0.5])) / a.distance(b);
        i += 1;
    }
    Ok(())
}

/// The striped pole at the toll gate, up for as long as somebody has just paid.
fn barrier(k: &mut Works) -> EngineResult<()> {
    let room = k.room("toll_gate")?;
    let mut m = Casting::default();
    let foot = room.floor(Vec3::new(1.4, 0., -3.6)).ok_or_else(|| bad("the toll pole needs a floor"))?;
    let head = foot + Y * 1.25;
    beam(&mut m.enamel, foot - Y * 0.2, head + Y * 0.12, 0.2, dimmed(oak(), 0.7))?;
    let way = Vec3::new(-0.62, 1.0, 0.44).normalize();
    for i in 0..9 {
        let tint = if i % 2 == 0 { rgb(214, 160, 58) } else { rgb(44, 40, 38) };
        beam(&mut m.enamel, head + way * (i as f32 * 0.42 - 0.6), head + way * ((i + 1) as f32 * 0.42 - 0.6), 0.11, tint)?;
    }
    boss(&mut m.bronze, head - way * 0.62, 0.17, old_iron())?;
    m.stops.push((foot + Y * 0.7, Vec3::new(0.16, 0.7, 0.16)));
    k.lay(m, vec![room.place()])
}

/// A pair of scales on a table or a plinth: `s` is its size, `tip` how far the beam leans.
fn balance(m: &mut Casting, foot: Vec3, along: Vec3, s: f32, tip: f32) -> EngineResult<()> {
    let c = brass();
    let square = along.cross(Y);
    lathe(&mut m.bronze, foot, [Y, along], &[(0., 0.34 * s, 0.), (0.06 * s, 0.34 * s, 0.), (0.1 * s, 0.12 * s, 0.), (0.16 * s, 0.075 * s, 0.), (1.0 * s, 0.05 * s, 0.), (1.06 * s, 0.09 * s, 0.), (1.12 * s, 0., 0.)], 14, |_| c)?;
    let top = foot + Y * s * 1.04;
    let arm = (along + Y * tip).normalize() * s * 0.62;
    beam(&mut m.bronze, top - arm, top + arm, 0.055 * s, c)?;
    for e in BOTH {
        let end = top + arm * e;
        let pan = end - Y * 0.58 * s;
        for i in 0..3 {
            let a = i as f32 * TAU / 3.;
            let rim = pan + (along * a.cos() + square * a.sin()) * 0.25 * s;
            beam(&mut m.bronze, end, rim, 0.012 * s, dimmed(c, 0.7))?;
        }
        lathe(&mut m.bronze, pan, [Y, along], &[(-0.07 * s, 0., 0.), (-0.06 * s, 0.13 * s, 0.), (0., 0.27 * s, 0.), (0.012 * s, 0.27 * s, 0.), (-0.03 * s, 0.13 * s, 0.), (-0.035 * s, 0., 0.)], 18, |_| c)?;
    }
    Ok(())
}

/// The false scales: twice as high as a house door, on three steps, one pan full of what
/// people brought and still too light.
fn scales(k: &mut Works) -> EngineResult<()> {
    const HIGH: f32 = 6.2;
    let room = k.room("false_scales")?;
    let mut m = Casting::default();
    let foot = room.floor(Vec3::new(1.2, 0., 6.4)).ok_or_else(|| bad("the scales need a floor"))?;
    for (i, r) in [1.9, 1.5, 1.15].into_iter().enumerate() {
        let y = i as f32 * 0.24;
        lathe(&mut m.stone, foot + Y * y, [Y, X], &[(-0.2, r, 0.), (0.21, r, 0.), (0.24, r - 0.04, 0.), (0.24, 0., 0.)], 10, |_| rgb(206, 198, 184))?;
    }
    m.stops.push((foot + Y * 0.36, Vec3::new(1.5, 0.36, 1.5)));
    m.stops.push((foot + Y * 2.2, Vec3::new(0.4, 2.2, 0.4)));
    let base = foot + Y * 0.7;
    balance(&mut m, base, X, HIGH, -0.13)?;
    // The gold in the light pan is a skin of coins over a horseshoe; the loaded pan hangs lower.
    let arm = Vec3::new(1., -0.13, 0.).normalize() * HIGH * 0.62;
    for (e, n) in [(-1., 26), (1., 16)] {
        let pan = base + Y * HIGH * 1.04 + arm * e - Y * 0.58 * HIGH;
        for i in 0..n {
            let a = i as f32 * 2.4;
            let r = 0.85 * (i as f32 / n as f32).sqrt();
            let p = pan + Vec3::new(a.cos() * r, 0.02 + 0.28 * (1. - r), a.sin() * r);
            if e < 0. {
                boss(&mut m.bronze, p, k.rng.range([0.12, 0.2]), rgb(236, 186, 84))?;
            } else {
                block(&mut m.enamel, p, super::hewn::axes(i as f32 * 40.), Vec3::new(0.24, 0.17, 0.2), dimmed(oak(), k.rng.range([0.5, 1.])), SAWN, &mut k.rng)?;
            }
        }
        for i in 0..8 {
            let a = i as f32 * TAU / 8.;
            boss(&mut m.bronze, pan + Vec3::new(a.cos() * 1.6, 0.05, a.sin() * 1.6), 0.07, brass())?;
        }
    }
    let top = base + Y * HIGH * 1.1;
    let roof = super::works::roof_over(&room, foot.x, foot.z);
    m.chain(Vec3::new(foot.x, roof + 0.3, foot.z), top, 0.24, old_iron())?;
    // Two hanging lamps, and tickets round the tariff board that hides the store.
    for x in [-4.5, 5.6] {
        let roof = super::works::roof_over(&room, x, -1.5);
        let p = Vec3::new(x, 4.6, -1.5);
        cord(&mut m.enamel, p + Y * 0.34, Vec3::new(x, roof + 0.4, -1.5), [0., 0.02], rgb(120, 104, 80))?;
        m.lantern(p, lamplight())?;
        m.lamps.push((p - Y * 0.6, amber(), 16., 14.));
    }
    if let Some(p) = room.wall(Vec3::new(3.8, 2.2, 0.), -Z, 20.) {
        bills(&mut m, Some(&room), p + Z * 0.05, Z, [1.3, 0.7], 9, &mut k.rng)?;
    }
    if let Some(p) = room.wall(Vec3::new(-3.8, 2.2, 0.), -Z, 20.) {
        bills(&mut m, Some(&room), p + Z * 0.05, Z, [1.3, 0.7], 9, &mut k.rng)?;
    }
    fallen(&mut m, &room, [0., 0.], [10., 10.], 70, &mut k.rng)?;
    k.lay(m, vec![room.place()])
}

/// The great vats of the oil cellar, black to the hoops.
fn vats(k: &mut Works) -> EngineResult<()> {
    let room = k.room("oil_cellar")?;
    let mut m = Casting::default();
    for (x, z, out) in [(-7.6, -8.3, Z), (7.6, -8.3, Z), (-7.4, 8.3, -Z), (-1.6, 8.6, -Z), (4.4, 8.3, -Z)] {
        let p = room.floor(Vec3::new(x, 0., z)).ok_or_else(|| bad(format!("a vat at {x}, {z} needs a floor")))?;
        tun(k, &mut m, p, out, [1.95, 4.2], false)?;
    }
    for (x, z) in [(-4.6, -5.4), (5.2, 5.4)] {
        let roof = super::works::roof_over(&room, x, z);
        let p = Vec3::new(x, 3.7, z);
        cord(&mut m.enamel, p + Y * 0.34, Vec3::new(x, roof + 0.4, z), [0., 0.02], rgb(120, 104, 80))?;
        m.lantern(p, lamplight())?;
        m.lamps.push((p - Y * 0.5, amber(), 9., 11.));
    }
    k.lay(m, vec![room.place()])
}

/// The debtors' gate: two pillars and a gable of marble round a slab that has no handle, and
/// more bills than wall.
fn gate(k: &mut Works) -> EngineResult<()> {
    let room = k.room("debtors_gate")?;
    let wall = room.wall(Vec3::new(4., 2., 3.6), X, 20.).ok_or_else(|| bad("the debtors' gate needs a wall"))?.x;
    let mut marble = Casting::default();
    let mut m = Casting::default();
    let pale = rgb(226, 224, 214);
    for s in BOTH {
        let foot = Vec3::new(wall - 0.35, 0., s * 3.1);
        lathe(&mut marble.stone, foot, [Y, X], &[(-0.3, 0.72, 0.), (0.22, 0.72, 0.), (0.34, 0.56, 0.), (0.42, 0.5, 0.03), (4.9, 0.43, 0.03), (5.0, 0.5, 0.), (5.16, 0.66, 0.), (5.4, 0.66, 0.), (5.4, 0., 0.)], 20, |_| pale)?;
        m.stops.push((foot + Y * 2.6, Vec3::new(0.6, 2.6, 0.6)));
        bills(&mut m, Some(&room), Vec3::new(wall - 0.04, 2.1, s * 6.6), -X, [2.6, 1.1], 34, &mut k.rng)?;
        // A green lamp on a bracket: his office is open.
        let hook = foot + Y * 3.4 - X * 0.42;
        beam(&mut m.bronze, hook, hook - X * 0.62, 0.06, old_iron())?;
        let green = Glow { pane: rgb(120, 220, 150), flame: rgb(130, 232, 160), window: rgb(120, 220, 150), lantern: rgb(130, 232, 164) };
        m.lantern(hook - X * 0.5 - Y * 0.37, green)?;
        m.lamps.push((hook - X * 1.1 - Y * 0.5, rgb(140, 236, 172), 14., 13.));
    }
    let lintel = Vec3::new(wall - 0.3, 5.68, 0.);
    block(&mut marble.stone, lintel, [X, Y, Z], Vec3::new(0.62, 0.3, 4.0), pale, SAWN, &mut k.rng)?;
    for (y, half) in [(6.12, 3.7), (6.42, 2.6), (6.72, 1.4)] {
        block(&mut marble.stone, lintel.with_y(y), [X, Y, Z], Vec3::new(0.5, 0.16, half), dimmed(pale, 0.94), SAWN, &mut k.rng)?;
    }
    // The seal: a coin with a hole where the face was.
    hoop(&mut m.bronze, lintel - X * 0.66, Y, Z, 0.24, 0.07, brass())?;
    finish::marble()?.apply_scaled(&mut marble.stone, 0.4)?;
    k.show(std::mem::take(&mut marble.stone), vec![room.place()]);
    // Chandelier of keys: every debtor's front door.
    let roof = super::works::roof_over(&room, -2.6, 0.);
    let ring = Vec3::new(-2.6, 4.9, 0.);
    hoop(&mut m.bronze, ring, X, Z, 1.2, 0.07, old_iron())?;
    for i in 0..3 {
        let a = i as f32 * TAU / 3.;
        beam(&mut m.bronze, ring + Vec3::new(a.cos() * 1.2, 0., a.sin() * 1.2), ring + Y * 1.6, 0.03, old_iron())?;
    }
    m.chain(Vec3::new(ring.x, roof + 0.3, 0.), ring + Y * 1.55, 0.16, old_iron())?;
    for i in 0..26 {
        let a = i as f32 * TAU / 26.;
        let p = ring + Vec3::new(a.cos() * 1.2, -0.03, a.sin() * 1.2);
        let long = k.rng.range([0.24, 0.6]);
        beam(&mut m.bronze, p, p - Y * long, 0.016, old_iron())?;
        beam(&mut m.bronze, p - Y * long, p - Y * (long + 0.2), 0.045, dimmed(brass(), k.rng.range([0.5, 1.])))?;
    }
    m.lamps.push((ring - Y * 0.6, amber(), 11., 13.));
    k.lay(m, vec![room.place()])
}

/// Lanterns on a string that hangs `sag` metres deep, `n` of them, and the light they give.
fn string(m: &mut Casting, a: Vec3, b: Vec3, sag: f32, n: usize, turn: usize) -> EngineResult<Vec3> {
    let on = |t: f32| a.lerp(b, t) - Y * sag * 4. * t * (1. - t);
    for i in 0..16 {
        beam(&mut m.enamel, on(i as f32 / 16.), on((i + 1) as f32 / 16.), 0.03, rgb(120, 104, 80))?;
    }
    for i in 0..n {
        let p = on((i + 1) as f32 / (n + 1) as f32);
        let tint = [rgb(255, 178, 88), rgb(255, 122, 70), rgb(255, 206, 120)][(i + turn) % 3];
        beam(&mut m.bronze, p, p - Y * 0.16, 0.02, old_iron())?;
        lathe(&mut m.light, p - Y * 0.3, [Y, X], &[(-0.17, 0.05, 0.), (-0.1, 0.12, 0.), (0.06, 0.13, 0.), (0.15, 0.05, 0.)], 8, |_| tint)?;
    }
    Ok(on(0.5) - Y * 0.5)
}

/// Strings of lanterns over the pit, from the pillars to both ends of the bridge.
fn bridge(k: &mut Works) -> EngineResult<()> {
    const HIGH: f32 = 14.2;
    let room = k.room("lantern_pit")?;
    let mut m = Casting::default();
    for (n, (from, to)) in [([-6.6, -1.2], [-3.4, -13.6]), ([-6.6, 1.2], [-3.2, 13.6]), ([6.6, -1.2], [3.4, -13.6]), ([6.6, 1.2], [3.2, 13.6])].into_iter().enumerate() {
        let [a, b] = [from, to].map(|[x, z]| Vec3::new(x, HIGH, z));
        // Both ends are looked for, so that no string ends in the air.
        let b = room.wall(a.lerp(b, 0.5), (b - a).normalize(), 20.).ok_or_else(|| bad("a string of lanterns has no far wall"))? + (b - a).normalize() * 0.3;
        let a = room.wall(a.lerp(b, 0.4), (a - b).normalize(), 20.).ok_or_else(|| bad("a string of lanterns has no pillar"))? + (a - b).normalize() * 0.3;
        let middle = string(&mut m, a, b, 1.15, 4, n)?;
        m.lamps.push((middle, amber(), 9., 12.));
    }
    k.lay(m, vec![room.place()])
}

/// `n` bills that somebody threw away: the middle of the piece of floor, and half of it.
fn fallen(m: &mut Casting, room: &Room, mid: [f32; 2], half: [f32; 2], n: usize, rng: &mut Rng) -> EngineResult<()> {
    for _ in 0..n {
        let [x, z] = [0, 1].map(|i| mid[i] + rng.range([-1., 1.]) * half[i]);
        let Some(p) = room.floor(Vec3::new(x, 0., z)) else { continue };
        let along = Vec3::new(rng.range([-1., 1.]), 0., rng.range([-1., 1.])).normalize_or(X);
        let size = Vec3::new(rng.range([0.11, 0.17]), rng.range([0.16, 0.24]), 0.006);
        block(&mut m.cloth, p + Y * 0.012, [along.cross(Y), along, Y], size, dimmed(paper(rng), 0.8), SAWN, rng)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stands_in_the_below_market_keeps_off_the_ways() {
        let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "underways").unwrap();
        let mut wrong = vec![];
        for (id, stands) in ROOMS {
            let room = Room::of(&w, id).unwrap();
            for &(prop, [x, z], up, ..) in stands.iter().filter(|s| s.0 != "den_rug" && s.2 == 0.) {
                let at = own(&room, Vec3::new(x, up, z));
                let berth = if [SEIZED, BOOTH, STILL].contains(&prop) { 1.1 } else { 0.5 };
                if at.x.abs() > room.size.x || at.z.abs() > room.size.z || room.on_a_way(at, berth) {
                    wrong.push(format!("{prop} at {x}, {z} in {id}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Whatever finds no wall to stand at stops the whole place from loading.
    #[test]
    #[ignore = "slow: makes every house front and all that stands in the street"]
    fn the_below_market_can_be_built() {
        let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "underways").unwrap();
        let (mut batches, mut lamps, mut solids) = Default::default();
        furnish(&mut Works::new(&w, "rubble", 3., &mut batches, &mut lamps, &mut solids)).unwrap();
        assert!(!lamps.is_empty());
    }
}
