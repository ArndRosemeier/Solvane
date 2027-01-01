//! Summoned bodies. The host owns the pet relationship and its feet.
//! A lost summon finishes its death clip without occupying a playable seat.
use crate::bodies::CreatureModels;
use crate::fx::{Bodies, Body, SpellFx};
use crate::host::Host;
use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::fight::{Depths, PET_TALL_M};
use solvane_rules::UnitId;
use std::collections::BTreeMap;

use crate::element_body::{Drive, EarthFx, ElementBody, Summons, FALL_S};

/// Mutate only via Pets::draw, including replacement and death cleanup.
pub struct Pets(BTreeMap<UnitId, PetBody>, Summons);

struct PetBody {
    entity: EntityId,
    model: String,
    kind: String,
    hit_s: f32,
    strike_left: f32,
    feet: Vec3,
    /// Where it looks, and where it means to.
    heading: crate::bodies::heading::Heading,
    faces: f32,
    owner: UnitId,
    speed: f32,
    fading: Option<f32>,
    fx: crate::fx_bodies::FxBody,
    /// A body made of its element (model `figure`): drawn by code, no clips;
    /// its entity is a bare pivot that carries the label.
    figure: Option<(String, ElementBody)>,
    /// Seconds since its strike began, while one plays (element bodies).
    strike_age: Option<f32>,
    /// Advance the swirl on render frames between the host's 20 Hz ticks.
    figure_time: f32,
    earth: EarthFx,
    /// How it lies along its way in the water.
    afloat: crate::bodies::swims::Afloat,
    /// How it hangs on a ladder.
    rungs: crate::bodies::climbs::OnRungs,
    /// Scale relative to the authored body or model.
    size: f32,
    /// Its height at that size (labels, numbers).
    height_m: f32,
    /// The name over it ("Ava · Earth Elemental L6"): set again when the
    /// pet levels with its caster.
    label: String,
    /// Sent away by its owner here: it vanishes instead of dying.
    dismissed: bool,
}

/// How high its feet are drawn, and whether it swims. Every pet counts as
/// [`PET_TALL_M`] tall in the fight, which has it at `y` in `fight`'s water; its
/// own body floats higher or lower (`own`), and is on the bottom when that is.
fn swims_at(y: f32, fight: Depths, own: Depths) -> (f32, bool) {
    if !(own.afloat() && fight.afloat()) {
        return (own.float, own.afloat());
    }
    let up = ((y - fight.ground) / (fight.float - fight.ground)).clamp(0.0, 1.0);
    (own.ground + up * (own.float - own.ground), true)
}

fn pet_label(world: &mut World, entity: EntityId, text: &str, height_m: f32) -> EngineResult<()> {
    world.set_label(
        entity,
        Label::new(text)
            .size(14.0)
            .color(rgb(148, 232, 209))
            .above(height_m + 0.3)
            .max_distance(28.0),
    )
}

impl PetBody {
    /// Tells its clips what it is doing.
    fn show_moves(&self, world: &mut World, models: &CreatureModels, fights: bool, swims: bool) -> EngineResult<()> {
        // A bigger body takes longer strides for the same speed.
        let mps = if self.strike_left > 0. {
            0.
        } else if self.rungs.on() {
            self.rungs.mps()
        } else {
            self.speed
        };
        world.set_anim_value(self.entity, "speed", mps / self.size)?;
        world.set_anim_flag(self.entity, "fighting", fights)?;
        models.show_afloat(world, self.entity, &self.model, swims)?;
        self.rungs.show(world, self.entity, &models.models[&self.model].climbs, self.size)
    }
}

impl Pets {
    /// Reads `data/looks/summons.json` (at startup, never while playing).
    pub fn load(path: &std::path::Path) -> EngineResult<Self> {
        Ok(Self(BTreeMap::new(), Summons::load(path)?))
    }

    /// The bodies made of their element, also for the wild ones.
    pub fn elements(&self) -> &Summons {
        &self.1
    }

    /// What the pet's body is doing ("idle", "walk", "run", "attack",
    /// "death"): its clip state, or for a body of its element the same
    /// words from its motion.
    pub fn state(&self, world: &World, id: UnitId) -> Option<String> {
        let b = self.0.get(&id)?;
        if b.figure.is_none() {
            return world.anim_state(b.entity).map(str::to_owned);
        }
        Some(
            if b.fading.is_some() {
                "death"
            } else if b.strike_age.is_some() {
                "attack"
            } else if b.speed > 2.0 * b.size {
                "run"
            } else if b.speed > 0.25 {
                "walk"
            } else {
                "idle"
            }
            .into(),
        )
    }

    /// Seconds from the start of its strike to the blow.
    pub fn hit_s(&self, unit: UnitId) -> Option<f32> {
        self.0.get(&unit).map(|body| body.hit_s)
    }

    pub fn model(&self, unit: UnitId) -> Option<&str> {
        self.0.get(&unit).map(|body| body.model.as_str())
    }

