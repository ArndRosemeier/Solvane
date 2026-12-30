//! Ada's room by itself, for its pictures: `HOUR_ROOM=1`.
//!
//! `HOUR_VIEWS=<eye>><target>;...` are cameras, each held `HOUR_HOLD` frames
//! (8). A place is `side:right,ahead,high` (`entrance:0,-6,1.7`), or
//! `x,y,z` from the room's middle; the picture's up is the up at the eye, or
//! the world's outside. `HOUR_FILM=<file>` plays the game's own walk instead,
//! a line a frame from `HOUR_FROM` on: sixteen numbers (eye, way, up, feet,
//! the body's turn) as `film_the_walk_round_adas_room` writes them. The body
//! is played by one of her dress forms.
//! `HOUR_SKY` is the hour (17.4). Without any of them one walks it: WASD,
//! the right mouse button, Space.
use engine::prelude::*;
use engine::{env, glam::Vec3Swizzles};
use thirteenth_hour::home::{Files, Home};
use thirteenth_hour::room::{self, ROOM};
use thirteenth_hour::tour::{self, Hands};
use thirteenth_hour::{ArchSite, Walker};

struct View {
    eye: Vec3,
    way: Vec3,
    up: Vec3,
    body: Option<(Vec3, Quat)>,
}

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

fn numbers(raw: &str) -> EngineResult<Vec<f32>> {
    raw.split([',', ' ']).map(|n| n.trim().parse().map_err(|e| bad(format!("{raw:?}: {e}")))).collect()
}

fn place(raw: &str) -> EngineResult<Vec3> {
    let (side, rest) = match raw.split_once(':') {
        None => (None, raw),
        Some((name, rest)) => {
            (Some(room::side_named(name).ok_or_else(|| bad(format!("no side {name:?}")))?), rest)
        }
    };
    let n = numbers(rest)?;
    let [a, b, c] = n[..] else { return Err(bad(format!("{raw:?}: three numbers"))) };
    Ok(side.map_or(Vec3::new(a, b, c), |side| {
        let (p, up) = ROOM.at(side, a, b);
        p + up * c
    }))
}

fn views() -> EngineResult<Vec<View>> {
    if let Some(film) = env::path("HOUR_FILM") {
        let text = std::fs::read_to_string(&film).map_err(|e| bad(format!("{}: {e}", film.display())))?;
        return text
            .lines()
            .skip(env::number("HOUR_FROM").unwrap_or(0.) as usize)
            .map(|line| {
                let n = numbers(line)?;
                if n.len() != 16 {
                    return Err(bad(format!("{line:?}: sixteen numbers")));
                }
                let v = |i: usize| Vec3::new(n[i], n[i + 1], n[i + 2]);
                let turn = Quat::from_xyzw(n[12], n[13], n[14], n[15]).normalize();
                Ok(View { eye: v(0), way: v(3), up: v(6), body: Some((v(9), turn)) })
            })
            .collect();
    }
    let Some(raw) = env::text("HOUR_VIEWS") else { return Ok(vec![]) };
    raw.split(';')
        .map(|v| {
            let (eye, to) = v.split_once('>').ok_or_else(|| bad(format!("{v:?}: use eye>target")))?;
            let (eye, to) = (place(eye)?, place(to)?);
            let up = room::underfoot(eye).map_or(Vec3::Y, |s| s.up);
            Ok(View { eye, way: (to - eye).normalize(), up, body: None })
        })
        .collect()
}

pub fn run() -> EngineResult<()> {
    let views = views()?;
    let film = env::path("HOUR_FILM").is_some();
    let hold = if film { 1 } else { env::number("HOUR_HOLD").unwrap_or(8.) as usize };
    let hour = env::number("HOUR_SKY").unwrap_or(17.4) as f32;
    let site = ArchSite::west_of(Vec3::ZERO);
    let repo = solvane_base::repo::root();
    let mut home = Home::prepare(
        Files {
            assets: &repo.join("game/assets"),
            textures: &repo.join("calibration/assets/textures"),
            list: &repo.join("data/looks/ada_room.json"),
        },
        site.room(),
    )?;
    let (mut n, mut seconds) = (0, 0f64);
    let mut walker = None;
    let mut there = false;
    let mut double = None;
    let settings = Settings::default()
        .window(1280, 720)
        .quality(Quality::High)
        .vsync(!env::verify_run())
        .audio(false);
    Engine::run_with_settings("Solvane  /  Ada's room", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_view_distance(600.)?;
            tour::build(world, site)?;
            show_arch(world, site)?;
            if film {
                let form = repo.join("game/assets/props/palace/palace_dress_form.glb");
                let form = Model::load_with(form, repo.join("game/assets"), &EngineLimits::default())?;
                double = Some(world.spawn(form));
            }
            if views.is_empty() {
                walker = Some(Walker::enter(world, site)?);
            }
        }
        while !there {
            there = home.enter(world, 64)?;
        }
        seconds += f64::from(frame.dt);
        if let Some(walker) = &mut walker {
            let input = &frame.input;
            let looking = input.mouse_down(MouseButton::Right);
            world.set_pointer_lock(looking);
            let (dx, dy) = if looking { input.look_delta(0.12) } else { (0., 0.) };
            let hands = Hands { walk: input.move_xz(), turn: dx, look: dy, jump: input.pressed(Key::Space) };
            walker.step(world, hands, frame.dt)?;
        } else {
            let view = &views[(n / hold.max(1)).min(views.len() - 1)];
            let eye = site.room() + view.eye;
            world.look_first_person_up(eye, view.way, view.up);
            if let Some((feet, turn)) = view.body {
                let at = site.room() + feet;
                world.set_place(double.expect("spawned at the start"), Place::new(at.x, at.y, at.z).with_rotation(turn))?;
            }
        }
        let eye = world.camera().eye();
        home.step(world, seconds, eye)?;
        world.report("eye", format!("{:?}", (eye - site.room()).xyz()));
        n += 1;
        Ok(())
    })
}

/// The arch as the palace shows it.
fn show_arch(world: &mut World, site: ArchSite) -> EngineResult<()> {
    let (deck, frame, panes) = site.parts()?;
    let glass = world.add_material(engine_canopy::glass())?;
    world.place_prepared(deck, site.place())?;
    for mesh in frame {
        world.place_prepared(mesh, site.place())?;
    }
    for pane in panes {
        let id = world.place_prepared(pane, site.place())?;
        world.set_custom_material(id, glass)?;
        world.set_casts_shadow(id, false)?;
    }
    Ok(())
}
