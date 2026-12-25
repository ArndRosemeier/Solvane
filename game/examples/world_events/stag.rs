//! The white stag and the hoard it leads to, on a quick mesh of real land.
//!
//! `STAG_LEG` is the stand it goes to (3) and `STAG_SINCE` the seconds since
//! it left the one before (60: it has long arrived). `STAG_BY=hoard` looks at
//! the hoard instead, with the stag at its last stand. `STAG_AT=x,z,heading`
//! is where its way begins. `STAG_VIEWS=x,y,z>x,y,z;...`: the camera and what
//! it looks at, in metres from the stag (or the hoard, ahead being out of its
//! mouth): across, up from the ground there, and ahead. Each is held for `STAG_HOLD` frames (30).
use super::stage::{bad, ground, number, point, setting, views};
use engine::prelude::*;
use solvane_game::events::EventShow;
use solvane_game::host::{Host, OpenGround};
use solvane_game::sounds::Sounds;
use solvane_rules::happenings::{EventsState, Happening, Kind, Leg};
use solvane_rules::save::WorldSave;
use std::sync::Arc;

const DEFAULT: &str = "5,1.6,3>0,1.3,0;-2.6,1.7,3.2>0,1.6,0.6;14,2,-14>0,1,0";
const HALF: f32 = 90.0;
const AT: &str = "3700,1700,30";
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
    } = point(&setting("STAG_AT").unwrap_or_else(|| AT.into()))?;
    let line = solvane_base::flat::Frame::new([x, z], heading);
    let def = &rules.events.stag;
    let steps = (def.way_m() / 15.0).ceil() as i32 + 1;
    let way: Vec<[f32; 2]> = (0..=steps)
        .map(|i| line.to_world([(i as f32 * 0.5).sin() * 6.0, i as f32 * 15.0]))
        .collect();
    let by_hoard = setting("STAG_BY").is_some_and(|v| v == "hoard");
    let to = if by_hoard {
        def.legs
    } else {
        number("STAG_LEG", 3)?
    };
    let since: f64 = number("STAG_SINCE", 60.0)?;
    let mut now = Happening {
        kind: Kind::WhiteStag,
        at: [x, 0.0, z],
        way,
        leg: Leg { to, left_s: STARTS },
        starts_s: STARTS - 300.0,
        ends_s: STARTS + 1500.0,
        level: 12,
    };
    let hoard = def.way(&now).beside(def.leg_m * def.legs as f32, 9.0);
    now.at = [hoard[0], land.height(hoard[0], hoard[1]), hoard[1]];
    let mut host = Host::new(rules, OpenGround, "Downs", vec![]);
    let mut save = WorldSave::new("Downs", "example", 0);
    save.clock_s = STARTS + since;
    save.events = EventsState {
        now: Some(now),
        had: None,
        craters: vec![],
    };
    host.restore_world(&save);
    let (stag, yaw, _) = host.stag().ok_or_else(|| bad("the stag is gone"))?;
    let mid = if by_hoard { hoard } else { stag };
    // Somebody stands by, as always in the game: it turns to them.
    let beside = solvane_base::flat::Frame::new(stag, yaw).to_world([14.0, 4.0]);
    host.join(
        "Ava",
        [beside[0], land.height(beside[0], beside[1]), beside[1]],
        0.0,
    );
    // The hoard is looked at by its mouth, which opens towards the way.
    let mouth = way_near(&host, hoard);
    let own = solvane_base::flat::Frame::new(mid, if by_hoard { mouth } else { yaw });
    let over = |p: Vec3| {
        let [x, z] = own.to_world([p.x, p.z]);
        Vec3::new(x, land.drawn_height(x, z) + p.y, z)
    };
    let views = views("STAG_VIEWS", DEFAULT, over)?;
    let hold: usize = number("STAG_HOLD", 30)?;
    let hour = number("STAG_HOUR", 7.2)?;
    let mut show = EventShow::new(land.clone());
    let mut sounds = None;
    let mut n = 0;
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false)
        .audio(false);
    Engine::run_with_settings("white stag", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_view_distance(2000.0)?;
            sounds = Some(Sounds::load(&solvane_game::game_root())?);
            world.spawn(ground(&land, mid, HALF, 0.5, |_| rgb(86, 112, 58))?);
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
            STARTS + since + n as f64 / 60.0,
            frame.dt,
        )?;
        n += 1;
        Ok(())
    })
}

/// The heading from the hoard to the nearest point of the stag's way.
fn way_near(host: &Host, hoard: [f32; 2]) -> f32 {
    let far = |p: &&[f32; 2]| solvane_base::flat::dist(hoard, **p);
    let way = host.events().now.iter().flat_map(|n| &n.way);
    way.min_by(|a, b| far(a).total_cmp(&far(b)))
        .map_or(0.0, |&p| solvane_base::flat::yaw_to(hoard, p))
}
