//! Weapons and shields in the hands, from what the player wears.
//!
//! Each held item base has an AssetGenerator model (`data/looks/items.json`)
//! with grip marks as empty glTF nodes (`grip`, `grip2`, `strap`, ...: +Y up
//! the handle toward the business end, +Z the leading edge, `extras.thickness`
//! the handle's diameter). The weapon goes on the hand bone placed by Actors'
//! grip maths (`actors_core::grip`, the same as `Holds` in Actors' viewer):
//! the mark lies along the closed fist of the rest pose, the style's wrist tilt
//! leans it toward the knuckles, a shield turns on its handle so the strap
//! lies along the forearm and the board against the back of the arm.
//! While the hands swim or climb it hangs on the back or the hip ([`stow`]).
//!
//! The fingers keep the clip's fist and the second hand of a two-hander is not
//! brought to its grip yet: both need per-bone pose edits after the animation,
//! which Engine does not offer (open work, see systems/ITEMS.md).

mod glimmer;
pub mod stow;

use crate::clipbake::under_hand_m;
use crate::clips::{Hold, StyleHolds};
use crate::host::{Avatar, Host};
use crate::items_look::ItemLooks;
use actors_core::grip::{
    fit_strap, hand_grip_frame, reverse_frame, weapon_in_hand, GripMark, HandJoints,
};
use engine::glam::EulerRot;
use engine::prelude::*;
use solvane_rules::inventory::{paperdoll_index, ItemId, MAIN_HAND, OFF_HAND};
use solvane_rules::items::{BaseDef, Slot};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

/// A held model's marks by name (weapon space): its file's, and `foot`, the
/// lower end of its handle's line ([`read_model`]).
pub type Marks = BTreeMap<String, GripMark>;

