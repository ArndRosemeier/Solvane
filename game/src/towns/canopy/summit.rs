//! Beyond the five shutters there are two independent ways to the crown.
//! A helical public promenade winds around the suspended pendulum. The
//! damaged pair of wells crosses the same height in two flights.
use super::*;
use engine::architecture::Walkway;
use std::f32::consts::TAU;

pub(super) fn build(deck: &mut Mesh, glow: &mut Mesh) -> EngineResult<()> {
    let base = 102.84;
    let stone = rgb(141, 168, 195);
    let gold = rgb(217, 171, 97);
    let white = rgb(212, 226, 240);
    let violet = rgb(218, 137, 255);
    let center = Vec3::new(175., base, 374.);
    // The approach goes over the handrail without cutting the original deck.
    for j in 0..10 {
        let at = Vec3::new(
            145.25 + 0.5 * j as f32,
            101. + (j + 1) as f32 * 1.84 / 11.,
            384.,
        );
        deck.add_box(at - Vec3::Y * 0.15, Vec3::new(0.5, 0.3, 5.6), white)?;
    }
    // Turn the corner past the surviving gables. Keep the final approach
    // inside the cheeks so a closed shutter cannot be skirted.
    deck.add_box(
        Vec3::new(154.5, base - 0.38, 384.),
        Vec3::new(9., 0.76, 6.),
        white,
    )?;
    deck.add_box(
        Vec3::new(156.5, base - 0.38, 376.),
        Vec3::new(5., 0.76, 10.),
        white,
    )?;
    deck.add_box(
        Vec3::new(178.5, base - 0.38, 374.),
        Vec3::new(39., 0.76, 6.),
        white,
    )?;
    for (x, z, dx, dz) in [
        (158.85, 382., 0.3, 10.),
        (154.5, 386.85, 9., 0.3),
        (156.5, 371.15, 5., 0.3),
    ] {
        deck.add_box(Vec3::new(x, base + 0.4, z), Vec3::new(dx, 0.8, dz), gold)?;
    }
    // Continuous side cheeks prevent walking around locked leaves.
    for s in [-1., 1.] {
        let wall = center + Vec3::Z * s * 3.25;
        deck.add_box(wall + Vec3::Y * 3., Vec3::new(32., 6.1, 0.5), stone)?;
        for h in [0.2, 5.8] {
            let band = Vec3::new(32. + 2. * PROUD, 0.055, 0.54);
            glow.add_box(wall + Vec3::Y * h, band, violet)?;
        }
    }
    deck.add_box(center + Vec3::Y * 6.4, Vec3::new(33., 0.8, 7.3), gold)?;
    for lock in crate::sylvaris::locks() {
        let gate = Vec3::from_array(lock.gate);
        for s in [-1., 1.] {
            deck.add_box(
                gate + Vec3::new(0., 3.1, s * 3.35),
                Vec3::new(1.2, 8., 0.77),
                gold,
            )?;
            glow.add_box(
                gate + Vec3::new(0., 3.1, s * 3.35),
                Vec3::new(1.28, 5.7, 0.81),
                violet,
            )?;
        }
    }
    deck.add_box(
        // From the end of the white walk on.
        Vec3::new(204., base - 0.4, 374.),
        Vec3::new(12., 0.8, 13.),
        stone,
    )?;
    deck.add_box(
        Vec3::new(222., base + 15.6, 374.),
        Vec3::new(12., 0.8, 12.),
        stone,
    )?;
    let crown = Vec3::new(247., base + 32., 374.);
    // A hair over the promenade and the well's collar, which both end on it.
    let floor = crown + Vec3::Y * (PROUD - 0.5);
    deck.add_box(floor, Vec3::new(24., 1., 26.), white)?;
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let ray = Vec3::new(a.cos(), 0., a.sin());
        if ray.x < -0.5 {
            continue;
        }
        let at = crown + ray * 10.;
        deck.add_box(at + Vec3::Y * 3., Vec3::new(1.3, 10., 1.3), stone)?;
        glow.add_box(at + Vec3::Y * 5., Vec3::new(1.34, 1., 1.34), violet)?;
        let tip = at + Vec3::Y * 8.;
        rod(deck, tip, crown + Vec3::Y * 16., 0.24, gold)?;
        rod(deck, at - Vec3::Y * 2., crown - Vec3::Y * 20., 0.6, gold)?;
    }
    spiral(deck, glow, base)
}

use super::wells::{line as rod, PROUD};

fn spiral(deck: &mut Mesh, glow: &mut Mesh, base: f32) -> EngineResult<()> {
    let gold = rgb(212, 162, 100);
    let blue = rgb(164, 222, 255);
    let pivot = Vec3::new(220., base, 402.);
    let mut path = vec![(Vec3::new(207., base, 380.5), 4.)];
    for j in 0..=160 {
        let t = j as f32 / 160.;
        let a = t * TAU * 2.5;
        let at = pivot + Vec3::new(-a.cos() * 13., 32. * t, a.sin() * 13.);
        path.push((at, 4.));
        if j % 10 == 0 {
            // (Up into the walk, which is 0.6 m thick.)
            rod(
                deck,
                at - Vec3::Y * 0.45,
                pivot + Vec3::Y * (32. * t - 5.),
                0.28,
                gold,
            )?;
        }
    }
    path.extend([
        (Vec3::new(235., base + 32., 395.), 4.),
        (Vec3::new(241., base + 32., 386.), 4.),
    ]);
    let walk = Walkway::new(&path)?;
    deck.append_translated(&walk.mesh(0.6, rgb(151, 187, 209))?, Vec3::ZERO)?;
    let edges: Vec<_> = walk.edges().collect();
    for span in edges.windows(2) {
        for side in 0..2 {
            let a = span[0][side];
            let b = span[1][side];
            rod(deck, a, a + Vec3::Y, 0.08, gold)?;
            rod(deck, a + Vec3::Y, b + Vec3::Y, 0.1, gold)?;
            rod(glow, a - Vec3::Y * 0.1, b - Vec3::Y * 0.1, 0.065, blue)?;
        }
    }
    rod(
        deck,
        pivot - Vec3::Y * 12.,
        pivot + Vec3::Y * 40.,
        0.65,
        gold,
    )?;
    for j in 0..8 {
        let a = TAU * j as f32 / 8.;
        let at = pivot + Vec3::new(a.cos() * 3., 14., a.sin() * 3.);
        for h in [-6., 33.] {
            rod(glow, at, pivot + Vec3::Y * h, 0.2, blue)?;
        }
    }
    Ok(())
}
