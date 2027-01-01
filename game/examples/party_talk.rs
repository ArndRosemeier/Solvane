//! Party chat by itself, over a plain backdrop: the HUD with its ability bar and
//! voice signs, the typed lines and the Voice page. A picture takes a minute where the game
//! takes ten. It never listens: the voices are made up.
//!
//! `TALK_VIEW=hud` (the default) is a party of three, one talking and one
//! silenced. `=typing` has the chat open with what was said before. `=page` is
//! the Voice page, `=try` the same during its try-out, `=keys` the Controls page,
//! `=bars` the action bars window. `TALK_SIZE=1440x900` sets another window.
//!
//! ```text
//! cargo build -p solvane_game --example party_talk
//! cd game && TALK_VIEW=hud ENGINE_VERIFY=/tmp/talk ENGINE_VERIFY_FRAMES=40 xvfb-run ../target/debug/examples/party_talk
//! ```
use engine::egui;
use engine::prelude::*;
use solvane_game::{
    bar_ui::{BarUi, BarView},
    combat_hud::{CombatHud, HudInput},
    encounters::CreatureLooks,
    game_root,
    host::{Event, Host, Kit, OpenGround},
    intent::Intent,
    items_look::ItemLooks,
    options_ui::Prefs,
    party_ui::PartyUi,
    spell_text, view::{self, Tone}, voice_ui,
};

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

fn main() -> EngineResult<()> {
    let root = game_root();
    let rules: &'static solvane_rules::Rules = Box::leak(Box::new(solvane_rules::Rules::load(root.join("../data")).map_err(bad)?));
    let shown = engine::env::text("TALK_VIEW").unwrap_or_else(|| "hud".into());
    let mut host = Host::new(rules, OpenGround, "Downs", vec![]);
    let mut seats = vec![];
    for (name, class, people) in [("Ysra", "paladin", "human"), ("Mira", "cleric", "elf"), ("Tarn", "warrior", "dwarf")] {
        seats.push(host.join_as(name, Kit::new(class, people, 40), [seats.len() as f32, 0., 0.], 0.).map_err(bad)?);
    }
    for (seat, line) in [
        (1, "I am at the well in the market"),
        (0, "Two minutes, I still have to sell the pelts"),
        (2, "Take your time. There is a gnoll camp north of the road, we could go there afterwards"),
        (1, "Good. I have learned the group heal"),
        (0, "On my way"),
    ] {
        host.apply_intent(seats[seat], Intent::PartyChat(line.into()));
        host.tick(); // the host takes one line a tick from each
    }
    let looks = CreatureLooks::load(&root.join("../data/looks/creatures.json")).map_err(bad)?;
    let mut hud = CombatHud::load(&root.join("ui"), &looks, rules.ui.target_debuffs.clone())?;
    hud.index_icons(&ItemLooks::load(root.join("../data/looks/items.json")).map_err(bad)?, rules);
    for hit in [41, 38, 52, 44, 47] {
        hud.say(format!("You hit the gnoll for {hit}, and it stumbles back towards the fire"), Tone::Quiet);
    }
    let skin = UiSkin::load(root.join("ui/skin.json"))?;
    let mut prefs = Prefs::load(None, true).map_err(bad)?;
    let mut chat = PartyUi::default();
    let who = seats[0];
    let friend = host.player(seats[1]).map(|p| p.unit).ok_or_else(|| bad("no friend"))?;
    prefs.voice.silence("Tarn");
    match shown.as_str() {
        "page" | "try" => prefs.ui.show_page("Voice"),
        "keys" => prefs.ui.show_page("Controls"),
        _ => {}
    }
    if shown == "try" {
        prefs.voice.try_out();
    }

    let mut bars_window = BarUi::new(&root.join("ui"))?;
    if shown == "bars" {
        bars_window.toggle(0);
    }
    let mut typing = false;
    let size = engine::env::text("TALK_SIZE").unwrap_or_else(|| "1600x900".into());
    let (wide, high) = size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or_else(|| bad("TALK_SIZE: 1600x900"))?;
    let settings = Settings::default().window(wide, high).quality(Quality::Low).vsync(false).fixed_dt(0.1);
    Engine::run_with_settings("party talk", settings, move |world, frame| {
        if frame.first {
            world.set_clear_color(rgb(52, 60, 66));
        }
        prefs.keep_in_step(world)?;
        // What this one says comes back as the friend's voice.
        for piece in prefs.voice.talk(true, true) {
            prefs.voice.hear(world, friend, "Mira", piece);
        }
        for e in host.take_events().iter().filter(|e| matches!(e.event, Event::PartyChat { .. })) {
            chat.on_event(&e.event, frame.time);
        }
        if prefs.ui.open {
            prefs.screen(world, frame, &skin)?;
            return Ok(());
        }
        if shown == "typing" && !typing {
            // (Again when it closed: a window without a desktop has no focus.)
            let enter = egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
            frame.ui.ctx().input_mut(|i| i.events.push(enter));
        }
        typing = chat.keys(frame, true);
        let party = view::party(&host, who);
        if let Some(mut v) = view::combat(&host, who) {
            v.meditation.get_or_insert(false); // the beads beside the portrait
            let walk = view::hud(&host, who);
            let sheet = host.fight().unit(v.unit).sheet();
            let bars = &host.player(who).ok_or_else(|| bad("no player"))?.kit.bars;
            let keys = prefs.opts.controls.keys().abilities().map(|k| k.as_str());
            let bar = bars.slots[0].clone().map(|id| v.slots.iter().position(|s| Some(&s.ability) == id.as_ref()));
            if bars_window.open {
                let icons: Vec<_> = sheet.abilities.iter().map(|a| hud.icon("paladin", &a.id)).collect();
                bars_window.draw(frame, &BarView {
                    rules: host.rules(), level: sheet.level, abilities: &sheet.abilities, icons: &icons, bars,
                    fighting: false, key: "N", slot_keys: &keys,
                });
                return Ok(());
            }
            let input = HudInput {
                pet_preview: &|_| None,
                combat: &v, cue: None, walk: walk.as_ref(), party: &party, away: &[], companion_open: None, class_id: "paladin",
                held: &[], bar: &bar, keys: &keys, bar_no: 0, switch_key: "Z", sit_key: "X", walk_key: "Shift", auto_key: "`",
                target_model: None, target_people: None,
                aura: &|unit, status| spell_text::aura_lines(host.rules(), host.fight(), unit, status, unit == v.unit),
            };
            hud.draw(frame, &input);
        }
        voice_ui::draw(frame, &skin, &party, &mut prefs.voice, &prefs.opts.voice, "V");
        chat.draw(frame, &skin, party.len(), None);
        Ok(())
    })
}