/// A held item's model: its parts and its marks (weapon space).
pub struct HeldModel {
    pub parts: Vec<Mesh>,
    /// Which parts are metal: only those take an enchantment's sheen.
    pub(crate) metal: Vec<bool>,
    pub marks: Marks,
    /// Points all over it (weapon space), for laying it on a body ([`stow`]).
    pub(crate) shape: Vec<Vec3>,
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

/// The empty nodes of a .glb with their place (top-level nodes only: the kit writes them so).
pub fn read_marks(path: &Path) -> EngineResult<Marks> {
    let bytes = std::fs::read(path)?;
    if bytes.len() < 20 || &bytes[0..4] != b"glTF" {
        return Err(bad(format!("{} is not a .glb", path.display())));
    }
    let len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
    let json: serde_json::Value =
        serde_json::from_slice(&bytes[20..20 + len.min(bytes.len() - 20)]).map_err(bad)?;
    let mut out = BTreeMap::new();
    for n in json["nodes"].as_array().into_iter().flatten() {
        if n.get("mesh").is_some() {
            continue;
        }
        let Some(name) = n["name"].as_str() else {
            continue;
        };
        let f = |v: &serde_json::Value, i: usize, d: f64| {
            v.get(i).and_then(|x| x.as_f64()).unwrap_or(d)
        };
        let t = &n["translation"];
        let r = &n["rotation"];
        let q = Quat::from_xyzw(
            f(r, 0, 0.0) as f32,
            f(r, 1, 0.0) as f32,
            f(r, 2, 0.0) as f32,
            f(r, 3, 1.0) as f32,
        );
        let (y, z) = (q * Vec3::Y, q * Vec3::Z);
        out.insert(
            name.to_string(),
            GripMark {
                point: [f(t, 0, 0.0), f(t, 1, 0.0), f(t, 2, 0.0)],
                axis: [y.x as f64, y.y as f64, y.z as f64],
                edge: [z.x as f64, z.y as f64, z.z as f64],
                thickness: n["extras"]["thickness"].as_f64().unwrap_or(0.03),
            },
        );
    }
    Ok(out)
}

fn v3(v: Vec3) -> [f64; 3] {
    [v.x as f64, v.y as f64, v.z as f64]
}
fn g3(v: [f64; 3]) -> Vec3 {
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

/// A bone's rest-pose matrix in model space.
pub(crate) fn rest(model: &AnimatedModel, bone: &str) -> Option<Mat4> {
    let i = model.skeleton.joint_index(bone)?;
    Some(model.skeleton.inverse_bind.get(i)?.inverse())
}

/// Where on the weapon the hand takes hold: at its `grip`, or on a long shaft
/// as far above the foot as `hold` says.
fn held_at(model: &AnimatedModel, marks: &Marks, hold: &Hold) -> Option<GripMark> {
    let (Some(share), Some(foot)) = (hold.foot, marks.get("foot")) else {
        return marks.get("grip").cloned();
    };
    let [x, y, z] = foot.point;
    Some(GripMark { point: [x, y + f64::from(under_hand_m(model, share)?), z], ..foot.clone() })
}

/// Where a held model goes on hand `side` ("r"/"l"), in that hand bone's space.
pub fn hand_local(model: &AnimatedModel, side: &str, marks: &Marks, hold: &Hold) -> Option<Mat4> {
    let grip = held_at(model, marks, hold)?;
    let (mark, strap) = (&grip, marks.get("strap").filter(|_| hold.strap));
    let at = |n: &str| rest(model, &format!("{n}_{side}")).map(|m| m.w_axis.truncate());
    let joints = HandJoints {
        wrist: v3(at("hand")?),
        index: v3(at("index_01")?),
        middle: v3(at("middle_01")?),
        ring: v3(at("ring_01")?),
        pinky: v3(at("pinky_01")?),
        thumb: v3(at("thumb_03")?),
    };
    let plain = hand_grip_frame(&joints, mark.thickness);
    let (mut turn, mut reverse) = (0.0, false);
    if let (Some(strap), Some(elbow)) = (strap, at("lowerarm")) {
        // The board lies against the back of the hand: away from the thumb side of the knuckles.
        let knuckles =
            (g3(joints.index) + g3(joints.middle) + g3(joints.ring) + g3(joints.pinky)) * 0.25;
        let to_thumb = g3(joints.thumb) - knuckles;
        let x = g3(plain.x);
        let back = x * -(x.dot(to_thumb).signum());
        (turn, reverse) = fit_strap(&plain, mark, strap.point, v3(elbow), v3(back));
    }
    let frame = if reverse {
        reverse_frame(&plain)
    } else {
        plain
    };
    let (q, p) = weapon_in_hand(&frame, mark, turn);
    let mut m = Mat4::from_rotation_translation(
        Quat::from_xyzw(q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32).normalize(),
        g3(p),
    );
    if hold.tilt != 0.0 {
        // The style's wrist tilt: the business end leans toward the knuckles, about the palm's normal.
        let o = g3(frame.origin);
        let turn = Mat4::from_translation(o)
            * Mat4::from_axis_angle(g3(frame.x).normalize(), hold.tilt.to_radians())
            * Mat4::from_translation(-o);
        m = turn * m;
    }
    Some(rest(model, &format!("hand_{side}"))?.inverse() * m)
}

/// What a body holds goes unseen with it while a veil hides it (invisibility, hiding: the
/// `aura_veil*` effects), and shows again after.
pub fn go_unseen<'a>(world: &mut World, parts: impl IntoIterator<Item = &'a EntityId>, unseen: bool) -> EngineResult<()> {
    for p in parts {
        if world.is_unseen(*p) != unseen {
            world.set_unseen(*p, unseen)?;
        }
    }
    Ok(())
}

/// A matrix as Engine's [`Place`] (uniform scale, yaw-pitch-roll).
pub fn place_of(m: Mat4) -> Place {
    let (s, q, t) = m.to_scale_rotation_translation();
    let (yaw, pitch, roll) = q.to_euler(EulerRot::YXZ);
    Place::new(t.x, t.y, t.z)
        .with_yaw_deg(yaw.to_degrees())
        .with_pitch_deg(pitch.to_degrees())
        .with_roll_deg(roll.to_degrees())
        .with_scale((s.x + s.y + s.z) / 3.0)
}

/// Attach a worn item to the same hand, in the same grip, on the dais and in play.
pub fn worn_grip(
    model: &AnimatedModel,
    marks: &Marks,
    slot: u8,
    shield: bool,
    holds: &StyleHolds,
) -> Option<(&'static str, Place)> {
    let (side, bone, hold) = if slot == MAIN_HAND {
        ("r", "hand_r", holds.main.unwrap_or_default())
    } else {
        let mut h = holds.off.unwrap_or_default();
        h.strap = shield && marks.contains_key("strap");
        ("l", "hand_l", h)
    };
    let local = hand_local(model, side, marks, &hold)?;
    Some((bone, place_of(local)))
}

/// The bone a worn item hangs on and its place there: where `stow` puts it on
/// the body, else in the hand.
fn mount(
    model: &AnimatedModel,
    rack: &mut stow::Rack,
    thing: &HeldModel,
    slot: u8,
    shield: bool,
    holds: &StyleHolds,
    stow: Option<&stow::Stow>,
) -> Option<(&'static str, Place)> {
    match stow {
        Some(stow) => rack.put(thing, stow, slot != OFF_HAND),
        None => worn_grip(model, &thing.marks, slot, shield, holds),
    }
}

/// Held models read on threads and kept, by a key of the reader's choice.
pub(crate) struct Shelf<K, M> {
    here: BTreeMap<K, Arc<M>>,
    /// Models a thread is reading now (reading one takes 80 to 95 ms: far
    /// too long for the frame the player changes weapons in).
    reading: BTreeMap<K, Receiver<Result<M, String>>>,
    /// Models that could not be read (said once), so nobody reads them again.
    unreadable: BTreeSet<K>,
}

impl<K, M> Default for Shelf<K, M> {
    fn default() -> Self {
        Shelf {
            here: BTreeMap::new(),
            reading: BTreeMap::new(),
            unreadable: BTreeSet::new(),
        }
    }
}

impl<K: Ord + Clone + std::fmt::Debug, M: Send + 'static> Shelf<K, M> {
    /// Is the model of `key` here, or known to be unreadable? If not, a thread
    /// runs `read` (started on the first call) and this says no until it is
    /// done. A verify run reads it at once, so its frames stay the same.
    pub fn settled(
        &mut self,
        key: &K,
        read: impl FnOnce() -> Result<M, String> + Send + 'static,
    ) -> EngineResult<bool> {
        if self.here.contains_key(key) || self.unreadable.contains(key) {
            return Ok(true);
        }
        let got = if engine::env::verify_run() {
            read()
        } else if let Some(rx) = self.reading.get(key) {
            match rx.try_recv() {
                Ok(got) => got,
                Err(TryRecvError::Empty) => return Ok(false),
                Err(TryRecvError::Disconnected) => Err("the thread reading it stopped".into()),
            }
        } else {
            let (tx, rx) = channel();
            engine::parallel::spawn_background(format!("held {key:?}"), move || {
                // (The holder may be gone by now: then nobody wants the model.)
                let _ = tx.send(read());
            })?;
            self.reading.insert(key.clone(), rx);
            return Ok(false);
        };
        self.reading.remove(key);
        match got {
            Ok(m) => {
                self.here.insert(key.clone(), Arc::new(m));
            }
            Err(e) => {
                crate::glog!("solvane: cannot load {key:?}: {e}");
                self.unreadable.insert(key.clone());
            }
        }
        Ok(true)
    }

