//! `LADDER_PETS=<creature>,...`: pets on the ladder, one after another: over
//! the lip, down the rungs, up again and out, as the game shows them
//! (`game/src/bodies/climbs.rs`). [`ROUND`] frames each.
use super::{bad, deck};
use engine::env;
use engine::prelude::*;
use solvane_areas::dungeon::{TownEntry, Warren};
use solvane_game::bodies::{climbs::OnRungs, heading::Heading, CreatureModels};
use solvane_game::dungeon::ladder::{pet_rungs, rungs_xz, Ladder};
use solvane_game::encounters::CreatureLooks;

pub const ROUND: u32 = 220;
const MPS: f32 = 2.5;
/// How deep it goes under the deck (m).
const DEEP_M: f32 = 3.4;

/// Where a pet is `t` seconds into its round, over the ground from the rungs
/// (0) to the deck (1) and in height over the deck.
fn way(t: f32) -> (f32, f32) {
    let down = DEEP_M / MPS;
    let (from, foot, back) = (0.5, 0.5 + down, 0.9 + 2.0 * down);
    match t {
        t if t < from => (1.0 - t / from, 0.0),
        t if t < foot => (0.0, (from - t) * MPS),
        t if t < foot + 0.4 => (0.0, -DEEP_M),
        t if t < back => (0.0, (t - back) * MPS),
        t => (((t - back) / 0.5).min(1.0), 0.0),
    }
}

pub fn film(ids: &str, warren: Warren, entry: TownEntry) -> EngineResult<()> {
    let root = solvane_base::repo::game();
    let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).map_err(bad)?;
    let ids: Vec<String> = ids.split(',').map(|s| s.trim().to_string()).collect();
    let models = CreatureModels::load(&root.join("assets/creatures"), solvane_base::repo::assets(), looks, &ids)?;
    let (yaw, near) = (env::number::<f32>("LADDER_YAW").unwrap_or(120.), env::number::<f32>("LADDER_NEAR").unwrap_or(6.5));
    let mut now: Option<(EntityId, OnRungs, Heading, Vec3)> = None;
    let mut at = 0u32;
    let settings = Settings::default().vsync(false).quality(Quality::Low);
    Engine::run_with_settings("ladder", settings, move |world, frame| {
        let e = &entry;
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(11.)));
            world.set_camera_lens(32., 0.05);
            deck(world, e, 0.8)?; // narrow, so that daylight reaches the rungs
            Ladder::alone(world, &warren, e)?;
        }
        let model = &models.looks.models_of(&ids[(at / ROUND) as usize % ids.len()]).map_err(bad)?[0];
        let cm = &models.models[model];
        let (out, up) = way((at % ROUND) as f32 / 60.);
        let [x, z] = rungs_xz(e);
        let [ox, oz] = e.world_xz(0., e.depth_m * 0.5 + 0.8);
        let feet = Vec3::new(x + (ox - x) * out, e.at[1] + up, z + (oz - z) * out);
        if at % ROUND == 0 {
            if let Some((old, ..)) = now.take() {
                world.despawn(old);
            }
            let body = world.spawn_animated_shared(cm.model.clone(), Place::new(feet.x, feet.y, feet.z))?;
            world.set_anim_graph(body, models.graph(model))?;
            now = Some((body, OnRungs::default(), Heading::new(e.yaw_deg + 180.), feet));
        }
        let Some((body, rungs, heading, was)) = &mut now else { return Ok(()) };
        let v = (feet - *was) / frame.dt.max(1e-3);
        *was = feet;
        let look = if at % ROUND < 60 { e.yaw_deg + 180. } else { e.yaw_deg };
        let to = rungs.follow(pet_rungs(std::slice::from_ref(e), feet.to_array()), feet.y, v.y, &cm.climbs, frame.dt).unwrap_or(look);
        let place = Place::new(feet.x, feet.y, feet.z).with_yaw_deg(heading.turn(to, frame.dt)).with_scale(cm.scale);
        world.set_place(*body, rungs.hangs(place, cm.height_m, 0.))?;
        let mps = if rungs.on() { rungs.mps() } else { v.x.hypot(v.z) };
        world.set_anim_value(*body, "speed", mps / cm.scale)?;
        rungs.show(world, *body, &cm.climbs, cm.scale)?;
        // From under the deck: nothing hides the rungs there.
        world.look_orbit(Vec3::new(x, e.at[1] - 1.6, z), near, e.yaw_deg + 180. - yaw, 0.);
        at += 1;
        Ok(())
    })
}