    /// Bodies whose pet is gone: a death clip, or gone at once when sent
    /// away or replaced; despawned when it has played.
    fn retire(
        &mut self,
        world: &mut World,
        host: &Host,
        models: &CreatureModels,
        dt: f32,
        spells: &mut SpellFx,
    ) -> EngineResult<()> {
        let fight = host.fight();
        for (&id, body) in &mut self.0 {
            let owner = host.players().find(|(_, p)| p.unit == body.owner);
            let current = owner.and_then(|(_, p)| fight.pet_of(p.unit));
            if current == Some(id) {
                continue;
            }
            // Departure and replacement have no corpse. Play a death only
            // while this seat's summon is actually gone.
            if current.is_some() || owner.is_none() || body.dismissed {
                body.fading = Some(0.);
            } else if let Some(left) = &mut body.fading {
                *left -= dt;
            } else if body.figure.is_some() {
                // A body of its element falls apart (ElementBody::update).
                world.remove_label(body.entity);
                body.fading = Some(FALL_S);
            } else {
                world.remove_label(body.entity);
                world.set_anim_value(body.entity, "speed", 0.)?;
                world.set_anim_flag(body.entity, "dead", true)?;
                body.fading = Some(models.models[&body.model].death_s());
            }
        }
        self.0.retain(|&id, b| {
            if b.fading.is_some_and(|t| t <= 0.) {
                spells.remove_unit(world, id);
                b.fx.remove(world);
                if let Some((_, body)) = &mut b.figure {
                    body.remove(world);
                }
                world.despawn(b.entity);
                return false;
            }
            true
        });
        Ok(())
    }

    pub fn draw(
        &mut self,
        world: &mut World,
        host: &Host,
        models: &CreatureModels,
        water: &dyn Fn([f32; 3], f32) -> Depths,
        dt: f32,
        me: UnitId,
        spells: &mut SpellFx,
    ) -> EngineResult<Option<String>> {
        self.retire(world, host, models, dt, spells)?;
        let fight = host.fight();
        let mut arrival = None;
        for (_, owner) in host.players() {
            let Some(id) = fight.pet_of(owner.unit) else {
                continue;
            };
            let pet = fight.unit(id);
            let Some(kind) = pet.pet_kind() else { continue };
            let model = &models.looks.models_of(kind).map_err(|e| EngineError::InvalidValue(e.to_string()))?[0];
            let cm = &models.models[model];
            let figure = models.looks.models[model].figure.clone();
            let reference_m = match &figure {
                Some(f) => self.1.bodies[f].height_m,
                None => cm.height_m,
            };
            let elemental = pet.sheet().tags.iter().any(|tag| tag == "elemental");
            let size = self.1.scale_at(pet.sheet().level, elemental, reference_m);
            let height_m = reference_m * size;
            let [x, y, z] = pet.pos();
            let ladder = crate::dungeon::ladder::pet_rungs(host.town_entries(), [x, y, z]);
            let (y, swims) = match ladder {
                Some(_) => (y, false),
                None => swims_at(y, water([x, y, z], PET_TALL_M), water([x, y, z], height_m)),
            };
            let at = Vec3::new(x, y, z);
            let place = |feet: Vec3, yaw| {
                Place::new(feet.x, feet.y, feet.z)
                    .with_yaw_deg(yaw)
                    .with_scale(cm.scale * size)
            };
            let entry = self.0.entry(id);
            let b = match entry {
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::btree_map::Entry::Vacant(e) => {
                    let entity = if figure.is_some() {
                        world.spawn_pivot(place(at, owner.yaw_deg))
                    } else {
                        let e = world
                            .spawn_animated_shared(cm.model.clone(), place(at, owner.yaw_deg))?;
                        world.set_anim_graph(e, models.graph(model))?;
                        e
                    };
                    if elemental {
                        spells.arrival(world, kind, at, height_m, id as u32);
                    }
                    let name = &pet.sheet().name;
                    let label = format!("{} · {name}", owner.name);
                    pet_label(world, entity, &label, height_m)?;
                    if owner.unit == me {
                        arrival = Some(format!("{name} answers your call."));
                    }
                    e.insert(PetBody {
                        entity,
                        model: model.clone(),
                        kind: kind.to_owned(),
                        hit_s: cm.hit_s,
                        strike_left: 0.,
                        feet: at,
                        heading: crate::bodies::heading::Heading::new(owner.yaw_deg).tall(height_m),
                        faces: owner.yaw_deg,
                        owner: owner.unit,
                        speed: 0.,
                        fading: None,
                        fx: Default::default(),
                        earth: EarthFx::default(),
                        afloat: Default::default(),
                        rungs: Default::default(),
                        figure: figure.map(|f| (f, ElementBody::default())),
                        strike_age: None,
                        figure_time: 0.,
                        size,
                        height_m,
                        label,
                        dismissed: false,
                    })
                }
            };
            // A pet levels with its caster: its name carries the level.
            let label = format!("{} · {}", owner.name, pet.sheet().name);
            if b.label != label || b.size != size {
                pet_label(world, b.entity, &label, height_m)?;
                b.label = label;
                b.size = size;
                b.height_m = height_m;
                b.heading = b.heading.tall(height_m);
            }
            // Interpolate the host's twenty ticks per second between frames.
            let (delta, was) = (at - b.feet, b.feet);
            if delta.length_squared() > 25.0 {
                b.feet = at;
                b.speed = 0.;
            } else if dt > 0. {
                // Use rendered displacement, smoothing the 20 Hz steps so a
                // single stride doesn't repeatedly switch between walk and run.
                let step = delta * (1.0 - (-18.0 * dt).exp());
                b.feet += step;
                let measured = b.afloat.follow(step / dt, swims, dt);
                b.speed += (measured - b.speed) * (1.0 - (-12.0 * dt).exp());
            }
            let face = pet
                .target()
                .filter(|&t| pet.engaged() && fight.unit(t).alive())
                .map(|t| Vec3::from_array(fight.unit(t).pos()) - at)
                .unwrap_or(delta);
            if face.x.hypot(face.z) > 0.03 {
                b.faces = flat::yaw_of(face);
            }
            let rise = if dt > 0.0 { (b.feet.y - was.y) / dt } else { 0.0 };
            if let Some(yaw) = b.rungs.follow(ladder, b.feet.y, rise, &cm.climbs, dt) {
                b.faces = yaw;
            }
            b.heading.turn(b.faces, dt);
            let mut model_feet = b.feet;
            if kind == "earth_elemental" {
                b.figure_time += dt;
                model_feet = EarthFx::emerge(b.feet, height_m, b.figure_time);
            }
            world.set_place(b.entity, b.rungs.hangs(place(model_feet, b.heading.deg()), height_m, b.afloat.pitch_deg()))?;
            // The final interpolated step must not cancel an attack the
            // host already committed. Let movement take over after contact.
            if kind == "earth_elemental" && b.fading.is_none() {
                let contact = b.strike_left > 0. && b.strike_left <= dt;
                b.earth
                    .update(world, &self.1.earth, b.feet, height_m, contact, dt)?;
            }
            b.strike_left = (b.strike_left - dt).max(0.);
            if b.figure.is_none() {
                b.show_moves(world, models, pet.engaged(), swims)?;
            }
        }
        self.animate_looks(world, host, models, dt)?;
        Ok(arrival)
    }