    /// The model of `key`, once [`Shelf::settled`] (none if it was unreadable).
    pub fn get(&self, key: &K) -> Option<Arc<M>> {
        self.here.get(key).cloned()
    }
}

/// What the player holds now, kept in step with their inventory.
pub struct Held {
    glimmer: glimmer::Glimmer,
    root: PathBuf,
    looks: ItemLooks,
    shelf: Shelf<String, HeldModel>,
    /// (paperdoll index, item id) -> spawned parts. Mutate only via Held::sync.
    shown: Vec<(u8, ItemId, bool, Vec<EntityId>)>,
    /// What is shown hangs on the body, not in the hands ([`stow`]).
    stowed: bool,
}

/// The body that holds things: bare, as its hands are measured, and in what
/// it wears; `stowed` while its hands are busy ([`stow::hands_busy`]).
pub struct Bearer<'a> {
    pub model: &'a AnimatedModel,
    pub clothed: &'a AnimatedModel,
    pub holds: Option<&'a StyleHolds>,
    pub stowed: bool,
}

/// Whether most of a part's surface is metal, by its own map (a blade, not its grip).
fn mostly_metal(part: &Mesh) -> bool {
    let factor = part.surface_material().metallic;
    let Some(orm) = part.material_maps().and_then(|m| m.orm.as_ref()) else {
        return factor > 0.5;
    };
    let texels = orm.rgba.texels();
    let at = |v: f32, side: u32| ((v.rem_euclid(1.0) * side as f32) as usize).min(side as usize - 1);
    let mesh = part.build();
    let sum: f32 = mesh
        .uvs
        .iter()
        .map(|[u, v]| {
            let texel = at(*v, orm.height) * orm.width as usize + at(*u, orm.width);
            f32::from(texels[texel * 4 + 2]) / 255.0
        })
        .sum();
    factor * sum > 0.5 * mesh.uvs.len() as f32
}

