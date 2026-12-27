//! Where weapons and shields hang while the hands are needed for something
//! else: swimming, or a wall one climbs.
//!
//! What goes where is data (`held.stowed` in `data/looks/items.json`, by kind
//! of item). A model's `sheath` mark goes to that place, as far off the body
//! as the clothes worn there and the thing's own shape ask for. A second thing
//! at the same place lies on the first: a shield over a mace.

use super::{place_of, rest, HeldModel};
use crate::bodies::{Afloat, OnWall};
use crate::clipbake::build_of;
use engine::glam::{Mat3, Mat4};
use engine::prelude::*;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The room (m) between what is stowed and what is under it.
const GAP_M: f32 = 0.006;
/// The part of the back (m) round the top of the chest that carries things:
/// aside, below, above.
const BACK_M: [f32; 3] = [0.2, 0.36, 0.12];
/// The hip is this far (m) above and below the pelvis, and nothing further
/// out than the second: the arms hang beside it.
const HIP_M: f32 = 0.12;
const HIP_MOST_M: f32 = 0.3;

/// Where a kind of item is stowed, for the main hand; the other hand's goes
/// on the other side.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stow {
    pub on: Site,
    /// The `sheath` mark's place (m, on a man of 1.8 m) from the top of the
    /// chest or the pelvis: outwards and up on the back, up and ahead at the hip.
    pub at: [f32; 2],
    /// Where the business end points, in the same two directions.
    pub points: [f32; 2],
    #[serde(default)]
    pub shows: Shows,
}

/// What of a stowed thing looks away from the body.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Shows {
    /// Its flat side: a blade, a bow.
    #[default]
    Side,
    /// Its leading face: a shield.
    Face,
    /// Its top, and what leads points on: a crossbow, whose stock is no handle.
    Top,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Site {
    Back,
    Hip,
}

/// Whether the hands have to let go of what they hold: on a wall always, in
/// the water unless there is something to fight.
pub fn hands_busy(water: Afloat, wall: OnWall, fight: bool) -> bool {
    wall.climbing || wall.mantling || (water.swimming && !fight)
}

/// A body with what is stowed on it so far.
pub struct Rack<'a> {
    body: &'a AnimatedModel,
    /// How far the body and what lies on it already reach out, by site and side.
    reach: BTreeMap<(Site, bool), Relief>,
}

impl<'a> Rack<'a> {
    /// `body` in the clothes it wears.
    pub fn of(body: &'a AnimatedModel) -> Self {
        Rack { body, reach: BTreeMap::new() }
    }

    /// The bone the thing hangs on and its place there. Put the main hand's
    /// first.
    pub fn put(&mut self, thing: &HeldModel, stow: &Stow, main: bool) -> Option<(&'static str, Place)> {
        let side = if main { rest(self.body, "hand_r")? } else { rest(self.body, "hand_l")? }.w_axis.x.signum();
        let size = build_of(self.body)?;
        let bone = if stow.on == Site::Back { "spine_05" } else { "pelvis" };
        let joint = rest(self.body, bone)?;
        let from = joint.w_axis.truncate();
        let [a, b] = stow.at.map(|m| m * size);
        // (On the back `points` is outwards and up, at the hip up and ahead.)
        let [p, q] = stow.points;
        let (out, spot, along) = match stow.on {
            Site::Back => (Vec3::NEG_Z, from + Vec3::new(a * side, b, 0.0), Vec3::new(p * side, q, 0.0)),
            Site::Hip => (Vec3::X * side, from + Vec3::new(0.0, a, b), Vec3::new(0.0, p, q)),
        };
        let along = along.normalize();
        let turn = match stow.shows {
            Shows::Side => Mat3::from_cols(out, along, out.cross(along)),
            Shows::Face => Mat3::from_cols(along.cross(out), along, out),
            Shows::Top => Mat3::from_cols(out.cross(along), out, along),
        };
        let sheath = Vec3::from(thing.marks.get("sheath").or(thing.marks.get("grip"))?.point.map(|v| v as f32));
        let mut place = Mat4::from_translation(spot) * Mat4::from_mat3(turn) * Mat4::from_translation(-sheath);
        let relief = (self.reach.entry((stow.on, stow.on == Site::Hip && main)))
            .or_insert_with(|| Relief::of(self.body, stow.on, from, out, size));
        // Let down on the body until the first of its points touches.
        let shape: Vec<Vec3> = thing.shape.iter().map(|p| place.transform_point3(*p)).collect();
        let off = (shape.iter()).filter_map(|p| Some(relief.at(*p)? - relief.out(*p))).fold(f32::MIN, f32::max);
        // (A thing that touches nothing keeps its mark on the bone.)
        let off = if off == f32::MIN { 0.0 } else { off + GAP_M };
        place = Mat4::from_translation(out * off) * place;
        for p in shape {
            relief.raise(p + out * off);
        }
        Some((bone, place_of(joint.inverse() * place)))
    }
}

/// How far a body reaches out on one side, seen from there: a height for
/// each small square of the plane through its bone.
struct Relief {
    from: Vec3,
    out: Vec3,
    cells: Vec<f32>,
}

/// The side (m) of a square, and how many there are along a side.
const CELL_M: f32 = 0.025;
const CELLS: i32 = 120;

impl Relief {
    /// The body and its clothes where the site is: no arms, which move away
    /// from their place at rest, no head and no skirts.
    fn of(body: &AnimatedModel, site: Site, from: Vec3, out: Vec3, size: f32) -> Relief {
        let mut relief = Relief { from, out, cells: vec![f32::MIN; (CELLS * CELLS) as usize] };
        let [aside, below, above] = BACK_M.map(|m| m * size);
        for p in body.meshes.iter().flat_map(|m| m.positions.iter()) {
            let d = *p - from;
            let near = match site {
                Site::Back => d.x.abs() < aside && d.y < above && d.y > -below,
                Site::Hip => d.y.abs() < HIP_M * size && d.dot(out) < HIP_MOST_M * size,
            };
            if near && d.dot(out) > 0.0 {
                relief.raise(*p);
            }
        }
        relief
    }

