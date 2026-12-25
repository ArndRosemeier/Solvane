//! The glade of a moon night and the stands of flowers round it.
//!
//! `MOON_SINCE`: seconds since dusk opened them (300); they take 45 to open.
//! `MOON_AT=x,z` is the glade. `MOON_VIEWS=x,y,z>x,y,z;...`: the camera and
//! what it looks at, in metres from the great flower, y over the ground
//! there. Each is held for `MOON_HOLD` frames (30).
use super::stage::{bad, ground, number, setting, views};
use engine::prelude::*;
use solvane_game::events::EventShow;
use solvane_game::host::{Host, OpenGround};
use solvane_game::look::LightFile;
use solvane_game::sounds::Sounds;
use solvane_rules::happenings::{EventsState, Happening, Kind};
use solvane_rules::save::WorldSave;
use std::sync::Arc;

const DEFAULT: &str = "0,1.7,14>0,0.6,0;5,1.2,5>0,0.9,0;1.2,1.3,1.6>0,1.2,0;40,1.7,30>20,0.3,0";
const HALF: f32 = 130.0;

pub fn run() -> EngineResult<()> {
    let root = solvane_game::game_root();
    let data = root.join("../data");
    let rules = &*Box::leak(Box::new(solvane_rules::Rules::load(&data).map_err(bad)?));
    let land = Arc::new(solvane_game::land::game_continent(
        &data,
        solvane_game::land::game_area()?,
        8.0,
    )?);
    let at = setting("MOON_AT").unwrap_or_else(|| "3700,1700".into());
    let (x, z) = at.split_once(',').ok_or_else(|| bad("MOON_AT: use x,z"))?;
    let [x, z]: [f32; 2] = [x.parse().map_err(bad)?, z.parse().map_err(bad)?];
    // The first night the sky really has for it.
    let night = |d: u64| {
        rules
            .events
            .of_day(&rules.world, d)
            .filter(|due| due.kind == Kind::MoonNight)
    };
    let due = (0..60)
        .find_map(night)
        .ok_or_else(|| bad("no moon night"))?;
    let now = Happening {
        kind: Kind::MoonNight,
        at: [x, land.height(x, z), z],
        way: vec![],
        leg: Default::default(),
        starts_s: due.starts_s,
        ends_s: due.ends_s,
        level: 12,
    };
    let over = |p: Vec3| Vec3::new(x + p.x, land.drawn_height(x + p.x, z + p.z) + p.y, z + p.z);
    let views = views("MOON_VIEWS", DEFAULT, over)?;
    let hold: usize = number("MOON_HOLD", 30)?;
    let clock = due.starts_s + number("MOON_SINCE", 300.0)?;
    let mut host = Host::new(rules, OpenGround, "Downs", vec![]);
    let mut save = WorldSave::new("Downs", "example", 0);
    save.clock_s = clock;
    save.events = EventsState {
        now: Some(now),
        had: None,
        craters: vec![],
    };
    host.restore_world(&save);
    let light = LightFile::load(&data.join("looks/light.json")).map_err(bad)?;
    let (hour, day) = solvane_game::sky_clock::SkyClock::sky_of(&rules.world, clock);
    let mut show = EventShow::new(land.clone());
    let mut sounds = None;
    let mut n = 0;
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false)
        .audio(false);
    Engine::run_with_settings("moon night", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky {
                day,
                ..PhysicalSky::at_hour(hour)
            }));
            world.set_moons(
                light
                    .moons
                    .iter()
                    .map(solvane_game::sky_clock::moon_spec)
                    .collect(),
            )?;
            world.set_view_distance(2000.0)?;
            sounds = Some(Sounds::load(&solvane_game::game_root())?);
            world.spawn(ground(&land, [x, z], HALF, 0.5, |_| rgb(86, 112, 58))?);
        }
        let (eye, to) = views[(n / hold.max(1)).min(views.len() - 1)];
        let Some(sounds) = sounds.as_mut() else {
            return Ok(());
        };
        world.look_at_up(eye, to, Vec3::Y);
        show.update(
            world,
            &host,
            None,
            sounds,
            clock + n as f64 / 60.0,
            frame.dt,
        )?;
        n += 1;
        Ok(())
    })
}
