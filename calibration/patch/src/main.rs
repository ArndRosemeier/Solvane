//! Calibration scene: one square kilometre of the Suncoast Downs, generated
//! from `data/areas` (the area strategy's first proof, 2026-12-06).
//!
//! The authored map (`maps/suncoast_patch.json`: the road, Beacon Hill's
//! tower, the Broken Aqueduct) and the biome and POI recipes go through the
//! `areas` crate; the game's `land` module draws them on Engine's streamed
//! world, the same code the game walks on. This scene only adds the cameras.
//!
//! Views (`PATCH_VIEW`):
//! - `hero` (default): the Broken Aqueduct from the road, the hand spot's
//!   own camera, for the paint-over comparison;
//! - `audit`: the walking audit. Every `PATCH_AUDIT_FRAMES` frames the camera
//!   jumps to another seeded spot of the patch, at a player's follow camera,
//!   and reports whether a POI and the landmark are in view
//!   (`audit_<n>_poi`, `audit_<n>_landmark`, and the shares over all shots).
//!
//! Run: `cargo run --release -p patch`. Verify runs: see `calibration/README.md`.
use engine::flat;
use engine::glam::Vec2;
use engine::prelude::*;
use solvane_areas::{noise, Area};
use solvane_game::land::spawn_land;
use std::path::PathBuf;
use std::sync::Arc;

const WIDTH: u32 = 1376;
const HEIGHT: u32 = 768;
const FOV_Y: f32 = 50.0;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

// ------------------------------------------------------------------ camera

fn yaw_pitch(from: Vec3, to: Vec3) -> (f32, f32) {
    let d = to - from;
    let yaw = flat::yaw_of(d);
    let pitch = d.y.atan2(Vec2::new(d.x, d.z).length()).to_degrees();
    (yaw, pitch)
}

/// A seeded player spot for audit shot `n`: on walkable ground, off the
/// pieces, with a facing.
fn audit_spot(area: &Area, n: u32) -> (Vec3, f32) {
    let b = area.map.bounds;
    let mut k = 0;
    loop {
        let h = noise::hash3(area.seed() ^ 0xA0D17, n as i64, k);
        let x = b[0] + 40.0 + noise::unit(h) * (b[2] - b[0] - 80.0);
        let z = b[1] + 40.0 + noise::unit(h.rotate_left(20)) * (b[3] - b[1] - 80.0);
        let yaw = noise::unit(h.rotate_left(40)) * 360.0;
        k += 1;
        if area.slope(x, z) < 0.4 || k > 50 {
            return (Vec3::new(x, area.height(x, z), z), yaw);
        }
    }
}

/// Is a point in view of the camera (inside the frame and not hidden by
/// the ground or a piece)?
fn in_view(world: &World, eye: Vec3, yaw: f32, pitch: f32, target: Vec3, max: f32) -> bool {
    let d = target - eye;
    let dist = d.length();
    if dist > max || dist < 1.0 {
        return false;
    }
    let (ty, tp) = yaw_pitch(eye, target);
    let half_h = FOV_Y * 0.5 * WIDTH as f32 / HEIGHT as f32;
    let dy = engine::angle::turn_deg(yaw, ty);
    if dy.abs() > half_h * 0.9 || (tp - pitch).abs() > FOV_Y * 0.45 {
        return false;
    }
    match world.cast_ray(eye, d / dist, dist) {
        Some(hit) => hit.distance > dist - 4.0,
        None => true,
    }
}

