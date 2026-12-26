//! The litter on a dungeon's floors (`solvane_areas::litter`): rock chips,
//! rubble and fallen blocks broken from its own walls, and the things that place is
//! strewn with (`data/looks/dungeons/strewn.json`), each kind one instanced
//! model per variant, seen only near by. Fallen blocks stop
//! walkers. Litter is left out where the game put a prop, a fire or a
//! light, so nothing lies inside a brazier or a cage.
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_areas::litter::{litter, Litter, LitterKind, Strewn, Thing};
use solvane_areas::noise::Rng;

use crate::land::fracture::{split, Wash};

/// How far off each kind is still drawn (metres).
fn seen_m(kind: LitterKind) -> f32 {
    match kind {
        LitterKind::Chip => 22.0,
        LitterKind::Rubble | LitterKind::Thing(_) => 35.0,
        LitterKind::Block => 70.0,
    }
}

/// The broken stones a kind draws from, each about 1 m across: how high and
/// how deep the pieces of one are, and their seeds. A block that fell from
/// the wall lies cracked, with a corner off.
fn stones(kind: LitterKind) -> &'static [(&'static [[f32; 2]], u64)] {
    match kind {
        LitterKind::Chip => &[
            (&[[0.42, 0.36]], 11),
            (&[[0.2, 0.42]], 12),
            (&[[0.55, 0.3]], 13),
            (&[[0.26, 0.34]], 14),
        ],
        LitterKind::Rubble => &[
            (&[[0.55, 0.42]], 21),
            (&[[0.3, 0.46], [0.24, 0.2]], 22),
            (&[[0.7, 0.38]], 23),
            (&[[0.44, 0.34], [0.3, 0.16]], 24),
        ],
        LitterKind::Block => &[
            (&[[0.56, 0.42], [0.26, 0.17], [0.16, 0.12]], 31),
            (&[[0.68, 0.36], [0.3, 0.2]], 32),
            (&[[0.36, 0.46], [0.36, 0.16], [0.14, 0.12]], 33),
        ],
        LitterKind::Thing(_) => &[],
    }
}

/// One of them: flat broken faces in a pale stone, coloured where it lies.
fn stone(pieces: &[[f32; 2]], seed: u64) -> EngineResult<Mesh> {
    let mut rng = Rng::new(seed ^ 0x5706e);
    let mut mesh = Mesh::new();
    for (k, &[high, deep]) in pieces.iter().enumerate() {
        // The first is the stone itself, the others broke off beside it.
        let half = if k == 0 { 0.5 } else { deep * 1.15 };
        let foot = match k {
            0 => Vec3::ZERO,
            1 => Vec3::new(0.12, 0., 0.42 + deep),
            _ => Vec3::new(-0.5, 0., -0.38 - deep),
        };
        let drift = Vec3::new(rng.range([-0.06, 0.06]), 0., rng.range([-0.06, 0.06]));
        let mut slab = split(&mut rng, foot, Vec3::new(half, high, deep), drift);
        slab.wash = Wash::Plain(rgb(255, 255, 255));
        slab.draw(&mut mesh)?;
    }
    Ok(mesh)
}

/// What the loose stones of a dungeon are broken from: the walls they lie by
/// (`data/looks/dungeons/stones.json`, by the lining of the room or the warren),
/// and what lies among them (`strewn.json` beside it).
#[derive(Clone, Debug)]
pub struct Stones {
    natural: Color,
    /// The linings' bounds. The last one that holds a stone wins, as in the paint.
    linings: Vec<([f32; 3], [f32; 3], Color)>,
    strewn: Strewn,
}