    /// Bodies of their element moved by code, the others' looks (glows,
    /// motes) kept on them.
    fn animate_looks(
        &mut self,
        world: &mut World,
        host: &Host,
        models: &CreatureModels,
        dt: f32,
    ) -> EngineResult<()> {
        for (&id, b) in &mut self.0 {
            if let Some((figure, body)) = &mut b.figure {
                b.figure_time += dt;
                let strike_s = b.strike_age.map(|age| age + dt);
                b.strike_age = strike_s.filter(|&age| age < b.hit_s * 2.2);
                body.update(
                    world,
                    &self.1.bodies[figure.as_str()],
                    &Drive {
                        feet: b.feet,
                        yaw_deg: b.heading.deg(),
                        size: b.size,
                        alive: b.fading.is_none(),
                        strike_s: b.strike_age,
                        hit_s: b.hit_s,
                        time: b.figure_time,
                        dt,
                        seed: id as u32,
                    },
                )?;
                continue;
            }
            let look = &models.looks.models[&b.model];
            b.fx.update(
                world,
                b.entity,
                models.looks.medium_of(&b.kind, &b.model),
                b.feet,
                b.heading.deg(),
                look.scale * b.size,
                b.fading.is_none(),
                host.time_s(),
                dt,
                id as u32,
            )?;
        }
        Ok(())
    }

    /// Every body gone at once, no death clip (the dojo when it closes).
    pub fn clear(&mut self, world: &mut World, spells: &mut SpellFx) {
        for (id, mut b) in std::mem::take(&mut self.0) {
            spells.remove_unit(world, id);
            b.fx.remove(world);
            if let Some((_, body)) = &mut b.figure {
                body.remove(world);
            }
            world.despawn(b.entity);
        }
    }

    /// The owner sent `id` away on this screen: it vanishes, no death clip.
    pub fn dismiss(&mut self, id: UnitId) {
        if let Some(b) = self.0.get_mut(&id) {
            b.dismissed = true;
        }
    }

    pub fn attack(&mut self, world: &mut World, id: UnitId) -> EngineResult<()> {
        if let Some(b) = self.0.get_mut(&id).filter(|b| b.fading.is_none()) {
            b.strike_left = b.hit_s;
            if b.figure.is_some() {
                b.strike_age = Some(0.);
                return Ok(());
            }
            world.set_anim_value(b.entity, "speed", 0.)?;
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
            if b.fading.is_some() {
                continue;
            }
            let cm = &models.models[&b.model];
            times.insert(id, cm.hit_s);
            bodies.creature(&models.looks, &b.model,
                id,
                Body {
                    entity: b.entity,
                    alive: true,
                    height_m: b.height_m,
                },
            );
        }
    }
}
