//! Set WARREN_ID=hollow_sun for the observatory, or leave it unset for Gnollcrag.
//! Calibration scene: the Gnollcrag Warrens, the alpha's dungeon, carved into
//! the continent's streamed voxel ground (`data/dungeons/gnollcrag_warrens.json`)
//! with its lights and dressing (`solvane_game::dungeon`), shot from the
//! named views in `data/looks/dungeons/gnollcrag_warrens.json`.
//!
//! `GNOLL_VIEW=<name>` holds one view; `GNOLL_VIEW=tour` (default) shows
//! every view (`GNOLL_VIEW=tour:a,b,c` only those, in that order) for `GNOLL_FRAMES` (40) frames each (a software renderer
//! needs about 40 to mesh a deep cave's rock: shoot the last frames), in the file's order, so
//! one verify run with `--shots` takes them all (the run reports which view
//! each frame range shows). `GNOLL_HOUR` sets the hour (15.5). `GNOLL_EYE` and
//! `GNOLL_LOOK` ("x,y,z") add a view named `here` (`GNOLL_VIEW=here`);
//! `GNOLL_ROOMS=1` adds a view in every room, named by the room's id;
//! `GNOLL_LANTERN=1` carries the player's lantern at the camera (`=<metres>`: a
//! bright work light reaching that far). `GNOLL_LAND=0` leaves the rock away: a
//! quick look at the stonework and the lamps alone. `GNOLL_MOBS=<camp>,...` puts
//! the creatures of these camps in their rooms (`dwellers.rs`), `GNOLL_FIGHT=<camp>` lets one fight there (`fight.rs`). The dungeon's wonders
//! are there as in the game; `GNOLL_WONDERS=0` leaves them out. So are its doors, levers, notes and
//! chests; `GNOLL_OPEN=<id>,...` opens some first, `GNOLL_NOTICED=<id>,...` notices
//! secrets first (`fittings.rs`). `GNOLL_TRY=1`: in every second view somebody tries the torch, barrel or
//! shelf in its middle, so that its last frame shows how far the thing gives.
//!
//! Run: `cargo run --release -p gnollcrag`; shots: see `calibration/README.md`.
mod dwellers;
mod fight;
mod fittings;

use engine::flat;
use engine::glam::Vec2;
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_areas::Area;
use solvane_game::dungeon::{gate_ends, spawn_dungeon, DungeonLooks, DungeonProps};
use solvane_game::host::Event;
use solvane_game::host::{DoorLook, Doorway};
use solvane_game::land::spawn_land;
use solvane_game::portals::{PortalLooks, Portals};
use solvane_game::wonders::{self, Wonders, WondersFile};
use std::path::PathBuf;
use std::sync::Arc;

const WIDTH: u32 = 1376;
const HEIGHT: u32 = 768;
const FOV_Y: f32 = 60.0;
const ID: &str = "gnollcrag_warrens";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

