//! What lies beside a road where somebody waits for whoever stops (`ambushes` in a region's file,
//! docs/overland/traps.md): a felled tree, a dead horse, a chest in the open, a cart that lost a
//! wheel. Behind it stands a bush for each of those who wait, and they crouch behind it
//! (`host_hangs.rs`, `lies`): their boots and the tops of their heads are what gives them away.
use super::traps::{earth, on_ground, Slope};
use super::DelveSetPlan;
use crate::dungeon::landmarks::forms::{beam, dimmed};
use crate::dungeon::landmarks::hewn::{block, posed_as_it_is, tumbled, Dress};
use crate::dungeon::landmarks::mill_race::sack;
use crate::dungeon::weather;
use crate::encounters::Camp;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::life::traps::{Hidden, HiddenIs, Stage};
use solvane_areas::noise::Rng;
use solvane_base::flat;
use std::f32::consts::{FRAC_PI_2, TAU};

/// How far before whoever crouches there their bush stands (m), and how tall it is.
const BUSH_M: f32 = 0.95;
const BUSH_TALL_M: f32 = 1.5;
/// How long the felled tree is (m).
const TREE_M: f32 = 7.5;

/// One part of a stage in its own frame: +Z the way from the road to those who wait.
struct Part {
    mesh: Mesh,
    at: Place,
    /// Boxes of about this size (m) stop a body. None: one walks through or over it.
    firm: Option<f32>,
}

impl Part {
    fn firm(mesh: Mesh, at: Place, cell: f32) -> Self {
        Self { mesh, at, firm: Some(cell) }
    }
    fn loose(mesh: Mesh, at: Place) -> Self {
        Self { mesh, at, firm: None }
    }
}

fn laid(x: f32, y: f32, z: f32, turn: Quat) -> Place {
    Place::new(x, y, z).with_rotation(turn)
}

/// A young pine cut through a moment ago: its stump, its chips, and the tree with its top to the road.
fn felled_tree(rng: &mut Rng) -> EngineResult<Vec<Part>> {
    let look = rng.range([0., 2.99]) as u32;
    let (tree, stump) = (tree_model(TreeSpecies::Pine, look)?, stump_model(TreeSpecies::Pine, 20 + look % 2)?);
    let small = TREE_M / tree.height;
    let thick = tree.trunk_radius * small;
    // Its top lies towards the road, and a little aside.
    let turn = Quat::from_rotation_y(rng.range([-0.5, 0.5])) * Quat::from_rotation_x(-FRAC_PI_2 + 0.07);
    let foot = Vec3::new(0., thick * 0.7, TREE_M * 0.42);
    let stump_small = (thick * 1.15 / stump.trunk_radius.max(0.05)).min(1.);
    let mut chips = Mesh::new();
    for _ in 0..46 {
        let (a, r) = (rng.range([0., TAU]), rng.range([0.15, 1.1]));
        let half = Vec3::new(rng.range([0.02, 0.06]), 0.006, rng.range([0.012, 0.03]));
        let c = dimmed(rgb(236, 208, 160), rng.range([0.8, 1.]));
        block(&mut chips, foot + Vec3::new(a.sin() * r, 0.015 - foot.y, 0.4 + a.cos() * r * 0.8), tumbled(18., rng), half, c, Dress { chip_m: 0.01, worn: 0.8 }, rng)?;
    }
    Ok(vec![
        Part::firm(tree.near, laid(foot.x, foot.y, foot.z, turn).with_scale(small), 0.7),
        Part::firm(stump.near, Place::new(foot.x + 0.1, 0., foot.z + 0.75).with_scale(stump_small), 0.5),
        Part::loose(chips, Place::new(0., 0., 0.)),
    ])
}

