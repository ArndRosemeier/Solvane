//! Gnollcrag's palisade (calibration/gnollcrag/concept/c1_palisade.jpg).
//! Independent limestone spurs above the carved yard. Their flanks and toes
//! disappear into the cliff and expose the parent rock in the clefts.

use super::{noise, Tile, Vec2, Vec3};
use engine::prelude::{Color, EngineResult, Growth, Mesh, Place, SurfaceMaterial, TextureLayer};
use solvane_areas::dungeon::Warren;

// Azimuth from the mouth, half-width (degrees), toe, crown and projection
// (metres). Interleave low shoulders and tall fractured ribs. Leave a window
// above the doorway. The lower right rib follows the end of the ravine.
const SPURS: [[f32; 5]; 11] = [
    [-64., 15., 8., 37., 6.],
    [-45., 17., 21., 51., 6.5],
    [-37., 15., 6., 23., 8.],
    [-19., 13., 11., 49., 7.8],
    [-8., 9., 18., 32., 5.2],
    [0., 16., 34., 58., 5.3],
    [15., 14., 12., 39., 7.6],
    [29., 11., 7., 27., 8.5],
    [36., 14., 25., 54., 5.5],
    [53., 17., 4.5, 28., 7.9],
    [65., 14., 16., 43., 5.6],
];

const SPANS: usize = 10;
const BEDS: usize = 10;
const ROWS: usize = BEDS * 3 + 1;
const POINTS: usize = (SPANS + 1) * ROWS;

