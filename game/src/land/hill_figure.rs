//! The far look of a figure cut into a hillside (`figures.json`). Near the
//! player the ground's own paint bares its chalk, at half a metre; farther
//! off the paint is six metres to a sample and would break its strokes into
//! blots. So from there on sheets of chalk lie on the slope, a hand proud,
//! cut to the same outlines. Made on the loading worker in pieces, each with
//! its own distance, so a hill can wear both at once.
use engine::prelude::*;
use solvane_areas::continent::{figure::Figure, Continent};
use solvane_areas::noise::noise2;

/// The fine paint reaches 128 m and trails the player by up to 32 m: the
/// sheets take over well inside that.
const NEAR_M: f32 = 78.0;
/// Pieces and the squares they are cut from, metres.
const PIECE_M: f32 = 24.0;
const STEP_M: f32 = 0.5;
/// How far the sheets stand off the ground (seen from [`NEAR_M`] and more).
const PROUD_M: f32 = 0.24;

pub type Sheets = Vec<(Vec<LodLevel>, Place)>;

pub fn prepare(land: &Continent) -> EngineResult<Sheets> {
    let mut out = vec![];
    for f in land.figures() {
        let [hu, hv] = f.half.map(|h| (h / PIECE_M).ceil() as i32);
        for j in -hv..hv {
            for i in -hu..hu {
                let from = [i as f32 * PIECE_M, j as f32 * PIECE_M];
                let [x, z] = f.point(from.map(|a| a + PIECE_M * 0.5));
                let at = Vec3::new(x, land.drawn_height(x, z), z);
                let sheet = sheet(f, from, at, &|x, z| land.drawn_height(x, z))?;
                if sheet.face_count() > 0 {
                    // Up close there is only the paint: a grain under the ground.
                    let none =
                        Shape::box_at((0.0, -3.0, 0.0), (0.01, 0.01, 0.01), rgb(200, 200, 194))?;
                    let levels = vec![
                        LodLevel::new(none, NEAR_M),
                        LodLevel::new(sheet, f32::INFINITY),
                    ];
                    out.push((levels, Place::new(at.x, at.y, at.z)));
                }
            }
        }
    }
    Ok(out)
}

/// One piece of a figure round `at`: every square cut along the outline.
fn sheet(
    f: &Figure,
    from: [f32; 2],
    at: Vec3,
    ground: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let n = (PIECE_M / STEP_M) as i32;
    let chalk = |p: [f32; 2]| {
        let [x, z] = f.point(p);
        f.bare(x, z) - 0.5
    };
    for j in 0..n {
        for i in 0..n {
            let c = |a: i32, b: i32| {
                [
                    from[0] + (i + a) as f32 * STEP_M,
                    from[1] + (j + b) as f32 * STEP_M,
                ]
            };
            // Counter-clockwise as seen from above the slope.
            let ring = [c(0, 0), c(1, 0), c(1, 1), c(0, 1)].map(|p| (p, chalk(p)));
            let mut cut = vec![];
            for k in 0..4 {
                let ((p, a), (q, b)) = (ring[k], ring[(k + 1) % 4]);
                if a >= 0.0 {
                    cut.push(p);
                }
                if (a >= 0.0) != (b >= 0.0) {
                    let t = a / (a - b);
                    cut.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
                }
            }
            if cut.len() < 3 {
                continue;
            }
            let ids = cut
                .iter()
                .map(|&p| {
                    let [x, z] = f.point(p);
                    let worn = 1.0
                        + 0.09 * noise2(5, p[0] / 3.1, p[1] / 3.1)
                        + 0.06 * noise2(6, p[0] / 0.9, p[1] / 0.9);
                    let v = |c: f32| (c * worn).clamp(0.0, 255.0) as u8;
                    let y = ground(x, z) + PROUD_M;
                    let id = m.add_point(Vec3::new(x, y, z) - at)?;
                    m.set_point_color(id, rgb(v(214.0), v(213.0), v(205.0)))?;
                    Ok(id)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            for k in 1..ids.len() - 1 {
                m.add_triangle(ids[0], ids[k], ids[k + 1])?;
            }
        }
    }
    if m.face_count() > 0 {
        m.set_surface_material(SurfaceMaterial {
            roughness: 0.95,
            ..SurfaceMaterial::DEFAULT
        });
    }
    Ok(m)
}

/// On the owner's thread: the pieces as models the tiles can place.
pub fn register(world: &mut World, sheets: Sheets) -> EngineResult<Vec<(LodId, Place)>> {
    sheets
        .into_iter()
        .map(|(levels, place)| Ok((world.spawn_lod(levels)?, place)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_areas::world::WorldMap;

    #[test]
    fn a_sheet_faces_the_sky_and_keeps_to_the_outline() {
        let map = WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        let f = &map.figures()[0];
        // The sweep of the back, near its middle.
        let from = [0.0, 0.0];
        let [x, z] = f.point([12.0, 12.0]);
        let at = Vec3::new(x, 0.0, z);
        let built = sheet(f, from, at, &|_, _| 0.0).unwrap().build();
        assert!(built.triangle_count() > 40);
        for t in built.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(built.positions[t[k] as usize]));
            assert!((b - a).cross(c - a).y >= 0.0);
            let mid = (a + b + c) / 3.0 + at;
            assert!(
                f.bare(mid.x, mid.z) > 0.2,
                "chalk outside the outline at {mid}"
            );
        }
    }
}