    fn out(&self, p: Vec3) -> f32 {
        (p - self.from).dot(self.out)
    }

    fn cell(&self, p: Vec3) -> [i32; 2] {
        let d = p - self.from;
        // (One of the two is what looks out, and the same for every point.)
        let across = if self.out.x == 0.0 { d.x } else { d.z };
        [across, d.y].map(|v| (v / CELL_M).floor() as i32 + CELLS / 2)
    }

    fn index([x, y]: [i32; 2]) -> Option<usize> {
        ((0..CELLS).contains(&x) && (0..CELLS).contains(&y)).then_some((y * CELLS + x) as usize)
    }

    fn raise(&mut self, p: Vec3) {
        let out = self.out(p);
        if let Some(i) = Self::index(self.cell(p)) {
            self.cells[i] = self.cells[i].max(out);
        }
    }

    /// How far out something is under `p` or right beside it.
    fn at(&self, p: Vec3) -> Option<f32> {
        let [x, y] = self.cell(p);
        let round = (-1..=1).flat_map(|i| (-1..=1).map(move |j| [x + i, y + j]));
        let most = round.filter_map(Self::index).map(|i| self.cells[i]).fold(f32::MIN, f32::max);
        (most > f32::MIN).then_some(most)
    }
}

/// Points all over a model's surface, no further apart than a [`Relief`]
/// can tell (a shaft has corners only at its ends).
pub(super) fn shape_of(parts: &[Mesh]) -> Vec<Vec3> {
    let mut seen = std::collections::BTreeSet::new();
    let mut shape = vec![];
    let step = CELL_M * 0.8;
    for part in parts {
        let mesh = part.build();
        for t in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(mesh.positions[i as usize]));
            let n = ((a.distance(b).max(b.distance(c)).max(c.distance(a)) / step).ceil() as i32).max(1);
            for i in 0..=n {
                for j in 0..=n - i {
                    let p = a + (b - a) * (i as f32 / n as f32) + (c - a) * (j as f32 / n as f32);
                    if seen.insert((p / (step * 0.5)).round().to_array().map(|v| v as i32)) {
                        shape.push(p);
                    }
                }
            }
        }
    }
    shape
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items_look::ItemLooks;
    use solvane_rules::items::Slot;

    fn looks() -> ItemLooks {
        ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap()
    }

    #[test]
    fn every_kind_of_weapon_and_shield_says_where_it_is_stowed() {
        let looks = looks();
        for b in &solvane_rules::test_rules().items.bases {
            let held = matches!(b.slot, Slot::MainHand | Slot::OffHand | Slot::TwoHand | Slot::Ranged);
            if held {
                assert!(looks.held.stowed.contains_key(&b.kind), "{}: no place for a {}", b.id, b.kind);
            }
        }
        for stow in looks.held.stowed.values().flatten() {
            assert!(Vec2::from(stow.points).length() > 0.1);
        }
    }

    #[test]
    fn hands_let_go_on_a_wall_and_in_quiet_water() {
        let (water, wall) = (Afloat { swimming: true, under: true }, OnWall { climbing: true, ..OnWall::default() });
        assert!(hands_busy(water, OnWall::default(), false));
        assert!(!hands_busy(water, OnWall::default(), true));
        assert!(hands_busy(Afloat::default(), wall, true));
        assert!(!hands_busy(Afloat::default(), OnWall::default(), false));
    }

    /// Whatever a people's body and armour, a stowed thing neither sinks into
    /// it nor hangs in the air behind it.
    #[test]
    #[ignore = "slow: loads every people's bases and dresses them"]
    fn what_is_stowed_lies_on_every_body() {
        let game = solvane_base::repo::game();
        let looks = looks();
        let rules = solvane_rules::test_rules();
        let mut bad = vec![];
        for (name, base) in crate::character::Base::all(game).unwrap() {
            let bare = std::sync::Arc::new(base.crowd_model().unwrap());
            for weight in ["cloth", "plate"] {
                let mut closet = crate::outfit::Wardrobe::crowd(&base.garments(), bare.clone());
                let body = closet.dress(&crate::outfit::kit(&looks, weight, 3).unwrap()).unwrap();
                for b in &rules.items.bases {
                    let Some(Some(stow)) = looks.held.stowed.get(&b.kind) else { continue };
                    let thing = super::super::read_model(game, &looks.held_model(&b.id, 3).unwrap()).unwrap();
                    let (bone, place) = Rack::of(&body).put(&thing, stow, b.slot != Slot::OffHand).unwrap();
                    let at = rest(&body, bone).unwrap() * place.to_matrix();
                    let out = if stow.on == Site::Back { Vec3::NEG_Z } else { Vec3::X * at.w_axis.x.signum() };
                    let joint = rest(&body, bone).unwrap().w_axis.truncate();
                    let relief = Relief::of(&body, stow.on, joint, out, build_of(&body).unwrap());
                    let shape = thing.shape.iter().map(|p| at.transform_point3(*p));
                    let gaps = shape.filter_map(|p| Some(relief.out(p) - relief.at(p)?));
                    let deepest = gaps.fold(f32::MAX, f32::min);
                    println!("{name:14} {weight:6} {:16} {:4.1} cm off", b.id, deepest * 100.0);
                    if !(0.0..0.02).contains(&deepest) {
                        bad.push(format!("{name} in {weight}: {} is {:.1} cm off", b.id, deepest * 100.0));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
