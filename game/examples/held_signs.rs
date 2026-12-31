//! What one sees of who holds a place that changes hands (`data/areas/signs/`), one after the
//! other on a strip of real land, without the game: pictures in a minute or two.
//!
//! `SIGNS=robbers,the_dead` picks them (else all), 40 m apart. The camera stands before each for
//! `SIGNS_HOLD` frames (12), `SIGNS_FROM=x,y,z` from its middle (-6,2.6,-7), at `SIGNS_HOUR` (11).
//! `SIGNS_AT=x,z` is where the first lies.
//!
//! `cd game && SIGNS_HOUR=23 python <Engine>/tools/verify.py held_signs --manifest-path Cargo.toml --shots 11,23`
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::life::{HeldBy, HeldPlace};
use solvane_game::camps::held::HeldSigns;
use solvane_game::host::{Host, OpenGround};
use std::sync::Arc;

const APART_M: f32 = 40.0;

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

fn numbers<const N: usize>(name: &str, or: [f32; N]) -> EngineResult<[f32; N]> {
    let Ok(raw) = std::env::var(name) else { return Ok(or) };
    let all: Vec<f32> = raw.split(',').map(|n| n.trim().parse().map_err(bad)).collect::<EngineResult<_>>()?;
    all.try_into().map_err(|_| bad(format!("{name}: {N} numbers with commas")))
}

/// The ground from `from` on, along x, a metre a cell.
fn spawn_land(world: &mut World, land: &Continent, from: [f32; 2], long: usize) -> EngineResult<()> {
    const BESIDE: usize = 60;
    let (wide, deep) = (long + BESIDE * 2, BESIDE * 2);
    let mut m = Mesh::new();
    let mut ids = vec![];
    for j in 0..=deep {
        for i in 0..=wide {
            let (x, z) = (from[0] + i as f32 - BESIDE as f32, from[1] + j as f32 - BESIDE as f32);
            let id = m.add_point(Vec3::new(x, land.drawn_height(x, z), z))?;
            m.set_point_color(id, rgb(150, 156, 120))?;
            ids.push(id);
        }
    }
    let row = wide + 1;
    for k in (0..deep * row).filter(|k| k % row < wide) {
        m.add_quad(ids[k], ids[k + row], ids[k + row + 1], ids[k + 1])?;
    }
    (*texture_layer(NaturalLayer::WildGrass)).clone().apply_triplanar(&mut m)?;
    world.spawn(m);
    Ok(())
}

fn main() -> EngineResult<()> {
    let data = solvane_game::game_root().join("../data");
    let land = Arc::new(solvane_game::land::game_continent(&data, solvane_game::land::game_area()?, 8.)?);
    let signs = solvane_areas::life::signs::load(&data).map_err(bad)?;
    let names: Vec<String> = match std::env::var("SIGNS") {
        Ok(some) => some.split(',').map(String::from).collect(),
        Err(_) => signs.keys().cloned().collect(),
    };
    let from = numbers("SIGNS_AT", [-2050.0, 4040.0])?;
    let eye = numbers("SIGNS_FROM", [-6.0, 2.6, -7.0])?;
    let [hour] = numbers("SIGNS_HOUR", [11.0])?;
    let [hold] = numbers("SIGNS_HOLD", [12.0])?;
    let places = names.iter().enumerate().map(|(n, name)| {
        let at = [from[0] + n as f32 * APART_M, from[1]];
        let sign = signs.get(name).ok_or_else(|| bad(format!("no sign {name}")))?.clone();
        // No camp of that name is in the world, so nobody of it was killed.
        let who = HeldBy {
            camps: vec![name.clone()], own: false, creatures: vec![], weight: 1.0, active: vec![],
            stands: vec![[at[0] + 1.5, at[1] + 1.0]], sign: Some(sign),
        };
        Ok(HeldPlace { id: name.clone(), region: "cinderwick".into(), at, who: vec![who], empty: 0.0, stays_days: None })
    });
    let places: Vec<HeldPlace> = places.collect::<EngineResult<_>>()?;
    let rules: &'static _ = Box::leak(Box::new(solvane_rules::Rules::load(&data).map_err(bad)?));
    let mut host = Host::new(rules, OpenGround, "Signs", vec![]);
    host.set_held_places(Arc::new(places.clone()));
    host.tick();
    let mut shown = HeldSigns::new(land.clone());
    let mut n = 0;
    let settings = Settings::default().window(960, 540).vsync(false);
    Engine::run_with_settings("held signs", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
            world.set_view_distance(600.)?;
            spawn_land(world, &land, from, names.len() * APART_M as usize)?;
        }
        let at = places[(n / hold.max(1.0) as usize).min(places.len() - 1)].at;
        let ground = |x: f32, z: f32| land.drawn_height(x, z);
        let from = Vec3::new(at[0] + eye[0], ground(at[0] + eye[0], at[1] + eye[2]) + eye[1], at[1] + eye[2]);
        shown.update(world, &host, from)?;
        world.look_at_up(from, Vec3::new(at[0], ground(at[0], at[1]) + 0.4, at[1]), Vec3::Y);
        n += 1;
        Ok(())
    })
}
