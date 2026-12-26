//! An upright processional floor beneath an upside-down audience chamber.
//! Releasing the resonance never deletes geometry beneath anyone's feet.
use super::{wells::line, *};
use engine::architecture::Walkway;
use std::f32::consts::TAU;

pub(super) fn build(deck: &mut Mesh, glow: &mut Mesh, entry: Vec3) -> EngineResult<()> {
    let teal = rgb(113, 233, 218);
    let gold = rgb(204, 159, 86);
    let stone = rgb(66, 86, 118);
    let ice = rgb(184, 210, 226);
    let hall = Vec3::new(0., 36., 121.);
    let path = Walkway::new(&[
        (entry, 5.6),
        (Vec3::new(-34., 36., 76.), 5.),
        (Vec3::new(-15., 36., 80.), 5.),
        (Vec3::new(-4., 36., 88.), 6.),
        (Vec3::new(0., 36., 97.), 6.),
        (Vec3::new(0., 36., 106.), 7.),
    ])?;
    deck.append_translated(&path.mesh(0.52, ice)?, Vec3::ZERO)?;
    let edges: Vec<_> = path.edges().collect();
    let post =
        |deck: &mut Mesh, foot: Vec3| line(deck, foot - Vec3::Y * 0.3, foot + Vec3::Y, 0.09, gold);
    for pair in edges.windows(2) {
        for (a, b) in [(pair[0][0], pair[1][0]), (pair[0][1], pair[1][1])] {
            line(deck, a + Vec3::Y, b + Vec3::Y, 0.12, gold)?;
            line(glow, a, b, 0.08, teal)?;
            let posts = (a.distance(b) / 2.4).ceil().max(1.) as usize;
            for k in 0..posts {
                post(deck, a.lerp(b, k as f32 / posts as f32))?;
            }
        }
    }
    for end in edges.last().into_iter().flatten() {
        post(deck, *end)?;
    }
    deck.add_box(hall - Vec3::Y * 0.45, Vec3::new(26., 0.9, 30.), stone)?;
    for s in [-1., 1.] {
        for j in -2..=2 {
            let at = hall + Vec3::new(11. * s, 0., 6. * j as f32);
            line(deck, at - Vec3::Y * 7., at + Vec3::Y * 26., 0.58, ice)?;
            for h in [1., 9., 17.] {
                line(deck, at + Vec3::Y * h, at + Vec3::Y * (h + 0.55), 1., gold)?;
                line(
                    glow,
                    at + Vec3::Y * (h + 0.55),
                    at + Vec3::Y * (h + 0.68),
                    0.97,
                    teal,
                )?;
            }
            line(
                deck,
                at + Vec3::Y * 14.,
                at + Vec3::new(-11. * s, 7., 0.),
                0.48,
                ice,
            )?;
            line(deck, at, at + Vec3::new(-11. * s, -15., 0.), 0.35, gold)?;
        }
    }
    // A chain of inverted crowns, progressively smaller toward the floor.
    for j in 0..4 {
        let c = hall + Vec3::Y * (5. + 4.8 * j as f32);
        let ring = |i: usize| {
            let a = TAU * i as f32 / 12.;
            c + Vec3::new(a.sin(), 0., a.cos()) * (2. + j as f32 * 1.6)
        };
        for i in 0..12 {
            let p = ring(i);
            line(deck, p, ring(i + 1), 0.16, gold)?;
            line(
                glow,
                p,
                p - Vec3::Y * if i % 2 == 0 { 1.6 } else { 0.6 },
                0.11,
                teal,
            )?;
            line(deck, p, c + Vec3::Y * 4.8, 0.09, gold)?;
        }
    }
    Ok(())
}
