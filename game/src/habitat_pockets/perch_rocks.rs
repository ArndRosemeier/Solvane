//! Perches on the top of the rocks the dressing really lays.
//!
//! A perch (`areas::pockets::PerchPoint`) is planned from the pocket alone,
//! with a guess of how tall each rock stands. The rocks themselves are Engine
//! models, stretched, tilted and sunk into the shaped ground, and a crown's
//! base blocks can stand over its capstones: a harpy put at the guess stood
//! inside the stone (Arnd, 2026-12-21, Harpy Ledges). Here each perch goes to
//! the highest point of the real rocks under it, from the same list of rocks
//! the dressing places ([`super::rocks`]).

use super::rocks::{boulder_field_rocks, outcrop_rocks, tor_rocks};
use super::*;
use solvane_areas::pockets::PerchPoint;
use solvane_base::flat;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// How far round a perch to look for the top of its rock, at most (m).
const REACH_M: f32 = 1.2;

/// Moves every perch onto the top of the habitat pocket rocks round it (onto
/// the ground in a rocky pocket whose stone there is not laid; a perch on a
/// story pocket's own stone stays). Needs the continent with its habitat
/// pockets attached (the shaped ground the rocks stand on). Rocks a camp
/// stage clears are counted: perch camps keep far from camp stages.
pub fn settle_perches(c: &Continent, perches: &mut [PerchPoint]) -> EngineResult<()> {
    let Some(plan) = c.habitat_pockets.as_deref() else {
        return Ok(());
    };
    let mut laid: HashMap<usize, Vec<Laid>> = HashMap::new();
    for perch in perches {
        let [x, _, z] = perch.at;
        let pad = REACH_M + 30.0;
        let mut near = Vec::new();
        for i in plan.in_tile([x - pad, z - pad], [x + pad, z + pad]) {
            if !laid.contains_key(&i) {
                laid.insert(i, pocket_rocks(&plan.pockets[i], c)?);
            }
            near.push(i);
        }
        let rocks: Vec<&Laid> = near.iter().flat_map(|i| &laid[i]).collect();
        let reach = (perch.radius_m * 0.75).clamp(0.3, REACH_M);
        if let Some(top) = top_near(&rocks, [x, z], reach) {
            perch.at = top;
        } else if near.iter().any(|&i| rocky(&plan.pockets[i], [x, z])) {
            // Its stone is not laid (a den mouth keeps it clear): the ground.
            perch.at = [x, c.drawn_height(x, z), z];
        }
        // Otherwise a story pocket's own stone (a monolith) holds it as planned.
    }
    Ok(())
}

/// The highest habitat pocket rock surface straight over or under `(x, z)`.
pub fn rock_top(c: &Continent, x: f32, z: f32) -> EngineResult<Option<f32>> {
    let Some(plan) = c.habitat_pockets.as_deref() else {
        return Ok(None);
    };
    let mut laid = Vec::new();
    for i in plan.in_tile([x - 30., z - 30.], [x + 30., z + 30.]) {
        laid.extend(pocket_rocks(&plan.pockets[i], c)?);
    }
    Ok(top_at(&laid.iter().collect::<Vec<_>>(), x, z))
}

/// Whether `at` lies in a pocket whose perches are on its jointed rocks.
fn rocky(pk: &ResolvedHabitatPocket, at: [f32; 2]) -> bool {
    matches!(pk.kind.as_str(), "tor" | "outcrop" | "boulder_field")
        && flat::dist(at, pk.at) <= pk.radius_m.max(3.0) + REACH_M
}

/// A rock as laid in the world: its triangles there and how far they reach.
struct Laid {
    tris: Vec<[Vec3; 3]>,
    min: Vec3,
    max: Vec3,
}

/// The rocks a pocket's dressing lays on `c`.
fn pocket_rocks(pk: &ResolvedHabitatPocket, c: &Continent) -> EngineResult<Vec<Laid>> {
    let rl = region_look(c, pk);
    rocks_of(pk, &|x, z| c.drawn_height(x, z), rl.rock_family, rl.sprig)
}