/// Reads a held item's model and its marks (file work: not for the main thread).
pub fn read_model(root: &Path, file: &str) -> Result<HeldModel, String> {
    let path = root.join(file);
    let scene = crate::material_assets::scene(&path, root).map_err(|e| e.to_string())?;
    let mut marks = read_marks(&path).map_err(|e| e.to_string())?;
    let shape = stow::shape_of(&scene.parts);
    let foot = shape.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    if let Some(grip) = marks.get("grip2").or(marks.get("grip")) {
        let (axis, edge) = ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        let foot = GripMark { point: [0.0, f64::from(foot), 0.0], axis, edge, thickness: grip.thickness };
        marks.insert("foot".into(), foot);
    }
    Ok(HeldModel {
        metal: scene.parts.iter().map(mostly_metal).collect(),
        parts: scene.parts,
        marks,
        shape,
    })
}

/// Follow the sheet's choice of active gear, even with both sets equipped.
/// Keep the real slot for identity. The ranged style uses the off (left) hand.
pub(crate) fn displayed_items(
    ranged: bool,
    worn: impl Fn(u8) -> Option<ItemId> + Clone,
) -> impl Iterator<Item = (u8, ItemId)> + Clone {
    let slots = if ranged {
        [Some(paperdoll_index(Slot::Ranged)), None]
    } else {
        [Some(MAIN_HAND), Some(OFF_HAND)]
    };
    slots
        .into_iter()
        .flatten()
        .filter_map(move |slot| worn(slot).map(|id| (slot, id)))
}

/// Whether `player` has a bow in hand: a bow class at close quarters holds
/// its blades (the Ranger).
fn bow_in_hand(host: &Host, player: &Avatar) -> bool {
    host.fight().unit(player.unit).sheet().ranged_weapon && !host.fight().fights_close(player.unit)
}

/// The base (`items.json`) of the weapon `player` has in the main hand, or of its bow.
pub fn base_in_hand<'a>(host: &'a Host, player: &Avatar) -> Option<&'a BaseDef> {
    let inv = &player.inventory;
    let (slot, _) = displayed_items(bow_in_hand(host, player), |i| inv.worn_at(i).map(|s| s.id)).next()?;
    let item = inv.worn_at(slot)?.thing.gear()?;
    host.rules().base(&item.base).ok()
}

