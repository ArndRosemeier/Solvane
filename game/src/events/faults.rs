//! What the world events put up, as it stands on its own ground: nothing
//! hangs in the air, no two faces share a plane. `EVENT=<part of a name>`
//! checks those alone.
use super::*;
use engine::world::WorldScan;
use solvane_rules::happenings::Happening;
use std::ops::Range;

/// A world of nothing but what an event brings.
fn laid(parts: impl IntoIterator<Item = (PreparedMesh, Place)>) -> EngineResult<World> {
    let mut world = World::new();
    for (mesh, place) in parts {
        world.place_prepared(mesh, place)?;
    }
    Ok(world)
}

fn at(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}

#[test]
#[ignore = "slow: shapes the whole continent and builds what every event puts up"]
fn nothing_an_event_puts_up_hangs_in_the_air_or_flickers() -> EngineResult<()> {
    const SEEDS: Range<u32> = 1..4;
    let only = engine::env::text("EVENT").unwrap_or_default();
    let wanted = |name: &str| name.contains(&only);
    let area = crate::land::game_area()?;
    let land = crate::land::game_continent(&solvane_base::repo::data(), area, 8.0)?;
    let events = &solvane_rules::test_rules().events;
    let ground = |p: Vec3| p.y <= land.drawn_height(p.x, p.z);
    let afloat = |p: Vec3| ground(p) || p.y <= land.map.frame.sea_level_m;
    let mut faults = 0;

    for l in &events.ship.landings {
        let now = |kind, at: [f32; 2]| Happening {
            kind,
            at: [at[0], land.drawn_height(at[0], at[1]), at[1]],
            way: vec![[at[0] + 40.0, at[1]]],
            leg: Default::default(),
            starts_s: f64::from(l.stall[0].abs()),
            ends_s: 4000.0,
            level: 5,
        };
        let shore = [l.stall[0], l.stall[1]];
        for (k, sail) in ["at anchor", "under sail"].into_iter().enumerate() {
            let name = format!("ship {} {sail}", l.id);
            if !wanted(&name) {
                continue;
            }
            let made = ship::build(&land, &events.ship, &now(Kind::MerchantShip, shore))?;
            let [furled, set] = made.canvas;
            let canvas = if k == 0 { furled } else { set };
            let hull = [(made.planks, Place::default()), (canvas, Place::default())];
            // (She is laid about the middle of the map, where she floats.)
            let ship = laid(hull.into_iter().chain(made.cargo))?;
            faults += crate::faults::count(&name, &ship, &|p| p.y < 0.0);
            if k == 0 {
                faults +=
                    crate::faults::count(&format!("{name}: stall"), &laid(made.stall)?, &ground);
            }
        }
        let name = format!("stag's hoard near {}", l.id);
        if wanted(&name) {
            let now = now(Kind::WhiteStag, shore);
            let foot = stag::chamber(&now, &land).0;
            let made = stag::mound(&land, &now)?
                .into_iter()
                .map(|(mesh, _)| (mesh, at(foot)));
            faults += crate::faults::count(&name, &laid(made)?, &ground);
        }
    }
    for shore in &events.tide.shores {
        let name = format!("bared shore {}", shore.id);
        if wanted(&name) {
            // (Weed, shells and pebbles hang and lie loosely: only what is
            // solid is asked what holds it up.)
            let (solid, loose): (Vec<_>, Vec<_>) = shore::build(&land, shore)?
                .parts
                .into_iter()
                .partition(|p| p.2);
            let bare = |parts: Vec<_>| parts.into_iter().map(|(mesh, place, _)| (mesh, place));
            let mut world = laid(bare(solid))?;
            faults += crate::faults::hanging(&name, &world, &afloat, WorldScan::default());
            for (mesh, place) in bare(loose) {
                world.place_prepared(mesh, place)?;
            }
            // (Of a thousand broken blocks two chips the size of a hand may meet.)
            faults += crate::faults::flickering(&name, &world, &ground, WorldScan::default(), 0.05);
        }
    }
    for seed in SEEDS {
        let name = format!("crater {seed}");
        if wanted(&name) {
            // Inland of a landing, on ground of its own.
            let [x, z, yaw] = events.ship.landings[0].stall;
            let [x, _, z] = solvane_base::flat::ahead([x, 0.0, z], yaw, 60.0 * seed as f32);
            let crater = Crater {
                at: [x, z],
                radius_m: 8.0,
                depth_m: 3.0,
                seed,
            };
            land.craters()
                .add(crater)
                .map_err(EngineError::InvalidValue)?;
            let made = crater::build(&land, &crater)?;
            let parts = made
                .parts
                .into_iter()
                .map(|(mesh, ..)| (mesh, at(made.foot)));
            faults += crate::faults::count(&name, &laid(parts)?, &ground);
        }
    }
    if wanted("chest") {
        let made = chest::parts(Vec3::ZERO, 0.0)?;
        let shut = made.into_iter().map(|(mesh, [shut, _])| (mesh, shut));
        faults += crate::faults::count("chest", &laid(shut)?, &|p| p.y <= 0.0);
    }
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}
