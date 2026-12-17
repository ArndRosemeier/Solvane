//! Overlapping granite beds wrap an enclosed hall. The opening is cut out
//! of the lower courses. All dimensions below are in the hold's frame.
use super::*;
use crate::land::fracture::split;
use solvane_areas::noise::{hash3, Rng};

pub(super) fn build(b: &mut Works<'_>) -> EngineResult<()> {
    b.enclosure(rgb(70, 77, 89))?;
    // The core seals the room against daylight between the split strata.
    b.rock
        .add_box([0., 47., HEART], [142., 10., 151.], rgb(57, 67, 82))?;
    let mut rock = Mesh::new();
    escarpment(&mut rock)?;
    for side in SIDES {
        shoulder(b, &mut rock, side)?;
    }
    apron(b, &mut rock)?;
    let granite = crate::material_assets::layer(crate::land::textures_dir().join("granite"), 18.)?;
    granite.apply_uv(&mut rock)?;
    rock.set_surface_material(SurfaceMaterial::STONE.with_seed(159.));
    rock.set_growth(Growth {
        moss: 0.19,
        lichen: 0.42,
        stains: 0.76,
    })?;
    b.art.add(rock, b.at);
    Ok(())
}

fn escarpment(mesh: &mut Mesh) -> EngineResult<()> {
    // Tall shoulders, a saddle over the archivolt, a second, higher ridge
    // further back. Overlap the foot of every ridge with the solid roof.
    for row in 0..6 {
        let z = 103. + row as f32 * 25.;
        for col in -6..=6 {
            let mut rng = Rng::new(hash3(0x129dc, col, row));
            let x = col as f32 * 11.6 + rng.range([-1.9, 1.9]);
            let seat = if row == 0 { lintel(x).max(41.) } else { 41. };
            let foot = v(x, seat, z + rng.range([-2., 2.]));
            let ridge =
                32. + 13. * (x * 0.072 + z * 0.043).sin() + 12. * (x * 0.12 - z * 0.067).cos();
            let height = ridge + rng.range([9., 29.]);
            let depth = if row == 0 { 14. } else { 23. };
            let size = v(rng.range([9., 14.]), height, depth);
            let drift = v(-height * 0.19, 0., height * 0.21);
            split(&mut rng, foot, size, drift).draw(mesh)?;
            if row == 0 {
                brow(mesh, &mut rng, foot, height)?;
            }
        }
    }
    // Pendant ribs break the long straight roof line seen from below.
    for i in 0..15 {
        let mut rng = Rng::new(hash3(0xad15, i, 0));
        for col in -4..=4 {
            let x = col as f32 * 15. + rng.range([-3., 3.]);
            let y = rng.range([36., 41.]) - x.abs() * 0.075;
            let p = v(x, y, 109. + i as f32 * 9.5);
            split(&mut rng, p, v(12., 55. - y, 9.5), v(-2., 0., 2.)).draw(mesh)?;
        }
    }
    Ok(())
}

/// Keep the exposed lower lip above the pier capitals and allow the
/// rock to descend again over the central row of gallery windows.
fn lintel(x: f32) -> f32 {
    let x = x.abs();
    if x < 8. {
        39.6
    } else if x < 26. {
        45.9
    } else if x < 38. {
        41.
    } else if x < 54. {
        34.2
    } else {
        30.2
    }
}

fn brow(mesh: &mut Mesh, rng: &mut Rng, root: Vec3, height: f32) -> EngineResult<()> {
    // Deep fissures trace a common dip. The lower edge follows the gallery
    // roofs, leaving the keystone and the lights visible from the street.
    for i in -2..=2 {
        let x = root.x + i as f32 * 2.7;
        let toe = v(
            x,
            lintel(x) + rng.range([0., 2.8]),
            root.z - rng.range([3., 9.]),
        );
        let h = height * rng.range([0.38, 0.94]);
        let size = v(rng.range([2.4, 5.2]), h, rng.range([5., 10.]));
        split(rng, toe, size, v(-h * 0.17, 0., h * 0.22)).draw(mesh)?;
        let ledge = toe + v(-1.3, h * 0.38, -1.7);
        let lip = v(size.x * 1.37, rng.range([2.4, 5.6]), size.z);
        split(rng, ledge, lip, v(-1., 0., 0.6)).draw(mesh)?;
    }
    Ok(())
}