/// The rocks a pocket's dressing lays on ground `height` (none for kinds
/// without jointed rock perches), with the dressing's own random stream.
fn rocks_of(
    pk: &ResolvedHabitatPocket,
    height: &dyn Fn(f32, f32) -> f32,
    family: RockFamily,
    sprig: &'static str,
) -> EngineResult<Vec<Laid>> {
    let mut rng = Rng::new(pk.seed as u64 ^ 0x5EED_4AB1);
    let r = pk.radius_m.max(3.0);
    let den = pk.den_anchor().map(|(dp, _)| dp);
    let pieces = match pk.kind.as_str() {
        "tor" => tor_rocks(pk, height, None, r, den, &mut rng).rocks,
        "outcrop" => outcrop_rocks(pk, height, None, r, den, &mut rng),
        "boulder_field" => boulder_field_rocks(pk, height, None, r, den, sprig, &mut rng).rocks,
        _ => Vec::new(),
    };
    pieces.iter().map(|p| lay(family, p)).collect()
}

fn lay(family: RockFamily, piece: &RockPiece) -> EngineResult<Laid> {
    let shape = model(family, piece.shape, piece.k)?;
    let m = piece.place().to_matrix();
    let tris: Vec<[Vec3; 3]> = shape
        .iter()
        .map(|t| t.map(|p| m.transform_point3(p)))
        .collect();
    let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for p in tris.iter().flatten() {
        min = min.min(*p);
        max = max.max(*p);
    }
    Ok(Laid { tris, min, max })
}

/// The triangles of the rock model a piece shows, in the model's own space
/// (built once per model, as the dressing's near level is).
fn model(family: RockFamily, shape: &str, k: u64) -> EngineResult<Arc<Vec<[Vec3; 3]>>> {
    static MODELS: OnceLock<Mutex<HashMap<u32, Arc<Vec<[Vec3; 3]>>>>> = OnceLock::new();
    let (s, kind) = match shape {
        "block" => (0, RockShape::Block),
        "slab" => (1, RockShape::Slab),
        _ => (2, RockShape::Boulder),
    };
    let seeds = ROCK_SEEDS[family as usize][s];
    let seed = seeds[(k as usize) % seeds.len()];
    let mut cache = MODELS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(m) = cache.get(&seed) {
        return Ok(m.clone());
    }
    let built = engine::rocks::rock_mesh(kind, seed, 2, None)?.mesh.build();
    let tris = Arc::new(
        built
            .indices
            .chunks_exact(3)
            .map(|t| [0, 1, 2].map(|j| built.positions[t[j] as usize]))
            .collect::<Vec<_>>(),
    );
    cache.insert(seed, tris.clone());
    Ok(tris)
}

/// The highest point of `rocks` within `reach` of `at`, if any rock is there.
fn top_near(rocks: &[&Laid], at: [f32; 2], reach: f32) -> Option<[f32; 3]> {
    let mut best: Option<[f32; 3]> = None;
    let mut look = |x: f32, z: f32| {
        if let Some(y) = top_at(rocks, x, z) {
            if best.is_none_or(|b| y > b[1]) {
                best = Some([x, y, z]);
            }
        }
    };
    look(at[0], at[1]);
    for ring in [0.5, 1.0] {
        for i in 0..8 {
            let a = i as f32 * TAU / 8.0;
            look(
                at[0] + reach * ring * a.cos(),
                at[1] + reach * ring * a.sin(),
            );
        }
    }
    best
}

/// The highest rock surface straight above or below `(x, z)`.
fn top_at(rocks: &[&Laid], x: f32, z: f32) -> Option<f32> {
    let mut top: Option<f32> = None;
    for rock in rocks {
        if x < rock.min.x || x > rock.max.x || z < rock.min.z || z > rock.max.z {
            continue;
        }
        if top.is_some_and(|t| t >= rock.max.y) {
            continue;
        }
        for [a, b, c] in &rock.tris {
            if let Some(y) = height_in(*a, *b, *c, x, z) {
                if top.is_none_or(|t| y > t) {
                    top = Some(y);
                }
            }
        }
    }
    top
}