impl Stones {
    pub(super) fn load(dir: &std::path::Path, w: &Warren) -> EngineResult<Self> {
        let stones: std::collections::BTreeMap<String, [u8; 3]> =
            solvane_base::files::read_json(&dir.join("stones.json")).map_err(EngineError::InvalidValue)?;
        let of = |lining: &str| -> EngineResult<Color> {
            let [r, g, b] = stones.get(lining).ok_or_else(|| {
                EngineError::InvalidValue(format!("stones.json: no stone for the lining {lining:?}"))
            })?;
            // (Their pale map and its hollows take light away: given back here.)
            let c = rgb(*r, *g, *b);
            Ok(Color { r: c.r * 2.2, g: c.g * 2.2, b: c.b * 2.2, a: 1.0 })
        };
        let linings = w.linings().into_iter().map(|(name, min, max)| Ok((min, max, of(name)?)));
        let strewn = Strewn::load(&dir.join("strewn.json")).map_err(EngineError::InvalidValue)?;
        if let Some((name, ..)) = w.linings().into_iter().find(|l| !strewn.linings.contains_key(l.0)) {
            return Err(EngineError::InvalidValue(format!("strewn.json: nothing for the lining {name:?}")));
        }
        Ok(Self {
            natural: of("natural")?,
            linings: linings.collect::<EngineResult<_>>()?,
            strewn,
        })
    }

