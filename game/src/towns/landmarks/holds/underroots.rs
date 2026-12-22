//! Follow the fading moons down to the eclipse. Take the violet gallery
//! to the west or the amber court to the east, rejoining at the Last Lamp.
use super::super::stonework::{block, section, Palette, Workshop};
use super::*;
use solvane_areas::noise::{hash3, Rng};

mod cavern;
mod eclipse;
mod galleries;
mod mouth;

fn moon() -> Color {
    rgb(176, 132, 237)
}

pub(super) fn build(b: &mut Works<'_>) -> EngineResult<()> {
    let mut shop = Workshop::new(Palette {
        ash: rgb(188, 180, 185),
        stone: rgb(85, 77, 107),
        shadow: rgb(42, 35, 62),
        bronze: rgb(183, 139, 92),
        cloth: rgb(95, 40, 98),
        light: rgb(255, 176, 87),
    });
    cavern::build(b, &mut shop)?;
    mouth::build(b, &mut shop)?;
    galleries::build(b, &mut shop)?;
    eclipse::needle(b, &mut shop)?;
    shop.install(b.art, b.at)
}

// Stepped shoulders, a dark fin and pale blades rising around it. Shared
// by the tall salons and the shorter votive pillars on the descent.
fn pinnacle(w: &mut Workshop, p: Vec3, width: f32, h: f32) -> EngineResult<()> {
    let d = w.dye;
    let at = |t| p + Vec3::Y * (h * t);
    section(
        &mut w.cut,
        p,
        [width; 2],
        at(0.61),
        [width * 0.78; 2],
        width * 0.18,
        d.stone,
    )?;
    for (t, r, y, c) in [
        // The foot reaches below the shaft it wraps.
        (0.044, 1.14, 0.092, d.shadow),
        (0.54, 0.88, 0.04, d.ash),
        (0.59, 0.96, 0.046, d.shadow),
    ] {
        block(
            &mut w.cut,
            at(t),
            v(r * width, y * h, r * width),
            0.18 * width,
            c,
        )?;
    }
    section(
        &mut w.metal,
        at(0.61),
        [width * 0.83; 2],
        at(1.),
        [0.045; 2],
        width * 0.12,
        d.shadow,
    )?;
    for along in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
        let root = at(0.18) + along * width * 0.48;
        let tip = at(0.51) + along * width * 0.42;
        taper(
            &mut w.cut,
            root,
            tip,
            width * 0.135,
            width * 0.107,
            d.shadow,
            5,
        )?;
        taper(
            &mut w.light,
            root + along * width * 0.113,
            tip + along * width * 0.088,
            width * 0.045,
            0.014,
            d.light,
            5,
        )?;
        taper(
            &mut w.metal,
            at(0.6) + along * width * 0.36,
            at(0.85) + along * width * 0.31,
            width * 0.107,
            0.014,
            d.bronze,
            5,
        )?;
    }
    Ok(())
}

// The ribs start vertically and meet at a cusp. All spans, including the
// small window mouldings, use the same spring line and curvature.
fn rib(spring: Vec3, span: Vec3, rise: f32) -> [Vec3; 5] {
    [(1., 0.), (0.94, 0.31), (0.77, 0.54), (0.47, 0.75), (0., 1.)]
        .map(|(x, y)| spring + span * x + Vec3::Y * (rise * y))
}

fn arch(
    mesh: &mut Mesh,
    spring: Vec3,
    half: Vec3,
    rise: f32,
    width: f32,
    tint: Color,
) -> EngineResult<()> {
    for s in SIDES {
        for pair in rib(spring, half * s, rise).windows(2) {
            // Slimmer ribs reach further into each other, so the ends of two
            // set side by side lie apart.
            let past = (pair[1] - pair[0]).normalize() * (0.01 / width);
            beam(mesh, pair[0] - past, pair[1] + past, width, tint)?;
        }
    }
    Ok(())
}
