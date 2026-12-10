//! Calibration scene: the towns' two bands, side by side on a green.
//!
//! The game's own musicians (`game/src/musicians.rs`, dressed and posed
//! from `data/townsfolk.json`) with nothing round them, so how each
//! instrument is held and played can be fitted and shot in a minute
//! instead of a game run. Their first piece starts at once.
//!
//! `MUSICIANS_VIEW=all` (default) shows both bands; an instrument's name
//! (`lute`, `wind_flute`, `drum`, `lyre`, `fiddle`, `brass_horn`) goes
//! close to its player, `<name>_side` from their bow-arm side. `tour` goes
//! round all twelve of those, 0.2 s each from second 1.5 (verify shots at
//! frames 96, 108, .. 228: front and side of each player in band order).
//! `MUSICIANS_PEOPLE=<people>` dresses another people (default `human`).
//! `MUSICIANS_RESTING=1`: they never start, so they rest between pieces
//! with their instruments on the floor (the first second shows them
//! taking nothing up).
use engine::prelude::*;
use solvane_game::musicians::{standing, Band};
use solvane_game::townsfolk;
use solvane_song::Music;
use std::path::PathBuf;
use std::sync::Arc;

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../game");

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

fn main() -> EngineResult<()> {
    let root = PathBuf::from(GAME);
    let view = std::env::var("MUSICIANS_VIEW").unwrap_or_else(|_| "all".into());
    let people = std::env::var("MUSICIANS_PEOPLE").unwrap_or_else(|_| "human".into());
    let resting = std::env::var("MUSICIANS_RESTING").is_ok_and(|v| v == "1");
    let (spec, players, instruments) = townsfolk::band_models(&root, &people).map_err(bad)?;
    let music = Arc::new(Music::load(&root.join("../data/music.json")).map_err(bad)?);
    let spec = spec.musicians;
    let mut bands: Vec<Band> = vec![];
    // (instrument, where its player's feet are, facing in degrees).
    let mut who: Vec<(String, Vec3, f32)> = vec![];
    let settings = Settings::default().vsync(false);
    Engine::run_with_settings("musicians", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(15.0)));
            let ground = world.spawn(Shape::box_at(
                (0.0, 0.0, 0.0),
                (60.0, 0.2, 60.0),
                rgb(96, 118, 74),
            )?);
            world.set_place(ground, Place::new(0.0, -0.1, 0.0))?;
            let wall = world.spawn(Shape::box_at(
                (0.0, 0.0, 0.0),
                (30.0, 4.0, 0.4),
                rgb(150, 140, 126),
            )?);
            world.set_place(wall, Place::new(0.0, 2.0, -3.0))?;
            for (i, band) in spec.bands.iter().enumerate() {
                // Facing +Z, toward the camera.
                let spot = [-2.6 + 5.2 * i as f64, 0.0, std::f64::consts::FRAC_PI_2];
                let places: Vec<(Vec3, f32)> =
                    standing(spot, band.instruments.len(), spec.spacing_m)
                        .into_iter()
                        .map(|(x, z, yaw)| (Vec3::new(x, 0.0, z), yaw))
                        .collect();
                for (kind, (feet, yaw)) in band.instruments.iter().zip(&places) {
                    who.push((kind.clone(), *feet, *yaw));
                }
                // Out since a while: the first piece is due. Every player
                // of the band, also of one that comes alone in a town.
                bands.push(Band::spawn(
                    world,
                    &spec,
                    band,
                    "calibration",
                    (0..band.instruments.len()).collect(),
                    &players,
                    &instruments,
                    &places,
                    -8.0,
                )?);
            }
        }
        // MUSICIANS_RESTING=1: nobody near, so they rest, instruments down.
        let ears = if resting {
            Vec3::splat(1.0e4)
        } else {
            Vec3::ZERO
        };
        for band in &mut bands {
            band.tick(world, &spec, &music, frame.time, ears, true, 1.0)?;
        }
        let touring;
        let view = if view == "tour" {
            let k = (((frame.time - 1.5) / 0.2).floor().max(0.0) as usize) % (who.len() * 2);
            touring = format!("{}{}", who[k / 2].0, if k % 2 == 1 { "_side" } else { "" });
            touring.as_str()
        } else {
            view.as_str()
        };
        let (name, side) = match view.strip_suffix("_side") {
            Some(n) => (n, true),
            None => (view, false),
        };
        match who.iter().find(|(kind, ..)| kind == name) {
            Some((_, feet, yaw)) => {
                // The orbit's angle runs from +X toward +Z; a facing from +Z toward +X.
                let (turn, far) = if side { (62.0, 1.25) } else { (0.0, 1.9) };
                world.look_orbit(*feet + Vec3::Y * 1.38, far, 90.0 - yaw + turn, 6.0);
            }
            None if name == "all" => world.look_orbit((0.0, 1.15, 0.0), 7.4, 90.0, 6.0),
            None => return Err(bad(format!("MUSICIANS_VIEW={view}: no such instrument"))),
        }
        world.check(
            "every band is out with its players",
            bands
                .iter()
                .zip(&spec.bands)
                .all(|(b, s)| b.entities().len() == s.instruments.len()),
        );
        for band in &bands {
            world.report(format!("{} band", band.post), &band.playing);
            world.report(format!("{} band does", band.post), band.doing());
        }
        if !resting && frame.time > 4.0 {
            world.check(
                "the bands took their instruments up",
                bands.iter().all(|b| b.holds_instruments()),
            );
        }
        Ok(())
    })
}
