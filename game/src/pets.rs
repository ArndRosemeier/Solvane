//! Summoned bodies. The host owns the pet relationship and its feet.
//! The client only draws the current living pet, including on a guest.
use super::*;

#[derive(Default)]
pub(super) struct Pets(BTreeMap<UnitId, PetBody>);

struct PetBody {
    entity: EntityId,
    model: String,
    feet: Vec3,
    yaw: f32,
}

impl Pets {
    pub fn shown(&self, id: UnitId) -> bool {
        self.0.contains_key(&id)
    }

    pub fn draw(
        &mut self,
        world: &mut World,
        host: &Host,
        models: &CreatureModels,
        land: &Continent,
        dt: f32,
        me: UnitId,
    ) -> EngineResult<Option<String>> {
        let fight = host.fight();
        self.0.retain(|id, body| {
            let present = host
                .players()
                .any(|(_, p)| fight.pet_of(p.unit) == Some(*id));
            if !present {
                world.despawn(body.entity);
            }
            present
        });
        let mut arrival = None;
        for (_, owner) in host.players() {
            let Some(id) = fight.pet_of(owner.unit) else {
                continue;
            };
            let pet = fight.unit(id);
            let Some(kind) = pet.pet_kind() else { continue };
            let model = &models.looks.models_of(kind).map_err(bad)?[0];
            let cm = &models.models[model];
            let [x, y, z] = pet.pos();
            let at = Vec3::new(
                x,
                solvane_game::dungeon::body_y(land, x, z, y, cm.height_m),
                z,
            );
            let place = |feet: Vec3, yaw| {
                Place::new(feet.x, feet.y, feet.z)
                    .with_yaw_deg(yaw)
                    .with_scale(cm.scale)
            };
            let entry = self.0.entry(id);
            let b = match entry {
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::btree_map::Entry::Vacant(e) => {
                    let entity =
                        world.spawn_animated_shared(cm.model.clone(), place(at, owner.yaw_deg))?;
                    world.set_anim_graph(entity, models.graph(model))?;
                    let name = &pet.sheet().name;
                    world.set_label(
                        entity,
                        Label::new(format!("{} · {name}", owner.name))
                            .size(14.0)
                            .color(rgb(148, 232, 209))
                            .above(cm.height_m + 0.3)
                            .max_distance(28.0),
                    )?;
                    if owner.unit == me {
                        arrival = Some(format!("{name} answers your call."));
                    }
                    e.insert(PetBody {
                        entity,
                        model: model.clone(),
                        feet: at,
                        yaw: owner.yaw_deg,
                    })
                }
            };
            // Interpolate the host's twenty ticks per second between frames.
            let delta = at - b.feet;
            let speed = if delta.length_squared() > 25.0 {
                b.feet = at;
                0.0
            } else {
                b.feet += delta * (1.0 - (-18.0 * dt).exp());
                (delta.x.hypot(delta.z) * 18.0).min(cm.run_mps)
            };
            let face = pet
                .target()
                .filter(|&t| pet.engaged() && fight.unit(t).alive())
                .map(|t| Vec3::from_array(fight.unit(t).pos()) - at)
                .unwrap_or(delta);
            if face.x.hypot(face.z) > 0.03 {
                b.yaw = face.x.atan2(face.z).to_degrees();
            }
            world.set_place(b.entity, place(b.feet, b.yaw))?;
            world.set_anim_value(b.entity, "speed", speed)?;
        }
        Ok(arrival)
    }

    pub fn attack(&self, world: &mut World, id: UnitId) -> EngineResult<()> {
        if let Some(b) = self.0.get(&id) {
            world.anim_trigger(b.entity, "attack")?;
        }
        Ok(())
    }

    pub fn add_to(
        &self,
        bodies: &mut Bodies,
        times: &mut BTreeMap<UnitId, f32>,
        models: &CreatureModels,
    ) {
        for (&id, b) in &self.0 {
            let cm = &models.models[&b.model];
            times.insert(id, cm.hit_s);
            bodies.units.insert(
                id,
                Body {
                    entity: b.entity,
                    alive: true,
                    height_m: cm.height_m,
                },
            );
        }
    }
}
