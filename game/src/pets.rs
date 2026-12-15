//! Summoned bodies. The host owns the pet relationship and its feet.
//! A lost summon finishes its death clip without occupying a playable seat.
use super::*;

use solvane_game::element_body::{Drive, EarthFx, ElementBody, Summons, FALL_S};

/// Mutate only via Pets::draw, including replacement and death cleanup.
pub(super) struct Pets(BTreeMap<UnitId, PetBody>, Summons);

struct PetBody {
    entity: EntityId,
    model: String,
    kind: String,
    hit_s: f32,
    strike_left: f32,
    feet: Vec3,
    yaw: f32,
    owner: UnitId,
    speed: f32,
    fading: Option<f32>,
    fx: solvane_game::fx_bodies::FxBody,
    /// A body made of its element (model `figure`): drawn by code, no clips;
    /// its entity is a bare pivot that carries the label.
    figure: Option<(String, ElementBody)>,
    /// Seconds since its strike began, while one plays (element bodies).
    strike_age: Option<f32>,
    /// Advance the swirl on render frames between the host's 20 Hz ticks.
    figure_time: f32,
    earth: EarthFx,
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

impl Pets {
    /// Reads `data/looks/summons.json` (at startup, never while playing).
    pub fn load(path: &std::path::Path) -> EngineResult<Self> {
        Ok(Self(BTreeMap::new(), Summons::load(path)?))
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

    pub fn model(&self, unit: UnitId) -> Option<&str> {
        self.0.get(&unit).map(|body| body.model.as_str())
    }

    pub fn draw(
        &mut self,
        world: &mut World,
        host: &Host,
        models: &CreatureModels,
        towns: &solvane_game::towns::MapTowns,
        dt: f32,
        me: UnitId,
        spells: &mut SpellFx,
    ) -> EngineResult<Option<String>> {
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
                let cm = &models.models[&body.model];
                body.fading = Some(
                    cm.model
                        .find_clip(&cm.clips.death)
                        .map_or(1., |clip| clip.duration),
                );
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
        let mut arrival = None;
        for (_, owner) in host.players() {
            let Some(id) = fight.pet_of(owner.unit) else {
                continue;
            };
            let pet = fight.unit(id);
            let Some(kind) = pet.pet_kind() else { continue };
            let model = &models.looks.models_of(kind).map_err(bad)?[0];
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
            let at = Vec3::new(x, towns.body_y([x, y, z], height_m), z);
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
                        yaw: owner.yaw_deg,
                        owner: owner.unit,
                        speed: 0.,
                        fading: None,
                        fx: Default::default(),
                        earth: EarthFx::default(),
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
            }
            // Interpolate the host's twenty ticks per second between frames.
            let delta = at - b.feet;
            if delta.length_squared() > 25.0 {
                b.feet = at;
                b.speed = 0.;
            } else if dt > 0. {
                // Use rendered displacement, smoothing the 20 Hz steps so a
                // single stride doesn't repeatedly switch between walk and run.
                let step = delta * (1.0 - (-18.0 * dt).exp());
                b.feet += step;
                let measured = step.x.hypot(step.z) / dt;
                b.speed += (measured - b.speed) * (1.0 - (-12.0 * dt).exp());
            }
            let face = pet
                .target()
                .filter(|&t| pet.engaged() && fight.unit(t).alive())
                .map(|t| Vec3::from_array(fight.unit(t).pos()) - at)
                .unwrap_or(delta);
            if face.x.hypot(face.z) > 0.03 {
                let yaw = face.x.atan2(face.z).to_degrees();
                b.yaw += solvane_game::bot::angle_diff(yaw, b.yaw).clamp(-540.0 * dt, 540.0 * dt);
            }
            let mut model_feet = b.feet;
            if kind == "earth_elemental" {
                b.figure_time += dt;
                model_feet = EarthFx::emerge(b.feet, height_m, b.figure_time);
            }
            world.set_place(b.entity, place(model_feet, b.yaw))?;
            // The final interpolated step must not cancel an attack the
            // host already committed. Let movement take over after contact.
            if kind == "earth_elemental" && b.fading.is_none() {
                let contact = b.strike_left > 0. && b.strike_left <= dt;
                b.earth
                    .update(world, &self.1.earth, b.feet, height_m, contact, dt)?;
            }
            b.strike_left = (b.strike_left - dt).max(0.);
            if b.figure.is_none() {
                // A bigger body takes longer strides for the same speed.
                let speed = if b.strike_left > 0. {
                    0.
                } else {
                    b.speed / size
                };
                world.set_anim_value(b.entity, "speed", speed)?;
            }
        }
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
                        yaw_deg: b.yaw,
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
                models.looks.volumes_of(&b.kind, &b.model),
                b.feet,
                b.yaw,
                look.scale * b.size,
                b.fading.is_none(),
                host.time_s(),
                dt,
                id as u32,
            )?;
        }
        Ok(arrival)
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
            bodies.units.insert(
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

/// Exercise the same six commands as the HUD. Record what the host did,
/// not just which buttons the script would have pressed.
#[derive(Default)]
struct Orders {
    step: u8,
    anchor: Option<[f32; 3]>,
    stayed: bool,
    followed: bool,
    passive: bool,
    attacked: bool,
    aggressive: bool,
    defensive: bool,
}

impl Orders {
    fn step(&mut self, t: f32, host: &mut Host, who: PlayerId, session: &mut Session) {
        use solvane_rules::fight::{PetCommand::*, PetStance::*};
        let Some(p) = host.player(who) else { return };
        let owner = p.unit;
        let f = host.fight();
        let Some(pet) = f.pet_of(owner) else { return };
        let pos = f.unit(pet).pos();
        let action = match self.step {
            0 if t >= 2.75 => {
                self.anchor = Some(pos);
                Stay
            }
            1 if t >= 3.9 => {
                self.stayed =
                    f.pet_staying(owner) && Some(pos) == self.anchor && f.distance(owner, pet) > 2.;
                Follow
            }
            2 if t >= 5.9 => {
                self.followed = !f.pet_staying(owner)
                    && Some(pos) != self.anchor
                    && f.distance(owner, pet) < 4.;
                Stance(Passive)
            }
            3 if t >= 7. => {
                self.passive = f.pet_stance(owner) == Passive
                    && f.unit(pet).target().is_none()
                    && f.unit(owner).target().is_some();
                Attack
            }
            4 if t >= 8.1 => Stance(Aggressive),
            5 if t >= 9. => {
                self.aggressive = f.pet_stance(owner) == Aggressive;
                Stance(Defensive)
            }
            6 => {
                self.defensive = f.pet_stance(owner) == Defensive;
                return;
            }
            _ => {
                if self.step == 4
                    && f.unit(pet).target().is_some()
                    && f.unit(pet).target() == f.unit(owner).target()
                {
                    self.attacked = true;
                }
                return;
            }
        };
        session.act(host, who, Intent::Pet(action));
        self.step += 1;
    }

    fn check(&self, world: &mut World) {
        for (key, ok) in [
            ("pet_stay", self.stayed),
            ("pet_follow", self.followed),
            ("pet_passive", self.passive),
            ("pet_attack", self.attacked),
            ("pet_aggressive", self.aggressive),
            ("pet_defensive", self.defensive),
        ] {
            world.report(key, ok);
            world.check(key, ok);
        }
    }
}

/// A spell selected from real class data. The demo uses normal host intents
/// and checks the graph the player actually sees.
pub(super) struct SummonDemo {
    pub kit: solvane_game::host::Kit,
    spell: String,
    kind: String,
    cast_s: f32,
    start: Option<f32>,
    phase: u8,
    exercise: bool,
    orders: Option<Orders>,
    states: BTreeSet<String>,
    swing_started: Option<f32>,
    struck: bool,
}

impl SummonDemo {
    pub fn from_settings(rules: &Rules, exercise: bool) -> EngineResult<Self> {
        let kind = setting("SOLVANE_PET").unwrap_or_else(|| "earth_elemental".into());
        let (class, ab) = rules
            .classes
            .iter()
            .find_map(|(id, c)| {
                c.abilities
                    .iter()
                    .find(|a| a.effects.summon.as_deref() == Some(&kind))
                    .map(|a| (id, a))
            })
            .ok_or_else(|| bad(format!("No summon ability for {kind}")))?;
        let people = std::iter::once("elf")
            .chain(rules.races.keys().map(String::as_str))
            .find(|r| rules.classes_of(r).is_ok_and(|list| list.contains(class)))
            .ok_or_else(|| bad(format!("No playable people for {class}")))?;
        Ok(Self {
            kit: solvane_game::host::Kit::new(class.clone(), people, ab.level),
            spell: ab.id.clone(),
            cast_s: ab.cast,
            kind,
            start: None,
            phase: 0,
            exercise,
            orders: (exercise && setting("SOLVANE_PET_CONTROLS").as_deref() == Some("1"))
                .then(Orders::default),
            states: BTreeSet::new(),
            swing_started: None,
            struck: false,
        })
    }

    pub fn step(
        &mut self,
        host: &mut Host,
        who: PlayerId,
        session: &mut Session,
    ) -> EngineResult<()> {
        let t = host.time_s() - *self.start.get_or_insert(host.time_s()) - self.cast_s;
        if let Some(orders) = &mut self.orders {
            orders.step(t, host, who, session);
        }
        match self.phase {
            0 => session.act(host, who, Intent::UseAbility(self.spell.clone())),
            1 if self.exercise && t >= 2.0 => {
                session.act(host, who, Intent::Walk(true));
                session.act(
                    host,
                    who,
                    Intent::Move {
                        forward: 1.0,
                        right: 0.0,
                    },
                );
            }
            2 if t >= 4.0 => session.act(host, who, Intent::Walk(false)),
            3 if t >= 5.5 => session.act(
                host,
                who,
                Intent::Move {
                    forward: 0.0,
                    right: 0.0,
                },
            ),
            4 if t >= 6.5 => {
                let p = host.player(who).expect("demo caster");
                let (s, c) = p.yaw_deg.to_radians().sin_cos();
                let [x, y, z] = p.feet;
                let foe = host
                    .spawn_mob(
                        "redjaw_scout",
                        p.kit.level,
                        [x + 2.0 * s, y, z + 2.0 * c],
                        p.yaw_deg + 180.0,
                        usize::MAX,
                        0,
                    )
                    .map_err(bad)?;
                session.act(host, who, Intent::Target(Some(foe as u32)));
                session.act(host, who, Intent::AutoAttack(true));
            }
            _ => return Ok(()),
        }
        self.phase += 1;
        Ok(())
    }

    pub fn orbit(&self) -> f32 {
        // Front for the approach, then side-on to see the arm reach its target.
        if self.phase < 4 {
            175.0
        } else {
            -106.0
        }
    }

    pub fn check(&mut self, world: &mut World, host: &Host, owner: UnitId, pets: &Pets) {
        let Some(start) = self.start else { return };
        let t = host.time_s() - start - self.cast_s;
        if t < 0.65 {
            return;
        }
        let fight = host.fight();
        let pet = fight.pet_of(owner);
        let body = pet.and_then(|id| pets.0.get(&id));
        if let Some(state) = pet.and_then(|id| pets.state(world, id)) {
            let state = state.as_str();
            if state == "attack" {
                let elapsed = t - *self.swing_started.get_or_insert(t);
                if body.is_some_and(|b| elapsed >= b.hit_s) {
                    self.struck = true;
                }
            } else {
                self.swing_started = None;
            }
            self.states.insert(state.to_string());
        }
        if t < 2.0 || !self.exercise {
            world.check(
                "the caster summoned the selected pet beside them",
                body.is_some()
                    && pet.is_some_and(|id| {
                        let dist = fight.distance(id, owner);
                        fight.unit(id).pet_kind() == Some(self.kind.as_str())
                            && (1.0..2.5).contains(&dist)
                    }),
            );
        }
        world.report(&self.kind, pet.is_some());
        if let Some(b) = body {
            world.report("pet_model", b.model.clone());
        }
        world.report(
            "pet_states",
            self.states.iter().cloned().collect::<Vec<_>>().join(" "),
        );
        world.report("pet_strike", self.struck);
        if self.exercise && t >= 12.0 && !engine::env::verify_run() {
            eprintln!("pet demo {}: {:?}", self.kind, self.states);
            world.request_exit();
        }
        if self.exercise && t >= 10.0 {
            if let Some(orders) = &self.orders {
                orders.check(world);
            }
            world.check(
                "the pet rested, followed and played a strike through contact",
                self.struck
                    && ["idle", "walk", "run", "attack"]
                        .iter()
                        .all(|s| self.states.contains(*s)),
            );
        }
    }
}
