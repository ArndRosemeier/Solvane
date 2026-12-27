//! The big rocks of the sea's floor, tables and tunnels, as models that every
//! reef shares. They are set down like the loose blocks, corals and weed on
//! them, so a rock and what grows on it are there together or not at all: a
//! skin of its own per tile could go missing and leave the rest hanging in the
//! water. Their bodies are the same shapes, triangle by triangle.
use super::*;
use std::sync::OnceLock;

const TUNNEL: &str = "reef_tunnel";
const TUNNELS: u64 = 4;
const TABLES: u64 = 3;
/// Rock is a landmark: it shows farther than what grows on it (m).
const SEEN_M: f32 = 170.;

/// Tables by size: name, half-width and height (m). One is stretched from
/// the nearest, so its texture and its breaks keep about their size.
const SIZES: [(&str, f32, f32); 3] =
    [("reef_table_toe", 1.35, 1.45), ("reef_table_low", 2.3, 1.9), ("reef_table_high", 2.3, 3.2)];

/// One shape, still without its stone, and the loose blocks that belong to it.
struct Shape {
    skin: Mesh,
    blocks: Vec<Place>,
    points: Vec<Vec3>,
    triangles: Vec<[u32; 3]>,
}

impl Shape {
    fn new(skin: Mesh, blocks: Vec<Place>) -> Self {
        let built = skin.build();
        Self {
            points: built.positions.clone(),
            triangles: built.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(),
            skin,
            blocks,
        }
    }

    /// The shape as it is drawn, in its stone.
    fn dressed(&self) -> EngineResult<Mesh> {
        let mut skin = self.skin.clone();
        skin::rock(&mut skin)?;
        finish(&mut skin)?;
        Ok(skin)
    }
}

/// Grown stone, as every formation shows it.
pub(super) fn finish(skin: &mut Mesh) -> EngineResult<()> {
    skin.set_surface_material(SurfaceMaterial::STONE.with_seed(271.));
    skin.set_growth(Growth { moss: 0.23, lichen: 0.37, stains: 0.46 })
}

/// Every kind with how many variants it has.
fn kinds() -> impl Iterator<Item = (&'static str, u64)> {
    [(TUNNEL, TUNNELS)].into_iter().chain(SIZES.map(|(name, ..)| (name, TABLES)))
}

/// Makes variant `k` of a kind.
fn make(kind: &str, k: u64) -> EngineResult<Shape> {
    let (mut skin, mut blocks) = (Mesh::new(), vec![]);
    if let Some(i) = SIZES.iter().position(|(name, ..)| *name == kind) {
        let (_, spread, height) = SIZES[i];
        let mut rng = Rng::new(0x5AB1E + 16 * i as u64 + k);
        rock::table(&mut skin, Place::default(), rng.range([0., std::f32::consts::TAU]), spread, height)?;
    } else {
        rock::channel(&mut skin, &mut blocks, Place::default(), &mut Rng::new(0x7E4 + k), true)?;
    }
    Ok(Shape::new(skin, blocks))
}

/// One shape, made the first time it is asked for.
fn shape(kind: &'static str, variant: u64) -> EngineResult<&'static Shape> {
    static SHAPES: [OnceLock<Result<Shape, String>>; (TUNNELS + 3 * TABLES) as usize] =
        [const { OnceLock::new() }; (TUNNELS + 3 * TABLES) as usize];
    let before: u64 = kinds().take_while(|(k, _)| *k != kind).map(|(_, n)| n).sum();
    SHAPES[(before + variant) as usize]
        .get_or_init(|| make(kind, variant).map_err(|e| e.to_string()))
        .as_ref()
        .map_err(|e| EngineError::InvalidValue(format!("reef rock: {e}")))
}

pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    for (name, variants) in kinds() {
        let levels = |k| Ok((vec![LodLevel::new(shape(name, k)?.dressed()?, SEEN_M)], Footing::Placed));
        out.push((name.into(), true, (0..variants).map(levels).collect::<EngineResult<_>>()?));
    }
    Ok(())
}

/// One rock set down: which model, which of its variants, and where.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rock {
    pub kind: &'static str,
    pub variant: u64,
    pub place: Place,
}

impl Site {
    /// The big rocks of a formation in the sea and the loose blocks on them.
    pub(super) fn lay(self) -> EngineResult<(Vec<Rock>, Vec<Place>)> {
        let mut rng = Rng::new(self.seed);
        let at = Place { position: self.water.bed, yaw_degrees: self.yaw, ..Place::default() };
        let (mut rocks, mut blocks) = (vec![], vec![]);
        match self.form {
            Some(Form::Channel) => {
                let variant = rng.next_u64() % TUNNELS;
                rocks.push(Rock { kind: TUNNEL, variant, place: at });
                let pose = at.to_matrix();
                blocks.extend(shape(TUNNEL, variant)?.blocks.iter().map(|b| Place {
                    position: pose.transform_point3(b.position),
                    yaw_degrees: b.yaw_degrees + at.yaw_degrees,
                    ..*b
                }));
                for (shoulder, h) in self.shoulders() {
                    rocks.push(table(&mut blocks, shoulder, &mut rng, h));
                }
            }
            Some(Form::Table(h)) => rocks.push(table(&mut blocks, at, &mut rng, h)),
            None => {}
        }
        Ok((rocks, blocks))
    }
}

/// A table `height` metres tall on `bed`: the model nearest to its size,
/// stretched to it.
pub(super) fn table(blocks: &mut Vec<Place>, bed: Place, rng: &mut Rng, height: f32) -> Rock {
    let spread = rock::beds(blocks, bed, rng, height);
    let wide = spread * bed.stretch.x;
    let off = |(_, w, h): &(&str, f32, f32)| (wide / w).ln().abs() + (height / h).ln().abs();
    let (kind, w, h) = SIZES.into_iter().min_by(|a, b| off(a).total_cmp(&off(b))).expect("three sizes");
    let stretch = Vec3::new(wide / w, height / h, wide / w);
    Rock { kind, variant: rng.next_u64() % TABLES, place: Place { stretch, ..bed } }
}

/// The body of `rocks` in one piece round `origin`; none without rocks.
pub(super) fn body(rocks: &[Rock], origin: Place) -> EngineResult<Option<SolidMesh>> {
    if rocks.is_empty() {
        return Ok(None);
    }
    let mut mesh = Mesh::new();
    for r in rocks {
        let (of, pose) = (shape(r.kind, r.variant)?, r.place.to_matrix());
        let ids = of
            .points
            .iter()
            .map(|p| mesh.add_point(pose.transform_point3(*p) - origin.position))
            .collect::<EngineResult<Vec<_>>>()?;
        for [a, b, c] in &of.triangles {
            mesh.add_triangle(ids[*a as usize], ids[*b as usize], ids[*c as usize])?;
        }
    }
    SolidMesh::new(&mesh.prepare(), &origin).map(Some)
}
