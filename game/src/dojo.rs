//! The training dojo of the ability dialog: a room of its own (a named
//! space, high above the world) shown through the dialog's pane
//! (`World::set_screen_view`), where a copy of the player uses the ability
//! on training dummies again and again ([`Drill`]).
//!
//! It draws the drill's private host the way the game draws its own: the
//! player's copy as another player's body ([`Others`]), the dummies as the
//! training-dummy creature (a friend wears a blue sash), a summoned pet as a
//! pet ([`Pets`]), the ability's effects through the shared table
//! ([`SpellFx`] in the dojo's space) at the moment the stage says the blow
//! lands. The numbers and health bars go back to the dialog as marks.
//!
//! ```ignore
//! dojo.show(world, rules, &spells, &me_avatar, "spark_lance", || Some(copy))?; // on open / next
//! let marks = dojo.frame(world, rules, &models, pane, (w, h), dt)?;
//! dojo.hide(world);                                        // on close
//! ```

use crate::ability_dialog::Mark;
use crate::ability_sweep::drill::Drill;
use crate::bodies::CreatureModels;
use crate::clips::ClipBook;
use crate::fx::{Blows, Bodies, Body, SpellFx, Stage};
use crate::host::{Avatar, Event, Stamped};
use crate::intent::PlayerId;
use crate::items_look::ItemLooks;
use crate::pet_bodies::Pets;
use crate::remote::{BodyCopy, Others};
use crate::rifts::Rifts;
use engine::egui::{pos2, Color32};
use engine::prelude::*;
use solvane_rules::fight::Depths;
use solvane_rules::fight::{Cause, FightEvent};
use solvane_rules::{Rules, UnitId};
use std::collections::BTreeMap;
use std::path::Path;
use crate::dojo_room::{Piece, LANTERNS, LANTERN_Y};
use engine::parallel::Job;

/// The bench's origin: the copy's first place, facing +Z. High above the
/// world, so nothing of the land's comes near it (names over heads fade
/// out long before).
pub const DOJO_AT: [f32; 3] = [0.0, 2500.0, 0.0];
/// The training dummy's model (`data/looks/creatures.json`).
const DUMMY_MODEL: &str = "training-dummy";
/// Seconds a number rises over a body before it is gone.
const NUMBER_S: f32 = 1.4;

/// A dummy's body: a foe as made, a friend with a sash round its middle.
struct Dummy {
    entity: EntityId,
    sash: Option<EntityId>,
    alive: bool,
}

/// A number rising over a body.
struct Number {
    unit: UnitId,
    text: String,
    color: Color32,
    age: f32,
}

/// One ability's drill and what draws it.
struct Run {
    ability: String,
    drill: Drill,
    generation: u64,
    dummies: BTreeMap<UnitId, Dummy>,
    numbers: Vec<Number>,
    stage: Stage,
    forms: crate::forms::Forms,
    tick: u64,
    now: f32,
    eye: Vec3,
    target: Vec3,
}

/// The dojo: the room and the drill shown in it.
pub struct Dojo {
    space: Option<SpaceId>,
    /// The room, made on a background thread while the game loads; put into
    /// the world as soon as it is ready ([`Self::bring_in`]).
    room_job: Option<Job<Result<Vec<Piece>, String>>>,
    room: Vec<EntityId>,
    lamps: Vec<LampId>,
    lamp_gain: f32,
    others: Others,
    pets: Pets,
    fx: Option<SpellFx>,
    rifts: Rifts,
    run: Option<Run>,
}

impl Dojo {
    /// What the dojo draws with: the game's clip book and item looks (for
    /// the player's copy), and the summons and planes tables. The room's
    /// mesh is made here (while the game loads).
    pub fn new(root: &Path, book: ClipBook, looks: ItemLooks) -> EngineResult<Self> {
        let bad = |e: String| EngineError::InvalidValue(e);
        Ok(Dojo {
            space: None,
            room_job: Some(crate::dojo_room::start(root)?),
            room: vec![],
            lamps: vec![],
            lamp_gain: 1.0,
            others: Others::new(root, book, looks),
            pets: Pets::load(&root.join("../data/looks/summons.json"))?,
            fx: None,
            rifts: Rifts::load(&root.join("../data/planes.json")).map_err(bad)?,
            run: None,
        })
    }