    fn at(&self, p: [f32; 3]) -> Color {
        let holds = |(min, max, _): &&([f32; 3], [f32; 3], Color)| (0..3).all(|a| (min[a]..=max[a]).contains(&p[a]));
        self.linings.iter().rev().find(holds).map_or(self.natural, |l| l.2)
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

/// A thing's levels of detail, each with how far off it is drawn.
fn thing_levels(name: &str) -> EngineResult<Vec<(PreparedMesh, f32)>> {
    let props = crate::pockets::props_dir();
    [
        ("", 7.0),
        ("_lod1", 16.0),
        ("_lod2", seen_m(LitterKind::Thing(0))),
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

pub(super) type Variant = (LitterKind, usize);
/// Where the pieces of one model lie.
pub(super) type Batch = (Variant, Vec<Place>);
/// Models that no dungeon needed before.
pub(super) type New = std::collections::BTreeMap<Variant, Vec<(PreparedMesh, f32)>>;

/// One model per variant for the whole world. Mutate only via prepare_litter.
#[derive(Default)]
pub(super) struct Models {
    variants: std::collections::BTreeMap<LitterKind, Vec<Lie>>,
    meshes: New,
}

/// Shared GPU owners live as long as these permanent dungeons. Mutate only via [`spawn_batch`].
#[derive(Default)]
pub(super) struct Owners(std::collections::BTreeMap<Variant, LodId>);

#[derive(Default)]
pub(super) struct Plan {
    batches: Vec<Batch>,
    blocks: Vec<(Place, Vec3)>,
}

/// Whether something `size` metres across at `p` lies over the rim of a
/// mouth, where the land falls away beside it: the voxels round such a rim
/// off, so it would hang in the air.
fn over_a_rim(p: Vec3, size: f32, land: &dyn Fn(f32, f32) -> f32) -> bool {
    // (Under the land there is no rim.)
    if land(p.x, p.z) > p.y + 3. {
        return false;
    }
    let reach = 0.5 + size * 0.5;
    (0..8).any(|k| {
        let to = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * reach;
        land(p.x + to.x, p.z + to.y) < p.y - 0.8 * reach
    })
}

pub(super) fn prepare_litter(
    warren: &Warren,
    keep_clear: &[(Vec3, f32)],
    rock: &Stones,
    land: &dyn Fn(f32, f32) -> f32,
    bank: &mut Models,
) -> EngineResult<Plan> {
    let things: Vec<&Thing> = rock.strewn.things.values().collect();
    let all: Vec<Litter> = litter(warren, &rock.strewn)
        .into_iter()
        .map(|mut l| {
            // At a mouth the land's own cut may lie below the carve's floor.
            l.at[1] = l.at[1].min(land(l.at[0], l.at[2]));
            l
        })
        .filter(|l| {
            let p = Vec3::from_array(l.at);
            !over_a_rim(p, l.size_m, land)
                && !keep_clear
                    .iter()
                    .any(|(c, r)| c.distance(p) < r + l.size_m * 0.5)
        })
        .collect();
    let mut plan = Plan::default();
    let mut by_kind = std::collections::BTreeMap::<LitterKind, Vec<&Litter>>::new();
    for l in &all {
        by_kind.entry(l.kind).or_default().push(l);
    }
    for (kind, mine) in by_kind {
        let thing = match kind {
            LitterKind::Thing(i) => Some(things[i]),
            _ => None,
        };
        let models = match bank.variants.entry(kind) {
            std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::btree_map::Entry::Vacant(e) => {
                let mut models = vec![];
                if let Some(t) = thing {
                    let lie = Lie { across: t.across_m, sink: t.sink, rolls: t.rolls };
                    models.push((thing_levels(&t.model)?, lie));
                }
                for &(pieces, seed) in stones(kind) {
                    let mut mesh = stone(pieces, seed)?;
                    crate::dungeon::pale_stone()?.apply_triplanar(&mut mesh)?;
                    models.push((
                        vec![(mesh.prepare(), seen_m(kind))],
                        Lie {
                            across: 1.0,
                            sink: 0.08,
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
                    // Each piece a little lighter or darker than the next. Things
                    // bring their own colour.
                    let grey = 0.8 + 0.35 * ((l.variant % 97) as f32 / 97.0);
                    let c = if thing.is_none() { rock.at(l.at) } else { Color::WHITE };
                    Place::new(l.at[0], l.at[1] - lie.sink * l.size_m + lift * s, l.at[2])
                        .with_yaw_deg(l.yaw_deg)
                        .with_pitch_deg(pitch + up)
                        .with_roll_deg(roll + over)
                        .with_scale(s)
                        .with_tint(Color {
                            r: grey * c.r,
                            g: grey * c.g,
                            b: grey * c.b * 0.97,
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

impl Models {
    /// The models of what [`prepare_litter`] met for the first time.
    pub(super) fn take_new(&mut self) -> New {
        std::mem::take(&mut self.meshes)
    }
}

impl Plan {
    /// Batch by batch, each on its own.
    pub(super) fn parts(self) -> (Vec<Batch>, Vec<(Place, Vec3)>) {
        (self.batches, self.blocks)
    }
}

/// The pieces of one model on a dungeon's floors, into the world. `new` holds
/// the model when no dungeon before had any of it.
pub(super) fn spawn_batch(world: &mut World, (variant, places): Batch, new: Option<Vec<(PreparedMesh, f32)>>, owners: &mut Owners) -> EngineResult<()> {
    if let Some(owner) = owners.0.get(&variant) {
        world.spawn_lod_like(*owner, &places)?;
        return Ok(());
    }
    let owner = world.spawn_lod_prepared(new.expect("prepared litter model"))?;
    world.set_lod_places(owner, &places)?;
    owners.0.insert(variant, owner);
    Ok(())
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
    fn litter_keeps_off_a_mouths_rim_but_lies_on_slopes_and_under_the_land() {
        let brow = |x: f32, _: f32| if x < 0. { 10. } else { 7. };
        assert!(over_a_rim(Vec3::new(-0.3, 10., 0.), 0.4, &brow));
        assert!(!over_a_rim(Vec3::new(-2., 10., 0.), 0.4, &brow));
        // Deep inside, the land's own edge far above means nothing.
        assert!(!over_a_rim(Vec3::new(-0.3, 2., 0.), 0.4, &brow));
        let slope = |x: f32, _: f32| x * 0.6;
        assert!(!over_a_rim(Vec3::new(1., 0.6, 0.), 0.4, &slope));
    }
    #[test]
    fn a_broken_stone_is_closed_flat_faced_and_of_its_size() {
        for kind in [LitterKind::Chip, LitterKind::Rubble, LitterKind::Block] {
            for &(pieces, seed) in stones(kind) {
                let mesh = stone(pieces, seed);
                let (lo, hi) = mesh.unwrap().bounds().unwrap();
                let across = (hi - lo).x.max((hi - lo).z);
                assert!((0.7..1.45).contains(&across), "{kind:?} {seed}: {across}");
                assert!(lo.y <= 0.0 && hi.y > 0.12, "{kind:?} {seed}");
            }
        }
    }

    #[test]
    fn every_lining_has_a_stone() {
        let data = solvane_base::repo::data();
        let stones: std::collections::BTreeMap<String, [u8; 3]> =
            solvane_base::files::read_json(&data.join("looks/dungeons/stones.json")).unwrap();
        let biome: serde_json::Value =
            solvane_base::files::read_json(&data.join("areas/biomes/suncoast_downs.json")).unwrap();
        let linings = biome["ground"]["paint"]["linings"].as_object();
        for name in linings.expect("the paint's linings").keys() {
            assert!(stones.contains_key(name), "{name}");
        }
        assert!(stones.contains_key("natural"));
    }

    #[test]
    fn every_lining_is_strewn_and_every_thing_has_its_models() {
        let data = solvane_base::repo::data();
        let strewn = Strewn::load(&data.join("looks/dungeons/strewn.json")).unwrap();
        let biome: serde_json::Value =
            solvane_base::files::read_json(&data.join("areas/biomes/suncoast_downs.json")).unwrap();
        let linings = biome["ground"]["paint"]["linings"].as_object();
        let linings = linings.expect("the paint's linings");
        for name in linings.keys() {
            assert!(strewn.linings.contains_key(name), "strewn.json: nothing for {name}");
        }
        for name in strewn.linings.keys() {
            assert!(linings.contains_key(name), "strewn.json: no lining {name}");
        }
        for (name, thing) in &strewn.things {
            for level in ["", "_lod1", "_lod2"] {
                let file = crate::pockets::props_dir().join(format!("litter/{}{level}.glb", thing.model));
                assert!(file.is_file(), "{name}: no {}", file.display());
            }
            let used = strewn.linings.values().chain([&strewn.natural]).any(|s| s.of.contains_key(name));
            assert!(used, "{name} lies nowhere");
        }
    }

    #[test]
    fn a_room_of_its_own_stone_strews_its_own() {
        use solvane_areas::dungeon::PieceKind;
        let data = solvane_base::repo::data();
        let w = Warren::load(&data.join("dungeons"), "sky_roost_of_vaelryx").unwrap();
        let stones = Stones::load(&data.join("looks/dungeons"), &w).unwrap();
        let in_room = |id: &str| match w.file().pieces.iter().find(|p| p.id == id).unwrap().kind {
            PieceKind::Chamber { at, .. } => stones.at(at),
            _ => panic!("{id} is no room"),
        };
        let (gold, ice) = (in_room("frozen_gold"), in_room("egg_cave"));
        assert!(gold.b < gold.r, "ice among the gold: {gold:?}");
        assert!(ice.b > ice.r, "gold among the ice: {ice:?}");
    }

    #[test]
    fn two_caves_share_a_model_but_keep_their_own_places() {
        let mut world = World::new();
        let mut owners = Owners::default();
        let mut models = Models::default();
        let variant = (LitterKind::Thing(0), 0);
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
            let mut new = models.take_new();
            for batch in plan.parts().0 {
                let model = new.remove(&batch.0);
                spawn_batch(&mut world, batch, model, &mut owners).unwrap();
            }
            assert!(models.meshes.is_empty() && new.is_empty());
            assert_eq!(owners.0.len(), 1);
        }
        assert_eq!(world.entity_count(), 2);
        // Only the inspection/calibration path may build on the caller.
        let play = concat!(include_str!("main.rs"), include_str!("play_loop.rs"));
        assert!(!play.contains("spawn_dungeon("));
        assert!(!play.contains("prepare_litter("));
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