fn main() -> EngineResult<()> {
    let data = root().join("../../data/areas");
    let area = Arc::new(
        Area::load(&data, "suncoast_patch")
            .map_err(|e| EngineError::InvalidValue(e.to_string()))?,
    );
    let view = setting("PATCH_VIEW").unwrap_or_else(|| "hero".into());
    let hour = setting("PATCH_HOUR")
        .and_then(|h| h.parse::<f32>().ok())
        .unwrap_or(16.5);
    let audit_frames = setting("PATCH_AUDIT_FRAMES")
        .and_then(|h| h.parse::<u64>().ok())
        .unwrap_or(40);
    let settings = Settings::default()
        .window(WIDTH, HEIGHT)
        .vsync(false)
        .quality(Quality::High);
    let mut audit = (0u32, 0u32, 0u32); // shots, with a POI, with the landmark
    let mut shot_cam: Option<(Vec3, f32, f32)> = None;
    let mut frame_no: u64 = 0;
    Engine::run_with_settings(
        "Solvane calibration: Suncoast Downs patch",
        settings,
        move |world, frame| {
            if frame.first {
                world.set_physical_sky(Some(PhysicalSky::at_hour(hour)));
                world.set_eye_adaptation(Some(EyeAdaptation::default()));
                world.set_weathering(Weathering::new(0.6, 0.7)?.edge_width(0.05)?);
                world.set_view_distance(4000.0)?;
                world.set_camera_lens(FOV_Y, 0.1);
                // The same land the game walks on (`solvane_game::land`); no
                // bodies, nobody walks here.
                let meshes = spawn_land(world, &area, None, None, false)?.piece_meshes;
                world.report("pois", area.pois.len());
                world.report("piece_meshes", meshes);
                world.report("sight_coverage", area.sight_coverage());
            }

            // The camera.
            let this_frame = frame_no;
            frame_no += 1;
            let (eye, yaw, pitch) = if view == "audit" {
                let n = (this_frame / audit_frames) as u32;
                let (feet, face) = audit_spot(&area, n);
                let back = Vec3::new(face.to_radians().sin(), 0.0, face.to_radians().cos());
                let mut eye = feet - back * 5.5 + Vec3::Y * 2.8;
                eye.y = eye.y.max(area.height(eye.x, eye.z) + 1.0);
                let (y, p) = yaw_pitch(eye, feet + back * 30.0 + Vec3::Y * 1.6);
                (eye, y, p)
            } else {
                let mut v = area.map.hand_spots[0]
                    .view
                    .clone()
                    .expect("the hand spot has a view");
                // PATCH_EYE / PATCH_LOOK = "x,z,height above ground": another camera.
                let three = |name: &str| {
                    setting(name).and_then(|s| {
                        let n: Vec<f32> =
                            s.split(',').filter_map(|t| t.trim().parse().ok()).collect();
                        (n.len() == 3).then(|| [n[0], n[1], n[2]])
                    })
                };
                if let Some([x, z, h]) = three("PATCH_EYE") {
                    (v.eye, v.eye_height_m) = ([x, z], h);
                }
                if let Some([x, z, h]) = three("PATCH_LOOK") {
                    (v.look_at, v.look_height_m) = ([x, z], h);
                }
                let eye = Vec3::new(
                    v.eye[0],
                    area.height(v.eye[0], v.eye[1]) + v.eye_height_m,
                    v.eye[1],
                );
                let at = Vec3::new(
                    v.look_at[0],
                    area.height(v.look_at[0], v.look_at[1]) + v.look_height_m,
                    v.look_at[1],
                );
                let (y, p) = yaw_pitch(eye, at);
                (eye, y, p)
            };
            world.look_first_person(eye, yaw, pitch);
            if frame.first || shot_cam.is_none_or(|c| c.0 != eye) {
                world.prepare_stream(20.0);
                shot_cam = Some((eye, yaw, pitch));
            }

            // The walking audit: judge each spot just before the camera moves on.
            if view == "audit" && this_frame % audit_frames == audit_frames - 2 {
                let n = (this_frame / audit_frames) as u32;
                let sight = area.map.pois.sight_m;
                let poi = area.sight_points().iter().any(|p| {
                    let t = Vec3::new(p[0], area.height(p[0], p[1]) + 1.2, p[1]);
                    in_view(world, eye, yaw, pitch, t, sight)
                });
                let landmark = area.map.landmarks.iter().any(|l| {
                    let t = Vec3::new(l.at[0], area.height(l.at[0], l.at[1]) + 12.0, l.at[1]);
                    in_view(world, eye, yaw, pitch, t, 3000.0)
                });
                audit.0 += 1;
                audit.1 += poi as u32;
                audit.2 += landmark as u32;
                world.report(format!("audit_{n}_poi"), poi);
                world.report(format!("audit_{n}_landmark"), landmark);
                world.report("audit_shots", audit.0);
                world.report("audit_poi_share", audit.1 as f32 / audit.0 as f32);
                world.report("audit_landmark_share", audit.2 as f32 / audit.0 as f32);
            }
            world.check("camera above the ground", eye.y > area.height(eye.x, eye.z));
            Ok(())
        },
    )
}