    /// The title room uses a fixed night exposure. Match its portrait lights.
    pub(crate) fn in_title(mut self) -> Self {
        self.lamp_gain = crate::title::LAMP_GAIN;
        self
    }

    /// The creator has no live player camera. Stand in the room so its lamps
    /// light the scene (Engine uploads only the camera space's lamp grid).
    /// The window looks at the cast, the backdrop faces the timber wall.
    pub(crate) fn title_camera(&self, world: &mut World) -> EngineResult<()> {
        if let Some(space) = self.space {
            world.live_in(space)?;
            let at = Vec3::from_array(DOJO_AT);
            // Stand beside the central lane so no follower reaches the backdrop camera.
            let eye = at + Vec3::new(4.0, 2.0, -2.0);
            world.look_at_up(eye, eye - Vec3::Z, Vec3::Y);
        }
        Ok(())
    }

    /// Both the creator and the live spell book watch the same private drill.
    pub fn demonstrate(
        &mut self, world: &mut World, rules: &'static Rules, spells: &SpellFx, of: &Avatar,
        ability: &str, body: impl FnOnce() -> Option<BodyCopy>, models: &CreatureModels,
        size: engine::egui::Vec2, dt: f32,
    ) -> EngineResult<(Vec<Mark>, String)> {
        let (_, pane) = crate::ability_dialog::AbilityDialog::layout(size);
        let shares = [pane.min.x / size.x, pane.min.y / size.y, pane.width() / size.x, pane.height() / size.y];
        if let Err(e) = self.show(world, rules, spells, of, ability, body) {
            return Ok((vec![], format!("The dojo cannot show this ability: {e}")));
        }
        let marks = self.frame(world, rules, models, shares, (size.x, size.y), dt)?;
        let status = match self.rounds() {
            (_, Some(why)) => format!("The ability was refused: {why}"),
            (0, None) => "Your copy steps up to the post...".to_string(),
            _ if self.run.as_ref().is_some_and(|r| r.drill.shows_appearance()) => "Preview · Replays automatically".to_string(),
            (1, None) => "Used once, and again after a breath".to_string(),
            (n, None) => format!("Used {n} times, and again after a breath"),
        };
        Ok((marks, status))
    }

    /// The ability drilled now.
    pub fn showing(&self) -> Option<&str> {
        self.run.as_ref().map(|r| r.ability.as_str())
    }