/// A horse on its side, its legs to the road.
fn dead_horse(rng: &mut Rng) -> EngineResult<Vec<Part>> {
    const COATS: [&str; 3] = ["horse", "horse-bay", "horse-chestnut"];
    let root = crate::game_root().join("../assets");
    let file = root.join(format!("wildmesh3d/{}.glb", COATS[rng.range([0., 2.99]) as usize]));
    let meshes = posed_as_it_is((&file, &root), "G1_Trot", 0.22)?;
    let (low, high) = meshes.iter().filter_map(Mesh::bounds).fold((Vec3::MAX, Vec3::MIN), |(a, b), (c, d)| (a.min(c), b.max(d)));
    // Its flank, half its girth from its middle, comes to lie on the ground, pressed in a little.
    let side = (high.x - low.x) * 0.5;
    let turn = Quat::from_rotation_y(FRAC_PI_2 + rng.range([-0.3, 0.3])) * Quat::from_rotation_z(FRAC_PI_2);
    let mid = turn * Vec3::new((low.x + high.x) * 0.5, (low.y + high.y) * 0.5, (low.z + high.z) * 0.5);
    let at = Vec3::new(-mid.x, side * 0.88 - mid.y, -mid.z);
    let mut parts: Vec<Part> = meshes.into_iter().map(|m| Part::firm(m, laid(at.x, at.y, at.z, turn), 0.5)).collect();
    // What it carried has come off.
    let mut bags = Mesh::new();
    for i in 0..4 {
        let mut one = Mesh::new();
        sack(&mut one, Vec3::ZERO, rng.range([0.6, 0.85]), rgb(176, 124, 78), rng)?;
        one.smooth_normals(75.);
        weather::canvas().apply_scaled(&mut one, 0.5)?;
        let at = Place::new(-1.1 + 0.6 * i as f32 + rng.range([-0.15, 0.15]), -0.03, -1.45 + rng.range([-0.35, 0.3]));
        parts.push(Part::loose(one, at.with_yaw_deg(rng.range([0., 360.]))));
    }
    // One is torn, and its grain has run out.
    for _ in 0..240 {
        let (a, r) = (rng.range([0., TAU]), 0.45 * rng.range([0., 1.]).powf(0.7));
        let half = rng.range([0.005, 0.011]);
        let p = Vec3::new(-0.4 + a.sin() * r, half * 0.6 + (0.45 - r) * 0.12, -1.9 + a.cos() * r * 0.7);
        block(&mut bags, p, tumbled(40., rng), Vec3::splat(half) * Vec3::new(1.5, 0.8, 1.), dimmed(rgb(222, 188, 118), rng.range([0.75, 1.])), Dress { chip_m: 0.005, worn: 1. }, rng)?;
    }
    parts.push(Part::loose(bags, Place::new(0., 0., 0.)));
    Ok(parts)
}

/// The cart's wheel on its +X side: its hub, how far it reaches, and where it begins (m).
const HUB: Vec3 = Vec3::new(0.95, 0.66, -1.1);
const WHEEL_M: f32 = 0.68;
const WHEEL_FROM_X: f32 = 0.79;
/// How far the cart leans with that end of its axle on the ground.
const LEANS: f32 = -0.29;

/// The faces of `mesh` in two: those whose middle `takes` says yes to, and the others.
fn parted(mesh: &Mesh, takes: impl Fn(Vec3) -> bool) -> EngineResult<[Mesh; 2]> {
    let whole = mesh.build();
    let mut out = [Mesh::new(), Mesh::new()];
    for t in whole.indices.chunks_exact(3) {
        let at = [t[0], t[1], t[2]].map(|i| i as usize);
        let mid = at.iter().map(|&i| whole.positions[i]).sum::<Vec3>() / 3.;
        let m = &mut out[usize::from(!takes(mid))];
        let mut ids = Vec::with_capacity(3);
        for i in at {
            let id = m.add_point(whole.positions[i])?;
            m.set_point_normal(id, whole.normals[i])?;
            m.set_point_uv(id, whole.uvs[i])?;
            ids.push(id);
        }
        m.add_triangle(ids[0], ids[1], ids[2])?;
    }
    for m in &mut out {
        if let Some(map) = mesh.albedo() {
            m.set_albedo_map(map.clone())?;
        }
        if let Some(maps) = mesh.material_maps() {
            m.set_material_maps(maps.clone())?;
        }
        m.set_surface_material(mesh.surface_material());
    }
    Ok(out)
}

/// What became of the lost wheel's spokes, in its own frame (its axle along x, the hub at the
/// origin). Robbers have sawn them through: every cut at the same length, clean and pale.
fn sawn_spokes(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut cuts = Mesh::new();
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let way = Vec3::new(0., a.cos(), a.sin());
        let old = dimmed(rgb(150, 122, 92), rng.range([0.85, 1.]));
        for (from, to, end) in [(0.12, 0.27, 0.27), (0.37, 0.58, 0.37)] {
            beam(&mut m, way * from, way * to, 0.055, old)?;
            beam(&mut cuts, way * (end - 0.012), way * (end + 0.012), 0.062, rgb(255, 240, 205))?;
        }
    }
    weather::wood().apply_scaled(&mut m, 0.5)?;
    m.append_translated(&cuts, Vec3::ZERO)?;
    Ok(m)
}

