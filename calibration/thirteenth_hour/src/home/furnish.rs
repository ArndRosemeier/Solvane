//! Puts her things where `data/looks/ada_room.json` says. A thing stands on
//! one of the six floors, `at` so far to the right and ahead of its middle;
//! what lies on it is `with` it, in its own metres. Whatever is higher than a
//! knee stops a walker.
use super::heap::{Heap, Read, Stood};
use super::kit::{self, whole, Kit, Sets};
use super::{at, clutter, instruments, makings, Files, Light, Made};
use crate::room::{side_named, Side, REACH, ROOM};
use engine::prelude::*;
use engine::vegetation::{fern_model, shrub_model, tree_model, wild_plant_model, TreeModel, TreeSpecies, WildPlant};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    /// What the file is for, for whoever opens it.
    #[serde(rename = "note")]
    _note: String,
    sides: BTreeMap<String, Vec<Thing>>,
}

/// One thing: `prop:<model under game/assets>`, `make:<name>`, `plant:<name>` or
/// `lay:<picture>`.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Thing {
    what: String,
    at: [f32; 2],
    /// Degrees from "ahead" to the left.
    #[serde(default)]
    yaw: f32,
    #[serde(default = "one")]
    size: f32,
    /// How far above the foot of what it stands with, in the metres of that.
    #[serde(default)]
    lift: f32,
    /// Leaning back, then to the side (degrees).
    #[serde(default)]
    lean: [f32; 2],
    /// Half the length and width of a carpet.
    #[serde(default)]
    half: [f32; 2],
    /// The colour of its covers, or of all of it when it has none.
    #[serde(default)]
    tint: Option<solvane_base::srgb::Srgb>,
    /// How high, how bright and how far a light of its own is.
    #[serde(default)]
    light: Option<[f32; 3]>,
    /// Whether it stops a walker, if not by its height.
    #[serde(default)]
    stops: Option<bool>,
    #[serde(default)]
    with: Vec<Thing>,
}

fn one() -> f32 {
    1.
}

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(format!("ada_room.json: {what}"))
}

/// Lower than this a thing gives way to feet (m).
const KNEE: f32 = 0.28;
/// No step any more: what stops a walker does so up to here at least.
const TOO_HIGH: f32 = 0.7;

struct Shop<'a> {
    files: Files<'a>,
    /// Models read once, however often they stand about.
    models: BTreeMap<String, Read>,
    /// All that was set down on the side in hand.
    heap: Heap,
    plants: BTreeMap<String, (TreeModel, Vec<Place>)>,
}

pub(super) fn build(files: Files<'_>, made: &mut Made) -> EngineResult<()> {
    let list: List = solvane_base::files::read_json(files.list).map_err(EngineError::InvalidValue)?;
    let sets = Sets::load(files)?;
    let mut shop = Shop { files, models: BTreeMap::new(), heap: Heap::default(), plants: BTreeMap::new() };
    for (name, things) in &list.sides {
        let side = side_named(name).ok_or_else(|| bad(format!("no side {name:?}")))?;
        for thing in things {
            if let Some(picture) = thing.what.strip_prefix("lay:") {
                shop.carpet(made, side, thing, picture)?;
                continue;
            }
            let foot = ROOM.place(side, thing.at[0], thing.at[1], thing.yaw);
            let (foot, turn) = (foot.position, Quat::from_mat4(&foot.to_matrix()));
            shop.put(made, thing, foot, turn, 1., true)?;
        }
        shop.heap.finish(&sets, made)?;
    }
    for (model, places) in shop.plants.into_values() {
        let levels = model.lod_levels().into_iter().map(|l| (l.mesh.prepare(), l.max_distance)).collect();
        made.plants.push((levels, places));
    }
    Ok(())
}