/// Stream once, above headroom even at the cave's highest arch. The relief
/// and its high ledge vegetation never change the underlying playable rock.
pub(super) fn stream(
    land: &super::Land,
    w: &Warren,
    tile: &mut Tile,
    ground: impl FnMut(Vec2) -> f32,
) -> EngineResult<()> {
    let [x, y, z] = w.file().site.yard.at;
    let Some(stone) = land.wall_rock.as_deref() else {
        return Ok(());
    };
    if !tile.contains(x, z) {
        return Ok(());
    }
    let Some(points) = relief(w, ground) else {
        return Ok(());
    };
    let mut mesh = Mesh::new();
    for spur in points.chunks_exact(POINTS) {
        let mut ids = Vec::with_capacity(POINTS);
        for &(pos, colour) in spur {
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
    }
    // Same limestone, normals and roughness as the cut. Larger joints here
    // help the larger formations read at a distance.
    finish(&mut mesh, stone)?;
    tile.spawn(mesh, Place::new(x, y, z));
    // Display-only, rooted in actual vertices of the unwalkable high ledges.
    // The accessible trees on the shoulders still go through Land::stand.
    for (spur, column, size) in [(2, 5, 0.53), (7, 4, 0.41)] {
        let root = points[spur * POINTS + column * ROWS + ROWS - 4].0;
        if let Some(tree) = land.models.by_kind("pine", spur as u64) {
            let tree_at = Place::new(x + root.x, y + root.y - 0.36, z + root.z)
                .with_yaw_deg(spur as f32 * 127.)
                .with_roll_deg(if spur == 2 { -7. } else { 4. })
                .with_scale(size);
            tile.place(tree, tree_at);
        }
    }
    Ok(())
}

fn finish(mesh: &mut Mesh, stone: &TextureLayer) -> EngineResult<()> {
    mesh.set_surface_material(SurfaceMaterial::STONE.with_seed(342.));
    stone.apply_scaled(mesh, stone.tile_metres * 1.65)?;
    mesh.set_growth(Growth {
        moss: 0.91,
        lichen: 0.39,
        stains: 0.61,
    })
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
        let rise = 4. + 8. * i as f32;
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
    let mut points = Vec::with_capacity(SPURS.len() * POINTS);
    for (i, [centre, width, toe, crown, reach]) in SPURS.into_iter().enumerate() {
        let seed = noise::hash3(file.seed, i as i64, 342);
        // Uneven beds terminate at each spur's edges. A few dip sharply,
        // others disappear into the wall before reaching a fracture.
        let seam = |k: usize| {
            let offset = if k == 0 || k == BEDS {
                0.
            } else {
                (noise::unit(noise::hash3(seed, k as i64, 0)) - 0.5) * 0.84
            };
            (k as f32 + offset) / BEDS as f32
        };
        let dip = (noise::unit(seed) - 0.5) * 4.;
        for column in 0..=SPANS {
            let u = 2. * column as f32 / SPANS as f32 - 1.;
            let degrees = centre + width * u;
            let (s, c) = degrees.to_radians().sin_cos();
            let dir = front * c + front.perp() * s;
            let survey = profile(w, dir, &mut ground)?;
            let base = toe + (u * 3.2 + dip).sin().abs() * 2.6;
            let crest = crown - 5. * u * u + 1.7 * (u * 5. + dip).sin();
            for row in 0..ROWS {
                let bed = row / 3;
                let (t, lip) = [(0., -0.5), (0.18, 0.48), (0.78, 0.13)][row % 3];
                let level = seam(bed) + t * (seam((bed + 1).min(BEDS)) - seam(bed));
                let rise = base + level * (crest - base) + dip * u * level * (1. - level) * 2.;
                let section = (rise - 4.) / 8.;
                let k = (section as usize).min(survey.len() - 2);
                let radius = survey[k] + (survey[k + 1] - survey[k]) * (section - k as f32);

                // Split the face with a leaning, rain-darkened fissure.
                // Keep rain streaks long and chips at bed edges short.
                let split = u - 0.26 * (rise * 0.12 + dip).sin() - 0.21;
                let fracture = 1. - noise::smoothstep(0.01, 0.22, split.abs());
                let grain = noise::noise2(seed, u * 3.6, rise * 0.34);
                let runoff = noise::fbm2(seed ^ 17, u * 2.6, rise * 0.062, 3);
                let bed_strength = 0.5 + noise::noise2(seed ^ 8, u * 1.4, bed as f32 * 0.53);
                let depth =
                    reach - fracture * 2.8 + 1.55 * grain + 2.1 * runoff + lip * bed_strength;
                // Keep sloping roots in the parent wall. Retreat quickly
                // at the crown to leave a ledge for moss and small pines.
                let flank = (u + 0.13 * (rise * 0.22 + dip).sin() * (1. - u.abs())).abs();
                let edge = (1. - noise::smoothstep(0.40, 1., flank))
                    * noise::smoothstep(0., 0.39, level)
                    * noise::smoothstep(0., 0.14, 1. - level);
                let p = dir * (radius + 3.8 - edge * (3.8 + depth));
                let light = (0.85 + 0.22 * grain + 0.22 * runoff - 0.35 * fracture
                    + lip * bed_strength * 0.24)
                    .clamp(0.28, 1.13);
                let moss = noise::smoothstep(0.83, 0.97, level);
                let colour = Color {
                    r: light * (1. - 0.43 * moss),
                    g: light * (1. - 0.17 * moss),
                    b: light * (1. - 0.55 * moss),
                    a: 1.,
                };
                points.push((Vec3::new(p.x, rise, p.y), colour));
            }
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
        assert_eq!(points.len(), SPURS.len() * POINTS);
        assert!(points.len() / POINTS * SPANS * (ROWS - 1) * 2 <= 6600);
        let gate = w.file().gates.iter().find(|g| g.id == "mouth").unwrap();
        let forward =
            (Vec2::new(gate.outside.at[0], gate.outside.at[2]) - Vec2::new(x, z)).normalize();
        for spur in points.chunks_exact(POINTS) {
            for (i, face) in spur.chunks_exact(ROWS).enumerate() {
                assert!(face.windows(2).all(|p| p[0].0.y < p[1].0.y));
                for (j, &(p, _)) in face.iter().enumerate() {
                    assert!(p.y > 4. && p.is_finite());
                    if Vec2::new(p.x, p.z).dot(forward.perp()).abs() < 7. {
                        assert!(p.y > 9., "gate clearance {p:?}");
                    }
                    if i == 0 || i == SPANS || j == 0 || j == ROWS - 1 {
                        assert!(
                            terrain(Vec2::new(x + p.x, z + p.z)) > y + p.y,
                            "unbacked {i}/{j} {p:?}"
                        );
                    }
                }
            }
        }
        assert!(relief(&w, |_| y).is_none());
    }
}
