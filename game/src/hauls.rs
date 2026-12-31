//! What a crew carries on its back (`crew.rs`, `hauls`): the load is on the first of a pair
//! from the place where it is taken up to the place where it is put down. In a fight, and in
//! death, it lies on the ground beside whoever let go of it. All of it follows from where they
//! are, so a guest sees the same without a message.

use crate::encounters::crew::Haul;
use crate::held::{place_of, rest, Shelf};
use crate::host::{Host, Mob};
use engine::mesh::PreparedMesh;
use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::UnitId;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// This near a point of the round (m) it is reached.
const THERE_M: f32 = 2.2;
/// How many loads that were let go lie about before the oldest is cleared away.
const LEFT: usize = 6;
/// The bone that carries, how high up the body and how far behind it (shares of its height).
const BONE: &str = "chest";
const UP: f32 = 0.62;
const BEHIND: f32 = 0.2;

/// How far somebody is on the round.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leg {
    /// On the way to a load.
    Out,
    Laden,
    /// On the way home without one.
    Back,
}

impl Leg {
    fn next(self, haul: &Haul, feet: [f32; 3], fights: bool) -> Leg {
        let near = |at: [f32; 3]| flat::dist(at, feet) < THERE_M;
        match self {
            Leg::Out if near(haul.from) && !fights => Leg::Laden,
            Leg::Laden if near(haul.to) || fights => Leg::Back,
            Leg::Back if near(haul.home) => Leg::Out,
            same => same,
        }
    }
}

/// The body of somebody who may carry.
pub struct Carrier<'a> {
    pub entity: EntityId,
    pub model: &'a AnimatedModel,
    pub feet: Vec3,
    pub yaw_deg: f32,
    /// How tall it stands in the world, and how much larger than it was made.
    pub height_m: f32,
    pub scale: f32,
}

struct Load {
    leg: Leg,
    /// On which body it hangs, and what hangs there.
    on: Option<(EntityId, Vec<EntityId>)>,
}

/// The loads in the world.
pub struct HaulsShown {
    root: PathBuf,
    shelf: Shelf<String, Vec<PreparedMesh>>,
    loads: BTreeMap<UnitId, Load>,
    left: Vec<Vec<EntityId>>,
}

impl HaulsShown {
    pub fn new(root: &Path) -> Self {
        HaulsShown { root: root.to_path_buf(), shelf: Shelf::default(), loads: BTreeMap::new(), left: vec![] }
    }

    /// Once a frame, after the mobs have moved. `body` gives the body of a unit that has one.
    pub fn update<'a>(&mut self, world: &mut World, host: &Host, body: impl Fn(UnitId) -> Option<Carrier<'a>>) -> EngineResult<()> {
<<<<<<< HEAD
        let mut firsts = BTreeMap::new();
        for m in host.mobs() {
            if let Some(haul) = host.camps()[m.camp].carried() {
                firsts.entry(m.camp).or_insert((m, haul));
            }
        }
        for (m, haul) in firsts.into_values() {
=======
        for (m, haul) in firsts(host) {
>>>>>>> origin/main
            let unit = host.fight().unit(m.unit);
            let fights = unit.engaged() || m.dead_since.is_some();
            let load = self.loads.entry(m.unit).or_insert(Load { leg: Leg::Out, on: None });
            let was = load.leg;
            load.leg = was.next(haul, m.feet, fights);
            let now = body(m.unit);
            let same = load.on.as_ref().is_none_or(|(on, _)| now.as_ref().is_some_and(|b| b.entity == *on));
            if load.leg != Leg::Laden || !same {
                for part in load.on.take().into_iter().flat_map(|(_, parts)| parts) {
                    world.despawn(part);
                }
            }
            let Some(b) = now else { continue };
            let lets_go = was == Leg::Laden && load.leg == Leg::Back && fights;
            if !(lets_go || load.leg == Leg::Laden && load.on.is_none()) {
                continue;
            }
            let (root, file) = (self.root.clone(), haul.load.clone());
            if !self.shelf.settled(&haul.load, move || read(&root, &file))? {
                continue;
            }
            let Some(meshes) = self.shelf.get(&haul.load) else { continue };
            let parts: Vec<EntityId> = meshes.iter().map(|p| world.spawn_prepared(p.clone())).collect();
            if lets_go {
                let at = b.feet + Quat::from_rotation_y(b.yaw_deg.to_radians()) * Vec3::new(0.75, 0.0, -0.35);
                let place = Place::new(at.x, at.y, at.z).with_yaw_deg(b.yaw_deg + 24.0);
                for part in &parts {
                    world.set_place(*part, place)?;
                    world.set_passable(*part, true)?;
                }
                self.left.push(parts);
                if self.left.len() > LEFT {
                    self.left.remove(0).into_iter().for_each(|e| world.despawn(e));
                }
            } else {
                let local = on_back(b.model, b.height_m, b.scale)
                    .ok_or_else(|| EngineError::InvalidValue(format!("{} hauls, but its body has no {BONE}", m.creature)))?;
                for part in &parts {
                    world.attach_to_bone(*part, b.entity, BONE, local)?;
                }
                load.on = Some((b.entity, parts));
            }
        }
        Ok(())
    }
}

