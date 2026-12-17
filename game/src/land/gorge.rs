//! Fractured limestone on the canopy rivers. The terrain carries the
//! continuous bank. Solid, flat-shaded facets break its silhouette.
use super::{wet_rock, Models};
use engine::{prelude::*, stream::Tile};
use solvane_areas::{
    continent::canopy::{Grove, FALLS, MOUTH, SOURCE},
    noise::{hash3, Rng},
};

pub(super) fn bank(g: &Grove, x: f32, z: f32) -> bool {
    (MOUTH..SOURCE).contains(&(z - g.origin[2])) && (x - g.center(z)).abs() <= 46.
}

/// Stream with the terrain workers. Assign a whole joint to one tile,
/// independent of which neighbouring tiles happen to be resident.
pub(super) fn stream(
    g: &Grove,
    tile: &mut Tile,
    stone: &TextureLayer,
    models: &Models,
) -> EngineResult<()> {
    let [x, y, z] = g.origin;
    if tile.max().x < x - 65.
        || tile.min().x > x + 120.
        || tile.max().y < z + MOUTH
        || tile.min().y > z + SOURCE
    {
        return Ok(());
    }
    let mut mesh = Mesh::new();
    let mut plants = Vec::new();
    survey(
        g,
        |x, z| tile.contains(x, z),
        |slab| {
            slab.draw(&mut mesh)?;
            slab.plants(g, |kind, seed, place| {
                if let Some(model) = models.by_kind(kind, seed) {
                    plants.push((model, place));
                }
            });
            Ok(())
        },
    )?;
    for (model, place) in plants {
        tile.place(model, place);
    }
    if mesh.face_count() > 0 {
        stone.apply_uv(&mut mesh)?;
        mesh.set_surface_material(SurfaceMaterial::STONE.with_seed(371.));
        mesh.set_growth(wet_rock::GROWTH)?;
        tile.spawn_solid(mesh, Place::new(x, y, z));
    }
    Ok(())
}

fn survey(
    g: &Grove,
    owns: impl Fn(f32, f32) -> bool,
    mut emit: impl FnMut(Slab) -> EngineResult<()>,
) -> EngineResult<()> {
    let [x, _, z] = g.origin;
    for side in [-1., 1.] {
        for i in -14..44 {
            let seed = hash3(0xacc7, (z + i as f32 * 10.) as i64, (x + side) as i64);
            let mut rng = Rng::new(seed);
            let at = i as f32 * 10. + rng.range([-3.5, 3.5]);
            if owns(g.center(z + at) + side * 24., z + at) {
                outcrop(g, at, side, &mut rng, &mut emit)?;
            }
        }
    }
    Ok(())
}

struct Joint {
    side: f32,
    clearance: f32,
    bend: f32,
    dip: f32,
}

struct Slab {
    rings: [[Vec3; 6]; 3],
    side: f32,
    color: Color,
    grain: Vec3,
    metres: f32,
}

fn outcrop(
    g: &Grove,
    at: f32,
    side: f32,
    rng: &mut Rng,
    mut emit: impl FnMut(Slab) -> EngineResult<()>,
) -> EngineResult<()> {
    let [x, y, z] = g.origin;
    let centre = g.center(z + at);
    let water = g.level(z + at);
    let clearance = FALLS.iter().map(|l| (l.z - at).abs()).fold(16., f32::min) - 2.;
    if clearance < 3. {
        return Ok(());
    }
    let half = rng.range([6., 11.]).min(clearance * 0.84);
    let bend = (g.center(z + at + half) - g.center(z + at - half)) / (2. * half);
    if bend.abs() > 0.72 {
        return Ok(());
    }
    let height = |d: f32| g.grade(centre + d * side, z + at, y) - water;
    let rise = height(47.);
    if rise < 12. {
        return Ok(());
    }
    let mut d = 8.;
    // Stagger the breaks between foot, main face and weathered crown.
    let first = rng.range([0.13, 0.33]);
    let second = rng.range([0.44, 0.73]);
    let last = rng.range([0.86, 1.08]);
    let joint = Joint {
        side,
        clearance,
        bend,
        dip: rng.range([-0.43, 0.43]),
    };
    for (base, top, size) in [
        (0., first, 0.68),
        (first * 0.52, second, 1.),
        (second * 0.72, last, 0.95),
    ] {
        while d < 38. && height(d) < rise * base + 2. {
            d += 1.;
        }
        if d >= 38. {
            break;
        }
        let foot = Vec3::new(centre - x + side * d, water - y + base * rise, at);
        let width = (half * size * rng.range([0.81, 1.28])).min(clearance - 0.8);
        let h = rise * (top - base);
        emit(joint.split(foot, width, h, rng))?;
        // Fragments shed from the toe, partly submerged. Keep a clear
        // passage through the narrowest reaches and between waterfall lips.
        if base == 0. && d > 16. && clearance > 6. {
            let mut pieces = Rng::new(hash3(0xf227, centre as i64, (z + at) as i64));
            let outward = pieces.range([1.5, 3.9]);
            let foot = foot - Vec3::new(side * outward, 0.9, 0.);
            let chip = joint.split(
                foot,
                pieces.range([2.4, 5.]),
                pieces.range([2.1, 5.2]),
                &mut pieces,
            );
            emit(chip)?;
        }
    }
    Ok(())
}