fn main() -> EngineResult<()> {
    let data = root().join("../../data");
    let id = setting("WARREN_ID").unwrap_or_else(|| ID.into());
    let area = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").map_err(bad)?);
    let land = solvane_game::land::continent(&data, "veridia", Some(area.clone()), 8.0)?;
    let warrens: Vec<Arc<Warren>> = Warren::for_continent(&data, &land)
        .map_err(bad)?
        .into_iter()
        .map(Arc::new)
        .collect();
    let warren = warrens
        .iter()
        .find(|w| w.id() == id)
        .cloned()
        .ok_or_else(|| bad(format!("unknown warren {id}")))?;
    let c = Arc::new(land.with_dungeons(warrens));
    let looks = DungeonLooks::for_warren(&data.join("looks/dungeons"), &warren)?;
    let props = DungeonProps::load(&looks, &root().join("../../game/assets/props"))?;
    let all: Vec<(String, (Vec3, Vec3))> = looks
        .views
        .iter()
        .map(|(k, v)| {
            (
                k.clone(),
                (Vec3::from_array(v.eye), Vec3::from_array(v.look)),
            )
        })
        .collect();
    let mut all = all;
    // A made dungeon (a hollow, a delve) has no cameras of its own: one
    // stands in each room, off to a side and looking across it. (GNOLL_ROOMS=1
    // gives any dungeon these views too, by the id of the room.)
    if all.is_empty() || setting("GNOLL_ROOMS").is_some() {
        for p in &warren.file().pieces {
            let eye = warren.chamber_spot(&p.id, [0.35, 0.3]);
            let across = warren.chamber_spot(&p.id, [-0.7, -0.5]);
            if let (Ok((eye, _)), Ok((look, _))) = (eye, across) {
                let up = |[x, y, z]: [f32; 3], h: f32| Vec3::new(x, y + h, z);
                all.push((p.id.clone(), (up(eye, 1.7), up(look, 1.1))));
            }
        }
    }
    // GNOLL_EYE and GNOLL_LOOK ("x,y,z" each) add a view of their own, "here".
    // Several, with ";" between them, are "here", "here1", "here2".
    if let (Some(eye), Some(look)) = (setting("GNOLL_EYE"), setting("GNOLL_LOOK")) {
        let v = |s: &str| -> EngineResult<Vec3> {
            let n: Vec<f32> = s
                .split(',')
                .map(|n| n.trim().parse().map_err(bad))
                .collect::<EngineResult<_>>()?;
            (n.len() == 3)
                .then(|| Vec3::new(n[0], n[1], n[2]))
                .ok_or_else(|| bad(format!("not x,y,z: {s}")))
        };
        for (i, (eye, look)) in eye.split(';').zip(look.split(';')).enumerate() {
            let name = if i == 0 { "here".into() } else { format!("here{i}") };
            all.push((name, (v(eye)?, v(look)?)));
        }
    }
    let view = setting("GNOLL_VIEW").unwrap_or_else(|| "tour".into());
    let per: u64 = setting("GNOLL_FRAMES")
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let hour: f32 = setting("GNOLL_HOUR")
        .and_then(|v| v.parse().ok())
        .unwrap_or(15.5);
    let pick = |name: &str| {
        all.iter()
            .find(|(k, _)| k == name)
            .cloned()
            .ok_or_else(|| {
                    let known: Vec<&str> = all.iter().map(|v| v.0.as_str()).collect();
                    bad(format!("GNOLL_VIEW: no view {name} among {known:?}"))
                })
    };
    // The views shown, in order: all of them, a list, or one held.
    let (views, tour) = match view.strip_prefix("tour") {
        Some("") => (all.clone(), true),
        Some(list) => (
            list.trim_start_matches(':')
                .split(',')
                .map(|n| pick(n.trim()))
                .collect::<EngineResult<Vec<_>>>()?,
            true,
        ),
        None => (vec![pick(&view)?], false),
    };
    let mut doorways = Portals::load(
        PortalLooks::load(&data.join("looks/portals.json")).map_err(bad)?,
        &root().join("../../game/assets/fx"),
    )?;
    let settings = Settings::default()
        .window(WIDTH, HEIGHT)
        .vsync(false)
        .quality(Quality::High);
    let waters = solvane_game::look::LightFile::load(&data.join("looks/light.json")).map_err(bad)?.water;
    let mut wonder = match setting("GNOLL_WONDERS").as_deref() {
        Some("0") => None,
        _ => {
            let mut file = WondersFile::load(&data).map_err(bad)?;
            file.places.retain(|p| p.dungeon == id);
            let props = root().join("../../game/assets/props");
            let one = [warren.clone()];
            Some(wonders::prepare_with_props(&file, &one, Some(&props)).map_err(bad)?)
        }
    };
    let mut wonders: Option<Wonders> = None;
    let mut realms = solvane_game::realm::Realms::load(&data.join("looks/realms.json")).map_err(bad)?;
    let mut rotors = vec![];
    let mut spills = vec![];
    let mut reveal = None;
    let mut embers = vec![];
    let mut things = solvane_game::dungeon::things::Things::default();
    let mut dwellers = dwellers::Dwellers::load(&data, &warren)?;
    let mut bout = fight::Bout::load(&data, &warren, &area, &c)?;
    let mut fittings = fittings::Fittings::load(&data, &root().join("../../game/assets/props"), &warren, &area, &c)?;
    let mut frame_no = 0u64;
    let mut shown_view = String::new();
    let mut dark = solvane_game::dungeon::dark_light::DarkLight::default();
    let mut canals = solvane_game::dungeon::high_water::Canals::default();
    let mut lantern: Option<LampId> = None;
    Engine::run_with_settings(
        "Solvane calibration: authored warrens",
        settings,
        move |world, frame| {
            if frame.first {
                world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
                world.set_light_shafts(4.0)?;
                world.set_view_distance(6000.0)?;
                world.set_camera_lens(FOV_Y, 0.1);
                // Comparisons: GNOLL_GI=0 lights without the probes (plain sky
                // light everywhere), GNOLL_DEBUG=<flags> sets Engine's debug shading.
                if setting("GNOLL_GI").as_deref() == Some("0") {
                    world.set_global_illumination(None);
                }
                if let Some(flags) = setting("GNOLL_DEBUG") {
                    world.set_debug_shading(flags.parse().map_err(bad)?);
                }
                if setting("GNOLL_LAND").as_deref() != Some("0") {
                    spawn_land(world, &area, Some(&c), None, false)?;
                }
                let shown = spawn_dungeon(
                    world,
                    &warren,
                    &looks,
                    &props,
                    &|x, z| c.height(x, z),
                    &std::collections::BTreeSet::new(),
                )?;
                world.report("dungeon_lamps", shown.lamps.len());
                world.report("dungeon_props", shown.props);
                rotors = shown.rotors;
                spills = shown.spills;
                reveal = shown.reveal;
                embers = shown.embers;
                things.add(shown.things);
                if let Some(made) = wonder.take() {
                    wonders = Some(Wonders::spawn(world, made, vec![warren.clone()])?);
                }
                if let Some(d) = &mut dwellers {
                    d.spawn(world)?;
                }
                // The mouth: a doorway that stands open (the game's host makes
                // the same one, `Host::add_gate`).
                for (id, (near, far, size)) in gate_ends(&warren).into_iter().enumerate() {
                    let door = Doorway {
                        id: id as u32,
                        look: DoorLook::Cave,
                        near_up: [0., 1., 0.],
                        near,
                        far,
                        by: None,
                        to: None,
                        until: None,
                        size: Some(size),
                    };
                    doorways.on_event(
                        world,
                        &Event::DoorOpened(door),
                        solvane_game::intent::PlayerId(0),
                        frame.time,
                    )?;
                }
                for (i, (k, _)) in views.iter().enumerate() {
                    world.report(
                        format!("view_{k}"),
                        format!("frames {}..{}", i as u64 * per, (i as u64 + 1) * per),
                    );
                }
            }
            let (name, (eye, look)) = {
                let i = if tour {
                    ((frame_no / per) as usize).min(views.len() - 1)
                } else {
                    0
                };
                if tour && frame_no / per >= views.len() as u64 {
                    world.request_exit();
                }
                views[i].clone()
            };
            frame_no += 1;
            let d = look - eye;
            let yaw = flat::yaw_of(d);
            let pitch = d.y.atan2(Vec2::new(d.x, d.z).length()).to_degrees();
            world.look_first_person(eye, yaw, pitch);
            if let Some(b) = &mut bout {
                // The camera stands at the eye and keeps the beast in view.
                let at = b.play(world, frame.dt)? + Vec3::Y * 3.0;
                world.look_at_up(eye, at, Vec3::Y);
            }
            let solvane = || solvane_game::realm::Outside {
                sky: Some(PhysicalSky::at_hour(hour)),
                atmosphere: None,
                clouds: None,
            };
            realms.follow(world, &c, eye, solvane)?;
            if let Some(w) = &mut wonders {
                w.update(world, eye, &[eye - Vec3::Y * 2.], frame.dt)?;
            }
            if let Some(d) = &mut dwellers {
                d.update(world, frame, &|camp| fittings.sweep(camp))?;
            }
            for r in &mut rotors {
                r.sync(world, eye, frame.time, false)?;
            }
            // (A third of a second later it has given as far as it goes.)
            if setting("GNOLL_TRY").is_some() && (frame_no / per) % 2 == 1 && frame_no % per == per - 22 {
                let tried = things.meant(eye, d.normalize(), eye - Vec3::Y * 1.7, 50.).map(|t| (t.thing, t.at, t.label.to_owned()));
                let (thing, at, label) = tried.ok_or_else(|| bad(format!("GNOLL_TRY: nothing to try in the middle of {name}")))?;
                world.report(format!("tried_{name}"), format!("{label} at {at:?}"));
                things.stir(thing, at);
            }
            things.update(world, frame.dt)?;
            for s in &mut spills {
                s.sync(world)?;
            }
            for e in &mut embers {
                e.sync(world)?;
            }
            // The Underways hide their boards and the keeper until one is near.
            if let Some(r) = &mut reveal {
                r.sync(world, frame.time)?;
            }
            // GNOLL_LANTERN=1: the player's lantern at the camera's hip;
            // GNOLL_LANTERN=<metres>: a bright white work light that far.
            if let Some(v) = setting("GNOLL_LANTERN") {
                let at = eye - Vec3::Y * 0.7;
                match lantern {
                    Some(lamp) => world.set_lamp_position(lamp, at)?,
                    None => {
                        let lamp = match v.parse::<f32>() {
                            Ok(reach) if reach > 1.0 => {
                                Lamp::point(at, rgb(255, 255, 255), 8.0, reach)
                            }
                            _ => solvane_game::lantern::light(at),
                        };
                        lantern = Some(world.add_lamp(lamp)?);
                    }
                }
            }
            if name != shown_view {
                // Deep caves are many voxel chunks a column: give the stream
                // time (a software renderer is slow), and say how long it took.
                let eye_adaptation = EyeAdaptation::default();
                let underground = c.height(eye.x, eye.z) - eye.y > 6.;
                world.set_under_land_light(underground.then(|| looks.gloom.light()))?;
                world.set_eye_adaptation(Some(if underground {
                    let eye = eye_adaptation.range(1.0, looks.eye_brighter_stops)?;
                    eye.compensation(eye.compensation_stops() + looks.eye_compensation_stops)?
                } else {
                    eye_adaptation
                }));
                let t0 = std::time::Instant::now();
                let ready = world.prepare_stream(300.0);
                world.report(
                    format!("stream_{name}"),
                    format!("ready {ready} after {:.1} s", t0.elapsed().as_secs_f32()),
                );
                shown_view = name.clone();
            }
            if let Some((id, _)) = waters.get_key_value(warren.id()) {
                solvane_game::look::WaterTint::follow_with_override(world, &waters, [], Some((id, 1.)));
            }
            doorways.update(world, frame.time)?;
            fittings.clock((frame_no / per) as usize);
            fittings.show(world, frame.dt)?;
            // The canals of the place, too (docs/dungeons/high_water.md).
            canals.update(world, Some(&warren), fittings.time_s())?;
            // A dark hour of the place, at the second GNOLL_TIME names (docs/dungeons/dark_hours.md).
            if warren.dark_hour().is_some() && c.height(eye.x, eye.z) - eye.y > 6. {
                dark.update(world, Some((&warren, eye - Vec3::Y * 1.7)), fittings.time_s(), 0.25)?;
                world.set_under_land_light(Some(dark.air(looks.gloom.light(), &warren)))?;
            }
            world.report("view", &name);
            // Water the land's water window holds at the eye (none is expected
            // in the warren: its pools are still sheets).
            let wet = world
                .water()
                .map(|w| (w.surface_at(eye), w.stats().wet_cells));
            world.report(format!("water_{name}"), format!("{wet:?}"));
            world.report("doorways_open", doorways.open_count());
            Ok(())
        },
    )
}