    /// Combat keys belong to this isolated drill while the player takes over.
    pub fn practicing(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.drill.practicing())
    }

    pub(crate) fn drill(&mut self) -> Option<&mut Drill> {
        self.run.as_mut().map(|r| &mut r.drill)
    }

    /// Times the ability went off in this drill, and why the last try was
    /// refused (for the dialog's line and the checks).
    pub fn rounds(&self) -> (u32, Option<String>) {
        self.run.as_ref().map_or((0, None), |r| {
            (r.drill.rounds(), r.drill.refused().map(str::to_string))
        })
    }

    /// Puts the room into the world (its space, its pieces once they are
    /// built). Asked for on every frame of the loading screen, so that the
    /// first dialog of a session does not pay for it in one long frame.
    pub fn bring_in(&mut self, world: &mut World, spells: &SpellFx) -> EngineResult<()> {
        let space = match self.space {
            Some(s) => s,
            None => {
                let s = world.space("dojo")?;
                self.space = Some(s);
                self.fx = Some(spells.for_space(s));
                s
            }
        };
        self.room_when_ready(world, space)
    }

    /// Starts the drill of `ability` for a copy of `of` (the room comes in
    /// now if the loading was over before it was built). The copy's body stays
    /// from the last drill; when there is none, `body` hands over the player's
    /// drawn body (copied whole, dressed, so it never shows up bare). None: made on a thread
    /// (an illusion is drawn on the player, the copy shows them as they are).
    pub fn show(
        &mut self,
        world: &mut World,
        rules: &'static Rules,
        spells: &SpellFx,
        of: &Avatar,
        ability: &str,
        body: impl FnOnce() -> Option<BodyCopy>,
    ) -> EngineResult<()> {
        if self.showing() == Some(ability) {
            return Ok(());
        }
        self.end_run(world);
        self.bring_in(world, spells)?;
        let drill = Drill::new(rules, of, ability, DOJO_AT).map_err(EngineError::InvalidValue)?;
        let copy = drill.tester();
        if self.others.lacks(copy) {
            if let Some(b) = body() {
                self.others.offer(rules, drill.host(), copy, b)?;
            }
        }
        let at = Vec3::from_array(DOJO_AT);
        self.run = Some(Run {
            ability: ability.to_string(),
            drill,
            generation: 0,
            dummies: BTreeMap::new(),
            numbers: vec![],
            stage: Stage::default(),
            forms: Default::default(),
            tick: 0,
            now: 0.0,
            eye: at + Vec3::new(1.6, 2.8, -5.0),
            target: at + Vec3::new(0.0, 1.1, 5.0),
        });
        Ok(())
    }

    /// The dialog closed: the drill and every body in the room go (the
    /// room stays for the next time), the window shows nothing.
    pub fn hide(&mut self, world: &mut World, rules: &'static Rules) -> EngineResult<()> {
        if let Some(run) = &self.run {
            let host = run.drill.host();
            self.others.update_shown(world, rules, host, &|_| false, 0.0)?;
        }
        self.end_run(world);
        world.set_screen_view(None)
    }

    /// Leave the title room without leaving a second dojo in the game space.
    pub(crate) fn remove(mut self, world: &mut World, rules: &'static Rules) {
        let _ = self.hide(world, rules);
        for e in self.room { world.despawn(e); }
        for l in self.lamps { world.remove_lamp(l); }
    }

    fn end_run(&mut self, world: &mut World) {
        let Some(mut run) = self.run.take() else { return };
        run.forms.clear(world);
        for (_, d) in run.dummies {
            if let Some(s) = d.sash {
                world.despawn(s);
            }
            world.despawn(d.entity);
        }
        if let Some(fx) = &mut self.fx {
            self.pets.clear(world, fx);
            fx.stop_all(world);
        }
        // The copy's body is kept for the next drill (same class, same
        // look): the next host's copy takes the same seat.
        self.run = None;
    }

    /// One frame of the drill, drawn into `pane` (`[x, y, w, h]` shares of
    /// the window) on a UI canvas of `ui_size` design units. Returns the
    /// numbers, names and bars over its picture.
    pub fn frame(
        &mut self,
        world: &mut World,
        rules: &'static Rules,
        models: &CreatureModels,
        pane: [f32; 4],
        ui_size: (f32, f32),
        dt: f32,
    ) -> EngineResult<Vec<Mark>> {
        let Some(space) = self.space else {
            return Ok(vec![]);
        };
        // (A run can start before the room is ready: it comes in then.)
        self.room_when_ready(world, space)?;
        let (Some(run), Some(fx)) = (self.run.as_mut(), self.fx.as_mut()) else {
            return Ok(vec![]);
        };
        // Reset and Watch return to a fresh host. A delayed projectile or
        // second post from the preceding attempt cannot cross into it.
        if run.generation != run.drill.generation() {
            run.generation = run.drill.generation();
            run.stage = Stage::default();
            run.numbers.clear();
            run.forms.clear(world);
            self.pets.clear(world, fx);
            fx.stop_all(world);
            let cast = run.drill.cast();
            run.dummies.retain(|unit, dummy| {
                let keep = cast.foes.contains(unit) || cast.friends.contains(unit);
                if !keep {
                    if let Some(sash) = dummy.sash { world.despawn(sash); }
                    world.despawn(dummy.entity);
                }
                keep
            });
        }
        let events = run.drill.step(dt);
        run.now += dt;
        let was = world.spawning_in();
        world.in_space(space)?;
        let drawn = draw_run(world, rules, models, run, &mut self.others, &mut self.pets, fx, &mut self.rifts, events, dt);
        world.in_space(was)?;
        drawn?;
        aim(run, dt);
        world.set_screen_view(Some(ScreenView {
            space,
            rect: pane,
            eye: run.eye,
            target: run.target,
        }))?;
        Ok(marks(world, run, &self.others, &self.pets, ui_size))
    }

    /// Spawns the room in the dojo's space once its background build is
    /// done (nothing before; an error if the build failed), with the
    /// lanterns' lamps and the garden's daylight at the doorway.
    fn room_when_ready(&mut self, world: &mut World, space: SpaceId) -> EngineResult<()> {
        let Some(job) = &self.room_job else {
            return Ok(());
        };
        let Some(done) = job.poll() else {
            return Ok(());
        };
        self.room_job = None;
        let pieces = done
            .and_then(|r| r)
            .map_err(|e| EngineError::InvalidValue(format!("the dojo room: {e}")))?;
        let at = Vec3::from_array(DOJO_AT);
        let was = world.spawning_in();
        world.in_space(space)?;
        let made = (|| {
            for p in pieces {
                let e = world.spawn_prepared(p.mesh);
                let o = at + p.at;
                world.set_place(e, Place::new(o.x, o.y, o.z))?;
                self.room.push(e);
            }
            for (x, z) in LANTERNS {
                let p = at + Vec3::new(x, LANTERN_Y, z);
                self.lamps.push(world.add_lamp(Lamp::point(p, rgb(255, 176, 104), 6.0 * self.lamp_gain, 10.0))?);
            }
            let door = at + Vec3::new(0.0, 2.2, 15.0);
            self.lamps.push(world.add_lamp(Lamp::point(door, rgb(236, 244, 255), 9.0 * self.lamp_gain, 10.0))?);
            Ok(())
        })();
        world.in_space(was)?;
        made
    }
}

