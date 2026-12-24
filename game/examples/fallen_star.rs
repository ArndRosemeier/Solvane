//! A star falling on real land, by itself: the streak, its landing and the
//! crater, on a quick mesh with the game's own grass colour.
//!
//! `STAR_VIEWS=since@x,y,z>x,y,z;...`: seconds since the star showed, then the
//! camera and what it looks at, in metres from the middle of the crater, with
//! y over the ground there as it was. Each is held for `STAR_HOLD` frames (12).
//! `STAR_HOUR` sets the sky (19.5).
//!
//! Shoot: `calibration/world_events/README.md`.
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_game::events::EventShow;
use solvane_game::host::{Host, OpenGround};
use solvane_game::sounds::Sounds;
use solvane_rules::happenings::{EventsState, Happening, Kind};
use solvane_rules::save::WorldSave;
use std::sync::Arc;

const DEFAULT: &str = "3@0,1.8,60>30,60,-120;5.6@0,1.8,60>0,12,0;40@9,3.4,15>0,-1,0;40@-5,2.2,7>0,-1.4,0;40@30,2,50>0,1,0";
/// Half the side of the land that is laid out, m.
const HALF: f32 = 130.0;
/// Where the star falls: open downs.
const AT: [f32; 2] = [3700.0, 1700.0];
const STARTS: f64 = 1000.0;

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

fn point(raw: &str) -> EngineResult<Vec3> {
    let n: Vec<f32> = raw.split(',').map(|n| n.trim().parse().map_err(bad)).collect::<EngineResult<_>>()?;
    match n[..] {
        [x, y, z] => Ok(Vec3::new(x, y, z)),
        _ => Err(bad(format!("{raw:?}: use x,y,z"))),
    }
}

/// The land as one mesh, turf outside and burnt earth in the crater.
fn ground(c: &Continent, step: f32) -> EngineResult<Mesh> {
    let n = (HALF * 2.0 / step) as usize;
    let mut m = Mesh::new();
    let mut ids = Vec::with_capacity((n + 1) * (n + 1));
    for j in 0..=n {
        for i in 0..=n {
            let (x, z) = (AT[0] - HALF + i as f32 * step, AT[1] - HALF + j as f32 * step);
            let id = m.add_point(Vec3::new(x, c.height(x, z), z))?;
            let burnt = c.craters().scorch(x, z);
            m.set_point_color(id, rgb(104, 122, 62).lerp(rgb(58, 49, 42), burnt))?;
            ids.push(id);
        }
    }
    for j in 0..n {
        for i in 0..n {
            let k = j * (n + 1) + i;
            m.add_quad(ids[k], ids[k + n + 1], ids[k + n + 2], ids[k + 1])?;
        }
    }
    TextureLayer::load(solvane_game::land::textures_dir().join("beach_sand"), 2.6)?.apply_triplanar(&mut m)?;
    Ok(m)
}

fn main() -> EngineResult<()> {
    let data = solvane_game::game_root().join("../data");
    let rules = &*Box::leak(Box::new(solvane_rules::Rules::load(&data).map_err(bad)?));
    let land = Arc::new(solvane_game::land::game_continent(&data, solvane_game::land::game_area()?, 8.0)?);
    let at = [AT[0], land.height(AT[0], AT[1]), AT[1]];
    let now = Happening { kind: Kind::FallenStar, at, way: vec![], starts_s: STARTS, ends_s: STARTS + 1500.0, level: 12 };
    let crater = now.crater(&rules.events.star).ok_or_else(|| bad("no crater"))?;
    let over = |p: Vec3| {
        let (x, z) = (at[0] + p.x, at[2] + p.z);
        Vec3::new(x, land.height(x, z) + p.y, z)
    };
    let views: Vec<(f64, Vec3, Vec3)> = setting("STAR_VIEWS")
        .unwrap_or_else(|| DEFAULT.into())
        .split(';')
        .map(|v| {
            let (since, v) = v.split_once('@').ok_or_else(|| bad(format!("{v:?}: use since@eye>target")))?;
            let (eye, to) = v.split_once('>').ok_or_else(|| bad(format!("{v:?}: use since@eye>target")))?;
            Ok((since.parse().map_err(bad)?, over(point(eye)?), over(point(to)?)))
        })
        .collect::<EngineResult<_>>()?;
    let hold: usize = setting("STAR_HOLD").map_or(Ok(12), |v| v.parse().map_err(bad))?;
    let hour: f32 = setting("STAR_HOUR").map_or(Ok(19.5), |v| v.parse().map_err(bad))?;
    let host_at = |craters| -> EngineResult<Host> {
        let mut host = Host::new(rules, OpenGround, "Downs", vec![]);
        let mut save = WorldSave::new("Downs", "example", 0);
        save.events = EventsState { now: Some(now.clone()), had: None, craters };
        host.restore_world(&save);
        Ok(host)
    };
    let (flying, landed) = (host_at(vec![])?, host_at(vec![crater])?);
    let falls_s = rules.events.star.falls_s;
    let mut show = EventShow::new(land.clone());
    let mut sounds = None;
    let mut turf = None;
    let mut n = 0;
    let settings = Settings::default().window(1280, 720).quality(Quality::High).vsync(false).audio(false);
    Engine::run_with_settings("fallen star", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_view_distance(2000.0)?;
            sounds = Some(Sounds::load(&solvane_game::game_root())?);
        }
        let k = n / hold.max(1);
        let (since, eye, to) = views[k.min(views.len() - 1)];
        let since = since + (n % hold.max(1)) as f64 / 60.0;
        let down = since >= falls_s;
        let host = if down { &landed } else { &flying };
        let Some(sounds) = sounds.as_mut() else { return Ok(()) };
        world.look_at_up(eye, to, Vec3::Y);
        show.update(world, host, None, sounds, STARTS + since, frame.dt)?;
        if turf.as_ref().is_none_or(|(d, _)| *d != down) {
            if let Some((_, old)) = turf.take() {
                world.despawn(old);
            }
            turf = Some((down, world.spawn(ground(&land, 0.5)?)));
        }
        n += 1;
        Ok(())
    })
}
