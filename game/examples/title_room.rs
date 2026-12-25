//! The title room by itself: no saves, no world made ready behind it, so a
//! picture of it takes a minute where the game takes ten.
//!
//! `TITLE_STEP` sets the seconds from frame to frame (1/60; 0.1 gets past the
//! opening in 55 frames). `TITLE_DRUM=<s>:<by>,...` rolls the XP drum at those
//! seconds, `SOLVANE_TITLE_CAM=ex,ey,ez,lx,ly,lz` holds the camera still.
//! Without a verify run it takes the mouse and keys like the game's own title.
//!
//! Shoot: `calibration/title/README.md`.
use engine::prelude::*;
use solvane_game::{game_root, look::LightFile, title::Title};

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

fn rolls(raw: &str) -> EngineResult<Vec<(f32, i8)>> {
    raw.split(',')
        .map(|r| {
            let (at, by) = r
                .split_once(':')
                .ok_or_else(|| bad(format!("{r:?}: use seconds:by")))?;
            Ok((
                at.trim().parse().map_err(bad)?,
                by.trim().parse().map_err(bad)?,
            ))
        })
        .collect()
}

fn main() -> EngineResult<()> {
    let light = LightFile::load(&game_root().join("../data/looks/light.json")).map_err(bad)?;
    let mut title = Title::new(&game_root(), &light, true)?;
    if let Some(raw) = engine::env::text("TITLE_DRUM") {
        title.script_drum(rolls(&raw)?);
    }
    let step = engine::env::text("TITLE_STEP").map_or(Ok(1. / 60.), |v| v.parse().map_err(bad))?;
    let settings = Settings::default()
        .window(1376, 768)
        .quality(Quality::High)
        .vsync(false)
        .fixed_dt(step);
    let mut rate = solvane_rules::XpRate::default();
    Engine::run_with_settings("title room", settings, move |world, frame| {
        title.sync_xp_rate(rate);
        title.frame(world, frame, &light)?;
        if let Some(chosen) = title.take_xp_rate() {
            rate = chosen;
            println!("title room: XP x{}", rate.times());
        }
        Ok(())
    })
}
