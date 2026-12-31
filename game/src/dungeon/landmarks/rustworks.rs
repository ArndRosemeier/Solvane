//! The Rustworks (docs/dungeons/underways_rustworks.md): the machines' stalls, what they worked at,
//! the rails they keep to, and the iron overhead. The models come from tools/works_props.py; one
//! table says where they stand, for the props and for their light. A camp whose machine waits as a
//! statue stands in one of the stalls that have no dead one in them.
use super::cooper_den::old_iron;
use super::forms::beam;
use super::room::Room;
use super::works::Works;
use super::*;
use crate::dungeon::{Dress, Dressing};

/// What stands in a room: its prop, where (m from the middle), its size and how it is turned.
pub(super) type Stand = (&'static str, [f32; 2], f32, f32);

const STALL: &str = "works_stall";
const RAILS: &str = "works_rails";
/// The dead ones: a stall has a floor of iron, so they stand on it as the living do.
const COLD: [&str; 2] = ["works_hand_cold", "works_riveter_cold"];

const ROOMS: &[(&str, &[Stand])] = &[
    (
        "factory_landing",
        &[
            ("works_hand_cold", [-4.6, -3.4], 1., 40.),
            ("works_bench", [4.6, -6.2], 1., 0.),
            ("works_work_lamp", [5.6, 3.8], 1., 215.),
            ("works_pipe_wall", [-6.3, 2.2], 1., 90.),
        ],
    ),
    (
        "chain_loft",
        &[
            ("works_boiler", [-2.6, 6.6], 1., 180.),
            ("works_pipe_wall", [4.6, 8.4], 1., 180.),
            ("works_scrap", [6.2, -6.6], 1., 30.),
            ("works_work_lamp", [-6.8, -6.], 1., 40.),
            ("works_work_lamp", [6.6, 5.4], 1., 230.),
            (RAILS, [-4., 1.9], 1., 90.),
            (RAILS, [0., 1.9], 1., 90.),
            (RAILS, [4., 1.9], 1., 90.),
            ("works_bench", [0.5, -8.3], 1., 0.),
        ],
    ),
    (
        "drive",
        &[
            (STALL, [-8.6, -12.8], 1., 0.),
            ("works_hand_cold", [-8.6, -12.9], 1., 0.),
            (STALL, [-5., -12.8], 1., 0.),
            (STALL, [4.4, -12.8], 1., 0.),
            (STALL, [-2.9, 12.8], 1., 180.),
            ("works_riveter_cold", [-2.9, 12.9], 1., 180.),
            (STALL, [0.5, 12.8], 1., 180.),
            (STALL, [3.9, 12.8], 1., 180.),
            ("works_work_lamp", [-12.6, 3.9], 1., 130.),
            ("works_work_lamp", [12.2, 4.6], 1., 230.),
            ("works_pipe_wall", [-13.3, 7.6], 1., 90.),
            ("works_bench", [-10.6, 13.2], 1., 180.),
            ("works_scrap", [10.8, 11.6], 1.1, 60.),
            ("works_pipe_wall", [13.3, 8.6], 1., 270.),
            (RAILS, [-10., 2.8], 1., 90.),
            (RAILS, [-6., 2.8], 1., 90.),
            (RAILS, [-2., 2.8], 1., 90.),
            (RAILS, [2., 2.8], 1., 90.),
            (RAILS, [6., 2.8], 1., 90.),
            (RAILS, [10., 2.8], 1., 90.),
        ],
    ),
    (
        "quench",
        &[
            ("works_quench_tank", [-6.4, -5.], 1.25, 90.),
            ("works_quench_tank", [-6.4, 4.6], 1.25, 90.),
            ("works_boiler", [4.4, 7.9], 1., 180.),
            ("works_pipe_wall", [-10.4, 0.], 1., 90.),
            ("works_work_lamp", [8.2, 5.2], 1., 230.),
            ("works_work_lamp", [-2., -9.4], 1., 0.),
            ("works_pipe_wall", [-1.6, 10.4], 1., 180.),
            ("works_scrap", [1.6, -9.4], 1., 0.),
            (RAILS, [-2.6, -4.], 1., 0.),
            (RAILS, [-2.6, 0.], 1., 0.),
            (RAILS, [-2.6, 4.], 1., 0.),
        ],
    ),
    (
        "wheel_pit",
        &[
            ("works_belt_drive", [-1., -6.6], 1.2, 90.),
            (STALL, [-9.8, -3.], 1., 90.),
            ("works_hand_cold", [-9.9, -3.], 1., 90.),
            ("works_scrap", [8.2, 7.], 1.2, 20.),
            ("works_bench", [4.6, 10.1], 1., 180.),
            ("works_work_lamp", [7.2, -8.2], 1., 320.),
            ("works_work_lamp", [1.6, 8.6], 1., 190.),
            ("works_pipe_wall", [-7.6, 10.4], 1., 180.),
        ],
    ),
    (
        "belt_room",
        &[
            (STALL, [-8.4, -9.8], 1., 0.),
            ("works_hand_cold", [-8.4, -9.9], 1., 0.),
            (STALL, [-5., -9.8], 1., 0.),
            (STALL, [1.8, 9.8], 1., 180.),
            ("works_riveter_cold", [1.8, 9.9], 1., 180.),
            (STALL, [5.2, 9.8], 1., 180.),
            (STALL, [8.6, 9.8], 1., 180.),
            ("works_belt_drive", [8.4, -7.], 1., 0.),
            ("works_work_lamp", [-9.6, 8.6], 1., 140.),
            ("works_work_lamp", [-1.6, -9.6], 1., 20.),
            ("works_bench", [-10.2, -5.4], 1., 90.),
        ],
    ),
    (
        "stamping_hall",
        &[
            ("works_drop_hammer", [5.4, -6.4], 1., 0.),
            ("works_drop_hammer", [11., -6.4], 1., 0.),
            ("works_drop_hammer", [-5.4, 6.8], 1., 180.),
            ("works_drop_hammer", [-10.8, 6.8], 1., 180.),
            ("works_drop_hammer", [5.6, 7.2], 1., 180.),
            (STALL, [8.2, -12.8], 1., 0.),
            (STALL, [4.4, -12.8], 1., 0.),
            ("works_hand_cold", [4.4, -12.9], 1., 0.),
            (STALL, [-8.1, 12.8], 1., 180.),
            (STALL, [-4.7, 12.8], 1., 180.),
            ("works_riveter_cold", [-4.7, 12.9], 1., 180.),
            (STALL, [-11.5, 12.8], 1., 180.),
            ("works_gauges", [-14.4, 2.6], 1., 90.),
            ("works_pipe_wall", [12.3, -13.4], 1., 0.),
            ("works_pipe_wall", [8., 13.4], 1., 180.),
            ("works_work_lamp", [13.4, -3.9], 1., 320.),
            ("works_work_lamp", [-13.4, -1.2], 1., 60.),
            ("works_work_lamp", [3., 12.6], 1., 190.),
            ("works_work_lamp", [-4.4, -12.6], 1., 20.),
            ("works_scrap", [-8., -12.2], 1.2, 70.),
            (RAILS, [-12., 2.8], 1., 90.),
            (RAILS, [-8., 2.8], 1., 90.),
            (RAILS, [-4., 2.8], 1., 90.),
            (RAILS, [0., 2.8], 1., 90.),
        ],
    ),
    (
        "upper_gauge",
        &[
            ("works_gauges", [-6., -9.4], 1., 0.),
            ("works_gauges", [0., -9.4], 1., 0.),
            ("works_gauges", [6., -9.4], 1., 0.),
            ("works_boiler", [-13.4, 0.], 1., 90.),
            ("works_pipe_wall", [-11.6, -9.4], 1., 0.),
            ("works_work_lamp", [-9.4, 7.4], 1., 150.),
            ("works_work_lamp", [9.8, 5.8], 1., 230.),
            ("works_bench", [14., 2.6], 1., 270.),
            ("works_scrap", [-13.6, 7.], 1., 0.),
            ("works_pipe_wall", [6.4, 9.4], 1., 180.),
        ],
    ),
    (
        "smelter",
        &[
            ("works_blast_furnace", [0., 9.6], 1., 180.),
            ("works_slag_trough", [5.6, 9.8], 1., 90.),
            ("works_slag_trough", [-5.6, 9.8], 1., 90.),
            ("works_ladle_crane", [-7., 4.6], 1., 0.),
            (STALL, [-11.8, -3.6], 1., 90.),
            (STALL, [11.8, -3.6], 1., 270.),
            (STALL, [11.8, -7.2], 1., 270.),
            ("works_hand_cold", [11.9, -7.2], 1., 270.),
            ("works_work_lamp", [-11.6, 1.6], 1., 60.),
            ("works_work_lamp", [5.6, -11.6], 1., 340.),
            ("works_scrap", [9.6, -11.4], 1.2, 0.),
            ("works_pipe_wall", [-10.6, 12.4], 1., 180.),
            ("works_bench", [11.2, 12.2], 1., 180.),
        ],
    ),
    (
        "brass_flume",
        &[
            ("works_boiler", [-7.6, 1.2], 1., 90.),
            ("works_pipe_wall", [5.4, -9.4], 1., 0.),
            ("works_pipe_wall", [9.4, -3.2], 1., 270.),
            ("works_scrap", [6.6, 7.2], 1.2, 40.),
            ("works_work_lamp", [4.2, 8.8], 1., 190.),
            ("works_work_lamp", [-4., -8.8], 1., 20.),
            ("works_hand_cold", [8.6, -7.4], 1., 300.),
        ],
    ),
    (
        "foreman_office",
        &[
            ("works_tube_desk", [-5.1, 1.6], 1., 90.),
            ("works_bench", [-0.6, 4.3], 1., 180.),
            ("works_work_lamp", [4.9, -3.6], 1., 300.),
            ("works_hand_cold", [3.9, 3.8], 1., 215.),
        ],
    ),
    (
        "fitters_den",
        &[
            ("works_bunk", [-4.8, 2.2], 1., 90.),
            ("works_bunk", [0.4, 4.4], 1., 0.),
            ("works_bench", [2.4, -4.3], 1., 0.),
            ("works_work_lamp", [4.6, 3.6], 1., 230.),
        ],
    ),
    (
        "pattern_store",
        &[
            ("works_bench", [-2.4, 5.3], 1., 180.),
            ("works_scrap", [4.2, -4.], 1., 20.),
            (STALL, [0.8, -4.8], 1., 0.),
            ("works_work_lamp", [-4.8, -4.6], 1., 40.),
            ("works_drop_hammer", [3.4, 4.6], 0.62, 200.),
            ("works_riveter_cold", [-4.4, 3.6], 1., 130.),
        ],
    ),
];

/// Halls with girders from wall to wall, and how high they run (share of the room).
const GIRDERS: &[(&str, f32)] =
    &[("chain_loft", 0.72), ("quench", 0.72), ("wheel_pit", 0.74), ("belt_room", 0.72), ("stamping_hall", 0.62), ("smelter", 0.66), ("upper_gauge", 0.74), ("brass_flume", 0.72)];

/// The light of a prop at scale 1: where, its colour, how strong and how far.
fn lights(prop: &str) -> Vec<(Vec3, [u8; 3], f32, f32)> {
    const LAMP: [u8; 3] = [255, 186, 108];
    const FIRE: [u8; 3] = [255, 122, 48];
    const TEAL: [u8; 3] = [96, 232, 216];
    let at = Vec3::new;
    match prop {
        "works_work_lamp" => vec![(at(0., 2.1, 0.75), LAMP, 26., 12.)],
        "works_boiler" => vec![(at(0., 1.1, 2.5), FIRE, 16., 9.)],
        "works_blast_furnace" => vec![(at(0., 1.6, 3.7), FIRE, 60., 17.), (at(0., 5.2, 3.4), FIRE, 16., 12.)],
        "works_drop_hammer" => vec![(at(0., 1.7, 0.75), FIRE, 7., 6.5)],
        "works_ladle_crane" => vec![(at(0.5, 2.8, 0.), FIRE, 12., 8.)],
        "works_slag_trough" => vec![(at(0., 0.9, 0.), FIRE, 10., 7.5)],
        STALL => vec![(at(0., 2.5, 0.85), LAMP, 4., 5.)],
        "works_tube_desk" => vec![(at(-0.6, 1.5, 0.6), LAMP, 4., 6.)],
        "heart_lamp" => vec![(at(0., 2.35, 0.), TEAL, 22., 12.)],
        "heart_cylinder" => vec![(at(0., 2.4, 2.1), TEAL, 14., 9.)],
        "heart_valve_stand" => vec![(at(0., 1.7, 0.3), TEAL, 4., 5.)],
        "works_gauges" => vec![(at(0., 1.7, 0.7), FIRE, 4., 5.)],
        _ => vec![],
    }
}

pub(crate) fn dress(w: &Warren, d: &mut Dressing) {
    set_out(w, d, ROOMS);
}

/// Puts a table's props among those the place's looks name.
pub(super) fn set_out(w: &Warren, d: &mut Dressing, rooms: &[(&str, &[Stand])]) {
    for (id, stands) in rooms {
        let Ok(room) = Room::of(w, id) else { continue };
        d.places.extend(stands.iter().map(|&(prop, [x, z], scale, yaw_deg)| Dress {
            chamber: Some((*id).into()),
            prop: prop.into(),
            at: [x / room.size.x, z / room.size.z],
            yaw_deg,
            scale,
            draught_m: None,
            up_m: if COLD.contains(&prop) && stands.iter().any(|s| s.0 == STALL && Vec2::from(s.1).distance(Vec2::new(x, z)) < 0.5) { 0.04 } else { 0. },
            pitch_deg: 0.,
            hung: false,
            roll_deg: 0.,
        }));
    }
}

/// How many props [`dress`] adds: their places are tested here.
#[cfg(test)]
pub(crate) fn stands() -> usize {
    ROOMS.iter().map(|(_, s)| s.len()).sum()
}

/// The light of a table's lamps and fires.
pub(super) fn light_up(k: &mut Works, rooms: &[(&str, &[Stand])]) -> EngineResult<()> {
    for (id, stands) in rooms {
        let room = k.room(id)?;
        let at = room.place().to_matrix();
        for &(prop, [x, z], scale, yaw) in *stands {
            for (off, [r, g, b], power, reach) in lights(prop) {
                let Some(foot) = room.floor(Vec3::new(x, 0., z)) else {
                    return Err(bad(format!("{prop} at {x}, {z} in {id} needs a floor")));
                };
                let p = Place::new(foot.x, foot.y, foot.z).with_yaw_deg(yaw).to_matrix().transform_point3(off * scale);
                k.light(Lamp::point(at.transform_point3(p), rgb(r, g, b), power * scale, reach * scale).shadows(false));
            }
        }
    }
    Ok(())
}

/// The light of lamps and fires, and what runs overhead.
pub(super) fn furnish(k: &mut Works) -> EngineResult<()> {
    light_up(k, ROOMS)?;
    for &(id, share) in GIRDERS {
        let room = k.room(id)?;
        overhead(k, &room, share * room.size.y)?;
    }
    Ok(())
}

/// Two girders that rest in the walls, what ties them, and the shaft that once drove everything.
pub(super) fn overhead(k: &mut Works, room: &Room, y: f32) -> EngineResult<()> {
    let (sx, z) = (room.size.x + 0.35, room.size.z * 0.46);
    let mut m = Casting::default();
    let dark = old_iron();
    for s in [-1., 1.] {
        for up in [0., 0.62] {
            beam(&mut m.bronze, Vec3::new(-sx, y + up, z * s), Vec3::new(sx, y + up, z * s), 0.2, dark)?;
        }
        let n = (sx / 1.1) as i32;
        for i in -n..n {
            let (a, b) = (i as f32 * 1.1, (i + 1) as f32 * 1.1);
            let (lo, hi) = if i % 2 == 0 { (0.06, 0.56) } else { (0.56, 0.06) };
            beam(&mut m.bronze, Vec3::new(a, y + lo, z * s), Vec3::new(b, y + hi, z * s), 0.08, dark)?;
        }
    }
    for i in -1..=1 {
        let x = i as f32 * room.size.x * 0.56;
        beam(&mut m.bronze, Vec3::new(x, y - 0.17, -z - 0.25), Vec3::new(x, y - 0.17, z + 0.25), 0.18, dark)?;
        // The shaft's hangers, and a pulley beside each.
        beam(&mut m.bronze, Vec3::new(x, y - 0.12, 0.4), Vec3::new(x, y - 1.02, 0.4), 0.12, dark)?;
        let p = Vec3::new(x + 0.7, y - 0.9, 0.4);
        forms::hoop(&mut m.bronze, p, Z, Y, 0.46, 0.14, rgb(150, 108, 60))?;
        for a in 0..3 {
            let d = Vec3::new(0., (a as f32 * TAU / 6.).cos(), (a as f32 * TAU / 6.).sin()) * 0.46;
            beam(&mut m.bronze, p - d, p + d, 0.06, dark)?;
        }
    }
    beam(&mut m.bronze, Vec3::new(-sx, y - 0.9, 0.4), Vec3::new(sx, y - 0.9, 0.4), 0.13, rgb(168, 126, 70))?;
    k.lay(m, vec![room.place()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_base::flat;

    fn warren() -> Warren {
        Warren::load(&solvane_base::repo::data().join("dungeons"), "underways").unwrap()
    }

    #[test]
    fn what_stands_in_the_works_keeps_off_the_ways() {
        let w = warren();
        for (id, stands) in ROOMS {
            let room = Room::of(&w, id).unwrap();
            for &(prop, [x, z], ..) in stands.iter().filter(|s| s.0 != RAILS) {
                assert!(x.abs() < room.size.x && z.abs() < room.size.z, "{prop} at {x}, {z} in {id}");
                assert!(!room.on_a_way(Vec3::new(x, 0., z), 0.6), "{prop} at {x}, {z} in {id} stands in the way");
            }
        }
    }

    #[test]
    fn every_machine_that_waits_does_so_in_a_stall_of_its_own() {
        let w = warren();
        let text = std::fs::read_to_string(solvane_base::repo::data().join("encounters/underways.json")).unwrap();
        let file: serde_json::Value = serde_json::from_str(&text).unwrap();
        let near = |id: &str, [x, z]: [f32; 2], at: [f32; 2]| {
            let mid = w.chamber_spot(id, [0., 0.]).unwrap().0;
            flat::dist([mid[0] + x, mid[2] + z], at) < 0.4
        };
        let mut waiting = 0;
        for camp in file["camps"].as_array().unwrap().iter().filter(|c| !c["mobs"][0]["statue"].is_null() && c["mobs"][0]["creature"] != "uw_roof_sentry") {
            // (The stone watchmen are the Inverted Towers': they wait out in the open.)
            let at = [0, 1].map(|i| camp["at"][i].as_f64().unwrap() as f32);
            let mut stalls = ROOMS.iter().flat_map(|(id, s)| s.iter().map(move |s| (*id, s)));
            assert!(stalls.clone().any(|(id, s)| s.0 == STALL && near(id, s.1, at)), "{}", camp["id"]);
            assert!(!stalls.any(|(id, s)| COLD.contains(&s.0) && near(id, s.1, at)), "{} has a dead one in it", camp["id"]);
            waiting += 1;
        }
        assert!(waiting >= 8);
    }
}
