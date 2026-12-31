//! The Heart of the Machine (docs/dungeons/underways_heart.md): the great pistons, their flywheels
//! and what else still runs down there. The props come from tools/creatures/heart_machines.py and
//! tools/works_props.py, set out and lit by the table and the hands of the Rustworks.
use super::cooper_den::old_iron;
use super::forms::{beam, hoop};
use super::rustworks::{light_up, overhead, set_out, Stand};
use super::works::Works;
use super::*;
use crate::dungeon::tide::Wheel;
use crate::dungeon::{weather, Dressing};

const PIPE: &str = "heart_main_pipe";
const LAMP: &str = "heart_lamp";
const CYLINDER: &str = "heart_cylinder";
const COLD: &str = "heart_warden_cold";
const RAIL: &str = "heart_railing";

const ROOMS: &[(&str, &[Stand])] = &[
    (
        "piston_hall",
        &[
            (CYLINDER, [-11., -9.4], 1., 0.),
            (CYLINDER, [0., -9.4], 1., 0.),
            (CYLINDER, [11., -9.4], 1., 0.),
            ("works_boiler", [-15.6, 9.6], 1.1, 135.),
            (PIPE, [18.2, -1.], 1., 270.),
            (LAMP, [4.4, 12.6], 1., 0.),
            (LAMP, [-7.6, 12.6], 1., 0.),
            (LAMP, [17.4, 4.6], 1., 0.),
            ("heart_valve_stand", [-5.4, -4.7], 1., 180.),
            (COLD, [16.2, 7.6], 1.22, 250.),
        ],
    ),
    (
        "equaliser",
        &[
            (PIPE, [-2., -11.3], 1., 0.),
            (PIPE, [12.3, 7.6], 0.8, 270.),
            (LAMP, [-11.4, -9.8], 1., 0.),
            (LAMP, [10.8, -9.8], 1., 0.),
            ("heart_valve_stand", [6.4, -9.6], 1., 0.),
            (COLD, [-11.4, 9.6], 1.22, 130.),
        ],
    ),
    (
        "bleed_valve",
        &[
            (CYLINDER, [-9.6, -7.4], 0.95, 50.),
            ("works_boiler", [8.8, -7.6], 1., 315.),
            (PIPE, [-12.3, 2.4], 1., 90.),
            (LAMP, [5.6, 10.8], 1., 0.),
            (LAMP, [-4.8, -10.8], 1., 0.),
            ("works_scrap", [9.4, 10.2], 1., 40.),
        ],
    ),
    (
        "flood_works",
        &[
            (CYLINDER, [-1.6, -12.], 1.1, 0.),
            (CYLINDER, [-14.8, 10.8], 1.1, 135.),
            (CYLINDER, [11.4, 11.], 1.1, 225.),
            ("works_boiler", [6., -12.], 1.15, 0.),
            ("works_boiler", [-7.6, -12.2], 1.15, 0.),
            (PIPE, [18.2, -4.4], 1., 270.),
            (LAMP, [-17.4, -8.], 1.1, 0.),
            (LAMP, [-9.6, 13.4], 1.1, 0.),
            (LAMP, [17., 1.4], 1.1, 0.),
            ("heart_valve_stand", [-15.6, 4.6], 1., 90.),
        ],
    ),
    (
        "heart",
        &[
            (LAMP, [-13.6, 9.4], 1.2, 0.),
            (LAMP, [13.6, 9.4], 1.2, 0.),
            (RAIL, [-4.6, 3.], 1., 90.),
            (RAIL, [-4.6, 5.], 1., 90.),
            (RAIL, [4.6, 3.], 1., 90.),
            (RAIL, [4.6, 5.], 1., 90.),
            (PIPE, [-16.2, 1.], 1., 90.),
            (PIPE, [16.2, 1.], 1., 270.),
            (COLD, [-9.6, 13.8], 1.22, 150.),
            (COLD, [9.6, 13.8], 1.22, 210.),
        ],
    ),
    (
        "hammer",
        &[
            ("works_drop_hammer", [-8.6, 9.6], 1.5, 180.),
            ("works_drop_hammer", [8., 9.8], 1.5, 180.),
            ("works_boiler", [10.4, -8.6], 1.1, 315.),
            (PIPE, [13.2, 0.4], 1., 270.),
            (LAMP, [0., 12.4], 1.1, 0.),
            ("works_work_lamp", [-11., -2.], 1., 60.),
            ("works_scrap", [-11.6, 3.4], 1.3, 20.),
            ("works_bunk", [5.6, -12.], 1.5, 0.),
        ],
    ),
    (
        "waste_weir",
        &[
            (PIPE, [0., 12.3], 1., 180.),
            (PIPE, [-7., -12.3], 1., 0.),
            (PIPE, [12.3, -4.4], 1., 270.),
            ("works_scrap", [-9.6, 9.4], 1.3, 0.),
            ("works_scrap", [9., -10.], 1.1, 80.),
            (LAMP, [-11.2, -4.6], 1., 0.),
            (LAMP, [7.4, 11.2], 1., 0.),
            (COLD, [-8.4, -9.2], 1.22, 40.),
        ],
    ),
    (
        "overseers_box",
        &[
            ("works_tube_desk", [-0.4, 3.9], 0.9, 180.),
            ("works_gauges", [-3.4, 4.2], 0.8, 180.),
            (LAMP, [3.8, 3.9], 0.85, 0.),
        ],
    ),
    (
        "lost_stores",
        &[
            ("works_scrap", [-3.4, -3.8], 1., 10.),
            (COLD, [0.6, 4.4], 1.22, 180.),
            (COLD, [3.2, 4.4], 1.22, 195.),
            ("works_bench", [2.6, -4.8], 1., 0.),
            (LAMP, [-4.8, -0.6], 0.9, 0.),
        ],
    ),
    (
        "makers_cell",
        &[
            ("works_tube_desk", [-1., -3.6], 0.9, 0.),
            ("works_bunk", [4.4, 1.6], 1., 270.),
            (LAMP, [-4.6, -2.8], 0.9, 0.),
            (COLD, [2.6, -3.6], 0.62, 340.),
        ],
    ),
];