/// The first of every pair that hauls, with what it hauls. Wild animals have no camp.
fn firsts(host: &Host) -> impl Iterator<Item = (&Mob, &Haul)> {
    let mut firsts = BTreeMap::new();
    for m in host.mobs() {
        let camp = host.camps().get(m.camp);
        if let Some(haul) = camp.and_then(|c| c.crew.as_ref()?.haul.as_ref()) {
            firsts.entry(m.camp).or_insert((m, haul));
        }
    }
    firsts.into_values()
}

/// Where a load hangs, in the bone's space: at its own size, whatever the size of the body.
fn on_back(model: &AnimatedModel, height_m: f32, scale: f32) -> Option<Place> {
    let at = Vec3::new(0.0, UP * height_m, -BEHIND * height_m) / scale;
    let lean = Quat::from_rotation_x(-0.5);
    let stands = Mat4::from_scale_rotation_translation(Vec3::splat(1.0 / scale), lean, at);
    Some(place_of(rest(model, BONE)?.inverse() * stands))
}

fn read(root: &Path, file: &str) -> Result<Vec<PreparedMesh>, String> {
    let scene = crate::material_assets::scene(&root.join(file), root).map_err(|e| e.to_string())?;
    Ok(scene.parts.into_iter().map(|p| p.prepare()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wild_animal_hauls_nothing_and_stops_nothing() {
        let mut h = Host::new(solvane_rules::test_rules(), crate::host::OpenGround, "Downs", vec![]);
        h.spawn_wild("wild_rabbit", 3, [0.; 3], 0., crate::host::WildWay::Flee).unwrap();
        assert_eq!(firsts(&h).count(), 0);
    }

    #[test]
    fn a_load_is_carried_one_way_and_dropped_in_a_fight() {
        let haul = Haul { load: "x".into(), home: [0.; 3], from: [10., 0., 0.], to: [30., 0., 0.] };
        let mut leg = Leg::Out;
        let mut walk = |x: f32, fights| {
            leg = leg.next(&haul, [x, 0., 0.], fights);
            leg
        };
        assert_eq!([walk(5., false), walk(10., false), walk(20., false)], [Leg::Out, Leg::Laden, Leg::Laden]);
        // Put down at the end; past the heap again on the way back it takes nothing.
        assert_eq!([walk(29., false), walk(10., false), walk(1., false)], [Leg::Back, Leg::Back, Leg::Out]);
        assert_eq!([walk(10., false), walk(15., true), walk(15., false)], [Leg::Laden, Leg::Back, Leg::Back]);
    }
}