/// An honest wheel has gone over a stone: its spokes are whole but for four side by side, and those
/// are torn to splinters, each at another length.
fn split_spokes(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut torn = Mesh::new();
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let way = Vec3::new(0., a.cos(), a.sin());
        let aside = Vec3::new(0., -a.sin(), a.cos());
        let old = dimmed(rgb(150, 122, 92), rng.range([0.85, 1.]));
        if i >= 4 {
            beam(&mut m, way * 0.12, way * 0.58, 0.055, old)?;
            continue;
        }
        let gap = rng.range([0.2, 0.42]);
        for (foot, end) in [(0.12, gap - 0.03), (0.58, gap + 0.06)] {
            beam(&mut m, way * foot, way * end, 0.055, old)?;
            for _ in 0..5 {
                let off = aside * rng.range([-0.022, 0.022]) + Vec3::X * rng.range([-0.022, 0.022]);
                let long = (end - foot).signum() * rng.range([0.03, 0.11]);
                let tip = way * (end + long) + off * 1.6;
                beam(&mut torn, way * (end - long * 0.3) + off, tip, 0.012, dimmed(rgb(224, 190, 142), rng.range([0.8, 1.])))?;
            }
        }
    }
    weather::wood().apply_scaled(&mut m, 0.5)?;
    m.append_translated(&torn, Vec3::ZERO)?;
    Ok(m)
}

/// A trader's cart down on one end of its axle, its wheel and some of its load before it.
fn broken_cart(honest: bool, rng: &mut Rng) -> EngineResult<Vec<Part>> {
    let props = crate::pockets::props_dir();
    let load = |file: &str| crate::pockets::scene_prop_meshes(&props.join(file), &props, file);
    let from_hub = |p: Vec3| Vec2::new(p.y - HUB.y, p.z - HUB.z).length();
    // Its side without a wheel looks to the road.
    let turn = Quat::from_rotation_y(FRAC_PI_2 + rng.range([-0.3, 0.3])) * Quat::from_rotation_z(LEANS);
    let down = Vec3::new(-HUB.x, 0., 0.);
    let at = -(turn * down) + Vec3::new(0., -0.02, 0.) + Quat::from_rotation_y(FRAC_PI_2) * down;
    let flat = Quat::from_rotation_z(FRAC_PI_2);
    let wheel_at = Place::new(-0.7, 0.1, -2.3).with_rotation(Quat::from_rotation_y(rng.range([0., TAU])) * flat);
    let mut parts = vec![];
    for m in load("camps/prop_caravan_cart.glb")? {
        let [wheel, cart] = parted(&m, |p| p.x > WHEEL_FROM_X && from_hub(p) < WHEEL_M)?;
        parts.push(Part::firm(cart, laid(at.x, at.y, at.z, turn), 0.5));
        let [_, rim_and_hub] = parted(&wheel, |p| (0.17..0.54).contains(&from_hub(p)))?;
        let mut hung = Mesh::new();
        hung.append_translated(&rim_and_hub, -HUB)?;
        parts.push(Part::loose(hung, wheel_at));
    }
    let spokes = if honest { split_spokes(rng)? } else { sawn_spokes(rng)? };
    parts.push(Part::loose(spokes, wheel_at));
    for m in load("camps/prop_supply_crates.glb")? {
        parts.push(Part::firm(m, Place::new(1.9, 0., -1.7).with_yaw_deg(rng.range([0., 90.])).with_scale(0.7), 0.4));
    }
    Ok(parts)
}

/// Trodden earth round the chest: many feet have been here.
fn trodden(rng: &mut Rng) -> EngineResult<Vec<Part>> {
    let mut m = Mesh::new();
    for _ in 0..60 {
        let (a, r) = (rng.range([0., TAU]), rng.range([0.6, 1.9]));
        let half = rng.range([0.015, 0.05]);
        block(&mut m, Vec3::new(a.sin() * r, half * 0.3, a.cos() * r), tumbled(30., rng), Vec3::new(half * 1.3, half * 0.7, half), earth(rng), Dress { chip_m: 0.02, worn: 1. }, rng)?;
    }
    Ok(vec![Part::loose(m, Place::new(0., 0., 0.))])
}