/// The drill's host drawn this frame: the copy, the dummies, a pet, the
/// effects and numbers of the blows that land now.
#[allow(clippy::too_many_arguments)]
fn draw_run(
    world: &mut World,
    rules: &'static Rules,
    models: &CreatureModels,
    run: &mut Run,
    others: &mut Others,
    pets: &mut Pets,
    fx: &mut SpellFx,
    rifts: &mut Rifts,
    events: Vec<Event>,
    dt: f32,
) -> EngineResult<()> {
    let host = run.drill.host();
    let tester = run.drill.tester();
    let me = host.player(tester).map(|p| p.unit).unwrap_or(usize::MAX);
    others.update_shown(world, rules, host, &|w: PlayerId| w == tester, dt)?;
    for e in &events {
        if let Event::Fight(fe) = e {
            others.on_fight_event(world, host, fe)?;
            if let FightEvent::Swing { unit, .. } | FightEvent::Used { unit, .. } = fe {
                pets.attack(world, *unit)?;
            }
        }
    }
    let floor = DOJO_AT[1];
    pets.draw(world, host, models, &|_, _| Depths::dry(floor), dt, me, fx)?;
    sync_dummies(world, models, run)?;
    let host = run.drill.host();
    let mut bodies = Bodies::default();
    let mut swing = BTreeMap::new();
    pets.add_to(&mut bodies, &mut swing, models);
    for (u, e, h) in others.units() {
        let alive = host.fight().unit(u).alive();
        bodies.units.insert(u, Body { entity: e, alive, height_m: h });
    }
    let dummy_m = models.models[DUMMY_MODEL].height_m;
    for (u, d) in &run.dummies {
        bodies.units.insert(*u, Body { entity: d.entity, alive: d.alive, height_m: dummy_m });
        swing.insert(*u, models.models[DUMMY_MODEL].hit_s);
    }
    run.forms.update(world, &bodies, host.fight(), models, pets.elements(), run.now)?;
    let stamped = events
        .into_iter()
        .map(|event| {
            run.tick += 1;
            Stamped { tick: run.tick, event }
        })
        .collect();
    run.stage.push(stamped, run.now, &Blows { host, fx, rifts, bodies: &bodies, swing });
    for e in run.stage.due(run.now) {
        let Event::Fight(fe) = &e else { continue };
        run.forms.on_event(world, fe)?;
        fx.on_event(world, fe, &bodies, host.fight(), rifts, run.now);
        crate::bodies::moves::recoil(world, &bodies, host.fight(), fe)?;
        landed(world, &run.dummies, &mut run.numbers, fe)?;
    }
    fx.settle(world, run.now)?;
    for n in &mut run.numbers {
        n.age += dt;
    }
    run.numbers.retain(|n| n.age < NUMBER_S);
    Ok(())
}

