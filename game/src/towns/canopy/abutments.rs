//! Sylvaris leaves the lantern and the river beneath it open. Pairs of
//! fluted piers rise from each bank into the inner and outer deck rings.
use super::*;
use engine::architecture::{sweep, Section};

pub(super) fn vault(
    land: &Continent,
    origin: Vec3,
    solids: &mut Vec<Solid>,
) -> EngineResult<PreparedMesh> {
    let mut stone = Mesh::new();
    let profile: [_; 8] =
        std::array::from_fn(|i| Vec2::from_angle(std::f32::consts::FRAC_PI_4 * i as f32));
    for side in [-1., 1.] {
        for lane in [-1., 0., 1.] {
            let at = city::HEART + Vec3::new(side * (51. + lane * lane * 5.), 0., lane * 18.);
            let grade = land.height(at.x + origin.x, at.z + origin.z) - origin.y;
            let base = at.with_y(grade - 5.);
            solids.push(Solid::post(base, 2.05, 14.));
            for ring in [12., 28.] {
                let d = Vec3::new(side, 0., lane * 0.78).normalize();
                let top = city::HEART + d * ring - Vec3::Y * 0.34;
                for line in [-1., 0., 1.] {
                    let gold = line != 0.;
                    let color = if gold {
                        rgb(227, 181, 100)
                    } else {
                        rgb(189, 213, 227)
                    };
                    let path: [_; 25] = std::array::from_fn(|i| {
                        let t = i as f32 / 24.;
                        let h = 1. - (1. - t).powi(3);
                        let p = base
                            .lerp(top, t.powi(3))
                            .with_y(base.y + (top.y - base.y) * h);
                        let r = 0.65 + 1.64 * (1. - t).powi(3) + 0.26 * t.powi(6);
                        Section {
                            center: p + Vec3::Z * line * r,
                            scale: Vec2::splat(if gold { r * 0.117 } else { r }),
                        }
                    });
                    stone
                        .append_translated(&sweep(&profile, &path, Vec3::Z, color)?, Vec3::ZERO)?;
                }
            }
        }
    }
    stone.set_surface_material(SurfaceMaterial {
        metallic: 0.34,
        roughness: 0.31,
        ..Default::default()
    });
    Ok(stone.prepare())
}
