//! One road bridge of Veridia on its land, built as the game builds it
//! (`Continent::bridges`, `land::bridges`), on a quick mesh of the ground
//! round it: a fast look at how a bridge sits on its banks without
//! streaming the whole continent.
//!
//! `BRIDGE=<n>` (0..; default the watch road's bridge by Gnollcrag),
//! `BRIDGE_VIEW=side|end|high` (default side), `BRIDGE_DIST` metres (70).
//!
//! Shoot: `python <Engine>/tools/verify.py bridges --manifest-path Cargo.toml --frames 3`
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::Warren;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use std::path::PathBuf;
use std::sync::Arc;

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

/// The ground round a point as one coloured mesh, and the water over it.
fn ground_mesh(c: &Continent, at: [f32; 2], half: f32, step: f32) -> EngineResult<(Mesh, Mesh)> {
    let n = (half * 2.0 / step) as usize;
    let mut land = Mesh::new();
    let mut water = Mesh::new();
    let mut ids = vec![];
    for j in 0..=n {
        for i in 0..=n {
            let (x, z) = (
                at[0] - half + i as f32 * step,
                at[1] - half + j as f32 * step,
            );
            let h = c.height(x, z);
            let id = land.add_point(Vec3::new(x - at[0], h, z - at[1]))?;
            let road = c
                .road_at(x, z)
                .is_some_and(|r| r.distance < r.width_m * 0.5 + 0.5);
            let color = if road {
                rgb(150, 128, 96)
            } else {
                rgb(96, 122, 70)
            };
            land.set_point_color(id, color)?;
            ids.push(id);
        }
    }
    for j in 0..n {
        for i in 0..n {
            let k = j * (n + 1) + i;
            // Both sides: a quick look, not a game mesh.
            land.add_quad(ids[k], ids[k + 1], ids[k + n + 2], ids[k + n + 1])?;
            land.add_quad(ids[k], ids[k + n + 1], ids[k + n + 2], ids[k + 1])?;
            let (x, z) = (
                at[0] - half + (i as f32 + 0.5) * step,
                at[1] - half + (j as f32 + 0.5) * step,
            );
            if let Some(w) = c.water_level(x, z).filter(|w| *w > c.height(x, z) - 0.05) {
                let (x0, z0) = (x - at[0] - step * 0.5, z - at[1] - step * 0.5);
                let p = [
                    water.add_point(Vec3::new(x0, w, z0))?,
                    water.add_point(Vec3::new(x0, w, z0 + step))?,
                    water.add_point(Vec3::new(x0 + step, w, z0 + step))?,
                    water.add_point(Vec3::new(x0 + step, w, z0))?,
                ];
                for id in p {
                    water.set_point_color(id, rgb(60, 92, 120))?;
                }
                water.add_quad(p[0], p[3], p[2], p[1])?;
                water.add_quad(p[0], p[1], p[2], p[3])?;
            }
        }
    }
    Ok((land, water))
}

fn main() -> EngineResult<()> {
    let map =
        WorldMap::load(&data(), "veridia").map_err(|e| EngineError::InvalidValue(e.to_string()))?;
    let patch = Arc::new(
        Area::load(&data().join("areas"), "suncoast_patch")
            .map_err(|e| EngineError::InvalidValue(e.to_string()))?,
    );
    let dungeons = Warren::load_all(&data().join("dungeons"))
        .map_err(|e| EngineError::InvalidValue(e.to_string()))?
        .into_iter()
        .map(Arc::new)
        .collect();
    let c = Continent::new(map, Some(patch), 8.0).with_dungeons(dungeons);
    let which = setting("BRIDGE")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or_else(|| {
            c.bridges
                .iter()
                .position(|b| (b.crossing[0] - 218.0).hypot(b.crossing[1] + 2718.0) < 50.0)
                .unwrap_or(0)
        });
    let b = c.bridges.get(which).ok_or_else(|| {
        EngineError::InvalidValue(format!(
            "BRIDGE={which}: there are {} bridges",
            c.bridges.len()
        ))
    })?;
    let looks = solvane_game::land::Looks::load(&solvane_game::land::textures_dir())?;
    let parts = solvane_game::land::bridges(&c, &looks)?;
    let at = b.crossing;
    let (land, water) = ground_mesh(&c, at, 90.0, 1.0)?;
    let mid = b.deck_at(b.length() * 0.5);
    let (p0, p1) = (
        b.deck_at(b.length() * 0.5 - 1.0),
        b.deck_at(b.length() * 0.5 + 1.0),
    );
    let yaw = (p1[0] - p0[0]).atan2(p1[2] - p0[2]).to_degrees();
    let dist: f32 = setting("BRIDGE_DIST")
        .and_then(|v| v.parse().ok())
        .unwrap_or(70.0);
    let view = setting("BRIDGE_VIEW").unwrap_or_else(|| "side".into());
    let (turn, height) = match view.as_str() {
        "end" => (0.0, 4.0),
        "high" => (90.0, 30.0),
        _ => (90.0, 3.0),
    };
    let a = (yaw + turn).to_radians();
    let target = Vec3::new(mid[0] - at[0], mid[1] - 1.5, mid[2] - at[1]);
    let (ex, ez) = (
        at[0] + target.x + a.sin() * dist,
        at[1] + target.z + a.cos() * dist,
    );
    let eye = Vec3::new(
        ex - at[0],
        c.height(ex, ez)
            .max(c.water_level(ex, ez).unwrap_or(f32::MIN))
            + height,
        ez - at[1],
    );
    let name = format!(
        "{} bridge over the {}",
        c.roads[b.road].id, c.rivers[b.river].id
    );
    let settings = Settings::default().window(1280, 720).vsync(false);
    let mut land = Some(land);
    let mut water = Some(water);
    let mut parts = Some(
        parts
            .into_iter()
            .nth(which)
            .map(|p| p.1)
            .unwrap_or_default(),
    );
    Engine::run_with_settings("bridges", settings, move |world, frame| {
        if frame.first {
            world.set_physical_sky(Some(PhysicalSky::at_hour(15.5)));
            if let Some(m) = land.take() {
                world.spawn(m);
            }
            if let Some(m) = water.take() {
                world.spawn(m);
            }
            for (mesh, place) in parts.take().unwrap_or_default() {
                let id = world.spawn(mesh);
                let p = place.position;
                world.set_place(
                    id,
                    Place::new(p.x - at[0], p.y, p.z - at[1]).with_yaw_deg(place.yaw_degrees),
                )?;
            }
        }
        let d = target - eye;
        let yaw = d.x.atan2(d.z).to_degrees();
        let pitch = (d.y / d.length()).asin().to_degrees();
        world.look_first_person(eye, yaw, pitch);
        frame.ui.text(Anchor::TopLeft, name.clone());
        world.report("bridge", name.clone());
        Ok(())
    })
}
