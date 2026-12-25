//! The great migration by itself: the herd as the game draws it, on a quick
//! mesh of real open land.
//!
//! `HERD_AT=x,z,heading` is where the middle of its way lies and where it
//! goes; `HERD_SINCE` the seconds since it set out (half of its time).
//! `HERD_VIEWS=x,y,z>x,y,z;...`: the camera and what it looks at, in metres
//! from the middle of the column: across, up from the ground there, and
//! ahead. Each is held for `HERD_HOLD` frames (30). `HERD_HOUR` sets the sky.
//!
//! Shoot: `calibration/world_events/README.md`.
use super::stage::{bad, ground, number, point, setting, views};
use engine::prelude::*;
use solvane_game::events::EventShow;
use solvane_game::host::{Host, OpenGround};
use solvane_game::livestock::Livestock;
use solvane_game::sounds::Sounds;
use solvane_rules::happenings::{EventsState, Happening, Kind};
use solvane_rules::save::WorldSave;
use std::sync::Arc;

const DEFAULT: &str = "60,3,-20>0,1,20;34,1.7,10>0,1.2,24;14,1.7,-6>-4,1.2,20;90,26,-90>0,0,20";
/// Half the side of the land that is laid out, m.
const HALF: f32 = 340.0;
/// Where the herd crosses: the open steppe.
const AT: &str = "3700,-350,70";
const STARTS: f64 = 1000.0;

pub fn run() -> EngineResult<()> {
    let root = solvane_game::game_root();
    let data = root.join("../data");
    let rules = &*Box::leak(Box::new(solvane_rules::Rules::load(&data).map_err(bad)?));
    let land = Arc::new(solvane_game::land::game_continent(
        &data,
        solvane_game::land::game_area()?,
        8.0,
    )?);
    let Vec3 {
        x,
        y: z,
        z: heading,
    } = point(&setting("HERD_AT").unwrap_or_else(|| AT.into()))?;
    let line = solvane_base::flat::Frame::new([x, z], heading);
    let lasts = rules.events.kinds[&Kind::Migration].lasts_s;
    let way: Vec<[f32; 2]> = (-28..=28)
        .map(|i| line.to_world([(i as f32 * 0.4).sin() * 14.0, i as f32 * 30.0]))
        .collect();
    let now = Happening {
        kind: Kind::Migration,
        at: [way[0][0], land.height(way[0][0], way[0][1]), way[0][1]],
        way,
        leg: Default::default(),
        starts_s: STARTS,
        ends_s: STARTS + lasts,
        level: 12,
    };
    let since = number("HERD_SINCE", lasts * 0.5)?;
    let herd = rules.events.herd(&now).ok_or_else(|| bad("no herd"))?;
    let mid = herd.middle(STARTS + since);
    let own = solvane_base::flat::Frame::new(mid, heading);
    let over = |p: Vec3| {
        let [x, z] = own.to_world([p.x, p.z]);
        Vec3::new(x, land.drawn_height(x, z) + p.y, z)
    };
    let views = views("HERD_VIEWS", DEFAULT, over)?;
    let hold: usize = number("HERD_HOLD", 30)?;
    let hour = number("HERD_HOUR", 8.0)?;
    let mut host = Host::new(rules, OpenGround, "Steppe", vec![]);
    let mut save = WorldSave::new("Steppe", "example", 0);
    save.clock_s = STARTS + since;
    save.events = EventsState {
        now: Some(now),
        had: None,
        craters: vec![],
    };
    host.restore_world(&save);
    let animals = Livestock::load(&root)?;
    let mut show = EventShow::new(land.clone());
    let mut sounds = None;
    let mut n = 0;
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false)
        .audio(false);
    Engine::run_with_settings("great herd", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_view_distance(2000.0)?;
            sounds = Some(Sounds::load(&solvane_game::game_root())?);
            world.spawn(ground(&land, mid, HALF, 2.0, |_| rgb(158, 142, 84))?);
        }
        let (eye, to) = views[(n / hold.max(1)).min(views.len() - 1)];
        let Some(sounds) = sounds.as_mut() else {
            return Ok(());
        };
        world.look_at_up(eye, to, Vec3::Y);
        show.update(
            world,
            &host,
            Some(&animals),
            sounds,
            STARTS + since + f64::from(n as u32) / 60.0,
            frame.dt,
        )?;
        n += 1;
        Ok(())
    })
}
