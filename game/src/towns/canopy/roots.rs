//! Vael-Root's suspended garden grows from both banks. These arches belong
//! to the valley, so they follow the surveyed hillside under the court.
use super::*;
use engine::architecture::{sweep, Section};
use std::f32::consts::{PI, TAU};

pub(super) fn grow(
    land: &Continent,
    origin: Vec3,
    solids: &mut Vec<Solid>,
) -> EngineResult<PreparedMesh> {
    let mut mesh = Mesh::new();
    let profile: [_; 12] = std::array::from_fn(|i| {
        let a = TAU * i as f32 / 12.;
        Vec2::from_angle(a) * (1. + 0.04 * (a * 4.).cos())
    });
    for side in [-1., 1.] {
        for n in -2..=2 {
            let arm = n as f32;
            let phi = 1.7 * arm + side;
            let mut foot =
                city::HEART + Vec3::new(side * (47. + 6. * phi.sin()), 0., arm * 11. + side * 4.);
            let ground = land.height(origin.x + foot.x, origin.z + foot.z) - origin.y;
            foot.y = ground - 3.5;
            let collar = city::HEART + Vec3::new(side * 1.9, -27., arm * 1.25);
            // Intertwine at the collar, spread into buttresses and turn down
            // into the earth. Keep the entire plunge channel open underneath.
            let at = |t: f32| {
                let a = collar - Vec3::Y * (20. + 3. * phi.cos());
                let b = foot + Vec3::Y * (10. + 3. * phi.sin()) - Vec3::X * side * 5.;
                let q = (PI * t).sin();
                let p = collar.lerp(a, t).lerp(a.lerp(b, t), t);
                let r = a.lerp(b, t).lerp(b.lerp(foot, t), t);
                p.lerp(r, t) + Vec3::Z * (q * 2.4 * (phi + TAU * t).sin())
            };
            let bark = rgb(123, 81, 43).lerp(rgb(177, 128, 69), 0.5 + 0.45 * phi.sin());
            for twist in [0., 1., -1.] {
                let path: [_; 29] = std::array::from_fn(|i| {
                    let t = i as f32 / 28.;
                    let spread = (PI * t).sin();
                    let size = 2.15 - 1.07 * spread + t.powi(7) * 1.32;
                    let turn = phi + t * TAU;
                    let drift =
                        Vec3::new(0., turn.cos(), turn.sin()) * twist * spread * (size + 0.25);
                    Section {
                        center: at(t) + drift,
                        scale: Vec2::splat(if twist == 0. { size } else { size * 0.33 }),
                    }
                });
                mesh.append_translated(&sweep(&profile, &path, Vec3::Z, bark)?, Vec3::ZERO)?;
            }
            // Only the ends intersect walkable terrain.
            for i in 19..=27 {
                let p = at(i as f32 / 28.);
                let g = land.height(origin.x + p.x, origin.z + p.z) - origin.y;
                if p.y - g < 4. && p.y + 2. > g {
                    solids.push(Solid::post(p - Vec3::Y * 1.8, 1.8, 3.6));
                }
            }
        }
    }
    // The lowest strands of the woven collar trail into open air.
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let path: [_; 17] = std::array::from_fn(|j| {
            let t = j as f32 / 16.;
            let turn = a + 1.8 * t * t;
            let radius = 2. + (a * 3.).sin() * t + 1.6 * t * t;
            let drop = 38. + t * (14. + 6. * (5. * a).cos());
            Section {
                center: city::HEART + Vec3::new(turn.sin() * radius, -drop, turn.cos() * radius),
                scale: Vec2::splat(1.45 * (1. - t.powi(3)).powi(2) + 0.05),
            }
        });
        mesh.append_translated(
            &sweep(&profile, &path, Vec3::Z, rgb(139, 89, 48))?,
            Vec3::ZERO,
        )?;
    }
    Ok(mesh.prepare())
}
