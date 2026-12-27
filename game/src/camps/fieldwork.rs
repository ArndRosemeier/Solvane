//! Mount equipment on existing solid supports. One local model per kind,
//! instanced with the same transforms as its host across the continent.
use super::{
    outposts::{FLAME, SKY},
    CampProp, EngineCampPlan,
};
use crate::towns::{
    architecture::{panel, rib},
    landmarks::beam,
};
use engine::prelude::*;
use solvane_areas::life::ShelterMark;
use solvane_base::flat::Turn;
use std::f32::consts::TAU;

const TUSKS: &str = "__tusks";
const SUN: &str = "__sun";
const FORK: &str = "__fork";
const CHIMES: &str = "__chimes";
const TROPHIES: &str = "__trophies";
const VANE: &str = "__vane";
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

pub(super) fn mount(key: &str) -> Option<&'static str> {
    match key {
        "orc_yurt" => Some(TUSKS),
        "watchtower" => Some(SUN),
        _ => None,
    }
}

/// A low badge lashed to a front post of the lean-to. Hidden camps
/// keep a low profile. A militia's mast doubles as a signalling vane.
pub(super) fn marks(plan: &EngineCampPlan, mark: Option<ShelterMark>) -> Vec<CampProp> {
    let (key, [r, g, b]) = match mark {
        None => return Vec::new(),
        Some(ShelterMark::Vane(c)) => (VANE, c),
        Some(ShelterMark::Streamers(c)) => (FORK, c),
        Some(ShelterMark::Trophies(c)) => (TROPHIES, c),
        Some(ShelterMark::Chimes(c)) => (CHIMES, c),
    };
    plan.tents
        .iter()
        .map(|t| {
            let tent = Turn::rad(t.yaw).about([t.x, t.z]);
            let [x, z] = tent.to_world([t.half_w, t.half_l]);
            CampProp {
                key,
                place: Place::new(x as f32, (t.y + t.height) as f32, z as f32)
                    .with_yaw_deg(t.yaw.to_degrees() as f32)
                    .with_tint(rgb(r, g, b)),
            }
        })
        .collect()
}

fn ring(m: &mut Mesh, origin: Vec3, a: Vec3, b: Vec3, w: f32, col: Color) -> EngineResult<()> {
    let point = |i: i32| {
        let t = i as f32 * TAU / 24.;
        origin + a * t.sin() + b * t.cos()
    };
    for i in 0..24 {
        beam(m, point(i), point(i + 1), w, col)?;
    }
    Ok(())
}

pub(super) fn model(key: &str) -> EngineResult<Option<Mesh>> {
    let mut m = Mesh::new();
    let gold = rgb(213, 152, 62);
    let dark = rgb(66, 52, 54);
    let jade = rgb(36, 126, 126);
    let bone = rgb(231, 207, 147);
    match key {
        SKY => {
            // Brass armillary on a stepped slate chart stand.
            for (y, r, top, col) in [
                (0., 1.24, 0.27, dark),
                (0.27, 0.94, 0.39, gold),
                (0.39, 0.71, 1.26, jade),
                (1.26, 1.12, 1.44, dark),
                (1.44, 1.15, 1.51, gold),
            ] {
                rib(&mut m, [(Y * y, r), (Y * top, r)], col)?;
            }
            let p = Y * 2.7;
            let axis = Y * 0.88 + X * 0.475;
            ring(&mut m, p, X * 1.16, Y * 1.16, 0.083, gold)?;
            ring(&mut m, p, Z * 1.09, axis * 1.09, 0.067, jade)?;
            ring(&mut m, p, Z * 1.26, axis.cross(Z) * 1.26, 0.091, gold)?;
            beam(&mut m, p - axis * 1.32, p + axis * 1.32, 0.084, gold)?;
            rib(
                &mut m,
                [
                    (p - Y * 0.34, 0.09),
                    (p - Y * 0.18, 0.31),
                    (p, 0.36),
                    (p + Y * 0.18, 0.31),
                    (p + Y * 0.34, 0.09),
                ],
                gold,
            )?;
            for i in 0..8 {
                let t = TAU * i as f32 / 8.;
                let v = X * t.sin() + Z * t.cos();
                beam(
                    &mut m,
                    Y * 1.52 + v * 0.76,
                    Y * 1.52 + v * 0.95,
                    0.045,
                    jade,
                )?;
            }
        }
        FLAME => {
            let brick = rgb(147, 73, 43);
            for (y, r, top, r2, col) in [
                (0., 1.34, 0.54, 1.18, dark),
                (0.54, 1.19, 0.71, 1.19, jade),
                (0.71, 1., 3.21, 0.63, brick),
                (3.21, 0.85, 3.54, 0.85, gold),
                (3.54, 0.83, 4.14, 1.22, dark),
                (4.14, 1.23, 4.27, 1.23, gold),
            ] {
                rib(&mut m, [(Y * y, r), (Y * top, r2)], col)?;
            }
            for i in 0..6 {
                let t = TAU * i as f32 / 6.;
                let v = X * t.sin() + Z * t.cos();
                beam(&mut m, Y * 0.63 + v * 0.96, Y * 3.4 + v * 0.64, 0.15, jade)?;
                rib(
                    &mut m,
                    [(Y * 4.11 + v, 0.15), (Y * 4.55 + v * 1.28, 0.036)],
                    brick,
                )?;
            }
        }
        TUSKS => {
            let p = Y * 3.43;
            for side in [-1., 1.] {
                let d = X * side;
                rib(
                    &mut m,
                    [
                        (p - d * 0.22, 0.18),
                        (p + d * 0.57 + Y * 0.33, 0.155),
                        (p + d * 1.18 + Y * 1.01, 0.095),
                        (p + d * 1.24 + Y * 1.58, 0.014),
                    ],
                    bone,
                )?;
                beam(
                    &mut m,
                    p + d * 0.46 + Y * 0.33,
                    p + d * 0.62 + Y * 0.47,
                    0.36,
                    dark,
                )?;
            }
            beam(&mut m, p - Y * 0.29, p + Y * 1.32, 0.17, dark)?;
            let q = p + Y * 1.18;
            panel(
                &mut m,
                [q - Z * 0.05, q - Y * 0.49, q + X * 0.83 - Y * 0.26],
                rgb(151, 39, 22),
            )?;
        }
        SUN => {
            let p = Y * 7.26;
            beam(&mut m, Y * 5.72, p, 0.14, dark)?;
            ring(&mut m, p, X * 0.54, Y * 0.54, 0.082, gold)?;
            for i in 0..8 {
                let t = TAU * i as f32 / 8.;
                let v = X * t.sin() + Y * t.cos();
                rib(&mut m, [(p + v * 0.48, 0.105), (p + v * 0.88, 0.012)], gold)?;
            }
            beam(&mut m, p - X * 0.51, p + X * 0.51, 0.062, gold)?;
            beam(&mut m, p - Y * 0.51, p + Y * 0.51, 0.062, gold)?;
        }
        FORK | VANE | CHIMES | TROPHIES => badge(&mut m, key, bone)?,
        _ => return Ok(None),
    }
    Ok(Some(m))
}

