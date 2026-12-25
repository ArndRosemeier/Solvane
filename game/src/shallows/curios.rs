//! The little finds between stops. Their teeth, handles and stamped faces
//! stand out against sand and are readable from the north, looking south.
use super::quarter::{bar, bronze, gold, oxide, post, radial};
use crate::{
    title::{lathe, torus, Facing},
    towns::architecture::rib,
};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

/// Different objects can share an interaction, e.g. the lost boot and the
/// pair of salvage weights. Choose their appearance before collecting batches.
pub(super) fn shape<'a>(id: &'a str, kind: &'a str) -> &'a str {
    match id.strip_prefix("coast/") {
        Some("coal") => "gauge",
        Some("invoice") => "compass",
        Some(
            s @ ("boot" | "mug" | "coin" | "rope" | "anchor" | "rung" | "tea" | "ticket" | "pot"
            | "key" | "chime"),
        ) => s,
        _ => kind,
    }
}

fn iron() -> Color {
    rgb(69, 70, 69)
}
fn stone() -> Color {
    rgb(93, 118, 101)
}
fn ivory() -> Color {
    rgb(227, 211, 154)
}
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub(super) fn model(kind: &str) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut glow = Mesh::new();
    match kind {
        "post" | "plate" | "ticket" => sign(&mut m, kind)?,
        "tablet" => tablet(&mut m)?,
        "bucket" | "pot" | "mug" | "tea" => vessel(&mut m, kind)?,
        "scrap" | "rung" => teeth(&mut m, kind == "rung")?,
        "weight" | "boot" => boots(&mut m, kind == "boot")?,
        "lens" | "glass" | "gauge" | "compass" | "coin" => dial(&mut m, &mut glow, kind)?,
        "light" | "chime" => lantern(&mut m, &mut glow, kind == "light")?,
        "key" | "rope" | "anchor" => ironwork(&mut m, kind)?,
        _ => {
            return Err(EngineError::InvalidValue(format!(
                "Unknown Brass Coast find {kind}"
            )))
        }
    }
    m.set_surface_material(SurfaceMaterial {
        metallic: 0.36,
        roughness: 0.54,
        ..SurfaceMaterial::DEFAULT.with_variation(67., 6.)
    });
    if glow.point_count() > 0 {
        glow.set_surface_material(SurfaceMaterial {
            // Glass takes its light from the water: more of its own burnt out
            // to a white disc in the bright shallows.
            emission: match kind {
                "light" => 5.4,
                "lens" | "glass" => 0.06,
                _ => 0.67,
            },
            roughness: 0.19,
            metallic: 0.42,
            ..SurfaceMaterial::DEFAULT
        });
        m.append_translated(&glow, Vec3::ZERO)?;
    }
    Ok(m)
}

fn hoop(m: &mut Mesh, at: Vec3, r: f32, s: f32, c: Color) -> EngineResult<()> {
    m.append_translated(&torus(r, s, 16, 6, c)?, at)
}

fn rim(m: &mut Mesh, at: Vec3, r: f32, s: f32, c: Color) -> EngineResult<()> {
    let point = |i: f32| {
        let a = i * TAU / 18.;
        at + v(a.sin(), a.cos(), 0.) * r
    };
    for i in 0..18 {
        bar(m, point(i as f32), point((i + 1) as f32), s, c)?;
    }
    Ok(())
}

fn disk(m: &mut Mesh, at: Vec3, r: f32, d: f32, c: Color) -> EngineResult<()> {
    m.append_translated(&Mesh::cylinder(at, Z, r, d, 20, c)?, Vec3::ZERO)
}