/// `None`: the honest cart.
fn stage(is: Option<Stage>, rng: &mut Rng) -> EngineResult<Vec<Part>> {
    match is {
        None => broken_cart(true, rng),
        Some(Stage::FelledTree) => felled_tree(rng),
        Some(Stage::DeadHorse) => dead_horse(rng),
        Some(Stage::BrokenCart) => broken_cart(false, rng),
        Some(Stage::Chest) => trodden(rng),
    }
}

/// The bush somebody crouches behind.
fn bush(look: u32) -> EngineResult<(Mesh, f32)> {
    let m = shrub_model(look % 3)?;
    Ok((m.near, BUSH_TALL_M / m.height))
}

/// Where the chest of a stage stands, in the stage's frame: in the middle, or before an honest cart
/// among the crates that slid off it.
pub(super) fn chest_of(h: &Hidden) -> Option<Vec3> {
    match h.is {
        HiddenIs::Ambush(Stage::Chest) => Some(Vec3::ZERO),
        HiddenIs::Cart => Some(Vec3::new(0.75, 0., -1.75)),
        _ => None,
    }
}

impl DelveSetPlan {
    /// What lies at every ambush, and the cover of those who wait there. (The chest itself is one
    /// of the land's fixed caches, [`super::treasure`].)
    pub fn add_ambushes(&mut self, c: &Continent, hidden: &[Hidden], camps: &[Camp]) -> EngineResult<()> {
        let bushes = (0..3).map(|k| bush(k).map(|(m, s)| (m.prepare(), s))).collect::<EngineResult<Vec<_>>>()?;
        for h in hidden {
            let is = match h.is {
                HiddenIs::Ambush(is) => Some(is),
                HiddenIs::Cart => None,
                HiddenIs::Trap(_) => continue,
            };
            let mut rng = Rng::new(u64::from(h.seed) ^ 0xA3B5);
            let base = Place::new(h.at[0], c.drawn_height(h.at[0], h.at[1]), h.at[1]).with_yaw_deg(h.yaw_deg);
            let slope = Slope::at(c, h.at, 2.5);
            for part in stage(is, &mut rng)? {
                let at = on_ground(base, part.at, slope);
                if let Some(cell) = part.firm {
                    for b in engine::solids::fit::fit(&part.mesh.build(), cell) {
                        let mut place = at;
                        place.position = at.to_matrix().transform_point3(b.center);
                        self.solids.push((place.with_scale(1.), b.half * at.scale));
                    }
                }
                self.scenery.push((part.mesh.prepare(), at));
            }
            if is.is_none() {
                continue;
            }
            let camp = camps.iter().find(|k| k.id == h.camp).ok_or_else(|| EngineError::InvalidValue(format!("{}: no camp {}", h.id, h.camp)))?;
            for (i, m) in camp.mobs.iter().enumerate() {
                let feet = [camp.at[0] + m.at[0], camp.at[1] + m.at[1]];
                let [x, _, z] = flat::ahead([feet[0], 0., feet[1]], m.yaw_deg, BUSH_M);
                let (mesh, scale) = &bushes[(h.seed as usize + i) % bushes.len()];
                self.scenery.push((mesh.clone(), Place::new(x, c.drawn_height(x, z) - 0.05, z).with_yaw_deg(rng.range([0., 360.])).with_scale(*scale)));
            }
        }
        Ok(())
    }
}

/// The four stages and the honest cart side by side, 9 m apart, with a bush behind each: `SIGHT=ambushes`.
pub(crate) fn show(art: &mut crate::towns::landmarks::Art, at: Place) -> EngineResult<()> {
    for (i, is) in [Some(Stage::FelledTree), Some(Stage::DeadHorse), Some(Stage::Chest), Some(Stage::BrokenCart), None].into_iter().enumerate() {
        // Seen from the road: those who wait are farther back.
        let base = Place { position: at.position + Vec3::X * 9. * i as f32, ..at }.with_yaw_deg(180.);
        for part in stage(is, &mut Rng::new(7 + i as u64))? {
            art.add(part.mesh, on_ground(base, part.at, Slope::default()));
        }
        if is == Some(Stage::Chest) {
            super::chests::show_one(art, solvane_areas::dungeon::ChestLook::SeaChest, 7, base, false)?;
        }
        let (mesh, scale) = bush(i as u32)?;
        art.add(mesh, Place { position: base.position + Vec3::new(2.2, 0., -4.), ..base }.with_scale(scale));
    }
    Ok(())
}