/// One stroke of the great machine (s). Everything down here keeps its time.
const STROKE_S: f32 = 6.4;
/// How high a cylinder stands, where its rod comes out.
const TOP_M: f32 = 4.2;
/// The flywheels between the pistons: from the middle of their room, and how far they reach.
const FLYWHEELS: [f32; 2] = [-5.5, 5.5];
const FLYWHEEL_M: f32 = 3.1;
const FLYWHEEL_Z: f32 = -10.2;

fn bronze() -> Color {
    rgb(166, 112, 60)
}
fn brass() -> Color {
    rgb(206, 158, 84)
}

pub(crate) fn dress(w: &Warren, d: &mut Dressing) {
    set_out(w, d, ROOMS);
}

/// How many props [`dress`] adds: their places are tested here.
#[cfg(test)]
pub(crate) fn stands() -> usize {
    ROOMS.iter().map(|(_, s)| s.len()).sum()
}

pub(super) fn furnish(k: &mut Works) -> EngineResult<()> {
    light_up(k, ROOMS)?;
    for (id, stands) in ROOMS {
        for (n, &(_, [x, z], scale, _)) in stands.iter().filter(|s| s.0 == CYLINDER).enumerate() {
            piston(k, id, Vec3::new(x, 0., z), scale, n as f32 / 3.)?;
        }
    }
    bodies(k)?;
    flywheels(k)?;
    fan(k)?;
    dais(k)?;
    plates(k)?;
    for (id, share) in [("piston_hall", 0.8), ("flood_works", 0.8), ("hammer", 0.8)] {
        let room = k.room(id)?;
        overhead(k, &room, share * room.size.y)?;
    }
    Ok(())
}

/// Smooth bodies for the cylinders, the hammers and the thin rails: what is read off them leaves chinks
/// when they stand askew or are made large.
fn bodies(k: &mut Works) -> EngineResult<()> {
    for (id, stands) in ROOMS {
        let room = k.room(id)?;
        let mut m = Casting::default();
        for &(prop, [x, z], scale, yaw) in *stands {
            let boxes: &[(f32, Vec3)] = match prop {
                CYLINDER => &[(0.67, Vec3::new(1.75, 0.67, 1.75)), (2.7, Vec3::new(1.3, 1.4, 1.3))],
                "works_drop_hammer" => &[(2.7, Vec3::new(1.36, 2.7, 0.5))],
                RAIL => &[(0.55, Vec3::new(1.02, 0.55, 0.08))],
                _ => continue,
            };
            for &(y, half) in boxes {
                m.turned.push((Place::new(x, y * scale, z).with_yaw_deg(yaw), half * scale));
            }
        }
        if !m.turned.is_empty() {
            k.lay(m, vec![room.place()])?;
        }
    }
    Ok(())
}