fn sign(m: &mut Mesh, kind: &str) -> EngineResult<()> {
    let h = Y * 0.815;
    post(
        m,
        Y * 0.377,
        0.11,
        1.31,
        if kind == "plate" {
            rgb(169, 50, 24)
        } else {
            bronze()
        },
    )?;
    for y in [0.135, 0.459, 1.024] {
        post(m, Y * y, 0.153, 0.065, gold())?;
    }
    m.add_box(h - Z * 0.117, v(0.932, 0.382, 0.11), oxide())?;
    m.add_box(
        h - Z * 0.181,
        v(0.846, 0.268, 0.033),
        if kind == "ticket" { ivory() } else { iron() },
    )?;
    for x in [-0.413, 0.413] {
        for y in [-0.146, 0.146] {
            disk(m, h + v(x, y, -0.19), 0.027, 0.076, gold())?;
        }
    }
    let p = h - Z * 0.209;
    if kind == "post" {
        // A straight-ahead mark from the approach and a three-dimensional
        // arrow for a diver looking down from the surface. +Z is south.
        for x in [-0.25, 0., 0.25] {
            for sign in [-1., 1.] {
                bar(
                    m,
                    p + v(x + sign * 0.089, -0.063, 0.),
                    p + v(x, 0.057, 0.),
                    0.026,
                    gold(),
                )?;
            }
        }
        let vane = Y * 1.143;
        post(m, vane - Y * 0.076, 0.059, 0.212, bronze())?;
        let tip = vane + Z * 0.502;
        bar(m, vane - Z * 0.34, tip, 0.047, gold())?;
        for s in [-1., 1.] {
            bar(m, vane + v(0.207 * s, 0., 0.212), tip, 0.044, gold())?;
        }
    } else if kind == "ticket" {
        for x in [-0.23, 0.17] {
            disk(m, p + X * x, 0.061, 0.026, iron())?;
        }
    } else {
        for s in [-1., 1.] {
            bar(m, p + s * X * 0.095, p + s * X * 0.36, 0.015, gold())?;
        }
        disk(m, p, 0.109, 0.052, gold())?;
        disk(m, p - Z * 0.028, 0.069, 0.042, oxide())?;
    }
    Ok(())
}

fn tablet(m: &mut Mesh) -> EngineResult<()> {
    m.add_box(Y * 0.337, v(0.67, 1.013, 0.335), stone())?;
    m.add_box(Y * 0.884, v(0.729, 0.136, 0.395), iron())?;
    let p = Y * 0.616 - Z * 0.169;
    m.add_box(p, v(0.532, 0.38, 0.036), rgb(69, 54, 51))?;
    for i in 0..5 {
        let length = 0.31 + 0.105 * (i % 2) as f32;
        m.add_box(
            p + v(length * 0.5 - 0.207, 0.117 - i as f32 * 0.057, -0.022),
            v(length, 0.019, 0.023),
            gold(),
        )?;
    }
    for i in 0..7 {
        let foot = v(i as f32 * 0.099 - 0.302, 0.061, -0.243);
        let h = 0.101 + 0.049 * ((i * 5) % 4) as f32;
        post(m, foot, 0.023, h + 0.174, ivory())?;
        let bud = foot + Y * (h + 0.17) * 0.45;
        post(m, bud, 0.047, 0.074, rgb(203, 97, 46))?;
        post(m, bud + Y * 0.03, 0.033, 0.051, ivory())?;
    }
    Ok(())
}

fn vessel(m: &mut Mesh, kind: &str) -> EngineResult<()> {
    let inside = rgb(66, 51, 39);
    let r = if kind == "bucket" { 0.322 } else { 0.242 };
    let tin = kind == "tea";
    post(
        m,
        Y * 0.18,
        0.224,
        0.651,
        if kind == "pot" {
            rgb(171, 86, 46)
        } else {
            oxide()
        },
    )?;
    m.append_translated(
        &lathe(
            &[(0.18, 0.055), (0.216, 0.18), (r, 0.632)],
            16,
            bronze(),
            Facing::Out,
            &|_, _| true,
        )?,
        Vec3::ZERO,
    )?;
    m.append_translated(
        &lathe(
            &[(0.21, 0.475), (r - 0.026, 0.637)],
            16,
            inside,
            Facing::In,
            &|_, _| true,
        )?,
        Vec3::ZERO,
    )?;
    hoop(m, Y * 0.163, 0.225, 0.023, iron())?;
    hoop(m, Y * 0.634, r - 0.009, 0.029, gold())?;
    post(m, Y * 0.512, 0.208, 0.033, inside)?;
    disk(m, Y * 0.416 - Z * (r * 0.93), 0.115, 0.081, gold())?;
    match kind {
        "pot" => {
            for i in 0..9 {
                let d = radial(TAU * i as f32 / 9.);
                let root = Y * 0.5 + d * 0.09;
                let h = 0.28 + (i % 4) as f32 * 0.091;
                rib(
                    m,
                    [
                        (root, 0.043),
                        (root + d * 0.064 + Y * h * 0.41, 0.05),
                        (root + d * 0.159 + Y * h * 0.8, 0.034),
                        (root + d * 0.225 + Y * h, 0.006),
                    ],
                    rgb(130, 152, 55),
                )?;
            }
        }
        "mug" => rim(m, Y * 0.401 + X * 0.285, 0.164, 0.039, gold())?,
        _ if tin => {
            post(m, Y * 0.659, r, 0.069, oxide())?;
            post(m, Y * 0.724, 0.069, 0.09, gold())?;
        }
        _ => {
            let p = |i: usize| {
                let a = PI * i as f32 / 12.;
                v(a.cos() * 0.352, 0.559 + a.sin() * 0.44, 0.)
            };
            for i in 0..12 {
                bar(m, p(i), p(i + 1), 0.021, iron())?;
            }
            for s in [-1., 1.] {
                bar(
                    m,
                    v(0.279 * s, 0.56, 0.),
                    v(0.388 * s, 0.56, 0.),
                    0.052,
                    gold(),
                )?;
            }
            bar(m, p(5), p(7), 0.036, bronze())?;
        }
    }
    Ok(())
}

