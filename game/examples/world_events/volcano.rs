//! A volcano by itself, awake, on a quick mesh of its real land in the colour
//! of ash: the lava, the plume and the fire, with the game's own code.
//!
//! `VOLCANO_VIEWS=clock@eye>target;...`: the world's second, then the camera
//! and what it looks at, in metres from the middle of the lake, with y over
//! the ground there. Each is held for `VOLCANO_HOLD` frames (12).
//! `VOLCANO_HOUR` sets the sky (15.5), `VOLCANO_HALF` how much land there is.
use super::stage::{bad, ground, number, point, setting};
use engine::prelude::*;
use solvane_game::volcano::VolcanoShow;
use std::sync::Arc;

const DEFAULT: &str =
    "300@0,3,-480>0,20,0;300@60,3,-46>-10,6,0;300@-18,2,-210>-24,0,-170;555@0,3,-480>0,60,0";

pub fn run() -> EngineResult<()> {
    let data = solvane_game::game_root().join("../data");
    let land = Arc::new(solvane_game::land::game_continent(
        &data,
        solvane_game::land::game_area()?,
        8.0,
    )?);
    let mid = land
        .volcanoes()
        .first()
        .ok_or_else(|| bad("no volcano"))?
        .spec
        .at;
    let over = |p: Vec3| {
        let (x, z) = (mid[0] + p.x, mid[1] + p.z);
        Vec3::new(
            x,
            land.height(x, z).max(land.lava_at(x, z).unwrap_or(0.0)) + p.y,
            z,
        )
    };
    let views: Vec<(f64, Vec3, Vec3)> = (setting("VOLCANO_VIEWS")
        .unwrap_or_else(|| DEFAULT.into())
        .split(';'))
    .map(|v| {
        let (clock, v) = v
            .split_once('@')
            .ok_or_else(|| bad(format!("{v:?}: use clock@eye>target")))?;
        let (eye, to) = v
            .split_once('>')
            .ok_or_else(|| bad(format!("{v:?}: use clock@eye>target")))?;
        Ok((
            clock.parse().map_err(bad)?,
            over(point(eye)?),
            over(point(to)?),
        ))
    })
    .collect::<EngineResult<_>>()?;
    let hold: usize = number("VOLCANO_HOLD", 12)?;
    let (hour, half): (f32, f32) = (
        number("VOLCANO_HOUR", 15.5)?,
        number("VOLCANO_HALF", 520.0)?,
    );
    let mut show = VolcanoShow::new(land.clone());
    let mut n = 0;
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false)
        .audio(false);
    Engine::run_with_settings("volcano", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_view_distance(4000.0)?;
            let ash = |p: Vec3| rgb(92, 84, 80).lerp(rgb(44, 40, 42), land.lava_burnt(p.x, p.z));
            world.spawn(ground(&land, mid, half, 2.0, ash)?);
        }
        let k = (n / hold.max(1)).min(views.len() - 1);
        let (clock, eye, to) = views[k];
        world.look_at_up(eye, to, Vec3::Y);
        show.update(world, None, clock + (n % hold.max(1)) as f64 / 60.0)?;
        while !show.ready() {
            std::thread::sleep(std::time::Duration::from_millis(5));
            show.update(world, None, clock)?;
        }
        n += 1;
        Ok(())
    })
}
