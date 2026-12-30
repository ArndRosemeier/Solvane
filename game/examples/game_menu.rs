//! The game menu (Escape) by itself, over a plain backdrop. A picture takes a
//! minute where the game takes ten.
//!
//! `MENU_VIEW=alone` (the default), `=guest`, `=hosting`, or `=stuck`: the
//! question Stuck asks.
//!
//! ```text
//! cargo build -p solvane_game --example game_menu
//! cd game && MENU_VIEW=alone ENGINE_VERIFY=/tmp/menu ENGINE_VERIFY_FRAMES=40 xvfb-run ../target/debug/examples/game_menu
//! ```
use engine::prelude::*;
use solvane_game::{
    game_menu::{CoopLine, PauseMenu, Shown},
    game_root,
    host::{Host, Kit, OpenGround},
};

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

fn main() -> EngineResult<()> {
    let root = game_root();
    let rules: &'static solvane_rules::Rules = Box::leak(Box::new(solvane_rules::Rules::load(root.join("../data")).map_err(bad)?));
    let view = engine::env::text("MENU_VIEW").unwrap_or_else(|| "alone".into());
    let mut host = Host::new(rules, OpenGround, "Downs", vec![]);
    let who = host.join_as("Ysra", Kit::new("paladin", "human", 14), [0.; 3], 0.).map_err(bad)?;
    let skin = UiSkin::load(root.join("ui/skin.json"))?;
    let coop = match view.as_str() {
        "guest" => CoopLine::Guest("You are in a friend's game".into()),
        "hosting" => CoopLine::Busy(vec!["Hosting  ·  2 of 4 players".into(), "Ysra's evening".into()]),
        _ => CoopLine::Free,
    };
    let mut menu = if view == "stuck" { PauseMenu::asking() } else { PauseMenu::default() };
    let settings = Settings::default().window(1600, 900).quality(Quality::Low).vsync(false).fixed_dt(0.1);
    Engine::run_with_settings("game menu", settings, move |world, frame| {
        if frame.first {
            world.set_clear_color(rgb(52, 60, 66));
        }
        let shown = Shown { host: &host, who, rules, coop: &coop, saved_at: Some(0.), now: frame.time };
        menu.draw(frame, &skin, &shown);
        Ok(())
    })
}