fn teeth(m: &mut Mesh, rung: bool) -> EngineResult<()> {
    for s in [-1., 1.] {
        let x = 0.365 * s;
        post(m, X * x + Y * 0.291, 0.056, 1.003, oxide())?;
        post(m, X * x + Y * 0.766, 0.084, 0.107, gold())?;
    }
    for y in [0.245, 0.49, 0.735] {
        if y != 0.735 && !rung {
            continue;
        }
        bar(
            m,
            v(-0.43, y, 0.),
            v(0.43, y, 0.),
            0.05,
            if rung { rgb(202, 221, 214) } else { bronze() },
        )?;
    }
    if !rung {
        for i in 0..8 {
            let at = X * (i as f32 * 0.079 - 0.278);
            let d = radial(i as f32 * 0.76);
            let height = 0.13 + 0.026 * d.z;
            m.add_box(at + Y * 0.79, v(0.055, height, 0.124), gold())?;
            disk(m, at + Y * 0.773 - Z * 0.066, 0.016, 0.029, oxide())?;
        }
    }
    Ok(())
}

fn boots(m: &mut Mesh, single: bool) -> EngineResult<()> {
    for x in if single {
        &[0.][..]
    } else {
        &[-0.182, 0.182][..]
    } {
        let p = X * *x;
        m.add_box(p + v(0., 0.041, -0.104), v(0.287, 0.253, 0.528), iron())?;
        post(m, p + Y * 0.367, 0.138, 0.613, rgb(101, 58, 39))?;
        m.add_box(p + v(0., 0.225, -0.146), v(0.264, 0.169, 0.403), bronze())?;
        m.add_box(p + v(0., 0.201, -0.303), v(0.278, 0.182, 0.139), gold())?;
        for y in [0.371, 0.536, 0.64] {
            hoop(m, p + Y * y, 0.141, 0.022, gold())?;
        }
        disk(m, p + v(0., 0.468, -0.128), 0.056, 0.068, oxide())?;
        let i = ivory();
        if single {
            m.add_box(p + Y * 0.757, v(0.203, 0.328, 0.041), i)?;
        } else {
            post(m, p + Y * 0.667, 0.125, 0.027, iron())?;
        }
    }
    Ok(())
}

fn dial(m: &mut Mesh, glow: &mut Mesh, kind: &str) -> EngineResult<()> {
    post(m, Y * 0.188, 0.123, 0.751, bronze())?;
    post(m, Y * 0.049, 0.238, 0.196, oxide())?;
    let p = Y * 0.781;
    let marked = matches!(kind, "compass" | "gauge" | "coin");
    disk(m, p, 0.303, 0.15, if marked { bronze() } else { oxide() })?;
    rim(m, p - Z * 0.079, 0.277, 0.036, gold())?;
    if marked {
        disk(
            m,
            p - Z * 0.088,
            0.241,
            0.052,
            if kind == "coin" { gold() } else { ivory() },
        )?;
        for i in 0..12 {
            let a = TAU * i as f32 / 12.;
            disk(
                m,
                p + v(a.cos() * 0.198, a.sin() * 0.198, -0.114),
                if i % 3 == 0 { 0.024 } else { 0.011 },
                0.033,
                iron(),
            )?;
        }
        if kind == "coin" {
            rim(m, p - Z * 0.117, 0.106, 0.022, bronze())?;
        } else {
            bar(
                m,
                p - Z * 0.152,
                p + v(0.083, 0.146, -0.152),
                0.021,
                rgb(193, 46, 16),
            )?;
            disk(m, p - Z * 0.145, 0.038, 0.071, gold())?;
        }
    } else {
        let c = if kind == "lens" {
            rgb(38, 132, 78)
        } else {
            rgb(62, 112, 128)
        };
        disk(glow, p - Z * 0.083, 0.255, 0.038, c)?;
        bar(
            glow,
            p + v(0.031, 0.134, -0.117),
            p + v(0.124, 0.057, -0.117),
            0.014,
            ivory(),
        )?;
        if kind == "glass" {
            bar(m, p - X * 0.497, p + X * 0.497, 0.043, gold())?;
            for s in [-1., 1.] {
                post(m, v(0.39 * s, 0.373, 0.), 0.044, 0.858, oxide())?;
            }
        } else {
            for i in 0..6 {
                let d = radial(i as f32 * TAU / 6.);
                rib(
                    m,
                    [
                        (d * 0.321 - Y * 0.026, 0.045),
                        (d * 0.189 + Y * 0.25, 0.032),
                        (d * 0.14 + Y * 0.52, 0.016),
                    ],
                    rgb(57, 112, 64),
                )?;
            }
        }
    }
    Ok(())
}