/// A blow that landed: the dummy flinches, a number rises.
fn landed(
    world: &mut World,
    dummies: &BTreeMap<UnitId, Dummy>,
    numbers: &mut Vec<Number>,
    fe: &FightEvent,
) -> EngineResult<()> {
    match fe {
        FightEvent::Hit { target, amount, cause, .. } if *amount > 0.0 => {
            if let Some(d) = dummies.get(target) {
                world.anim_trigger(d.entity, "attack")?;
            }
            let color = match cause {
                Cause::Swing => Color32::from_rgb(255, 236, 210),
                _ => Color32::from_rgb(255, 190, 90),
            };
            numbers.push(Number { unit: *target, text: format!("{:.0}", amount), color, age: 0.0 });
        }
        FightEvent::Healed { target, amount, .. } if *amount > 0.0 => {
            numbers.push(Number {
                unit: *target,
                text: format!("+{:.0}", amount),
                color: Color32::from_rgb(120, 240, 140),
                age: 0.0,
            });
        }
        _ => {}
    }
    Ok(())
}

/// The dummies in the picture: foes as made, friends with a sash; each
/// where the drill's host has it, fallen when it falls.
fn sync_dummies(world: &mut World, models: &CreatureModels, run: &mut Run) -> EngineResult<()> {
    let host = run.drill.host();
    let cast = run.drill.cast().clone();
    let fight = host.fight();
    let cm = &models.models[DUMMY_MODEL];
    let wanted: Vec<(UnitId, bool)> = (cast.foes.iter().map(|u| (*u, false)))
        .chain(cast.friends.iter().map(|u| (*u, true)))
        .collect();
    for (u, friend) in wanted {
        let unit = fight.unit(u);
        let [x, _, z] = unit.pos();
        // Friends face the copy; foes stand as the drill turned them.
        let yaw = 180.0;
        let place = Place::new(x, DOJO_AT[1], z).with_yaw_deg(yaw).with_scale(cm.scale);
        let d = match run.dummies.entry(u) {
            std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::btree_map::Entry::Vacant(e) => {
                let entity = world.spawn_animated_shared(cm.model.clone(), place)?;
                world.set_anim_graph(entity, models.graph(DUMMY_MODEL))?;
                let sash = if friend {
                    let s = world.spawn(sash_mesh()?);
                    world.attach_to_bone(s, entity, "post", Place::new(0.0, 0.47, 0.0).with_roll_deg(12.0))?;
                    Some(s)
                } else {
                    None
                };
                e.insert(Dummy { entity, sash, alive: true })
            }
        };
        world.set_place(d.entity, place)?;
        let alive = !run.stage.down(u, unit.alive());
        if alive != d.alive {
            world.set_anim_flag(d.entity, "dead", !alive)?;
            d.alive = alive;
        }
    }
    Ok(())
}

