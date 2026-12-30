//! Other players' bodies (co-op, alpha M6): the guests on the host's
//! screen, and on a guest's screen the host and the other guests.
//!
//! Each is drawn the way a player's own body is: their people's base in
//! their look (or the default player for the demo character), their class's
//! combat clips, what they wear and hold. Their clips are baked on a thread
//! (a second or two), so a friend arriving never stalls the frame; the body
//! appears when it is ready. It stands where the world last saw the player
//! and runs there between ticks ([`crate::host::Host::seen_player`],
//! `host_net::follow`).

use crate::bodies::{player_rig_as, Arms, PlayerRig};
use crate::character::Base;
use crate::clips::ClipBook;
use crate::held::{stow::hands_busy, Bearer, Held};
use crate::host::Host;
use crate::intent::PlayerId;
use crate::items_look::ItemLooks;
use crate::outfit::Wardrobe;
use engine::prelude::*;
use solvane_rules::fight::FightEvent;
use solvane_rules::{Rules, UnitId};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use thirteenth_hour::ArchSite;

/// Compare both pending and visible bodies without copying character data each frame.
struct Appearance {
    unit: UnitId,
    people: Option<String>,
    illusion: bool,
}

impl Appearance {
    fn matches(&self, p: &crate::host::Avatar, rules: &Rules) -> bool {
        let disguise = p.disguise(rules);
        let people = p
            .look
            .as_ref()
            .map(|l| disguise.unwrap_or(&l.people));
        self.unit == p.unit
            && self.people.as_deref() == people
            && self.illusion == disguise.is_some()
    }
}

/// What the thread makes for one player (or a copy of a body already drawn).
struct Built {
    appearance: Appearance,
    wardrobe: Option<Wardrobe>,
    /// The dressed model to start in (a copy's; None: the bare rig model,
    /// dressed once the wardrobe is).
    dressed: Option<Arc<AnimatedModel>>,
    rig: PlayerRig,
    scale: f32,
    face: Vec<(String, f32)>,
    height_m: f32,
}

/// A body already drawn (the player's own), handed over whole for a
/// second body of the same character ([`Others::offer`]): nothing is baked
/// or dressed again, so it appears in the frame it is asked for, dressed.
pub struct BodyCopy {
    /// [`PlayerRig::copy`] of the drawn body's rig.
    pub rig: PlayerRig,
    /// [`Wardrobe::share`] of the drawn body's wardrobe.
    pub wardrobe: Option<Wardrobe>,
    /// The model the drawn body wears now (dressed, or the bare rig model).
    pub dressed: Arc<AnimatedModel>,
    pub scale: f32,
    pub face: Vec<(String, f32)>,
    pub height_m: f32,
}

/// One other player's body.
struct Other {
    expression: crate::face::Face,
    entity: EntityId,
    rig: PlayerRig,
    scale: f32,
    face: Vec<(String, f32)>,
    height_m: f32,
    appearance: Appearance,
    wardrobe: Option<Wardrobe>,
    held: Held,
    feet: Vec3,
    heading: crate::bodies::heading::Heading,
    /// Against what the heading is read: its up in the palace's arch and in
    /// Ada's room, and up as everywhere outside.
    up: Vec3,
    tilt: crate::bodies::tilt::Tilt,
    rise: crate::bodies::aloft::Seen,
    swing_n: usize,
    casting: crate::ability_pose::AbilityPose,
}

impl Other {
    /// On the palace's walls: straight on to where they were seen, over the
    /// curves, at the pace of [`crate::host::follow`], and turned as the
    /// surface turns. False on ordinary ground, where the caller moves them.
    fn over_walls(&mut self, arch: Option<ArchSite>, seen: Vec3, yaw: f32, speed: f32, dt: f32) -> bool {
        let stands = |p: Vec3| arch.and_then(|a| a.up_at(p));
        let off = seen - self.feet;
        let far = off.length();
        let sent = stands(seen).filter(|_| far < crate::host::FOLLOW_JUMP_M && dt > 0.0);
        let Some(sent) = sent else {
            self.up = Vec3::Y;
            return false;
        };
        let pace = (far / 0.075).max(speed).min(far / dt);
        self.feet += off.normalize_or_zero() * pace * dt;
        let up = stands(self.feet).unwrap_or(Vec3::Y);
        self.heading.carry(thirteenth_hour::carried(self.up, up));
        self.heading.turn(yaw + thirteenth_hour::carried(sent, up), dt);
        self.up = up;
        true
    }

