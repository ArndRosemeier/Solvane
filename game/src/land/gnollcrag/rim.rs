//! The layered limestone behind the palisade (gnollcrag/reference/po_approach).
//! One continuous high relief on the existing wall, from the yard's tile.
//! The low rock, the walkable cut and the mouth stay entirely terrain.

use super::{noise, Tile, Vec2, Vec3};
use engine::prelude::{
    natural_layer, Color, EngineResult, Growth, Mesh, NaturalLayer, Place, SurfaceMaterial,
};
use solvane_areas::dungeon::Warren;

const SPANS: usize = 84;
// Unequal beds. Each has a recessed seam, a lip and an eroded upper face.
const BEDS: [f32; 14] = [
    9.5, 12.5, 16., 21.5, 24., 29., 31.5, 36., 39., 45., 48., 53., 59., 64.,
];
const ROWS: usize = (BEDS.len() - 1) * 3 + 1;

/// Stream once, above headroom even at the cave's highest arch. No changes
/// to the terrain field, collisions, navigation or the cave's carved floor.
pub(super) fn stream(
    w: &Warren,
    tile: &mut Tile,
    ground: impl FnMut(Vec2) -> f32,
) -> EngineResult<()> {
    let [x, y, z] = w.file().site.yard.at;
    if !tile.contains(x, z) {
        return Ok(());
    }
    let Some(points) = relief(w, ground) else {
        return Ok(());
    };
    let mut mesh = Mesh::new();
    let mut ids = Vec::with_capacity(points.len());
    for (pos, colour) in points {
        let id = mesh.add_point(pos)?;
        mesh.set_point_color(id, colour)?;
        ids.push(id);
    }
    for i in 0..SPANS {
        for j in 0..ROWS - 1 {
            let a = i * ROWS + j;
            let b = a + ROWS;
            mesh.add_quad(ids[a], ids[b], ids[b + 1], ids[a + 1])?;
        }
    }
    mesh.set_surface_material(SurfaceMaterial::STONE.with_seed(342.));
    natural_layer(NaturalLayer::RockFace).apply_scaled(&mut mesh, 9.0)?;
    mesh.set_growth(Growth {
        moss: 0.39,
        lichen: 0.28,
        stains: 0.57,
    })?;
    tile.spawn(mesh, Place::new(x, y, z));
    Ok(())
}

// Survey a single ray at 3 m intervals. The ravine is a cut open to the
// sky: where it bites into the wall, follow the rock *behind* the cut.
// If the land no longer backs this composition, don't leave a floating rim.
fn profile(w: &Warren, dir: Vec2, ground: &mut impl FnMut(Vec2) -> f32) -> Option<[f32; 8]> {
    let yard = &w.file().site.yard;
    let [x, y, z] = yard.at;
    let at = |r| Vec2::new(x, z) + dir * r;
    let mut r = yard.radius_m - 7.;
    let mut h = ground(at(r)) - y;
    let mut result = [0.; 8];
    let (mut prev_r, mut prev_h) = (r, h);
    for (i, radius) in result.iter_mut().enumerate() {
        let rise = 8. + 8. * i as f32;
        while h < rise {
            if r > yard.radius_m + 35. {
                return None;
            }
            (prev_r, prev_h) = (r, h);
            r += 3.;
            h = ground(at(r)) - y;
        }
        let t = ((rise - prev_h) / (h - prev_h).max(0.01)).clamp(0., 1.);
        *radius = prev_r + (r - prev_r) * t;
        loop {
            let p = at(*radius);
            let air = w.open([p.x, y + rise, p.y]);
            if air < -0.5 {
                break;
            }
            *radius += (air + 0.8).max(1.);
            if *radius > yard.radius_m + 38. {
                return None;
            }
        }
    }
    Some(result)
}