/// The camera follows the copy and keeps those it aims at in view: from
/// behind and a little to the right, over the shoulder.
fn aim(run: &mut Run, dt: f32) {
    let host = run.drill.host();
    let fight = host.fight();
    let Some(me) = host.player(run.drill.tester()) else { return };
    let feet = Vec3::from_array(me.feet);
    let cast = run.drill.cast();
    let others: Vec<Vec3> = (cast.foes.iter().chain(&cast.friends))
        .map(|u| Vec3::from_array(fight.unit(*u).pos()))
        .collect();
    if run.drill.shows_appearance() {
        // From the side, a whole procession stays visible behind its owner.
        run.eye = feet + Vec3::new(4.4, 2.0, 2.4);
        run.target = feet + Vec3::new(0.0, 0.9, -0.8);
        return;
    }
    let (eye, target) = shot(feet, &others);
    let k = 1.0 - (-dt * 3.0).exp();
    run.eye += (eye - run.eye) * k;
    run.target += (target - run.target) * k;
}

/// Metres the eye keeps from the room's walls and ceiling.
const WALL_CLEAR: f32 = 0.6;

/// Where the camera stands and looks for the copy at `feet` and those it
/// aims at: behind it and a little to the right, farther back the farther
/// they stand. Always inside the room: where the wall behind the copy stops
/// it going back (a spell used from 9 m off), it rises instead, so the
/// picture still holds the copy and the dummies, never the back of a wall.
fn shot(feet: Vec3, others: &[Vec3]) -> (Vec3, Vec3) {
    use crate::dojo_room::{CEILING, X0, X1, Z0, Z1};
    let middle = if others.is_empty() {
        feet + Vec3::Z * 2.0
    } else {
        let sum: Vec3 = others.iter().copied().sum();
        (feet + sum / others.len() as f32) * 0.5
    };
    let reach = others.iter().map(|p| p.distance(feet)).fold(3.0, f32::max);
    let back = 3.5 + reach * 0.45;
    let at = Vec3::from_array(DOJO_AT);
    let want = Vec3::new(feet.x + 1.4, feet.y + 2.2 + reach * 0.12, feet.z - back);
    let z = want.z.clamp(at.z + Z0 + WALL_CLEAR, at.z + Z1 - WALL_CLEAR);
    let lost = (z - want.z).max(0.0);
    let eye = Vec3::new(
        want.x.clamp(at.x + X0 + WALL_CLEAR, at.x + X1 - WALL_CLEAR),
        (want.y + lost * 0.6).clamp(at.y + 0.5, at.y + CEILING - WALL_CLEAR),
        z,
    );
    (eye, middle + Vec3::Y * 1.0)
}

