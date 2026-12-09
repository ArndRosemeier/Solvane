//! The loading view on its own, for shots: the passage the game shows
//! while the world loads (`solvane_game::loading`), painted every frame on
//! the main thread so verify shots see it as a player does.
//!
//! `python <Engine>/tools/verify.py loading_view --manifest-path Cargo.toml
//! --frames 200 --shots 60,120 --width 1376 --height 768`
//! (`LOADING_T0=<s>` starts the flight that many seconds in.)

use engine::prelude::*;

fn main() -> EngineResult<()> {
    // From the game's folder, as the game runs (asset paths stay inside it).
    let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game");
    std::env::set_current_dir(&game)?;
    let skin = UiSkin::load("ui/skin.json")?;
    let t0: f32 = std::env::var("LOADING_T0")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0);
    let settings = Settings::default().window(1376, 768).vsync(false);
    Engine::run_with_settings("loading view", settings, move |world, frame| {
        if frame.first {
            world.set_whats_new_button(false);
        }
        let p = (frame.time / 8.0).min(1.0);
        solvane_game::loading::preview(&frame.ui, &skin, t0 + frame.time, p, "Entering Oakhaven");
        world.report("time", frame.time);
        Ok(())
    })
}