    /// What the hands do this frame: the ability being shown (a bow's
    /// draw held or loosed) and what they hold.
    fn hands(&mut self, world: &mut World, host: &Host, p: &crate::host::Avatar, stowed: bool) -> EngineResult<()> {
        self.casting.tick(world, self.entity, &self.rig, host.fight().time())?;
        self.rig.take_up(world, self.entity, crate::held::base_in_hand(host, p))?;
        let holds = self.rig.holds_now(host.fight().fights_close(p.unit));
        let clothed = self.wardrobe.as_ref().and_then(|w| w.dressed()).unwrap_or_else(|| self.rig.model.clone());
        let bearer = Bearer { model: &self.rig.model, clothed: &clothed, holds, stowed };
        self.held.sync(world, self.entity, bearer, host, p)
    }

    fn drawn_height(&self) -> f32 {
        self.height_m + self.rig.saddle_lift(self.scale)
    }

    fn sync_label(&self, world: &mut World, name: &str, up: Vec3) -> EngineResult<()> {
        // Over the head, wherever that is (in the arch it may hang down).
        let above = (self.drawn_height() + 0.3) * up.y;
        if let Some(label) = world.label(self.entity) {
            if label.above == above && label.text == name {
                return Ok(());
            }
        }
        world.set_label(
            self.entity,
            Label::new(name)
                .size(15.0)
                .color(rgb(150, 210, 255))
                .above(above)
                .max_distance(60.0),
        )
    }

    fn despawn(mut self, world: &mut World) {
        self.held.clear(world);
        self.rig.clear_mount(world);
        world.despawn(self.entity);
    }
}

/// Every other player's body.
pub struct Others {
    root: PathBuf,
    book: Arc<ClipBook>,
    looks: ItemLooks,
    bodies: BTreeMap<PlayerId, Other>,
    building: BTreeMap<PlayerId, Receiver<Result<Built, String>>>,
    /// Bodies handed over ready ([`Others::offer`]), drawn in the next update.
    copies: BTreeMap<PlayerId, Built>,
    /// Bodies made so far (for reports).
    pub made: u32,
    /// The palace's inverted arch, where a friend may stand on the wall or
    /// overhead ([`Others::update`]).
    arch: Option<ArchSite>,
}

impl Others {
    pub fn new(root: &Path, book: ClipBook, looks: ItemLooks) -> Self {
        Others {
            root: root.to_path_buf(),
            book: Arc::new(book),
            looks,
            bodies: BTreeMap::new(),
            building: BTreeMap::new(),
            copies: BTreeMap::new(),
            made: 0,
            arch: None,
        }
    }

    /// How many other players are drawn now.
    pub fn count(&self) -> usize {
        self.bodies.len()
    }

    /// The body of player unit `unit`, if drawn: its entity and height.
    pub fn body_of(&self, unit: UnitId) -> Option<(EntityId, f32)> {
        self.bodies
            .values()
            .find(|o| o.appearance.unit == unit)
            .map(|o| (o.entity, o.drawn_height()))
    }

    /// Every drawn body: unit, entity, height.
    pub fn units(&self) -> Vec<(UnitId, EntityId, f32)> {
        self.bodies
            .values()
            .map(|o| (o.appearance.unit, o.entity, o.drawn_height()))
            .collect()
    }

    /// Whether `who` has no body yet, drawn or on its way.
    pub fn lacks(&self, who: PlayerId) -> bool {
        !self.bodies.contains_key(&who)
            && !self.building.contains_key(&who)
            && !self.copies.contains_key(&who)
    }

    /// Draws `who` of `host` in a copy of a body already drawn (the
    /// player's own, for the dojo's copy) in place of making one on a
    /// thread. The copy must show what `who` looks like: no illusion.
    pub fn offer(&mut self, rules: &Rules, host: &Host, who: PlayerId, copy: BodyCopy) -> EngineResult<()> {
        let Some(p) = host.player(who) else {
            return Ok(());
        };
        if p.disguise(rules).is_some() {
            return Err(EngineError::InvalidValue(format!(
                "{} wears an illusion: their body cannot be copied", p.name
            )));
        }
        let appearance = Appearance {
            unit: p.unit,
            people: p.look.as_ref().map(|l| l.people.clone()),
            illusion: false,
        };
        self.copies.insert(
            who,
            Built {
                appearance,
                wardrobe: copy.wardrobe,
                dressed: Some(copy.dressed),
                rig: copy.rig,
                scale: copy.scale,
                face: copy.face,
                height_m: copy.height_m,
            },
        );
        Ok(())
    }