/// Numbers, names and health bars over the picture, in design units.
fn marks(world: &World, run: &Run, others: &Others, pets: &Pets, (w, h): (f32, f32)) -> Vec<Mark> {
    // A combat bar floats above a small costume and obscures orbiting followers.
    if run.drill.shows_appearance() { return vec![]; }
    let host = run.drill.host();
    let fight = host.fight();
    let head = |u: UnitId| -> Option<Vec3> {
        let e = run.dummies.get(&u).map(|d| (d.entity, 2.05)).or_else(|| others.body_of(u))?;
        let at = world.world_transform(e.0).ok()?.w_axis.truncate();
        Some(at + Vec3::Y * (e.1 + 0.15))
    };
    let mut out = vec![];
    let cast = run.drill.cast();
    let me = host.player(run.drill.tester()).map(|p| p.unit);
    let summoned: Vec<_> = me.into_iter().flat_map(|m| fight.pets_of(m))
        .filter(|&id| fight.unit(id).pet_kind().is_some()).collect();
    for u in cast.foes.iter().chain(&cast.friends).chain(me.iter()).chain(&summoned) {
        let at = if summoned.contains(u) {
            let p = Vec3::from_array(fight.unit(*u).pos());
            pets.model(*u).map(|_| p + Vec3::Y * 1.8)
        } else {
            head(*u)
        };
        let Some(p) = at.and_then(|a| world.screen_view_point(a, w, h)) else { continue };
        let max = fight.max_hp(*u).max(1.0);
        let unit = fight.unit(*u);
        let color = if cast.foes.contains(u) {
            Color32::from_rgb(255, 150, 130)
        } else {
            Color32::from_rgb(170, 215, 255)
        };
        let asleep = unit.statuses(fight.time())
            .find(|(s, _, _, _)| s.cc == Some(solvane_rules::data::Cc::Mez));
        out.push(Mark {
            at: pos2(p.x, p.y),
            // A friend on the bench is a party member drawn as a dummy.
            text: if !run.dummies.contains_key(u) {
                unit.sheet().name.clone()
            } else if let Some((_, left, _, _)) = asleep.filter(|_| run.drill.practicing()) {
                let selected = me.is_some_and(|m| fight.unit(m).target() == Some(*u));
                let prefix = if selected { "Selected · " } else { "" };
                format!("{prefix}Asleep · {left:.1}s")
            } else if run.drill.practicing() && me.is_some_and(|m| fight.unit(m).target() == Some(*u)) {
                "Selected dummy".into()
            } else {
                "Training dummy".into()
            },
            color,
            bar: Some(unit.hp() / max),
            alpha: 1.0,
        });
    }
    for n in &run.numbers {
        let Some(top) = head(n.unit) else { continue };
        let t = n.age / NUMBER_S;
        let a = top + Vec3::Y * (0.35 + t * 0.8);
        let Some(p) = world.screen_view_point(a, w, h) else { continue };
        out.push(Mark {
            at: pos2(p.x, p.y),
            text: n.text.clone(),
            color: n.color,
            bar: None,
            alpha: (1.0 - t).clamp(0.0, 1.0).sqrt(),
        });
    }
    out
}

/// A band round the dummy's middle: the sign of a friend.
fn sash_mesh() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let blue = rgb(40, 90, 200);
    let (rx, rz, half) = (0.53_f32, 0.27_f32, 0.07_f32);
    let n = 24;
    let mut ring = vec![];
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        let lo = m.add_point(Vec3::new(c * rx, -half, s * rz))?;
        let hi = m.add_point(Vec3::new(c * rx, half, s * rz))?;
        m.set_point_color(lo, blue)?;
        m.set_point_color(hi, blue)?;
        ring.push((lo, hi));
    }
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        // Outward, counter-clockwise seen from outside.
        m.add_quad(a.0, a.1, b.1, b.0)?;
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dojo_room::{CEILING, X0, X1, Z0, Z1};

    /// Mesmerize, any spell used from 9 m off: the camera went back behind
    /// the room's back wall and the pane showed the wall (Arnd 2026-12-21).
    #[test]
    fn the_dojo_camera_stays_inside_the_room() {
        let at = Vec3::from_array(DOJO_AT);
        let p = |ahead: f32, right: f32| at + Vec3::new(right, 0.0, ahead);
        let scenes: [(Vec3, Vec<Vec3>); 5] = [
            (p(0.0, 0.0), vec![p(9.0, 0.0)]),
            (p(0.0, 0.0), vec![p(9.0, 0.0), p(10.0, -2.6)]),
            (p(0.0, 0.0), vec![p(9.0, 0.0), p(10.0, -2.6), p(10.0, 2.6)]),
            (p(7.5, 0.0), vec![p(9.0, 0.0)]),
            (p(0.0, 0.0), vec![]),
        ];
        for (feet, others) in scenes {
            let (eye, target) = shot(feet, &others);
            let l = eye - at;
            assert!(
                l.x > X0 && l.x < X1 && l.z > Z0 && l.z < Z1 && l.y > 0.0 && l.y < CEILING,
                "{feet:?} {others:?}: eye at {l:?} is outside the room"
            );
            assert!(target.z > eye.z, "it looks ahead, at the bench");
        }
    }
}