/// Where the vertical line at `(x, z)` meets triangle `abc`, if it does.
fn height_in(a: Vec3, b: Vec3, c: Vec3, x: f32, z: f32) -> Option<f32> {
    let d = (b.z - c.z) * (a.x - c.x) + (c.x - b.x) * (a.z - c.z);
    if d.abs() < 1e-9 {
        return None;
    }
    let u = ((b.z - c.z) * (x - c.x) + (c.x - b.x) * (z - c.z)) / d;
    let v = ((c.z - a.z) * (x - c.x) + (a.x - c.x) * (z - c.z)) / d;
    let w = 1.0 - u - v;
    (u >= 0.0 && v >= 0.0 && w >= 0.0).then(|| u * a.y + v * b.y + w * c.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_of_a_box_is_found_and_air_is_not() {
        let corners = [
            Vec3::new(0., 2., 0.),
            Vec3::new(2., 2., 0.),
            Vec3::new(2., 2., 2.),
            Vec3::new(0., 2., 2.),
        ];
        let floor = corners.map(|p| p - Vec3::Y * 2.);
        let tris = vec![
            [corners[0], corners[1], corners[2]],
            [corners[0], corners[2], corners[3]],
            [floor[0], floor[1], floor[2]],
            [floor[0], floor[2], floor[3]],
        ];
        let rock = Laid {
            tris,
            min: Vec3::ZERO,
            max: Vec3::splat(2.),
        };
        assert_eq!(top_at(&[&rock], 1., 1.), Some(2.));
        assert_eq!(top_at(&[&rock], 3., 1.), None);
        // From beside the box, the perch moves onto it.
        let p = top_near(&[&rock], [2.4, 1.], 1.0).unwrap();
        assert_eq!(p[1], 2.);
        assert!(p[0] <= 2.);
    }

    /// The tor of Harpy Ledges (`pockets.json`), on level ground.
    fn harpy_ledges_tor() -> ResolvedHabitatPocket {
        use solvane_areas::noise::hash3;
        ResolvedHabitatPocket {
            id: "harpy_ledges_tor_0".into(),
            kind: "tor".into(),
            region: "suncoast_downs".into(),
            at: [0., 0.],
            center_y: 0.,
            radius_m: 18.,
            width_m: None,
            yaw_deg: 320.,
            seed: (hash3(61304, 0, 0x57A7) >> 32) as u32,
            den: false,
            terrain: ResolvedHabitatTerrain::None,
            aabb: [-18., -18., 18., 18.],
        }
    }

    #[test]
    fn harpies_perch_on_the_top_of_the_tor_not_inside_it() -> EngineResult<()> {
        perches_hold(&[RockFamily::Granite])
    }

    #[test]
    #[ignore = "slow: lays a tor of every kind of rock, 0.2 s"]
    fn harpies_perch_on_the_top_of_a_tor_of_any_rock() -> EngineResult<()> {
        perches_hold(&[
            RockFamily::Granite,
            RockFamily::Limestone,
            RockFamily::Sandstone,
        ])
    }

    fn perches_hold(families: &[RockFamily]) -> EngineResult<()> {
        let pk = harpy_ledges_tor();
        let flat = |_: f32, _: f32| 0.;
        for &family in families {
            let laid = rocks_of(&pk, &flat, family, "sprig")?;
            let rocks: Vec<&Laid> = laid.iter().collect();
            for planned in pk.perches(&flat) {
                let [x, y, z] = planned.at;
                let top = top_at(&rocks, x, z).expect("a capstone under every planned perch");
                eprintln!("planned perch {y:.2} m, rock top there {top:.2} m");
                let reach = (planned.radius_m * 0.75).clamp(0.3, REACH_M);
                let [sx, sy, sz] = top_near(&rocks, [x, z], reach).unwrap();
                // On the stone: nothing of it above the feet, and stone under them.
                assert_eq!(top_at(&rocks, sx, sz), Some(sy));
                assert!(
                    sy >= top - 1e-4 && sy > 1.5,
                    "a perch stands up on the crown: {sy}"
                );
            }
        }
        Ok(())
    }
}