    fn start(&mut self, rules: &'static Rules, host: &Host, who: PlayerId) -> EngineResult<()> {
        let Some(p) = host.player(who) else {
            return Ok(());
        };
        let class = rules
            .class(&p.kit.class)
            .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
        let arms = Arms::of(rules, &self.book, &p.kit.class)?;
        let mut look = p.look.clone();
        let disguise = p.disguise(rules);
        if let (Some(l), Some(people)) = (&mut look, disguise) {
            people.clone_into(&mut l.people);
        }
        let appearance = Appearance {
            unit: p.unit,
            people: look.as_ref().map(|l| l.people.clone()),
            illusion: disguise.is_some(),
        };
        let (root, book) = (self.root.clone(), self.book.clone());
        let (tx, rx) = channel();
        engine::parallel::spawn_background("remote player body", move || {
            let made = (|| -> EngineResult<Built> {
                let base = look
                    .as_ref()
                    .map(|l| Base::find(&root, &l.people, l.look.body))
                    .transpose()?;
                // An illusion shows a plain member of that people.
                let look = match (look, &base) {
                    (Some(mut l), Some(b)) if appearance.illusion => {
                        l.look = crate::illusion_body::illusion_look(b, &l.look);
                        Some(l)
                    }
                    (l, _) => l,
                };
                let character = base.as_ref().zip(look.as_ref().map(|l| &l.look));
                let rig = player_rig_as(&root, &book, &arms, &class.abilities, character)?;
                let (scale, face, height_m) = match (&base, &look) {
                    (Some(b), Some(l)) => (
                        b.scale(&l.look),
                        crate::character::face_weights(b, &l.look),
                        l.look.height_m,
                    ),
                    _ => (1.0, vec![], 1.8),
                };
                Ok(Built {
                    appearance,
                    wardrobe: rig.wardrobe(),
                    dressed: None,
                    rig,
                    scale,
                    face,
                    height_m,
                })
            })();
            let _ = tx.send(made.map_err(|e| e.to_string()));
        })
        .expect("start the remote player body thread");
        self.building.insert(who, rx);
        Ok(())
    }

    /// Once a frame: bodies for players who came, gone for those who left,
    /// each moved, dressed and animated as the world last saw them. `me` is
    /// this screen's own player (drawn by the game itself).
    pub fn update(
        &mut self,
        world: &mut World,
        rules: &'static Rules,
        host: &Host,
        me: PlayerId,
        arch: Option<ArchSite>,
        dt: f32,
    ) -> EngineResult<()> {
        self.arch = arch;
        self.update_shown(world, rules, host, &|w| w != me, dt)
    }