fn relief(w: &Warren, mut ground: impl FnMut(Vec2) -> f32) -> Option<Vec<(Vec3, Color)>> {
    let file = w.file();
    let [x, _, z] = file.site.yard.at;
    let mouth = file.gates.iter().find(|g| g.id == "mouth")?.outside.at;
    let front = Vec2::new(mouth[0] - x, mouth[2] - z).try_normalize()?;
    let mut points = Vec::with_capacity((SPANS + 1) * ROWS);
    for column in 0..=SPANS {
        let degrees = 156. * (column as f32 / SPANS as f32 - 0.5);
        let (s, c) = degrees.to_radians().sin_cos();
        let dir = front * c + front.perp() * s;
        let survey = profile(w, dir, &mut ground)?;
        // A common fold carries through several columns. The strata bow
        // together even where a vertical fracture crosses them.
        let fold = 0.86 * (degrees * 0.18).sin() + 0.54 * (degrees * 0.36).sin();
        for row in 0..ROWS {
            let bed = row / 3;
            let (t, lip, shade) =
                [(0., -0.64, 0.66), (0.16, 0.3, 0.97), (0.81, 0.12, 1.0)][row % 3];
            let bottom = BEDS[bed];
            let top = BEDS[(bed + 1).min(BEDS.len() - 1)];
            let level = bottom + t * (top - bottom);
            let edge = noise::smoothstep(0., 5., level - BEDS[0])
                * noise::smoothstep(0., 9., 64. - level)
                * noise::smoothstep(0., 10., 78. - degrees.abs());
            let rise = level + edge * fold;
            let section = (rise - 8.) / 8.;
            let k = (section as usize).min(survey.len() - 2);
            let radius = survey[k] + (survey[k + 1] - survey[k]) * (section - k as f32);

            // The strongest upright just left of the mouth. The shorter
            // buttresses on the right step down towards the cleft.
            let strike = degrees + 2.4 * (0.10 * rise + s).sin();
            let mut jut = 0.0_f32;
            for (centre, width, reach, crown) in [
                (-62., 13., 4.7, 37.),
                (-37., 14., 3.9, 54.),
                (-15., 11., 6.6, 48.),
                (-4., 7., 4.1, 26.),
                (14., 14., 5.2, 39.),
                (35., 10., 3.9, 32.),
                (57., 15., 5.5, 28.),
            ] {
                let flank = 1. - noise::smoothstep(0.25, 1., (strike - centre).abs() / width);
                jut = jut.max(reach * flank * noise::smoothstep(0., 7., crown - rise));
            }
            let grain = noise::noise2(file.seed ^ 0x342, degrees * 0.16, rise * 0.19);
            let runoff = noise::fbm2(file.seed ^ 0x343, strike * 0.14, rise * 0.022, 3);
            let depth = 2.9 + jut + lip + 1.1 * grain + 1.5 * runoff;
            // Bury the complete perimeter in the parent wall. Shallow
            // flutes reveal occasional pieces of the original cliff.
            let d = radius + 3.8 - edge * (3.8 + depth);
            let p = dir * d;
            let value = shade * (1.32 + 0.10 * jut + 0.26 * grain + 0.70 * runoff);
            let colour = Color {
                r: value,
                g: value * 1.02,
                b: value * 1.06,
                a: 1.0,
            };
            points.push((Vec3::new(p.x, rise, p.y), colour));
        }
    }
    Some(points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gnollcrag_relief_is_backed_clear_and_bounded() {
        let w = Warren::load(
            &crate::land::areas_dir().with_file_name("dungeons"),
            super::super::WARRENS,
        )
        .unwrap();
        let [x, y, z] = w.file().site.yard.at;
        let terrain = |p: Vec2| w.shape_height(p.x, p.y, y + 200.);
        let points = relief(&w, terrain).unwrap();
        assert_eq!(points.len(), (SPANS + 1) * ROWS);
        assert!((points.len() / ROWS - 1) * (ROWS - 1) * 2 <= 6600);
        for (i, face) in points.chunks_exact(ROWS).enumerate() {
            assert!(face.windows(2).all(|p| p[0].0.y < p[1].0.y));
            for (j, &(p, _)) in face.iter().enumerate() {
                assert!(p.y > 9. && p.is_finite());
                if i == 0 || i == SPANS || j == 0 || j == ROWS - 1 {
                    assert!(
                        terrain(Vec2::new(x + p.x, z + p.z)) > y + p.y,
                        "unbacked {i}/{j} {p:?}"
                    );
                }
            }
        }
        assert!(relief(&w, |_| y).is_none());
    }
}
