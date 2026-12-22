//! The litter on a dungeon's floors (`solvane_areas::litter`): rock chips,
//! rubble and fallen blocks in Engine's rocks, bones and skulls, each kind
//! one instanced model per variant, seen only near by. Fallen blocks stop
//! walkers. Litter is left out where the game put a prop, a fire or a
//! light, so nothing lies inside a brazier or a cage.
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_areas::litter::{litter, Litter, LitterKind};

/// How far off each kind is still drawn (metres).
fn seen_m(kind: LitterKind) -> f32 {
    match kind {
        LitterKind::Chip => 22.0,
        LitterKind::Rubble | LitterKind::Bone | LitterKind::Skull => 35.0,
        LitterKind::Block => 70.0,
    }
}

/// The rock models a kind draws from: (shape, seed).
fn rocks(kind: LitterKind) -> &'static [(RockShape, u32)] {
    match kind {
        LitterKind::Chip => &[
            (RockShape::Block, 11),
            (RockShape::Slab, 12),
            (RockShape::Block, 13),
            (RockShape::Slab, 14),
        ],
        LitterKind::Rubble => &[
            (RockShape::Block, 21),
            (RockShape::Slab, 22),
            (RockShape::Boulder, 23),
        ],
        LitterKind::Block => &[
            (RockShape::Block, 31),
            (RockShape::Block, 32),
            (RockShape::Slab, 33),
        ],
        LitterKind::Bone | LitterKind::Skull => &[],
    }
}

const BONE: (u8, u8, u8) = (214, 204, 178);

/// A long bone one metre long along x, knobbed at both ends.
fn bone_mesh() -> EngineResult<Mesh> {
    let c = rgb(BONE.0, BONE.1, BONE.2);
    let mut m = Shape::cylinder((0.0, 0.06, 0.0), Vec3::X, 0.055, 0.9, 6, c)?;
    for x in [-0.46f32, 0.46] {
        let knob = Shape::ball((0.0, 0.0, 0.0), 0.1, c)?;
        m.append_translated(&knob, Vec3::new(x, 0.08, 0.0))?;
    }
    Ok(m)
}

/// A skull one metre across (stretched by [`skull_stretch`]): a beast's
/// long one with a snout, or a round one.
fn skull_mesh(long: bool) -> EngineResult<Mesh> {
    let c = rgb(BONE.0 - 10, BONE.1 - 12, BONE.2 - 14);
    let mut m = Shape::ball((0.0, 0.3, 0.0), 0.5, c)?;
    if long {
        let snout = Shape::ball((0.0, 0.0, 0.0), 0.28, c)?;
        m.append_translated(&snout, Vec3::new(0.0, 0.2, 0.55))?;
    }
    Ok(m)
}

fn skull_stretch(long: bool) -> Vec3 {
    if long {
        Vec3::new(0.55, 0.45, 1.0)
    } else {
        Vec3::new(0.85, 0.75, 1.0)
    }
}

type Variant = (LitterKind, usize);

/// One model per variant for the whole world. Mutate only via prepare_litter.
#[derive(Default)]
pub(super) struct Models {
    variants: std::collections::BTreeMap<LitterKind, Vec<(f32, f32, Vec3)>>,
    meshes: std::collections::BTreeMap<Variant, PreparedMesh>,
}

/// Shared GPU owners live as long as these permanent dungeons. Mutate only via Plan::spawn.
#[derive(Default)]
pub(super) struct Owners(std::collections::BTreeMap<Variant, LodId>);

#[derive(Default)]
pub(super) struct Plan {
    batches: Vec<(Variant, Vec<Place>)>,
    blocks: Vec<(Place, Vec3)>,
}