/// The rod of one cylinder with its crosshead, going up and down.
fn piston(k: &mut Works, id: &str, at: Vec3, scale: f32, ahead: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Mesh::new();
    let drum = |m: &mut Mesh, y: f32, r: f32, high: f32, dye: Color| -> EngineResult<()> {
        m.append_translated(&Mesh::cylinder(Vec3::Y * y, Y, r, high, 28, dye)?, Vec3::ZERO)
    };
    drum(&mut m, -0.7, 0.3, 4.2, brass())?;
    drum(&mut m, 1.5, 0.62, 0.3, old_iron())?;
    drum(&mut m, 2.1, 1.02, 1.0, bronze())?;
    for y in [1.72, 2.48] {
        drum(&mut m, y, 1.1, 0.14, brass())?;
    }
    drum(&mut m, 2.75, 0.5, 0.4, old_iron())?;
    for a in 0..4 {
        let d = Vec3::new((a as f32 * TAU / 4.).cos(), 0., (a as f32 * TAU / 4.).sin());
        beam(&mut m, Y * 0.9 + d * 0.3, Y * 1.5 + d * 0.85, 0.14, old_iron())?;
    }
    weather::metal().apply_scaled(&mut m, 1.6)?;
    let foot = room.place().to_matrix().transform_point3(at + Y * (TOP_M * scale));
    let stand = Place::new(foot.x, foot.y, foot.z).with_scale(scale);
    k.art.rotors.push(Wheel::pumping(m.prepare(), stand, STROKE_S, 2.0, ahead));
    Ok(())
}

/// The wheels that carry one piston's stroke to the next, each on its axle between two blocks.
fn flywheels(k: &mut Works) -> EngineResult<()> {
    let room = k.room("piston_hall")?;
    let mut blocks = Casting::default();
    for (n, x) in FLYWHEELS.into_iter().enumerate() {
        let mut m = Mesh::new();
        let round = |a: f32, r: f32| Vec3::new(0., a.cos() * r, a.sin() * r);
        for (off, r, thick, dye) in [(0., FLYWHEEL_M - 0.22, 0.42, old_iron()), (0.24, FLYWHEEL_M - 0.3, 0.12, brass()), (-0.24, FLYWHEEL_M - 0.3, 0.12, brass())] {
            hoop(&mut m, X * off, Y, Vec3::Z, r, thick, dye)?;
        }
        for i in 0..8 {
            let a = TAU * i as f32 / 8.;
            beam(&mut m, round(a, 0.3), round(a, FLYWHEEL_M - 0.3), 0.22, bronze())?;
        }
        m.append_translated(&Mesh::cylinder(Vec3::ZERO, X, 0.5, 0.7, 20, bronze())?, Vec3::ZERO)?;
        m.append_translated(&Mesh::cylinder(Vec3::ZERO, X, 0.2, 7.0, 14, brass())?, Vec3::ZERO)?;
        weather::metal().apply_scaled(&mut m, 1.6)?;
        let hub = Vec3::new(x, FLYWHEEL_M + 0.35, FLYWHEEL_Z);
        let c = room.place().to_matrix().transform_point3(hub);
        k.art.rotors.push(Wheel::rolling(m.prepare(), Place::new(c.x, c.y, c.z).with_yaw_deg(180. * n as f32), STROKE_S));
        for s in [-1., 1.] {
            let p = Vec3::new(x + s * 1.15, 0., FLYWHEEL_Z);
            beam(&mut blocks.bronze, p - Vec3::Z * 0.9, p + Vec3::Z * 0.9, 0.5, old_iron())?;
            for z in [-0.7, 0.7] {
                beam(&mut blocks.bronze, p + Vec3::Z * z + Y * 0.1, p + Y * hub.y, 0.24, old_iron())?;
            }
            hoop(&mut blocks.bronze, p + Y * hub.y, Y, Vec3::Z, 0.34, 0.16, brass())?;
        }
    }
    k.lay(blocks, vec![room.place()])
}