fn lantern(m: &mut Mesh, glow: &mut Mesh, light: bool) -> EngineResult<()> {
    post(m, Y * 0.16, 0.119, 0.619, bronze())?;
    post(m, Y * 0.126, 0.247, 0.195, stone())?;
    post(m, Y * 0.446, 0.271, 0.096, gold())?;
    post(m, Y * 1.042, 0.288, 0.073, bronze())?;
    m.append_translated(
        &lathe(
            &[(0.292, 1.077), (0.23, 1.149), (0.048, 1.243)],
            20,
            oxide(),
            Facing::Out,
            &|_, _| true,
        )?,
        Vec3::ZERO,
    )?;
    post(m, Y * 1.239, 0.057, 0.107, gold())?;
    if light {
        post(glow, Y * 0.757, 0.15, 0.558, rgb(38, 183, 255))?;
        for i in 0..6 {
            let d = radial(TAU * i as f32 / 6.);
            rib(
                m,
                [
                    (d * 0.186 + Y * 0.478, 0.027),
                    (d * 0.239 + Y * 0.747, 0.023),
                    (d * 0.192 + Y * 1.023, 0.027),
                ],
                iron(),
            )?;
        }
    } else {
        for i in 0..8 {
            let d = radial(TAU * i as f32 / 8.);
            let h = 0.22 + 0.034 * i as f32;
            post(
                m,
                d * 0.188 + Y * (1.015 - h / 2.),
                0.032,
                h,
                if i % 2 == 0 { gold() } else { oxide() },
            )?;
        }
        bar(m, Y * 0.645, Y * 1.028, 0.013, iron())?;
        m.append_translated(&Mesh::ball(Y * 0.653, 0.068, bronze())?, Vec3::ZERO)?;
    }
    Ok(())
}

fn ironwork(m: &mut Mesh, kind: &str) -> EngineResult<()> {
    if kind == "rope" {
        post(m, Y * 0.08, 0.287, 0.413, stone())?;
        for i in 0..4 {
            hoop(m, Y * (0.058 + 0.067 * i as f32), 0.302, 0.036, bronze())?;
        }
        rim(m, Y * 0.491, 0.272, 0.04, gold())?;
    } else {
        let key = kind == "key";
        let stem = if key { gold() } else { iron() };
        post(m, Y * 0.328, 0.041, 0.886, stem)?;
        rim(m, Y * 0.847, 0.125, 0.034, gold())?;
        if key {
            for h in [0.088, 0.247, 0.358] {
                m.add_box(v(0.095, h, 0.), v(0.221, 0.064, 0.061), stem)?;
            }
        } else {
            bar(
                m,
                X * -0.283 + Y * 0.651,
                X * 0.283 + Y * 0.651,
                0.04,
                bronze(),
            )?;
            for s in [-1., 1.] {
                rib(
                    m,
                    [
                        (Y * 0.151, 0.051),
                        (v(0.191 * s, 0.189, 0.), 0.049),
                        (v(0.337 * s, 0.352, 0.), 0.087),
                    ],
                    oxide(),
                )?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_rules::quests::dives::finds;

    #[test]
    fn small_finds_include_the_anchor_and_the_letter_in_the_boot() {
        let mut forms = std::collections::BTreeSet::new();
        for f in finds() {
            if matches!(f.kind.as_str(), "dome" | "bell" | "echo" | "hatch") {
                continue;
            }
            let key = shape(&f.id, &f.kind);
            if !forms.insert(key) {
                continue;
            }
            let mesh = model(key).unwrap();
            let (lo, hi) = mesh.bounds().unwrap();
            assert!(
                lo.y < 0. && hi.y > 0.6 && hi.y < 1.35,
                "{key} {lo:?} {hi:?}"
            );
            assert!(mesh.face_count() < 2600, "{key} {}", mesh.face_count());
        }
        assert!(["anchor", "weight", "boot", "mug", "pot", "light"]
            .iter()
            .all(|s| forms.contains(s)));
    }
}