impl Held {
    /// `root` is the game folder (`game/`), where `items.json`'s paths start.
    pub fn new(root: &Path, looks: ItemLooks) -> Self {
        Held {
            glimmer: Default::default(),
            root: root.to_path_buf(),
            looks,
            shelf: Shelf::default(),
            shown: vec![],
            stowed: false,
        }
    }

    /// Only the local player's hand is a proximity sensor.
    pub fn local(mut self) -> Self {
        self.glimmer.local = true;
        self
    }

    /// Takes everything out of the hands (the body goes away).
    pub fn clear(self, world: &mut World) {
        for (_, _, _, parts) in self.shown {
            for p in parts {
                world.despawn(p);
            }
        }
    }

    /// How many items are in hand now.
    pub fn count(&self) -> usize {
        self.shown.len()
    }

    /// Puts what the player wears in the hands of `body` (built from `bearer.model`), and takes away what
    /// it no longer wears; or on its back and hips while `bearer.stowed`. Cheap when nothing
    /// changed. While a veil (invisibility, hiding: the
    /// `aura_veil*` effects) hides the body, what it holds goes unseen with it.
    pub fn sync(
        &mut self,
        world: &mut World,
        body: EntityId,
        bearer: Bearer,
        host: &Host,
        player: &Avatar,
    ) -> EngineResult<()> {
        self.sync_parts(world, body, bearer, host, player)?;
        self.glimmer
            .animate(world, host, player, &self.looks.enchantments)?;
        // A body in a creature's form (forms.rs) is unseen, and so is what it holds.
        let veiled =
            player.ride.in_saddle() || world.body_fx().veils(body) || world.is_unseen(body);
        go_unseen(world, self.shown.iter().flat_map(|(_, _, _, parts)| parts), veiled)
    }

