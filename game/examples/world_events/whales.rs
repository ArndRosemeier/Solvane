//! The whale passage by itself, on a quick sea over the real bed.
//!
//! `WHALE_DO=breath|dive|leap` picks the move that is looked at (leap): the
//! scene begins `WHALE_BEFORE` seconds before its height (1.0). `WHALE_AT=x,z,heading`
//! is where the middle of the way lies. `WHALE_VIEWS=x,y,z>x,y,z;...`: the
//! camera and what it looks at, in metres from where that whale is at the
//! height of its move: across, up from the sea, and ahead. Each is held for
//! `WHALE_HOLD` frames (30). `WHALE_HOUR` sets the sky, `WHALE_SKY=overcast` greys it.
use super::stage::{bad, ground, number, point, setting, views};
use engine::prelude::*;
use engine::water::{HeightMapTerrain, Sea, Swell, Water, WaterLook, WaterRegion};
use solvane_game::events::EventShow;
use solvane_game::host::{Host, OpenGround};
use solvane_game::sounds::Sounds;
use solvane_rules::happenings::{EventsState, Happening, Kind, Move};
use solvane_rules::save::WorldSave;
use std::sync::Arc;

const DEFAULT: &str = "42,3,10>0,2.5,0";
const HALF: f32 = 160.0;
const AT: &str = "5200,2600,20";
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
    } = point(&setting("WHALE_AT").unwrap_or_else(|| AT.into()))?;
    let line = solvane_base::flat::Frame::new([x, z], heading);
    let sea = land.map.frame.sea_level_m;
    let half = rules.events.pod.way_m[0] * 0.5;
    let way = vec![line.to_world([0.0, -half]), line.to_world([0.0, half])];
    let now = Happening {
        kind: Kind::WhalePassage,
        at: [way[0][0], sea, way[0][1]],
        way,
        leg: Default::default(),
        starts_s: STARTS,
        ends_s: STARTS + rules.events.kinds[&Kind::WhalePassage].lasts_s,
        level: 1,
    };
    let act = match setting("WHALE_DO").as_deref() {
        Some("breath") => Move::Breath,
        Some("dive") => Move::Dive,
        None | Some("leap") => Move::Leap,
        Some(other) => return Err(bad(format!("WHALE_DO={other}: use breath, dive or leap"))),
    };
    let pod = rules.events.pod(&now).ok_or_else(|| bad("no pod"))?;
    let at_height = (0..14_000)
        .map(|i| STARTS + 60.0 + f64::from(i) * 0.1)
        .find_map(|clock| {
            pod.whales.iter().find_map(|w| {
                let pose = pod.pose(w, clock);
                let here = pose
                    .act
                    .is_some_and(|(m, t, _)| m == act && (0.0..0.1).contains(&(t - act.peak_s())));
                here.then_some((clock, pose))
            })
        });
    let (clock, pose) = at_height.ok_or_else(|| bad("none does that"))?;
    let mid = pod.way.beside(pose.along_m, pose.side_m);
    let own = solvane_base::flat::Frame::new(mid, heading);
    let over = |p: Vec3| {
        let [x, z] = own.to_world([p.x, p.z]);
        Vec3::new(x, sea + p.y, z)
    };
    let views = views("WHALE_VIEWS", DEFAULT, over)?;
    let hold: usize = number("WHALE_HOLD", 30)?;
    let hour = number("WHALE_HOUR", 8.0)?;
    let weather = match setting("WHALE_SKY").as_deref() {
        None | Some("clear") => SkyWeather::CLEAR,
        Some("overcast") => SkyWeather::OVERCAST,
        Some(other) => return Err(bad(format!("WHALE_SKY={other}: use clear or overcast"))),
    };
    let clock = clock - number("WHALE_BEFORE", 1.0)?;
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
    Engine::run_with_settings("whale passage", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour).with_weather(weather)));
            // The game's own air and grade: spray tuned under a plainer sky glows in the game.
            world.set_atmosphere(Some(
                Atmosphere::earth()
                    .haze(12.0)
                    .haze_height(320.0)
                    .distance_scale(11.0),
            ))?;
            world.set_color_grade(ColorGrade {
                exposure: 0.77,
                contrast: 1.6,
                temperature: 0.45,
                ..ColorGrade::default()
            })?;
            world.set_view_distance(3000.0)?;
            sounds = Some(Sounds::load(&solvane_game::game_root())?);
            world.spawn(ground(&land, mid, HALF, 4.0, |_| rgb(120, 116, 96))?);
            let bed = HeightMapTerrain(|x, z| land.drawn_height(x, z));
            let mid = Vec2::from(mid);
            let mut water = Water::new(
                WaterRegion::new(mid - HALF, mid + HALF, 1.0, -80.0, 60.0),
                &bed,
            )
            .with_look(WaterLook::ocean());
            water.flood_sea(sea);
            water.set_sea(Some(Sea::calm(sea).with_swell(Swell {
                height: 0.5,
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