pub(super) fn prepare_litter(
    warren: &Warren,
    keep_clear: &[(Vec3, f32)],
    bank: &mut Models,
) -> EngineResult<Plan> {
    let all: Vec<Litter> = engine::parallel::on_background_threads(|| litter(warren))
        .into_iter()
        .filter(|l| {
            let p = Vec3::from_array(l.at);
            !keep_clear
                .iter()
                .any(|(c, r)| c.distance(p) < r + l.size_m * 0.5)
        })
        .collect();
    let mut plan = Plan::default();
    for kind in LitterKind::ALL {
        let mine: Vec<&Litter> = all.iter().filter(|l| l.kind == kind).collect();
        if mine.is_empty() {
            continue;
        }
        let models = match bank.variants.entry(kind) {
            std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::btree_map::Entry::Vacant(e) => {
                let models: Vec<(Mesh, f32, f32, Vec3)> = match kind {
                    LitterKind::Bone => vec![(bone_mesh()?, 1.0, 0.02, Vec3::ONE)],
                    LitterKind::Skull => vec![
                        (skull_mesh(true)?, 1.1, 0.04, skull_stretch(true)),
                        (skull_mesh(false)?, 0.9, 0.06, skull_stretch(false)),
                    ],
                    _ => rocks(kind)
                        .iter()
                        .map(|&(shape, seed)| {
                            let r = rock_model(shape, seed)?;
                            Ok((r.near, (2.0 * r.foot).max(0.1), 0.2, Vec3::ONE))
                        })
                        .collect::<EngineResult<_>>()?,
                };
                e.insert(
                    models
                        .into_iter()
                        .enumerate()
                        .map(|(i, (mesh, across, sink, stretch))| {
                            bank.meshes.insert((kind, i), mesh.prepare());
                            (across, sink, stretch)
                        })
                        .collect(),
                )
            }
        };
        let n = models.len();
        for (v, &(across, sink, stretch)) in models.iter().enumerate() {
            let places: Vec<Place> = mine
                .iter()
                .filter(|l| l.variant as usize % n == v)
                .map(|l| {
                    let s = l.size_m / across;
                    // Each piece a little lighter or darker than the next.
                    let grey = 0.8 + 0.35 * ((l.variant % 97) as f32 / 97.0);
                    Place::new(l.at[0], l.at[1] - sink * l.size_m, l.at[2])
                        .with_yaw_deg(l.yaw_deg)
                        .with_scale(s)
                        .with_stretch(stretch)
                        .with_tint(Color {
                            r: grey,
                            g: grey,
                            b: grey * 0.97,
                            a: 1.0,
                        })
                })
                .collect();
            if places.is_empty() {
                continue;
            }
            plan.batches.push(((kind, v), places));
        }
        // A fallen block stops a walker.
        if kind == LitterKind::Block {
            for l in &mine {
                let h = l.size_m * 0.35;
                plan.blocks.push((
                    Place::new(l.at[0], l.at[1] + h * 0.5, l.at[2]).with_yaw_deg(l.yaw_deg),
                    Vec3::new(l.size_m * 0.4, h * 0.5 + 0.05, l.size_m * 0.4),
                ));
            }
        }
    }
    Ok(plan)
}

impl Plan {
    pub(super) fn spawn(
        self,
        world: &mut World,
        models: &mut Models,
        owners: &mut Owners,
    ) -> EngineResult<usize> {
        let mut pieces = 0;
        for (variant, places) in self.batches {
            if let Some(owner) = owners.0.get(&variant) {
                world.spawn_lod_like(*owner, &places)?;
            } else {
                let mesh = models
                    .meshes
                    .remove(&variant)
                    .expect("prepared litter model");
                let owner = world.spawn_lod_prepared(vec![(mesh, seen_m(variant.0))])?;
                world.set_lod_places(owner, &places)?;
                owners.0.insert(variant, owner);
            }
            pieces += places.len();
        }
        for (at, half) in self.blocks {
            world.add_collider_box(at, half)?;
        }
        Ok(pieces)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_caves_share_a_model_but_keep_their_own_places() {
        let mut world = World::new();
        let mut owners = Owners::default();
        let mut models = Models::default();
        let variant = (LitterKind::Bone, 0);
        models.meshes.insert(
            variant,
            Shape::box_at((0., 0., 0.), (1., 1., 1.), rgb(255, 255, 255))
                .unwrap()
                .prepare(),
        );
        for n in 1..=2 {
            let plan = Plan {
                batches: vec![(variant, vec![Place::default(); n])],
                blocks: vec![],
            };
            assert_eq!(plan.spawn(&mut world, &mut models, &mut owners).unwrap(), n);
            assert!(models.meshes.is_empty());
            assert_eq!(owners.0.len(), 1);
        }
        assert_eq!(world.entity_count(), 2);
        // Only the inspection/calibration path may build on the caller.
        let play = concat!(include_str!("main.rs"), include_str!("play_loop.rs"));
        assert!(!play.contains("spawn_dungeon("));
        assert!(!play.contains("prepare_litter("));
        assert!(play.contains("caves.spawn_next("));
        assert!(play.contains("dressing_job.poll()"));
        assert!(!play.contains("camps::dress_with_props("));
        let land = include_str!("land.rs")
            .split("impl LandLoader {")
            .nth(1)
            .unwrap()
            .split("const GRASS:")
            .next()
            .unwrap();
        assert!(land.contains("world.spawn_lod_prepared(levels)"));
        assert!(!land.contains("world.spawn_lod("));
    }
}