impl Joint {
    /// Both banks use the same section, mirrored across the stream.
    /// Each break has its own inclination, while the beds share their dip.
    fn split(&self, foot: Vec3, w: f32, h: f32, rng: &mut Rng) -> Slab {
        let Self {
            side,
            clearance,
            bend,
            dip,
        } = *self;
        let slip = rng.range([-0.29, 0.29]);
        let rake = dip + rng.range([-0.16, 0.16]);
        let lean = rng.range([0.04, 0.38]);
        let reach = rng.range([1.2, 4.6]);
        let toe = rng.range([0.21, 0.8]);
        let heel = rng.range([0.1, 0.73]);
        let cut = rng.range([1.2, 5.]).min(h * 0.42);
        let bevel = rng.range([1., 3.8]);
        let shade = rng.range([0.82, 1.]);
        let shape = [
            (2., -1.),
            (-reach, -toe),
            (-reach, heel),
            (rng.range([1., 4.]), 1.),
            (10., 0.68),
            (10., -0.75),
        ];
        let drift = (clearance - w).min(h * 0.4) * rng.range([-0.9, 0.9]);
        let mut rings = [[Vec3::ZERO; 6]; 3];
        for (i, (x, t)) in shape.into_iter().enumerate() {
            let z = t * w;
            let y = h + (rake * z - 0.42 * x.max(0.) + 0.20 * x.min(0.)).clamp(-h * 0.38, h * 0.38);
            let point = |depth: f32, rise: f32| {
                let along = z + drift * (rise / h).clamp(0., 1.);
                foot + Vec3::new(
                    side * (depth + z * slip + rise * lean) + bend * along,
                    rise,
                    along,
                )
            };
            let front = i == 1 || i == 2;
            rings[0][i] = point(x + if front { 2. } else { 0. }, -2.);
            rings[1][i] = point(x, y - cut * rng.range([0.56, 1.16]));
            rings[2][i] = point(x + if front { bevel } else { 0. }, y);
        }
        Slab {
            rings,
            side,
            grain: Vec3::new(-side * slip, 1., -rake).normalize(),
            metres: 7. + 0.95 * reach,
            color: rgb(247, 253, 255).lerp(rgb(25, 30, 40), 1. - shade),
        }
    }
}

impl Slab {
    fn plants(&self, g: &Grove, plant: impl FnMut(&'static str, u64, Place)) {
        let origin = Vec3::from_array(g.origin);
        let [a, b] = if self.side > 0. { [1, 2] } else { [2, 1] };
        let edge = [a, b].map(|i| origin + self.rings[1][i]);
        let foot = origin + (self.rings[0][1] + self.rings[0][2]) * 0.5;
        wet_rock::colonise(edge, foot, g.level(foot.z), plant);
    }

    fn draw(&self, mesh: &mut Mesh) -> EngineResult<()> {
        let mut quad = |mut f: [usize; 4]| -> EngineResult<()> {
            if self.side < 0. {
                f.reverse();
            }
            let p = f.map(|i| self.rings[i / 6][i % 6]);
            // Project the bedding onto each fracture plane. Each slab has
            // its own scale and dip, so joints break up the repeating grain.
            let n = (p[2] - p[0]).cross(p[3] - p[1]).normalize();
            let u = self.grain.cross(n).try_normalize().unwrap_or(Vec3::Z);
            let v = n.cross(u);
            let [a, b, c, d] = p.map(|point| {
                let id = mesh.add_point(point)?;
                mesh.set_point_color(id, self.color)?;
                mesh.set_point_uv(id, [point.dot(u) / self.metres, point.dot(v) / self.metres])?;
                Ok::<_, EngineError>(id)
            });
            mesh.add_quad(a?, b?, c?, d?)
        };
        for start in [0, 6] {
            for i in 0..6 {
                let a = start + i;
                let b = start + (i + 1) % 6;
                quad([a, b, b + 6, a + 6])?;
            }
        }
        quad([3, 2, 1, 0])?;
        quad([5, 4, 3, 0])?;
        quad([12, 13, 14, 15])?;
        quad([12, 15, 16, 17])
    }
}

#[test]
fn fractured_banks_leave_the_falls_open() -> EngineResult<()> {
    use solvane_areas::continent::canopy::Style;
    for style in [Style::Arbor, Style::Crystal] {
        let g = Grove {
            style,
            town: 0,
            origin: [0.; 3],
            entry: [-320., -21., -120.],
        };
        let mut count = 0;
        survey(
            &g,
            |_, _| true,
            |slab| {
                for l in FALLS {
                    let side = (slab.rings[0][0].z - l.z).signum();
                    assert!(slab
                        .rings
                        .iter()
                        .flatten()
                        .all(|v| (v.z - l.z) * side >= 1.99));
                }
                count += 1;
                Ok(())
            },
        )?;
        assert!(count > 100);
    }
    Ok(())
}

#[test]
#[ignore = "slow: survey all the limestone against both real canopy rivers"]
fn each_outcrop_is_anchored_and_has_solid_faces() -> EngineResult<()> {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
    let land = super::game_continent(&data, super::game_area()?, 8.)?;
    assert_eq!(land.groves.len(), 2);
    for g in &land.groves {
        let [x, y, z] = g.origin;
        survey(
            g,
            |_, _| true,
            |slab| {
                let foot = &slab.rings[0];
                assert!(
                    foot.iter().any(|v| land.height(x + v.x, z + v.z) > y + v.y),
                    "floating base {foot:?}"
                );
                let mut mesh = Mesh::new();
                slab.draw(&mut mesh)?;
                let built = mesh.build();
                assert!(built.uvs.iter().flatten().all(|v| v.is_finite()));
                assert_eq!(built.indices.len(), 32 * 3);
                for t in built.indices.chunks_exact(3) {
                    let p = |i: usize| built.positions[t[i] as usize];
                    assert!((p(1) - p(0)).cross(p(2) - p(0)).length() > 0.001);
                }
                Ok(())
            },
        )?;
    }
    Ok(())
}
