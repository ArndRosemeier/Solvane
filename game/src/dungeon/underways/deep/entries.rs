//! Two piers outside each lid, with clear ground in front and behind.
//! A landmark at the lip repeats the material and light of the room below.
use super::*;

fn outside(e: &TownEntry) -> bool {
    matches!(
        e.pin.as_str(),
        "underways_aqueduct" | "underways_factory" | "underways_well" | "underways_sea_cave"
    )
}

fn post(e: &TownEntry, s: f32) -> Vec3 {
    v((e.width_m * 0.5 + 0.68) * s, 0., -0.65)
}

/// Body and save recovery use the same footprint and turn.
pub(crate) fn piers(e: &TownEntry) -> impl Iterator<Item = (Place, Vec3)> + '_ {
    BOTH.into_iter().filter(move |_| outside(e)).map(move |s| {
        let p = post(e, s);
        let [x, z] = e.world_xz(p.x, p.z);
        (
            Place::new(x, e.at[1] + 1.31, z).with_yaw_deg(e.yaw_deg),
            v(0.51, 2.41, 0.51),
        )
    })
}

pub(super) fn build(e: &TownEntry) -> EngineResult<Option<Room>> {
    if !outside(e) {
        return Ok(None);
    }
    let mut r = Room {
        at: place(Vec3::from_array(e.at)).with_yaw_deg(e.yaw_deg),
        ..Room::default()
    };
    let a = post(e, -1.);
    let b = post(e, 1.);
    let mid = a.lerp(b, 0.5);
    let sea = e.pin == "underways_sea_cave";
    for foot in [a, b] {
        r.stone
            .add_box(foot + Y * 0.07, [1.02, 2.34, 1.02], marble())?;
        r.stone.add_box(foot + Y * 1.14, [1., 0.19, 1.], cream())?;
        let timber = matches!(e.pin.as_str(), "underways_well" | "underways_sea_cave");
        if timber {
            drum(&mut r.oak, foot + Y * 2.37, Y, 0.254, 2.92, oak())?;
            for i in 0..4 {
                drum(
                    &mut r.oak,
                    foot + Y * (1.46 + i as f32 * 0.081),
                    Y,
                    0.281,
                    0.071,
                    cream(),
                )?;
            }
        } else {
            for i in 0..6 {
                let colour = if i % 3 == 0 {
                    rgb(162, 78, 56)
                } else {
                    rgb(197, 102, 72)
                };
                let width = if i == 5 { 0.95 } else { 0.817 };
                r.stone.add_box(
                    foot + Y * (1.41 + i as f32 * 0.42),
                    [width, 0.421, width],
                    colour,
                )?;
            }
        }
        let lamp = foot + v(0., 2.74, 0.72);
        beam(
            &mut r.metal,
            foot + Y * 3.25,
            lamp + Y * 0.51,
            0.075,
            iron(),
        )?;
        beam(&mut r.metal, lamp, lamp + Y * 0.51, 0.031, bronze())?;
        let tint = if sea { blue() } else { amber() };
        r.lantern(lamp, tint, 0.167)?;
        r.shine(lamp, tint, 8., 6.);
    }
    let axle = mid + Y * 3.7;
    match e.pin.as_str() {
        "underways_aqueduct" => {
            city::arch(&mut r, axle, X, b.x, 0.79, rgb(190, 83, 56))?;
            for i in -4..=1 {
                let x = i as f32 * 0.61;
                let foot = ((b.x * b.x - x * x).max(0.).sqrt() - 0.12).max(-0.02);
                r.stone.add_box(
                    axle + v(x, (foot + 2.4) * 0.5, 0.),
                    [0.613, 2.4 - foot, 0.79],
                    rgb(168, 72, 48),
                )?;
                r.stone.add_box(
                    axle + v(x, 2.4 + 0.325, 0.),
                    [0.61, 0.65, 0.9],
                    rgb(185, 91, 65),
                )?;
            }
            for (foot, h) in [(a, 0.83), (b, 1.3)] {
                shores::cap(&mut r, foot + Y * 1.205 + Z * 0.45, h)?;
            }
        }
        "underways_factory" => {
            drum(&mut r.metal, axle, X, 0.244, 2. * b.x + 0.98, bronze())?;
            for foot in [a, b] {
                drum(&mut r.metal, foot + Y * 4.32, Y, 0.394, 1.94, iron())?;
                for y in [3.89, 5.17] {
                    drum(&mut r.metal, foot + Y * y, Y, 0.463, 0.138, bronze())?;
                }
            }
            let hub = axle + Z * 0.41;
            drum(&mut r.metal, hub - Z * 0.2, Z, 0.199, 0.55, gold())?;
            machines::wheel(&mut r, hub, 0.81)?;
        }
        "underways_well" => {
            drum(&mut r.oak, axle, X, 0.152, 2. * b.x + 0.67, oak())?;
            for i in -4..=4 {
                drum(
                    &mut r.oak,
                    axle + X * i as f32 * 0.101,
                    X,
                    0.219,
                    0.096,
                    cream(),
                )?;
            }
            let bell = axle - Y * 0.62;
            beam(&mut r.metal, bell, axle, 0.036, iron())?;
            rib(
                &mut r.metal,
                [
                    (bell - Y * 0.23, 0.304),
                    (bell, 0.217),
                    (bell + Y * 0.17, 0.185),
                ],
                gold(),
            )?;
            drum(&mut r.metal, bell - Y * 0.261, Y, 0.065, 0.14, bronze())?;
            let end = b + Y * 3.7 + X * 0.31;
            beam(&mut r.metal, end, end + Y * 0.55, 0.076, iron())?;
            drum(&mut r.oak, end + Y * 0.55, X, 0.083, 0.43, oak())?;
        }
        _ => {
            // Beacon pennants, with enough slack to echo the lamps on the lake.
            let at = |i: usize| {
                let t = i as f32 / 10.;
                a.lerp(b, t) + Y * (3.74 - 1.42 * t * (1. - t))
            };
            for i in 0..10 {
                let (p, q) = (at(i), at(i + 1));
                beam(&mut r.oak, p, q, 0.053, cream())?;
                crate::towns::architecture::panel(
                    &mut r.oak,
                    [p, q, p.lerp(q, 0.5) - Y * 0.43],
                    if i % 2 == 0 {
                        cream()
                    } else {
                        rgb(51, 137, 156)
                    },
                )?;
            }
        }
    }
    Ok(Some(r))
}