impl Shop<'_> {
    /// `thing` on a foot at `p` that is turned by `turn`, and all that is with it.
    fn put(&mut self, made: &mut Made, thing: &Thing, p: Vec3, turn: Quat, size: f32, grounded: bool) -> EngineResult<()> {
        // As the table shrinks, so does the way up to its top.
        let p = p + turn * Vec3::Y * thing.lift * size;
        let size = size * thing.size;
        #[cfg(test)]
        made.named.push((thing.what.clone(), at(p).with_rotation(turn).with_scale(size)));
        let leant = turn
            * Quat::from_rotation_x(-thing.lean[0].to_radians())
            * Quat::from_rotation_z(thing.lean[1].to_radians());
        let bounds = self.show(made, thing, Stood { at: p, turn: leant, size })?;
        if let Some((low, high)) = bounds {
            let stops = thing.stops.unwrap_or(grounded && high.y * size > KNEE);
            if stops {
                // A little within what is seen: nobody hangs on a fringe.
                // Nor does anybody step up on a low thing by walking at it.
                let high = high.with_y(high.y.max(TOO_HIGH / size));
                let half = (high - low) * 0.5 * size * Vec3::new(0.92, 1., 0.92);
                let mid = p + leant * ((high + low) * 0.5 * size);
                made.solids.push((at(mid).with_rotation(leant), half.max(Vec3::splat(0.03))));
            }
        }
        if let Some([high, bright, reach]) = thing.light {
            let spot = p + turn * Vec3::Y * high * size;
            made.lights.push(Light { at: spot, bright, reach, color: rgb(255, 204, 144) });
        }
        for child in &thing.with {
            let spot = p + turn * (Vec3::new(child.at[0], 0., child.at[1]) * size);
            let turn = turn * Quat::from_rotation_y(child.yaw.to_radians());
            self.put(made, child, spot, turn, size, false)?;
        }
        Ok(())
    }

    /// Hands the thing itself over; its bounds in its own metres.
    fn show(&mut self, made: &mut Made, thing: &Thing, place: Stood) -> EngineResult<Option<(Vec3, Vec3)>> {
        let (kind, name) = thing.what.split_once(':').ok_or_else(|| bad(format!("{:?} is no thing", thing.what)))?;
        let whole = at(place.at).with_rotation(place.turn).with_scale(place.size);
        match kind {
            "prop" => {
                if !self.models.contains_key(name) {
                    let model = self.heap.model(self.files, name)?;
                    self.models.insert(name.into(), model);
                }
                let model = &self.models[name];
                let tint = thing.tint.map(|c| rgb(c.0[0], c.0[1], c.0[2]));
                self.heap.stand(model, place, tint)?;
                Ok(Some(model.bounds))
            }
            "make" => {
                let mut kit = Kit::default();
                let pictures = self.make(&mut kit, name, made, (place.at, place.turn))?;
                instruments::pictures(made, pictures, whole);
                self.heap.lay(&kit, place)
            }
            "plant" => {
                if !self.plants.contains_key(name) {
                    self.plants.insert(name.into(), (plant(name)?, vec![]));
                }
                let (model, places) = self.plants.get_mut(name).expect("put in above");
                places.push(whole);
                let r = model.trunk_radius.max(0.05);
                // Only a trunk stops anybody; leaves give way.
                Ok(name.starts_with("tree").then(|| (Vec3::new(-r, 0., -r), Vec3::new(r, 2.5, r))))
            }
            _ => Err(bad(format!("{:?} is no thing", thing.what))),
        }
    }

    fn make(&self, kit: &mut Kit, name: &str, made: &mut Made, (foot, turn): (Vec3, Quat)) -> EngineResult<Vec<Mesh>> {
        let files = self.files;
        match name {
            "hearth" => {
                makings::hearth(kit)?;
                made.fires.push((foot + turn * Vec3::new(0., 0.34, 0.08), turn * Vec3::Y));
            }
            "tea_table" => makings::round_table(kit, 0.42, 0.52, None)?,
            "night_table" => makings::round_table(kit, 0.3, 0.6, None)?,
            "dining_table" => makings::round_table(kit, 1.15, 0.76, Some(rgb(250, 244, 230)))?,
            "garden_table" => makings::round_table(kit, 0.45, 0.68, Some(rgb(214, 226, 206)))?,
            "bookcase_1" => makings::bookcase(kit, 1.7, 2.9, 1)?,
            "bookcase_2" => makings::bookcase(kit, 1.7, 2.9, 2)?,
            "bookcase_3" => makings::bookcase(kit, 1.3, 2.2, 3)?,
            "bookcase_4" => makings::bookcase(kit, 1.1, 1.3, 4)?,
            "desk" => makings::desk(kit)?,
            "tub" => makings::tub(kit, 0.95)?,
            "small_tub" => makings::tub(kit, 0.5)?,
            "pot" => makings::pot(kit)?,
            "can" => makings::can(kit)?,
            "slippers_red" => makings::slippers(kit, rgb(170, 48, 58))?,
            "slippers_blue" => makings::slippers(kit, rgb(58, 82, 130))?,
            "pouf_green" => makings::pouf(kit, rgb(66, 104, 78))?,
            "pouf_plum" => makings::pouf(kit, rgb(124, 58, 92))?,
            "rolls" => makings::rolls(kit)?,
            "washing" => makings::washing(kit)?,
            "mirror" => makings::mirror(kit)?,
            "card" => makings::card(kit)?,
            "candles" => makings::candles(kit)?,
            "cushions" => makings::cushions(kit)?,
            "globe_lamp" => kit::silk_lamp(kit, 0.34, 0.19)?,
            "standard_lamp" => kit::silk_lamp(kit, 1.42, 0.3)?,
            "sofa_green" => clutter::sofa(kit, (40, 92, 68))?,
            "sofa_plum" => clutter::sofa(kit, (112, 50, 78))?,
            "screen" => return clutter::screen(kit, files),
            "pile_1" => clutter::pile(kit, 1)?,
            "pile_2" => clutter::pile(kit, 2)?,
            "pile_3" => clutter::pile(kit, 3)?,
            "sheets_1" => clutter::sheets(kit, 1)?,
            "sheets_2" => clutter::sheets(kit, 2)?,
            "leaves" => clutter::leaves(kit)?,
            "cage" => clutter::cage(kit)?,
            "harpsichord" => return instruments::harpsichord(kit, files),
            "harp" => instruments::harp(kit)?,
            "easel" => return instruments::easel(kit, files),
            "canvases" => return instruments::canvases(kit, files),
            "paints" => instruments::paints(kit)?,
            "picture_supper" => return instruments::framed(kit, files, "paint_supper.jpg", 0.75, 1.),
            "picture_garden" => return instruments::framed(kit, files, "paint_garden.jpg", 1.2, 0.9),
            _ => return Err(bad(format!("nobody here makes {name:?}"))),
        }
        Ok(vec![])
    }

    /// A carpet that lies on the ground as the ground goes, over curves too.
    fn carpet(&self, made: &mut Made, side: Side, thing: &Thing, name: &str) -> EngineResult<()> {
        const N: usize = 14;
        let [long, wide] = thing.half;
        let turn = Vec2::from_angle(thing.yaw.to_radians());
        let tint = thing.tint.map_or(rgb(224, 208, 196), |c| rgb(c.0[0], c.0[1], c.0[2]));
        let mut m = Mesh::new();
        let mut ids = vec![];
        for j in 0..=N {
            for i in 0..=N {
                let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
                let off = turn.rotate(Vec2::new((u * 2. - 1.) * wide, (v * 2. - 1.) * long));
                let spot = Vec2::from(thing.at) + off;
                if spot.abs().max_element() > REACH {
                    return Err(bad(format!("the carpet {name} at {:?} leaves its side", thing.at)));
                }
                let (p, up) = ROOM.at(side, spot.x, spot.y);
                // The edges lie flat, the middle has a wave or two in it.
                let rise = 0.014 + 0.006 * (kit::chance((i * 31 + j) as u32) - 0.5);
                let edge = i % N == 0 || j % N == 0;
                let id = m.add_point(p + up * if edge { 0.004 } else { rise } + up * thing.lift)?;
                m.set_point_normal(id, up)?;
                m.set_point_uv(id, [u, 1. - v])?;
                m.set_point_color(id, tint)?;
                ids.push(id);
            }
        }
        for j in 0..N {
            for i in 0..N {
                let k = j * (N + 1) + i;
                m.add_quad(ids[k], ids[k + 1], ids[k + N + 2], ids[k + N + 1])?;
            }
        }
        m.set_surface_material(SurfaceMaterial { roughness: 0.97, ..Default::default() });
        kit::paint(&mut m, self.files, &format!("{name}.jpg"))?;
        whole(made, m, Vec3::ZERO, true);
        Ok(())
    }
}

fn plant(name: &str) -> EngineResult<TreeModel> {
    let wild = |plant: WildPlant| wild_plant_model(plant, 0);
    match name {
        "tree" => tree_model(TreeSpecies::Maple, 3),
        "tree_olive" => tree_model(TreeSpecies::Olive, 1),
        "fern" => fern_model(1),
        "fern_2" => fern_model(2),
        "shrub" => shrub_model(1),
        "monstera" => wild(WildPlant::Monstera),
        "banana" => wild(WildPlant::Banana),
        "elephant_ear" => wild(WildPlant::ElephantEar),
        "heliconia" => wild(WildPlant::HangingHeliconia),
        "ginger" => wild(WildPlant::TorchGinger),
        "lavender" => wild(WildPlant::Lavender),
        "foxglove" => wild(WildPlant::Foxglove),
        "bluebell" => wild(WildPlant::Bluebell),
        "philodendron" => wild(WildPlant::Philodendron),
        "bromeliad" => wild(WildPlant::Bromeliad),
        _ => Err(bad(format!("no plant {name:?}"))),
    }
}
