//! The travelling merchant ship by itself, on a quick sea over the real bed,
//! without her captain (who is one of the townsfolk).
//!
//! `SHIP_AT` picks a landing of `data/events.json` (the first) and
//! `SHIP_SINCE` the seconds since she came in sight (400: she lies at anchor
//! and sells). `SHIP_BY=ship` measures the views from the ship, not from the
//! stall. `SHIP_VIEWS=x,y,z>x,y,z;...`: the camera and what it looks at, in
//! metres: across, up from the ground (from the sea for the ship), and ahead,
//! which is inland at the stall. Each is held for `SHIP_HOLD` frames (30).
//! `SHIP_HOUR` sets the sky.
use super::stage::{bad, ground, number, setting, views};
use engine::prelude::*;
use engine::water::{HeightMapTerrain, Sea, Swell, Water, WaterLook, WaterRegion};
use solvane_game::events::EventShow;
use solvane_game::host::{Host, OpenGround};
use solvane_game::sounds::Sounds;
use solvane_rules::happenings::{EventsState, Happening, Kind};
use solvane_rules::save::WorldSave;
use std::sync::Arc;

const DEFAULT: &str = "2.5,1.7,6>0,1.3,0;9,2.4,9>-4,2,-20";
const HALF: f32 = 130.0;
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
    let def = &rules.events.ship;
    let at = setting("SHIP_AT").unwrap_or_else(|| def.landings[0].id.clone());
    let landing = def
        .landings
        .iter()
        .find(|l| l.id == at)
        .ok_or_else(|| bad(format!("SHIP_AT={at}: no such landing")))?;
    let [x, z, yaw] = landing.stall;
    let now = Happening {
        kind: Kind::MerchantShip,
        at: [x, land.drawn_height(x, z), z],
        way: solvane_game::host::ship_way::sea_way(&land, landing)
            .ok_or_else(|| bad("no way through the sea"))?,
        leg: Default::default(),
        starts_s: STARTS,
        ends_s: STARTS + rules.events.kinds[&Kind::MerchantShip].lasts_s,
        level: 12,
    };
    let clock = STARTS + number("SHIP_SINCE", 400.0)?;
    let berth = def.berth(&now, clock).ok_or_else(|| bad("no berth"))?;
    let by_ship = setting("SHIP_BY").is_some_and(|v| v == "ship");
    let own = if by_ship {
        solvane_base::flat::Frame::new(berth.at, berth.yaw_deg)
    } else {
        solvane_base::flat::Frame::new([x, z], yaw)
    };
    let sea = land.map.frame.sea_level_m;
    let over = |p: Vec3| {
        let [x, z] = own.to_world([p.x, p.z]);
        Vec3::new(
            x,
            p.y + if by_ship {
                sea
            } else {
                land.drawn_height(x, z).max(sea)
            },
            z,
        )
    };
    let views = views("SHIP_VIEWS", DEFAULT, over)?;
    let hold: usize = number("SHIP_HOLD", 30)?;
    let hour = number("SHIP_HOUR", 9.0)?;
    let mut host = Host::new(rules, OpenGround, "Coast", vec![]);
    let mut save = WorldSave::new("Coast", "example", 0);
    save.clock_s = clock;
    save.events = EventsState {
        now: Some(now),
        had: None,
        craters: vec![],
    };
    host.restore_world(&save);
    let mut show = EventShow::new(land.clone());
    let mut sounds = None;
    let mut n = 0;
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(false)
        .audio(false);
    Engine::run_with_settings("merchant ship", settings, move |world, frame| {
        let mid = if by_ship { berth.at } else { [x, z] };
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_view_distance(3000.0)?;
            sounds = Some(Sounds::load(&solvane_game::game_root())?);
            world.spawn(ground(&land, mid, HALF, 1.0, |_| rgb(196, 176, 138))?);
            let bed = HeightMapTerrain(|x, z| land.drawn_height(x, z));
            let mid = Vec2::from(mid);
            let mut water = Water::new(
                WaterRegion::new(mid - HALF, mid + HALF, 1.0, -80.0, 60.0),
                &bed,
            )
            .with_look(WaterLook::ocean());
            water.flood_sea(sea);
            water.set_sea(Some(Sea::calm(sea).with_swell(Swell {
                height: 0.4,
                period: 7.0,
                direction_deg: 250.0,
            })));
            world.set_water(Some(water));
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
