//! Lanterncap Wood (docs/dungeons/underways_lanterncap.md): giant mushrooms that light their
//! caves, the moss under them, and what the growers left behind. The models come from
//! tools/mushroom_props.py; one table says where they stand, for the props and for their light.
use super::room::Room;
use super::works::{Loose, Works};
use super::*;
use crate::dungeon::{Dress, Dressing};

/// What stands in a room: its prop, where (m from the middle), its size and how it is turned.
type Stand = (&'static str, [f32; 2], f32, f32);

const TALL: &str = "lantern_cap_tall";
const BROAD: &str = "lantern_cap_broad";
const BELL: &str = "lantern_cap_bell";
const BLUE: &str = "cap_ring_blue";
const AMBER: &str = "cap_ring_amber";
const STUMP: &str = "cap_stump";
const RUST: &str = "cap_stump_amber";
const LOG: &str = "cap_log";
const POT: &str = "growers_pot";

const ROOMS: &[(&str, &[Stand])] = &[
    ("dew_step", &[(BELL, [6.1, -5.0], 0.95, 40.), (AMBER, [-7.3, 1.6], 1., 0.), (LOG, [-3.2, 6.9], 0.9, 24.), (BLUE, [-1.9, -7.6], 0.8, 0.)]),
    (
        "lanterncap",
        &[
            (TALL, [5., -8.6], 1.08, 210.),
            (BROAD, [-5.4, -9.4], 1.1, 30.),
            (BELL, [-6.2, 7.2], 1.2, 80.),
            (TALL, [11., 5.4], 0.86, 20.),
            (BROAD, [4.6, 10.2], 0.8, 150.),
            (STUMP, [-12.7, -3.5], 1., 60.),
            (RUST, [13.6, -4.6], 1.1, 200.),
            (BLUE, [12.4, 2.2], 1.1, 0.),
            (BLUE, [-8.6, -10.], 1.1, 90.),
            (AMBER, [-3.6, 10.6], 1., 0.),
            (AMBER, [8.4, -6.], 0.9, 50.),
        ],
    ),
    ("moth_nest", &[(BROAD, [-5.4, 7.4], 0.85, 0.), (STUMP, [8., -4.4], 1., 120.), (BLUE, [4.8, -8.2], 1., 0.), (AMBER, [-4.2, -8.6], 1.1, 30.)]),
    ("hopper_burrow", &[(LOG, [3., -3.4], 0.8, 40.), (AMBER, [4.5, 1.4], 0.9, 0.), (AMBER, [-1.4, -4.8], 1., 70.)]),
    ("glassroot", &[(RUST, [4.6, 8.], 1., 220.), (RUST, [-7.6, 5.4], 0.85, 140.), (BLUE, [8., -5.4], 1., 0.)]),
    ("milk_vein", &[(BROAD, [6.2, -6.6], 0.9, 60.), (BLUE, [-6.2, -7.2], 1.1, 0.), (STUMP, [7., 6.6], 1., 230.), (AMBER, [-3.4, 8.8], 1., 0.)]),
    ("spore_rim", &[(TALL, [-6.4, -6.2], 0.78, 100.), (BELL, [-8., 5.2], 0.9, 0.), (AMBER, [2.4, -9.2], 1., 0.), (LOG, [8., 4.4], 0.9, 60.)]),
    (
        "gill_throne",
        &[
            ("gill_fan", [-11.8, 0.], 1.25, 90.),
            (TALL, [-8.8, -10.2], 0.95, 200.),
            (TALL, [-9.2, 9.8], 1., 340.),
            (BROAD, [5.2, -11.8], 0.95, 10.),
            (BELL, [5.8, 12.], 1.1, 0.),
            (AMBER, [-3.4, -4.], 0.8, 0.),
            (AMBER, [-4.6, 3.4], 0.9, 40.),
            (AMBER, [-0.4, 5.2], 0.7, 80.),
            (AMBER, [2.6, -5.4], 0.75, 10.),
            (BLUE, [-10.8, -5.6], 1.3, 0.),
            (BLUE, [-11., 5.6], 1.3, 60.),
            (STUMP, [-13., -5.4], 1.1, 70.),
            (STUMP, [-13.2, 5.6], 1.2, 110.),
        ],
    ),
    ("reed_gate", &[(BELL, [5.8, 5.], 0.8, 0.), (BLUE, [-6.8, 3.6], 1., 0.), (AMBER, [6.6, -4.2], 1., 0.)]),
    (
        "growers_loft",
        &[(POT, [-1.6, -4.7], 1., 0.), (POT, [0.8, -4.9], 1.15, 60.), (POT, [2.4, -4.4], 0.9, 20.), (POT, [4.6, -2.6], 1.1, 100.), (POT, [-5.4, 1.6], 1.2, 10.), (POT, [-4.9, 2.8], 0.9, 200.), (BLUE, [4.6, 2.9], 0.9, 0.)],
    ),
    ("silk_larder", &[(AMBER, [-3.6, -2.6], 0.9, 0.), (BLUE, [3.7, -1.7], 0.8, 60.)]),
    ("dew_spring", &[(BLUE, [-2.4, 3.6], 1., 0.), (BLUE, [4.2, -1.8], 0.8, 40.), (AMBER, [0.4, 4.2], 0.8, 0.)]),
];

/// How far over its foot a giant's gills hang and how strong and far they light, at scale 1.
fn gills(prop: &str) -> Option<(f32, Color, f32, f32)> {
    let teal = rgb(112, 236, 220);
    let blue = rgb(120, 190, 250);
    let amber = rgb(255, 186, 104);
    Some(match prop {
        TALL => (5.6, teal, 38., 16.),
        BROAD => (3.9, blue, 30., 14.),
        BELL => (2.1, teal, 15., 11.),
        BLUE => (0.7, blue, 4., 6.5),
        POT => (0.8, blue, 2.6, 5.),
        // Embers of a glow: the side caves have nothing else.
        AMBER => (0.7, amber, 4., 6.5),
        RUST => (1.6, amber, 7., 9.),
        LOG => (1., amber, 3.5, 6.),
        _ => return None,
    })
}

/// Puts the table's props among those the place's looks name.
pub(crate) fn dress(w: &Warren, d: &mut Dressing) {
    for (id, stands) in ROOMS {
        let Ok(room) = Room::of(w, id) else { continue };
        d.places.extend(stands.iter().map(|&(prop, [x, z], scale, yaw_deg)| Dress {
            chamber: Some((*id).into()),
            prop: prop.into(),
            at: [x / room.size.x, z / room.size.z],
            yaw_deg,
            scale,
            draught_m: None,
            up_m: 0.,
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

/// Moss over every floor of the wood, and the light under the caps.
pub(super) fn furnish(k: &mut Works) -> EngineResult<()> {
    for (id, stands) in ROOMS {
        let room = k.room(id)?;
        if *id != "growers_loft" {
            let green = [rgb(196, 214, 150), rgb(120, 146, 116)];
            let _ = Loose { stone: ("moss_hollow", 3.4), tints: green, deep: [0.1, -0.07, 0.18], waves: 0.3, line: &[] }.over(k, &room)?;
        }
        let at = room.place().to_matrix();
        for &(prop, [x, z], scale, _) in *stands {
            let Some((up, color, power, reach)) = gills(prop) else { continue };
            let Some(foot) = room.floor(Vec3::new(x, 0., z)) else {
                return Err(bad(format!("{prop} at {x}, {z} in {id} needs a floor")));
            };
            // Beside the stalk, so that it does not stand in its own light.
            let p = foot + Vec3::new(0.35, up, 0.35) * scale;
            k.light(Lamp::point(at.transform_point3(p), color, power * scale, reach * scale).shadows(false));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mushroom_stands_in_its_room_off_the_ways_and_out_of_the_dust() {
        let data = solvane_base::repo::data();
        let w = Warren::load(&data.join("dungeons"), "underways").unwrap();
        for (id, stands) in ROOMS {
            let room = Room::of(&w, id).unwrap();
            for &(prop, [x, z], scale, _) in *stands {
                assert!(Vec2::new(x / room.size.x, z / room.size.z).length() < 0.99, "{prop} at {x}, {z} in {id}");
                // Small ones give way; what stops a walker keeps off the passages' floor.
                let berth = match prop {
                    TALL | BROAD | BELL => 2.6 + 0.7 * scale,
                    BLUE | AMBER | POT => 1.,
                    _ => 2.6,
                };
                assert!(!room.on_a_way(Vec3::new(x, 0., z), berth), "{prop} at {x}, {z} in {id} stands in the way");
                let p = room.place().to_matrix().transform_point3(Vec3::new(x, 0., z));
                for vent in &w.fittings.hazards {
                    let near = solvane_base::flat::dist([p.x, p.z], vent.center);
                    assert!((p.y - vent.center[1]).abs() > 3. || near > 1.8, "{prop} in {id} stands on {}", vent.id);
                }
            }
        }
    }
}