/// The great fan under the roof of the equaliser, whose breath somebody has borrowed.
fn fan(k: &mut Works) -> EngineResult<()> {
    let room = k.room("equaliser")?;
    let mid = Vec3::new(0., room.size.y * 0.7, 0.);
    let mut m = Mesh::new();
    m.append_translated(&Mesh::cylinder(Vec3::ZERO, Y, 0.7, 0.8, 20, bronze())?, Vec3::ZERO)?;
    for i in 0..6 {
        let a = TAU * i as f32 / 6.;
        let (out, side) = (Vec3::new(a.cos(), 0., a.sin()), Vec3::new(-a.sin(), 0., a.cos()));
        let blade = (side + Y * 0.42).normalize();
        add_turned_box(&mut m, out * 2.7, [out, blade.cross(out), blade], Vec3::new(2.1, 0.05, 0.62), bronze())?;
        beam(&mut m, out * 0.6, out * 4.7, 0.14, old_iron())?;
    }
    hoop(&mut m, Vec3::ZERO, X, Vec3::Z, 4.85, 0.16, brass())?;
    weather::metal().apply_scaled(&mut m, 1.6)?;
    let c = room.place().to_matrix().transform_point3(mid);
    k.art.rotors.push(Wheel::turning(m.prepare(), Place::new(c.x, c.y, c.z), STROKE_S * 0.75));
    let mut shaft = Casting::default();
    let roof = super::works::roof_over(&room, 0., 0.);
    beam(&mut shaft.bronze, mid + Y * 0.3, Y * (roof + 0.4), 0.36, old_iron())?;
    k.lay(shaft, vec![room.place()])
}

/// Where one walks between the machines: two rows of iron plates on the stone, riveted, worn out of
/// true, one missing here and there. From and to are metres from the middle of the room.
const PLATED: &[(&str, [f32; 2], [f32; 2])] = &[
    ("piston_hall", [-17.6, 0.], [17.6, 0.]),
    ("equaliser", [-11.6, 0.], [11.6, 0.]),
    ("equaliser", [0., 1.8], [0., 10.4]),
    ("bleed_valve", [0., -10.4], [0., 10.4]),
    ("flood_works", [-17.4, 0.], [-5.4, 0.]),
    ("flood_works", [5.4, 0.], [17.4, 0.]),
    ("flood_works", [0., -13.2], [0., -5.4]),
];

fn plates(k: &mut Works) -> EngineResult<()> {
    const PLATE_M: f32 = 1.5;
    for &(id, a, b) in PLATED {
        let room = k.room(id)?;
        let mut m = Casting::default();
        let (a, b) = (Vec3::new(a[0], 0., a[1]), Vec3::new(b[0], 0., b[1]));
        let along = (b - a).normalize();
        let side = Vec3::new(-along.z, 0., along.x);
        for i in 0..(a.distance(b) / PLATE_M) as usize {
            for row in BOTH {
                if k.rng.range([0., 1.]) < 0.07 {
                    continue;
                }
                let turn = Quat::from_rotation_y(k.rng.range([-0.02, 0.02]));
                let mid = a + along * ((i as f32 + 0.5) * PLATE_M) + side * (row * PLATE_M * 0.5) + Y * k.rng.range([0.0, 0.02]);
                let (u, v) = (turn * along, turn * side);
                let dye = if k.rng.range([0., 1.]) < 0.2 { bronze() } else { old_iron() };
                add_turned_box(&mut m.bronze, mid, [u, Y, v], Vec3::new(PLATE_M * 0.485, 0.04, PLATE_M * 0.485), dye)?;
                for (du, dv) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                    let p = mid + (u * du + v * dv) * (PLATE_M * 0.41) + Y * 0.045;
                    m.bronze.append_translated(&Mesh::cylinder(p, Y, 0.05, 0.03, 8, brass())?, Vec3::ZERO)?;
                }
            }
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

/// Where the Regent stands: rings of brass let into the floor.
fn dais(k: &mut Works) -> EngineResult<()> {
    let room = k.room("flood_works")?;
    let mut m = Casting::default();
    for (r, thick, dye) in [(4.6, 0.16, brass()), (3.4, 0.1, old_iron()), (1.6, 0.12, brass())] {
        hoop(&mut m.bronze, Y * 0.01, X, Vec3::Z, r, thick, dye)?;
    }
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let d = Vec3::new(a.cos(), 0., a.sin());
        beam(&mut m.bronze, d * 1.6 + Y * 0.005, d * 4.6 + Y * 0.005, 0.09, bronze())?;
    }
    k.lay(m, vec![room.place()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::room::Room;

    #[test]
    fn what_stands_round_the_heart_keeps_off_the_ways() {
        let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "underways").unwrap();
        for (id, stands) in ROOMS {
            let room = Room::of(&w, id).unwrap();
            for &(prop, [x, z], ..) in *stands {
                assert!(x.abs() < room.size.x && z.abs() < room.size.z, "{prop} at {x}, {z} in {id}");
                assert!(!room.on_a_way(Vec3::new(x, 0., z), 0.6), "{prop} at {x}, {z} in {id} stands in the way");
            }
        }
    }
}