    fn sync_parts(
        &mut self,
        world: &mut World,
        body: EntityId,
        bearer: Bearer,
        host: &Host,
        player: &Avatar,
    ) -> EngineResult<()> {
        let rules = host.rules();
        let inv = &player.inventory;
        let want = displayed_items(bow_in_hand(host, player), |i| inv.worn_at(i).map(|s| s.id)).map(|(i, id)| {
            (
                i,
                id,
                inv.worn_at(i)
                    .is_some_and(|s| s.durability > rules.items.durability.broken_at),
            )
        });
        let same = want.clone().eq(self
            .shown
            .iter()
            .map(|(i, id, active, _)| (*i, *id, *active)));
        if same && self.stowed == bearer.stowed {
            return Ok(());
        }
        // The models first: until all are read, the hands keep what they hold.
        let mut all_here = true;
        for (i, _, _) in want.clone() {
            let Some(item) = inv.worn_at(i).and_then(|s| s.thing.gear()) else {
                continue;
            };
            let tier = rules.tier_for(item.ilvl).tier;
            if let Some(file) = self.looks.held_model(&item.base, tier) {
                let (root, name) = (self.root.clone(), file.clone());
                all_here &= self.shelf.settled(&file, move || read_model(&root, &name))?;
            }
        }
        if !all_here {
            return Ok(());
        }
        self.stowed = bearer.stowed;
        let none = StyleHolds::default();
        let holds = bearer.holds.unwrap_or(&none);
        let mut rack = stow::Rack::of(bearer.clothed);
        if same {
            // The same things, only from the hands to the body or back.
            for (i, _, _, parts) in &self.shown {
                let Some(item) = inv.worn_at(*i).and_then(|s| s.thing.gear()) else { continue };
                let file = self.looks.held_model(&item.base, rules.tier_for(item.ilvl).tier);
                let Some(m) = file.and_then(|f| self.shelf.get(&f)) else { continue };
                let stow = bearer.stowed.then(|| self.looks.stow(rules, &item.base)).flatten();
                if let Some((bone, local)) = mount(bearer.model, &mut rack, &m, *i, item.block > 0.0, holds, stow) {
                    for p in parts {
                        world.attach_to_bone(*p, body, bone, local)?;
                    }
                }
            }
            return Ok(());
        }
        for (_, _, _, parts) in self.shown.drain(..) {
            for p in parts {
                world.despawn(p);
            }
        }
        self.glimmer.seeking = false;
        for (i, id, active) in want {
            let Some(item) = inv.worn_at(i).and_then(|s| s.thing.gear()) else {
                continue;
            };
            let tier = rules.tier_for(item.ilvl).tier;
            let Some(file) = self.looks.held_model(&item.base, tier) else {
                continue;
            };
            // (Read above; an unreadable model was said there.)
            let Some(m) = self.shelf.get(&file) else {
                continue;
            };
            let stow = bearer.stowed.then(|| self.looks.stow(rules, &item.base)).flatten();
            let Some((bone, local)) = mount(bearer.model, &mut rack, &m, i, item.block > 0.0, holds, stow) else {
                crate::glog!("solvane: cannot fit the grip of {file} to the character's hand");
                continue;
            };
            let mut parts = vec![];
            for (mesh, metal) in m.parts.iter().zip(&m.metal) {
                let mut part = mesh.clone();
                part.set_sheds_snow(true);
                if active && *metal {
                    self.glimmer
                        .finish(rules, &self.looks.enchantments, item, &mut part);
                }
                let e = world.spawn(part);
                world.attach_to_bone(e, body, bone, local)?;
                parts.push(e);
            }
            self.shown.push((i, id, active, parts));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_selection_follows_the_sheet_for_ranged_and_mixed_kits() {
        let ranged = paperdoll_index(Slot::Ranged);
        let starter = |i: u8| (i == ranged).then_some(ItemId(11));
        assert!(displayed_items(true, starter).eq([(ranged, ItemId(11))]));
        let all = |i: u8| Some(ItemId(i.into()));
        assert!(displayed_items(true, all).eq([(ranged, ItemId(ranged.into()))]));
        assert!(displayed_items(false, all).eq([
            (MAIN_HAND, ItemId(MAIN_HAND.into())),
            (OFF_HAND, ItemId(OFF_HAND.into())),
        ]));
        let main = |i: u8| (i == MAIN_HAND).then_some(ItemId(3));
        assert!(displayed_items(false, main).eq([(MAIN_HAND, ItemId(3))]));
        assert_eq!(displayed_items(false, |_| None).count(), 0);
        // Both views must delegate to Held without choosing equipment themselves.
        for view in [
            concat!(include_str!("main.rs"), include_str!("play_loop.rs")),
            include_str!("remote.rs"),
        ] {
            assert!(view.contains("Held::new("));
            assert!(!view.contains("paperdoll_index(Slot::Ranged)"));
        }
    }

    /// How deep (m) a shaft of `model`'s length in the right hand goes into
    /// a body of plain capsules, over `clip`: at worst and on average.
    fn depth_in_body(body: &AnimatedModel, clip: &str, local: Mat4, ends: [f32; 2]) -> (f32, f32) {
        let j = |n: &str| body.skeleton.joint_index(n).unwrap_or_else(|| panic!("no {n}"));
        let capsules = [
            ("pelvis", "spine_05", 0.14f32),
            ("spine_05", "head", 0.09),
            ("thigh_l", "calf_l", 0.085),
            ("thigh_r", "calf_r", 0.085),
            ("calf_l", "foot_l", 0.055),
            ("calf_r", "foot_r", 0.055),
        ]
        .map(|(a, b, r)| (j(a), j(b), r));
        let hand = j("hand_r");
        let i = body.clips.iter().position(|c| c.name == clip).unwrap_or_else(|| panic!("no clip {clip}"));
        const STEPS: usize = 24;
        let (mut worst, mut sum) = (0f32, 0f32);
        for step in 0..STEPS {
            let time = body.clips[i].duration * (step as f32 + 0.5) / STEPS as f32;
            let skin = engine::anim::sample_joint_matrices(body, i, time);
            let at: Vec<Mat4> = skin.iter().zip(&body.skeleton.inverse_bind).map(|(m, b)| *m * b.inverse()).collect();
            let shaft = at[hand] * local;
            let mut deep = 0f32;
            for k in 0..=48 {
                let q = shaft.transform_point3(Vec3::Y * (ends[0] + (ends[1] - ends[0]) * k as f32 / 48.0));
                for (a, b, r) in capsules {
                    let (a, b) = (at[a].w_axis.truncate(), at[b].w_axis.truncate());
                    let t = ((q - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                    deep = deep.max(r - q.distance(a + (b - a) * t));
                }
            }
            worst = worst.max(deep);
            sum += deep;
        }
        (worst, sum / STEPS as f32)
    }

    /// Halberds, spears, scythes and staves stand clear of the body while
    /// their bearer stands, walks, runs, jumps and swims, and at most brush it in a swing.
    #[test]
    #[ignore = "slow: loads a people's base and bakes its clips"]
    fn no_long_shaft_goes_through_the_body() {
        let game = solvane_base::repo::game();
        let looks = ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap();
        let book = crate::clips::ClipBook::load(solvane_base::repo::data().join("looks/clips.json")).unwrap();
        let rules = solvane_rules::test_rules();
        let base = crate::character::Base::find(game, "human", solvane_rules::save::Body::M).unwrap();
        let mut body = base.crowd_model().unwrap();
        let calm = ["calm.idle", "combat.idle", "calm.walk", "walk.forward", "walk.back", "run.travel", "run.forward", "run.back", "walk.left", "walk.right", "run.left", "run.right", "combat.tread", "combat.swim", "combat.dive", "jump", "jump.run"];
        let blows = ["attack", "strike", "heavy", "sweep"];
        // (A player's body plays every swing, and the first clip of the rest.)
        let clips = |way: &[String], slot: &str| {
            let all = book.slot_in(way, slot).unwrap().all();
            all[..if slot == "attack" { all.len() } else { 1 }].to_vec()
        };
        let names: BTreeSet<String> = (book.in_hand.values())
            .flat_map(|w| calm.iter().chain(&blows).flat_map(|s| clips(w, s)).collect::<Vec<_>>())
            .collect();
        crate::humanoids::bake(&mut body, &solvane_base::repo::assets(), &book, names).unwrap();
        let mut bad = vec![];
        for base in rules.items.bases.iter().filter(|b| book.in_hand.contains_key(book.kind_of(b))) {
            let way = &book.in_hand[book.kind_of(base)];
            let m = read_model(game, &looks.held_model(&base.id, 3).unwrap()).unwrap();
            let ys = m.parts.iter().flat_map(|p| p.build().positions.iter().map(|p| p[1]).collect::<Vec<_>>());
            let ends = ys.fold([0f32, 0f32], |e, y| [e[0].min(y), e[1].max(y)]);
            let hold = book.holds_in(way).unwrap().main.unwrap();
            let local = hand_local(&body, "r", &m.marks, &hold).unwrap();
            // (What is swung with both hands may touch; it only has to be carried clear.)
            let carried = ["calm.idle", "calm.walk", "run.travel", "combat.tread", "combat.swim", "combat.dive", "jump", "jump.run"];
            let checks = match hold.foot {
                Some(_) => vec![(&calm[..], 0.035, 0.01), (&blows[..], 0.13, 0.02)],
                None => vec![(&carried[..], 0.035, 0.01)],
            };
            for (slots, most, usual) in checks {
                for (slot, clip) in slots.iter().flat_map(|s| clips(way, s).into_iter().map(move |c| (*s, c))) {
                    let (worst, mean) = depth_in_body(&body, &clip, local, ends);
                    println!("{:12} {slot:12} {clip:24} worst {:4.1} cm, mean {:4.1} cm", base.id, worst * 100.0, mean * 100.0);
                    if worst > most || mean > usual {
                        bad.push(format!("{} in `{clip}`: {worst:.3} m, {mean:.3} m on average", base.id));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