fn shoulder(b: &mut Works<'_>, mesh: &mut Mesh, side: f32) -> EngineResult<()> {
    // Keep the great buttresses outside the piers. The toes descend into
    // the graded shoulders, with a collision core at walking height.
    for i in 0..15 {
        let mut rng = Rng::new(hash3(0x5ca7, side as i64, i));
        let z = 77. + i as f32 * 12.;
        let x = if i < 2 { 68. } else { 77. };
        let foot = v(side * x, -14., z);
        let h = rng.range([61., 87.]) - (100. - z).max(0.) * 1.37;
        let size = v(12., h, 13.);
        b.solid(foot + Vec3::Y * 19., v(17., 38., 20.));
        split(&mut rng, foot, size, v(-side * 6., 0., 8.)).draw(mesh)?;
        for j in -2..=2 {
            let p = foot + v(side * j as f32 * 4.4, 0., -5.);
            let size = v(5., h * rng.range([0.58, 1.08]), 7.5);
            split(&mut rng, p, size, v(-side * 3., 0., 7.)).draw(mesh)?;
        }
    }
    Ok(())
}

/// A few low ledges and wind-stunted spruce give the approach a human
/// scale. Keep the inner shoulder and both statue plinths accessible.
fn apron(b: &mut Works<'_>, mesh: &mut Mesh) -> EngineResult<()> {
    let mut trees = Vec::new();
    for side in SIDES {
        let mut rng = Rng::new(hash3(0x6561, side as i64, 0));
        for (x, z, rise) in [
            (18., 64., 4.8),
            (24., 71., 7.4),
            (31., 78., 6.1),
            (42., 87., 10.4),
        ] {
            let centre = v(x * side, b.site.level(z) - b.site.rise, z);
            b.solid(centre + Vec3::Y * 0.62, v(8., 6., 8.));
            for i in -1..=1 {
                let t = i as f32;
                let origin = centre + v(2.6 * t * side, -4., 1.65 * t);
                let height = (rise + 4.) * rng.range([0.72, 1.12]);
                let size = v(rng.range([2.35, 3.8]), height, rng.range([3.7, 5.2]));
                let stone = split(&mut rng, origin, size, v(side * 1.4, 0., 0.82));
                stone.draw(mesh)?;
                // Barycentre of an actual top face. The trunk meets the
                // sloping stone even when the upper ring slips sideways.
                let cap = stone.rings[2];
                let root = (cap[0] + cap[1] + cap[2]) / 3. - Vec3::Y * 0.34;
                if i == 0 || rng.chance(0.61) {
                    trees.push((root, rng.range([3.4, 8.25])));
                }
            }
        }
    }
    b.art.plant(b.at, TreeSpecies::Spruce, 142, trees)
}

#[test]
#[ignore = "slow: build and triangulate the complete escarpment"]
fn ironspine_keeps_the_gate_and_gallery_clear() -> EngineResult<()> {
    let mut mesh = Mesh::new();
    escarpment(&mut mesh)?;
    let model = mesh.build();
    assert!(model.indices.len() / 3 < 12_000);
    assert!(model.uvs.iter().flatten().all(|v| v.is_finite()));
    let mut peak = 0f32;
    for t in model.indices.chunks_exact(3) {
        let p = |i: usize| model.positions[t[i] as usize];
        assert!((p(1) - p(0)).cross(p(2) - p(0)).length() > 0.001);
        for i in 0..3 {
            let pt = p(i);
            assert!(pt.is_finite() && pt.y > 26.);
            if pt.x.abs() < 15. && pt.z < 99. {
                assert!(pt.y > 36., "rock in the upper gallery at {pt:?}");
            }
            peak = peak.max(pt.y);
        }
    }
    assert!(peak > 90.);
    Ok(())
}
