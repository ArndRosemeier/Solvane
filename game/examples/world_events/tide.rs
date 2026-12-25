//! A bed the lowest tide leaves, by itself: the cave, the old ship and the
//! chest as the game builds them, on a quick mesh of the real shore, with the
//! sea drawn back or in.
//!
//! `TIDE_SHORE=<id of data/events.json>` (the first), `TIDE_OUT=0|1` (1: the
//! sea is out), `TIDE_OPEN=0|1` (0: the chest is shut), `TIDE_HOUR` (9.5).
//! `TIDE_VIEWS=x,y,z>x,y,z;...`: the camera and what it looks at in the cave's
//! own metres: across, up from the ground there, and out towards the beach.
//! Each is held for `TIDE_HOLD` frames (12).
//!
//! Shoot: `calibration/world_events/README.md`.
use super::stage::{bad, ground, number, setting, views};
use engine::prelude::*;
use engine::water::{HeightMapTerrain, Sea, Surf, Swell, Water, WaterLook, WaterRegion};
use solvane_game::events::{chest, shore};

const DEFAULT: &str =
    "10,1.8,44>-6,1,0;0.5,1.7,13>0,1,-2;0.4,1.7,4>0,0.4,-1;-14,1.7,20>-24,1.5,0;30,9,60>-8,0,-6";
/// Half the side of the shore that is laid out, m.
const HALF: f32 = 110.0;

pub fn run() -> EngineResult<()> {
    let data = solvane_game::game_root().join("../data");
    let rules = solvane_rules::Rules::load(&data).map_err(bad)?;
    let land = solvane_game::land::game_continent(&data, solvane_game::land::game_area()?, 8.0)?;
    let tide = &rules.events.tide;
    let id = setting("TIDE_SHORE").unwrap_or_else(|| tide.shores[0].id.clone());
    let bared = tide
        .shores
        .iter()
        .find(|s| s.id == id)
        .ok_or_else(|| bad(format!("no shore `{id}`")))?
        .clone();
    let [x, z, yaw] = bared.cave;
    let mid = Vec2::new(x, z);
    let out = Vec2::from(solvane_base::flat::toward(yaw));
    let over = |p: Vec3| {
        let at = mid + Vec2::new(out.y, -out.x) * p.x + out * p.z;
        Vec3::new(at.x, land.drawn_height(at.x, at.y) + p.y, at.y)
    };
    let views = views("TIDE_VIEWS", DEFAULT, over)?;
    let hold: usize = number("TIDE_HOLD", 12)?;
    let hour = number("TIDE_HOUR", 9.5)?;
    let open: usize = number("TIDE_OPEN", 0)?;
    let sea = land.map.frame.sea_level_m - number("TIDE_OUT", 1.0)? * tide.drops_m;
    let foot = over(Vec3::ZERO);
    let mut n = 0;
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false)
        .audio(false);
    Engine::run_with_settings("lowest tide", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_view_distance(2000.0)?;
            // Turf above, sand below, dark where the sea has been.
            let high = land.map.frame.sea_level_m;
            world.spawn(ground(&land, mid.to_array(), HALF, 1.0, |p| {
                let dry = rgb(96, 118, 58).lerp(rgb(255, 250, 240), land.beach(p.x, p.z, p.y, 0.0));
                dry.lerp(
                    rgb(150, 138, 120),
                    solvane_base::ease::smoothstep(0.4, -0.2, p.y - high),
                )
            })?);
            solvane_game::land::strand::spawn(world, &land, mid - HALF, mid + HALF)?;
            let built = shore::build(&land, &bared)?;
            for (mesh, place, _) in built.parts {
                world.place_prepared(mesh, place)?;
            }
            engine::living_lights::LivingLights::new().add_ceiling(world, built.lights)?;
            world.add_lamp(built.lamp)?;
            for (mesh, places) in chest::parts(foot, yaw)? {
                world.place_prepared(mesh, places[open.min(1)])?;
            }
            let bed = HeightMapTerrain(|x, z| land.drawn_height(x, z));
            let mut water = Water::new(
                WaterRegion::new(mid - HALF, mid + HALF, 1.0, -60.0, 60.0),
                &bed,
            )
            .with_look(WaterLook::ocean());
            water.flood_sea(sea);
            water.set_sea(Some(
                Sea::calm(sea)
                    .with_swell(Swell {
                        height: 0.5,
                        period: 7.0,
                        direction_deg: 250.0,
                    })
                    .with_surf(Surf {
                        height: 0.6,
                        period: 7.0,
                    }),
            ));
            world.set_water(Some(water));
        }
        let (eye, to) = views[(n / hold.max(1)).min(views.len() - 1)];
        world.look_at_up(eye, to, Vec3::Y);
        n += 1;
        Ok(())
    })
}