    /// [`Self::update`] for the players `shown` picks (the ability dialog's
    /// dojo draws only the player's copy of its host).
    pub fn update_shown(
        &mut self,
        world: &mut World,
        rules: &'static Rules,
        host: &Host,
        shown: &dyn Fn(PlayerId) -> bool,
        dt: f32,
    ) -> EngineResult<()> {
        let others: Vec<PlayerId> = host
            .players()
            .map(|(w, _)| w)
            .filter(|w| shown(*w))
            .collect();
        // Gone: their bodies go.
        let gone: Vec<PlayerId> = self
            .bodies
            .keys()
            .chain(self.building.keys())
            .chain(self.copies.keys())
            .filter(|w| !others.contains(w))
            .copied()
            .collect();
        for w in gone {
            if let Some(o) = self.bodies.remove(&w) {
                o.despawn(world);
            }
            self.building.remove(&w);
            self.copies.remove(&w);
        }
        for w in &others {
            if let (Some(o), Some(p)) = (self.bodies.get(w), host.player(*w)) {
                // A seat taken by someone else, or an illusion that began
                // or faded: a new body.
                if !o.appearance.matches(p, rules) {
                    if let Some(o) = self.bodies.remove(w) {
                        o.despawn(world);
                    }
                }
            }
            if self.lacks(*w) {
                self.start(rules, host, *w)?;
            }
        }
        self.adopt_ready(world, rules, host)?;
        // Each body: where the world saw it, dressed, animated.
        for (w, o) in self.bodies.iter_mut() {
            let (Some(p), Some((feet, yaw, speed))) = (host.player(*w), host.seen_player(*w))
            else {
                continue;
            };
            let order = crate::host::follow(o.feet.to_array(), feet, yaw, speed, dt);
            let from = o.feet;
            if !o.over_walls(self.arch, feet.into(), yaw, speed, dt) {
                let mut f = order.teleport.map_or(o.feet, Vec3::from_array);
                f.x += order.velocity[0] * dt;
                f.z += order.velocity[2] * dt;
                // Height: towards where it was seen (the owner's own ground).
                f.y += (feet[1] - f.y) * (1.0 - (-dt * 12.0).exp());
                if order.teleport.is_some() {
                    f.y = feet[1];
                }
                o.feet = f;
                o.heading.turn(yaw, dt);
            }
            let (f, up) = (o.feet, o.up);
            let rose_mps = (f - from).dot(up) / dt.max(1e-3);
            let u = host.fight().unit(p.unit);
            // Afloat as Engine floats a swimmer of this size (its Swim).
            let swim = engine::physics::Swim::for_height(1.8 * o.scale);
            let level = world.water_level_at(f.x, f.y, f.z);
            let water = crate::bodies::Afloat {
                swimming: level.is_some_and(|l| l - f.y > swim.float_depth - 0.15),
                under: level.is_some_and(|l| f.y + swim.eye_height < l),
            };
            // A diver lies along the way they go, as at home.
            let way = Vec3::new(order.velocity[0], rose_mps, order.velocity[2]);
            o.tilt.follow(way, water.under && u.alive() && order.teleport.is_none(), dt);
            let speed = if water.under { o.tilt.mps() } else { speed };
            let mut place = Place::new(f.x, f.y, f.z)
                .with_yaw_deg(o.heading.deg())
                .with_pitch_deg(o.tilt.pitch_deg())
                .with_scale(o.scale * crate::forms::costume_scale(host.fight(), p.unit));
            if up != Vec3::Y {
                place = place.with_rotation(thirteenth_hour::standing(up, o.heading.deg()));
            }
            world.set_place(o.entity, place)?;
            o.rig.stand_on(world, o.entity, up)?;
            o.rig.ride(world, o.entity, p.ride, speed)?;
            o.sync_label(world, &p.name, up)?;
            let wall = crate::bodies::OnWall {
                climbing: p.climb.climbing,
                mantling: p.climb.mantling,
                up_mps: if p.climb.climbing { rose_mps } else { 0.0 },
                right_mps: 0.0,
                step: p.climb.step,
            };
            let rose_mps = if order.teleport.is_some() { 0.0 } else { rose_mps };
            let air = o.rise.follow(!p.grounded, rose_mps, dt);
            o.rig.drive(
                world,
                o.entity,
                speed,
                p.forward < 0.0,
                u.engaged(),
                !u.alive(),
                water,
                wall,
                air,
                u.meditating(),
            )?;
            if let Some(wd) = o.wardrobe.as_mut() {
                if wd.sync(world, o.entity, rules, &self.looks, &p.inventory)? {
                    for (m, v) in &o.face {
                        let _ = world.set_morph_weight(o.entity, m, *v);
                    }
                }
            }
            let activity = if world.camera().eye().distance_squared(f) < 16.0 * 16.0 {
                crate::face::Activity::in_game(!u.alive(), u.engaged(), u.meditating(), false)
            } else {
                crate::face::Activity::Still
            };
            let persona = p.look.as_ref().map(|l| l.look.persona).unwrap_or_default();
            o.expression.update(world, o.entity, dt, persona, activity)?;
            o.hands(world, host, p, hands_busy(water, wall, u.engaged()))?;
        }
        Ok(())
    }

