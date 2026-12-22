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

/// How a kind's model lies: its size at scale 1, how far it sinks into the
/// ground (a share of the piece's size), and whether it rolls over.
#[derive(Clone, Copy)]
struct Lie {
    across: f32,
    sink: f32,
    rolls: bool,
}

/// The bones' models, AssetGenerator's `sculpt_loose_*` (see
/// `assets/props/README.md`).
fn bones(kind: LitterKind) -> &'static [(&'static str, Lie)] {
    match kind {
        LitterKind::Bone => &[(
            "sculpt_loose_bone",
            Lie {
                across: 0.486,
                sink: 0.02,
                rolls: false,
            },
        )],
        LitterKind::Skull => &[
            // Longer than its share of the ground: a snout is slender.
            (
                "sculpt_loose_beast_skull",
                Lie {
                    across: 0.29,
                    sink: 0.03,
                    rolls: false,
                },
            ),
            (
                "sculpt_loose_skull",
                Lie {
                    across: 0.25,
                    sink: 0.03,
                    rolls: true,
                },
            ),
        ],
        LitterKind::Chip | LitterKind::Rubble | LitterKind::Block => &[],
    }
}

/// A bone's levels of detail, each with how far off it is drawn.
fn bone_levels(name: &str) -> EngineResult<Vec<(PreparedMesh, f32)>> {
    let props = crate::pockets::props_dir();
    [
        ("", 7.0),
        ("_lod1", 16.0),
        ("_lod2", seen_m(LitterKind::Bone)),
    ]
    .into_iter()
    .map(|(level, until)| {
        let path = props.join(format!("litter/{name}{level}.glb"));
        let mut parts = crate::material_assets::scene(&path, &props)?.parts;
        match (parts.pop(), parts.is_empty()) {
            (Some(mesh), true) => Ok((mesh.prepare(), until)),
            _ => Err(EngineError::InvalidValue(format!(
                "{}: one part expected",
                path.display()
            ))),
        }
    })
    .collect()
}

/// A man's skull rests on its teeth and the back of its head, or on its
/// side: how it leans, and how far that lifts its middle (at scale 1).
fn skull_leans(variant: u32) -> (f32, f32, f32) {
    match (variant / 7) % 3 {
        0 => (0.0, 78.0, 0.066),
        1 => (0.0, -84.0, 0.068),
        _ => (-16.0, 0.0, 0.0),
    }
}

/// The pitch and roll that lay a thing turned by `yaw_deg` flat on ground
/// that rises by `rise` per metre towards +x and +z.
fn tilt(yaw_deg: f32, rise: [f32; 2]) -> (f32, f32) {
    let [sin, cos] = engine::flat::toward(yaw_deg);
    let ahead = rise[0] * sin + rise[1] * cos;
    let aside = rise[0] * cos - rise[1] * sin;
    (-ahead.atan().to_degrees(), aside.atan().to_degrees())
}

type Variant = (LitterKind, usize);

/// One model per variant for the whole world. Mutate only via prepare_litter.
#[derive(Default)]
pub(super) struct Models {
    variants: std::collections::BTreeMap<LitterKind, Vec<Lie>>,
    meshes: std::collections::BTreeMap<Variant, Vec<(PreparedMesh, f32)>>,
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
                let mut models = vec![];
                for (name, lie) in bones(kind) {
                    models.push((bone_levels(name)?, *lie));
                }
                for &(shape, seed) in rocks(kind) {
                    let r = rock_model(shape, seed)?;
                    let across = (2.0 * r.foot).max(0.1);
                    models.push((
                        vec![(r.near.prepare(), seen_m(kind))],
                        Lie {
                            across,
                            sink: 0.2,
                            rolls: false,
                        },
                    ));
                }
                let mut lies = vec![];
                for (i, (levels, lie)) in models.into_iter().enumerate() {
                    bank.meshes.insert((kind, i), levels);
                    lies.push(lie);
                }
                e.insert(lies)
            }
        };
        let n = models.len();
        for (v, &lie) in models.iter().enumerate() {
            let places: Vec<Place> = mine
                .iter()
                .filter(|l| l.variant as usize % n == v)
                .map(|l| {
                    let s = l.size_m / lie.across;
                    let (pitch, roll, lift) = if lie.rolls {
                        skull_leans(l.variant)
                    } else {
                        (0.0, 0.0, 0.0)
                    };
                    let (up, over) = tilt(l.yaw_deg, l.rise);
                    // Each piece a little lighter or darker than the next.
                    let grey = 0.8 + 0.35 * ((l.variant % 97) as f32 / 97.0);
                    Place::new(l.at[0], l.at[1] - lie.sink * l.size_m + lift * s, l.at[2])
                        .with_yaw_deg(l.yaw_deg)
                        .with_pitch_deg(pitch + up)
                        .with_roll_deg(roll + over)
                        .with_scale(s)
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
                let levels = models
                    .meshes
                    .remove(&variant)
                    .expect("prepared litter model");
                let owner = world.spawn_lod_prepared(levels)?;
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
    fn a_bone_on_a_slope_lies_on_it_from_end_to_end() {
        let rise = [0.4, -0.25];
        for yaw in [0.0, 40.0, 155.0, 290.0] {
            let (pitch, roll) = tilt(yaw, rise);
            let place = Place::new(0.0, 0.0, 0.0)
                .with_yaw_deg(yaw)
                .with_pitch_deg(pitch)
                .with_roll_deg(roll);
            for end in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                let p = place.to_matrix().transform_point3(end * 0.27);
                let ground = p.x * rise[0] + p.z * rise[1];
                assert!((p.y - ground).abs() < 0.015, "{yaw}: {p} over {ground}");
            }
        }
    }
    #[test]
    fn two_caves_share_a_model_but_keep_their_own_places() {
        let mut world = World::new();
        let mut owners = Owners::default();
        let mut models = Models::default();
        let variant = (LitterKind::Bone, 0);
        models.meshes.insert(
            variant,
            vec![(
                Shape::box_at((0., 0., 0.), (1., 1., 1.), rgb(255, 255, 255))
                    .unwrap()
                    .prepare(),
                35.0,
            )],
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