/// What marks a shelter as its people's: a post with a dyed part. Only that
/// part takes the clan's colour, the wood and the horns keep their own.
fn badge(m: &mut Mesh, key: &str, bone: Color) -> EngineResult<()> {
    let wood = rgb(134, 104, 72);
    let cloth = rgb(255, 244, 198);
    let mut plain = Mesh::new();
    if matches!(key, CHIMES | TROPHIES) {
        beam(&mut plain, -Y * 0.22, Y * 0.93, 0.08, wood)?;
        let tip = Y * 0.86;
        beam(&mut plain, tip - X * 0.67, tip + X * 0.08, 0.063, wood)?;
        for i in 0..3 {
            let a = tip - X * (0.2 + 0.2 * i as f32);
            let b = a - Y * (0.13 + 0.05 * i as f32);
            beam(&mut plain, a, b, 0.019, wood)?;
            if key == CHIMES {
                let end = b - Y * (0.24 + 0.075 * i as f32);
                rib(m, [(b, 0.036), (end, 0.036)], Color::WHITE)?;
            } else {
                rib(
                    &mut plain,
                    [
                        (b, 0.07),
                        (b - Y * 0.2, 0.054),
                        (b - Y * 0.33 + Z * 0.1, 0.012),
                    ],
                    bone,
                )?;
                // Each horn hangs in a dyed binding.
                rib(m, [(b + Y * 0.02, 0.06), (b - Y * 0.07, 0.078)], cloth)?;
            }
        }
    } else {
        let tip = Y * if key == VANE { 1.37 } else { 0.87 };
        beam(&mut plain, -Y * 0.25, tip, 0.081, wood)?;
        for i in [0., 0.27] {
            let p = tip - Y * (0.05 + i);
            panel(
                m,
                [p, p - Y * 0.27, p - X * (0.88 - i) + Z * 0.19 - Y * 0.13],
                cloth,
            )?;
        }
        if key == VANE {
            beam(&mut plain, tip - X * 0.35, tip + X * 0.35, 0.062, wood)?;
        }
    }
    plain.set_surface_material(plain.surface_material().in_own_color());
    m.append_translated(&plain, Vec3::ZERO)
}

#[test]
fn equipment_is_built_once_in_model_space() -> EngineResult<()> {
    for key in [SKY, FLAME, TUSKS, SUN, FORK, VANE, CHIMES, TROPHIES] {
        let mesh = model(key)?.unwrap();
        assert!((1..1700).contains(&mesh.face_count()), "{key}");
    }
    Ok(())
}
