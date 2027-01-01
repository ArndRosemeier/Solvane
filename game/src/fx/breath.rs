//! A cast from a mouth tracks the posed bone until the last puff. The
//! front of the plume reaches the victim on the same clock as the hit.
use super::*;
use crate::{encounters::CreatureLooks, fx_bodies::VolumeLook};
use std::sync::Arc;
pub(super) const FLIGHT: f32 = 0.25;
const END: f32 = 0.91;

#[derive(Clone)]
pub(super) struct Outlet {
    bone: Arc<str>,
    at: Vec3,
    scale: f32,
}
impl Bodies {
    pub fn creature(&mut self, looks: &CreatureLooks, model: &str, unit: UnitId, body: Body) {
        self.units.insert(unit, body);
        if let Some(mouth) = looks.detail(model).and_then(|d| d.mouth.as_ref()) {
            self.mouths.insert(
                unit,
                Outlet {
                    bone: Arc::from(mouth.bone.as_str()),
                    at: Vec3::from_array(mouth.at),
                    scale: looks.models[model].scale,
                },
            );
        } else {
            self.mouths.remove(&unit);
        }
    }
    pub(super) fn breath<'a>(
        &'a self,
        table: &'a FxTable,
        fight: &Fight,
        user: UnitId,
        a: &Ability,
    ) -> Option<(&'a Outlet, &'a [VolumeLook])> {
        let outlet = self.mouths.get(&user)?;
        if !a.spell || a.cast <= 0. {
            return None;
        }
        let Delivery::Damage(kind, _) = delivery(fight, user, a) else {
            return None;
        };
        Some((outlet, table.breath.get(&kind)?))
    }
}
#[derive(Default)]
// Mutate only via Streams::begin, tick, interrupt, stop and clear.
pub(super) struct Streams(BTreeMap<UnitId, Jet>);
struct Jet {
    id: String,
    outlet: Outlet,
    layers: Vec<VolumeLook>,
    live: Vec<FxVolumeId>,
    from: Body,
    to: Body,
    start: f32,
    charge: f32,
}
impl Streams {
    pub(super) fn begin(
        &mut self,
        world: &mut World,
        user: UnitId,
        id: &str,
        outlet: &Outlet,
        layers: &[VolumeLook],
        from: Body,
        to: Body,
        now: f32,
        charge: f32,
    ) {
        self.stop(world, user);
        self.0.insert(
            user,
            Jet {
                id: id.to_owned(),
                outlet: outlet.clone(),
                layers: layers.to_vec(),
                live: vec![],
                from,
                to,
                start: now,
                charge,
            },
        );
    }
    pub(super) fn interrupt(&mut self, world: &mut World, user: UnitId, id: &str) {
        if self
            .0
            .get(&user)
            .is_some_and(|j| j.charge > 0. && j.id == id)
        {
            self.stop(world, user);
        }
    }
    pub(super) fn stop(&mut self, world: &mut World, user: UnitId) {
        if let Some(j) = self.0.remove(&user) {
            j.retire(world);
        }
    }
    pub(super) fn clear(&mut self, world: &mut World) {
        for j in self.0.values() {
            j.retire(world);
        }
        self.0.clear();
    }
    pub(super) fn tick(&mut self, world: &mut World, now: f32) -> EngineResult<()> {
        let mut done = vec![];
        for (&u, j) in &mut self.0 {
            if !j.draw(world, now)? {
                done.push(u);
            }
        }
        for u in done {
            self.stop(world, u);
        }
        Ok(())
    }
}
fn extent(t: f32, charge: f32) -> Option<(f32, f32)> {
    if charge > 0. {
        return (t < charge + 0.2).then_some((0., (t / charge).clamp(0., 1.)));
    }
    (t < END).then_some(((t / FLIGHT).clamp(0., 1.), ((END - t) / 0.28).clamp(0., 1.)))
}
impl Jet {
    fn retire(&self, world: &mut World) {
        for id in &self.live {
            world.fx_volumes_mut().remove(*id);
        }
    }
    fn draw(&mut self, world: &mut World, now: f32) -> EngineResult<bool> {
        let Some((reach, fade)) = extent(now - self.start, self.charge) else {
            return Ok(false);
        };
        let (Ok(bone), Ok(target)) = (
            world.bone_transform(self.from.entity, &self.outlet.bone),
            world.world_transform(self.to.entity),
        ) else {
            return Ok(false);
        };
        let mouth = bone.transform_point3(self.outlet.at);
        let hit = target.w_axis.truncate() + Vec3::Y * self.to.height_m * 0.56;
        let delta = hit - mouth;
        let axis = delta.normalize_or(Vec3::Z);
        let length = delta.length() * reach;
        let size = self.outlet.scale.sqrt() * (0.21 + 0.79 * reach);
        for (i, l) in self.layers.iter().enumerate() {
            let mut v = l.volume(size, fade);
            v.axis = axis;
            v.half_length = length * 0.5;
            v.center = mouth + axis * v.half_length;
            v.flow = axis * 8.0;
            v.seed = 71 + i as u32 * 37;
            if let Some(&id) = self.live.get(i) {
                if let Some(body) = world.fx_volumes_mut().get_mut(id) {
                    *body = v;
                }
            } else {
                self.live.push(world.fx_volumes_mut().spawn(v)?);
            }
        }
        Ok(true)
    }
}
#[test]
fn mouth_cast_uses_the_staged_hit_clock_and_retires() {
    let table = FxTable::load(&solvane_base::repo::data().join("fx.json")).unwrap();
    for kind in [DamageType::Cold, DamageType::Fire] {
        assert!(!table.breath[&kind].is_empty());
    }
    assert_eq!(extent(1., 2.), Some((0., 0.5)));
    assert_eq!(extent(FLIGHT, 0.), Some((1., 1.)));
    assert_eq!(extent(END, 0.), None);
    for code in [
        include_str!("../play_loop.rs"),
        include_str!("../pet_bodies.rs"),
    ] {
        assert!(code.contains("bodies.creature("));
        assert!(!code.contains(".mouths.insert("));
    }
}