    /// Copies handed over become bodies at once; finished bakes become
    /// bodies (one a frame, all at once in a verify run).
    fn adopt_ready(&mut self, world: &mut World, rules: &'static Rules, host: &Host) -> EngineResult<()> {
        for (w, b) in std::mem::take(&mut self.copies) {
            self.adopt(world, rules, host, w, b)?;
        }
        let ready: Vec<PlayerId> = self.building.keys().copied().collect();
        for w in ready {
            let got = match self.building.get(&w).map(|rx| rx.try_recv()) {
                Some(Ok(r)) => r,
                Some(Err(std::sync::mpsc::TryRecvError::Empty)) => continue,
                _ => Err("the body thread stopped".to_string()),
            };
            self.building.remove(&w);
            let b = got.map_err(|e| {
                EngineError::InvalidValue(format!("another player's body could not be made: {e}"))
            })?;
            // Spread simultaneous joins across frames, as for townsfolk.
            if self.adopt(world, rules, host, w, b)? && !world.is_verifying() {
                break;
            }
        }
        Ok(())
    }

    /// `b` drawn as `w`'s body where the world saw them; false if they are
    /// gone or look otherwise now (made again next frame).
    fn adopt(&mut self, world: &mut World, rules: &'static Rules, host: &Host, w: PlayerId, b: Built) -> EngineResult<bool> {
        let Some((feet, yaw, _)) = host.seen_player(w) else {
            return Ok(false);
        };
        let Some(p) = host.player(w) else { return Ok(false) };
        // A seat or illusion may have changed during the bake. Rebuild next frame.
        if !b.appearance.matches(p, rules) {
            return Ok(false);
        }
        let at = Vec3::from_array(feet);
        let copied = b.dressed.is_some();
        let e = world.spawn_animated_shared(
            b.dressed.unwrap_or_else(|| b.rig.model.clone()),
            Place::new(at.x, at.y, at.z)
                .with_yaw_deg(yaw)
                .with_scale(b.scale),
        )?;
        for (m, v) in &b.face {
            world.set_morph_weight(e, m, *v)?;
        }
        world.set_anim_graph(e, b.rig.graph())?;
        world.set_foot_ik(e, Some(FootIk::default()))?;
        self.made += 1;
        if copied {
            crate::gnote!("solvane: {} is drawn (a copy of the drawn body)", p.name);
        } else {
            crate::gnote!(
                "solvane: {} is drawn ({} clips baked in {:.1} s)",
                p.name,
                b.rig.baked,
                b.rig.bake_s
            );
        }
        self.bodies.insert(
            w,
            Other {
                entity: e,
                rig: b.rig,
                scale: b.scale,
                face: b.face,
                expression: crate::face::Face::new(p.look.as_ref().map_or(0, |l| l.look.face_seed)),
                height_m: b.height_m,
                appearance: b.appearance,
                wardrobe: b.wardrobe,
                held: Held::new(&self.root, self.looks.clone()),
                feet: at,
                heading: crate::bodies::heading::Heading::new(yaw),
                up: Vec3::Y,
                tilt: Default::default(),
                rise: Default::default(),
                swing_n: 0,
                casting: Default::default(),
            },
        );
        Ok(true)
    }

    pub fn speak(&mut self, who: PlayerId) {
        if let Some(o) = self.bodies.get_mut(&who) {
            o.expression.speak();
        }
    }

    pub fn hit(&mut self, host: &Host, unit: UnitId, damage: f32) {
        if let Some(o) = self.bodies.values_mut().find(|o| o.appearance.unit == unit) {
            o.expression.hit(damage, host.fight().max_hp(unit));
        }
    }

    /// Swings and casts of other players start their clips at once (as the
    /// game does for its own player).
    /// `host` says who fights at close quarters (a ranger's blade swings).
    pub fn on_fight_event(&mut self, world: &mut World, host: &Host, fe: &FightEvent) -> EngineResult<()> {
        let unit = match fe {
            FightEvent::Swing { unit, .. }
            | FightEvent::CastStarted { unit, .. }
            | FightEvent::Used { unit, .. }
            | FightEvent::CastStopped { unit, .. }
            | FightEvent::Interrupted { unit, .. } => *unit,
            _ => return Ok(()),
        };
        let Some(o) = self.bodies.values_mut().find(|o| o.appearance.unit == unit) else {
            return Ok(());
        };
        match fe {
            FightEvent::Swing { .. } if !o.rig.swings.is_empty() => {
                let swings = o.rig.swings_now(host.fight().fights_close(unit));
                world.anim_trigger(o.entity, &swings[o.swing_n % swings.len()])?;
                o.swing_n += 1;
            }
            FightEvent::Swing { .. } => {}
            _ => o.casting.on_event(world, o.entity, &o.rig, fe, host.fight().time())?,
        }
        Ok(())
    }
}
