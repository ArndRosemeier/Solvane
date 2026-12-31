//! What a few people do at their posts all day (`gesture` of a giver in
//! `data/townsfolk.json`). The rule of the game is a plain idle; the ghosts of
//! the Palace of the Thirteenth Hour died at their work and go on with it.
//! They stop and turn to whoever talks to them, then take it up again.

use super::laps::{Laps, Swimmer, Way, CLIPS as SWIMS};
use super::{bake_poses, BuiltGiver, FolkSpec, Giver, GiverLook};
use crate::bodies::heading::Heading;
use crate::clipbake::gesture::{check_keys, keyed, Made};
use crate::clipbake::{lay_in_water, InWater};
use engine::anim::sample_joint_matrices;
use engine::prelude::*;
use serde::Deserialize;
use solvane_base::flat;
use solvane_rules::quests::QuestLog;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Seconds from the work to listening and back.
const TURNS_S: f32 = 0.45;
/// Things handled are moved only this near the eye.
const SEEN_M: f32 = 70.0;
/// The clips of whoever sits: their seat is made for the base's height.
const SEATED: [&str; 4] = ["bench sit", "bench drink", "bench eat", "bench craft"];

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Gesture {
    /// A clip of the libraries or of `made`, over and over.
    #[serde(default = "idle")]
    pub clip: String,
    /// What they stand in while somebody talks to them.
    #[serde(default = "idle")]
    pub listens: String,
    /// Whoever sits turns only the head.
    #[serde(default)]
    pub seated: bool,
    /// Where they do it, from their post: to its left, up, ahead (m), and
    /// how far they turn to their left there.
    #[serde(default)]
    pub at: [f32; 4],
    #[serde(default)]
    pub things: Vec<Thing>,
    /// They swim round their room instead.
    #[serde(default)]
    pub swims: Option<Laps>,
    /// What they do once the player who looks has done a quest.
    #[serde(default)]
    pub after: Option<Box<After>>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct After {
    pub quest: String,
    pub gesture: Gesture,
}

/// Something they have in the hand or beside them. Places and turns are as
/// the body stands (to its left, up, ahead; pitch, yaw, roll) when a round of
/// the gesture begins, in metres and degrees.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Thing {
    /// A model under `game/assets/props`, without `.glb`.
    pub model: String,
    /// The bone that carries it from there on. Without one it stays beside them.
    #[serde(default)]
    pub bone: Option<String>,
    pub at: [f32; 3],
    #[serde(default)]
    pub turn: [f32; 3],
    #[serde(default = "whole")]
    pub size: [f32; 3],
    /// The point of the model that is there and that it turns about.
    #[serde(default)]
    pub pivot: [f32; 3],
    /// Another frame its places are counted from, as the body stands: to its
    /// left, up, ahead; pitch, yaw, roll (the slope of a lectern).
    #[serde(default)]
    pub on: [f32; 6],
    /// They hold it: it goes along when they turn to somebody.
    #[serde(default)]
    pub carried: bool,
    /// One bumps into it.
    #[serde(default)]
    pub solid: bool,
    /// `[second, left, up, ahead, pitch, yaw, roll]`: where they move it.
    #[serde(default)]
    pub moves: Vec<Vec<f32>>,
    /// `[second, wide, high, deep]`: how it gives way under the hands.
    #[serde(default)]
    pub gives: Vec<Vec<f32>>,
}

fn idle() -> String {
    "idle".into()
}

fn whole() -> [f32; 3] {
    [1.0; 3]
}

impl Gesture {
    /// This one and the one that may follow it.
    fn all(&self) -> impl Iterator<Item = &Gesture> {
        std::iter::once(self).chain(self.after.iter().map(|a| &a.gesture))
    }

    fn clips(&self) -> impl Iterator<Item = &str> {
        let swims = self.swims.iter().flat_map(|_| SWIMS);
        [self.clip.as_str(), self.listens.as_str()].into_iter().chain(swims)
    }

    fn check(&self, made: &BTreeMap<String, Made>) -> Result<(), String> {
        let round = made.get(&self.clip).map(|m| m.seconds);
        for thing in &self.things {
            let seconds = round.unwrap_or(f32::MAX);
            let keys = check_keys(&thing.moves, 7, seconds).and_then(|()| check_keys(&thing.gives, 4, seconds));
            keys.map_err(|e| format!("{}: {e}", thing.model))?;
            if round.is_none() && !(thing.moves.is_empty() && thing.gives.is_empty()) {
                return Err(format!("{} moves to the time of {}, which is not one of `made`", thing.model, self.clip));
            }
        }
        if let Some(laps) = &self.swims {
            laps.check()?;
        }
        match &self.after {
            Some(after) if after.gesture.after.is_some() => Err("only one gesture can follow another".into()),
            Some(after) => after.gesture.check(made),
            None => Ok(()),
        }
    }
}

impl GiverLook {
    /// All the clips they need.
    pub(super) fn clips<'a>(&'a self, spec: &'a FolkSpec) -> impl Iterator<Item = String> + 'a {
        let work = self.gesture.iter().flat_map(Gesture::all).flat_map(Gesture::clips).map(String::from);
        std::iter::once(spec.clip_of(&self.pose)).chain(work)
    }

    pub(super) fn sits(&self, spec: &FolkSpec) -> bool {
        // (A made clip sits as the one it is made on.)
        self.clips(spec).any(|c| SEATED.contains(&spec.made.get(&c).map_or(c.as_str(), |m| m.body.as_str())))
    }

    pub(super) fn things(&self) -> impl Iterator<Item = &str> {
        self.gesture.iter().flat_map(Gesture::all).flat_map(|g| &g.things).map(|t| t.model.as_str())
    }
}

impl FolkSpec {
    /// How far from their post somebody's gesture can take them (m), for those
    /// it does: the host lets one talk to them there.
    pub fn roams(&self) -> BTreeMap<String, f32> {
        // (They glide on a little, and the big ones reach farther.)
        const SPARE_M: f32 = 1.0;
        let far = |g: &Gesture| g.swims.as_ref().map_or(g.at[0].hypot(g.at[2]), Laps::roams_m);
        (self.givers.iter())
            .filter_map(|(id, look)| {
                let first = look.gesture.as_ref()?;
                let m = first.after.as_ref().map_or(0.0, |a| far(&a.gesture)).max(far(first));
                (m > 0.0).then(|| (id.clone(), m + SPARE_M))
            })
            .collect()
    }

    pub(super) fn check_gestures(&self) -> Result<(), String> {
        for (name, made) in &self.made {
            made.check().map_err(|e| format!("made {name}: {e}"))?;
        }
        for (id, look) in &self.givers {
            if let Some(gesture) = &look.gesture {
                gesture.check(&self.made).map_err(|e| format!("giver {id}: {e}"))?;
            }
        }
        Ok(())
    }
}

pub(super) fn model_file(name: &str) -> PathBuf {
    crate::pockets::props_dir().join(format!("{name}.glb"))
}

/// Reads what these people handle. On the dressing thread.
pub(crate) fn load_things<'a>(names: impl Iterator<Item = &'a str>) -> Result<BTreeMap<String, PreparedMesh>, String> {
    let names: BTreeSet<&str> = names.collect();
    names
        .into_iter()
        .map(|name| {
            let mesh = crate::material_assets::mesh(model_file(name), &crate::pockets::props_dir()).map_err(|e| format!("{name}: {e}"))?;
            Ok((name.to_string(), mesh.prepare()))
        })
        .collect()
}

/// Puts the clips `wanted` on a body: the libraries', then what is made of them.
pub(super) fn bake(model: &mut AnimatedModel, assets: &Path, spec: &FolkSpec, wanted: &BTreeSet<String>) -> Result<(), String> {
    let made: Vec<_> = wanted.iter().filter_map(|c| spec.made.get_key_value(c)).collect();
    let mut parts: BTreeSet<String> = wanted.iter().filter(|c| !spec.made.contains_key(*c)).cloned().collect();
    parts.extend(made.iter().flat_map(|(_, m)| m.parts().cloned()));
    parts.remove("idle");
    bake_poses(model, assets, &parts)?;
    for name in SWIMS.iter().filter(|c| wanted.contains(**c)) {
        // (Nobody swims at a surface here: the hips are the middle of it all.)
        lay_in_water(model, name, InWater::Dives, 0.0)?;
        model.smooth_clip(name, true).map_err(|e| e.to_string())?;
    }
    for (name, made) in made {
        crate::clipbake::gesture::gesture(model, name, made)?;
    }
    Ok(())
}

/// Who looks on and who talks, this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Onlooker<'a> {
    pub dt: f32,
    /// The world's clock.
    pub now_s: f64,
    /// The player here.
    pub feet: Option<Vec3>,
    /// Whom they talk to.
    pub talks_to: Option<&'a str>,
    pub quests: Option<&'a QuestLog>,
    /// Nobody can see them yet: they rush to where the world's clock has them.
    pub unseen: bool,
}

/// One of them at work.
pub(super) struct Work {
    body: EntityId,
    /// After the quest.
    later: bool,
    things: Vec<EntityId>,
    /// The post's frame, and that of the place where they do it.
    post: Mat4,
    place: Mat4,
    home_deg: f32,
    scale: f32,
    heading: Heading,
    listens: bool,
    /// How far into the clip they are, and how long a round of it takes.
    phase_s: f32,
    round_s: f32,
    /// How much of what they handle is in hand, 0 while it lies.
    busy: f32,
    swims: Option<Swimmer>,
}

/// Where a thing is, in the frame of the place where they do it.
fn thing_place(thing: &Thing, second: f32, seconds: f32, busy: f32) -> Mat4 {
    let of = |keys: &[Vec<f32>], n: usize, still: f32| {
        if keys.is_empty() {
            return still;
        }
        let rest = keyed(keys, n, 0.0, seconds);
        rest + (keyed(keys, n, second, seconds) - rest) * busy
    };
    let m = |n: usize| of(&thing.moves, n, if n < 4 { thing.at[n - 1] } else { thing.turn[n - 4] });
    let g = |n: usize| of(&thing.gives, n, 1.0) * thing.size[n - 1];
    let stands = |x, y, z, [pitch, yaw, roll]: [f32; 3]| Place::new(x, y, z).with_pitch_deg(pitch).with_yaw_deg(yaw).with_roll_deg(roll);
    let [x, y, z, pitch, yaw, roll] = thing.on;
    let at = stands(m(1), m(2), m(3), [m(4), m(5), m(6)]).with_stretch(Vec3::new(g(1), g(2), g(3)));
    stands(x, y, z, [pitch, yaw, roll]).to_matrix() * at.to_matrix() * Mat4::from_translation(-Vec3::from(thing.pivot))
}

/// A frame as the world takes it, stretched as it is.
fn placed(m: Mat4) -> Place {
    let (size, _, _) = m.to_scale_rotation_translation();
    crate::held::place_of(m).with_scale(1.0).with_stretch(size)
}

impl Work {
    fn begin(
        world: &mut World,
        post: &Giver,
        body: EntityId,
        gesture: &Gesture,
        later: bool,
        with: (&BuiltGiver, &BTreeMap<String, PreparedMesh>, &BTreeMap<String, Made>),
        see: &Onlooker,
    ) -> EngineResult<Self> {
        let (built, meshes, made) = with;
        let bad = |e: String| EngineError::InvalidValue(format!("{}: {e}", post.id));
        let f = post.feet;
        let frame = Place::new(f.x, f.y, f.z).with_yaw_deg(post.yaw_deg).with_scale(built.scale).to_matrix();
        let [x, y, z, turn] = gesture.at;
        let place = frame * Place::new(x, y, z).with_yaw_deg(turn).to_matrix();
        let home_deg = post.yaw_deg + turn;
        let clip = built.model.clips.iter().position(|c| c.name == gesture.clip).ok_or_else(|| bad(format!("no clip {}", gesture.clip)))?;
        let long = built.model.clips[clip].duration.max(0.1);
        let round_s = made.get(&gesture.clip).map_or(long, |m| m.seconds);
        let mut things = vec![];
        for thing in &gesture.things {
            let mesh = meshes.get(&thing.model).ok_or_else(|| bad(format!("no model {}", thing.model)))?;
            let at = thing_place(thing, 0.0, 1.0, 0.0);
            let id = world.place_prepared(mesh.clone(), placed(place * at))?;
            things.push(id);
            world.set_exterior(id, true)?;
            if let Some(bone) = &thing.bone {
                let sk = &built.model.skeleton;
                let joint = sk.joint_index(bone).ok_or_else(|| bad(format!("no bone {bone}")))?;
                let hand = sample_joint_matrices(&built.model, clip, 0.0)[joint] * sk.inverse_bind[joint].inverse();
                world.attach_to_bone(id, body, bone, Place::default())?;
                world.set_place(id, placed(hand.inverse() * at))?;
                world.set_passable(id, true)?;
                continue;
            }
            world.set_place(id, placed(place * at))?;
            if thing.solid {
                world.add_body(id, Body::fixed().shape(BodyShape::BoundingBox))?;
            } else {
                world.set_passable(id, true)?;
            }
        }
        let swims = gesture.swims.as_ref().map(|laps| Swimmer::new(Way::new(laps, frame), see.now_s));
        world.play_animation(body, swims.as_ref().map_or(gesture.clip.as_str(), |s| s.clip))?;
        world.set_animation_blend(body, TURNS_S)?;
        world.set_place(body, placed(place))?;
        Ok(Self {
            body, later, things, post: frame, place, home_deg, swims, round_s,
            scale: built.scale,
            heading: Heading::new(home_deg),
            listens: false,
            phase_s: 0.0,
            busy: 1.0,
        })
    }

    fn end(&mut self, world: &mut World) {
        for id in self.things.drain(..) {
            world.despawn(id);
        }
    }

    /// Where the feet of the body are, or would be.
    fn stands(&self) -> Vec3 {
        match &self.swims {
            Some(s) => s.at - Vec3::Y * 0.8 * self.scale,
            None => self.place.w_axis.truncate(),
        }
    }

    fn step(&mut self, world: &mut World, gesture: &Gesture, seconds: Option<f32>, see: &Onlooker, listens: bool) -> EngineResult<()> {
        let head = see.feet.map(|f| f + Vec3::Y * 1.6);
        if let Some(s) = &mut self.swims {
            let clip = s.clip;
            let place = s.swim(see.now_s, see.dt, see.feet, listens);
            if s.clip != clip {
                world.play_animation(self.body, s.clip)?;
            }
            world.set_animation_speed(self.body, s.pace)?;
            let near = head.filter(|h| h.distance(s.at) < 4.5);
            world.set_look_at(self.body, near.map(LookAt::at))?;
            return world.set_place(self.body, place.with_scale(self.scale));
        }
        if listens != self.listens {
            self.listens = listens;
            if gesture.listens != gesture.clip {
                world.play_animation(self.body, if listens { &gesture.listens } else { &gesture.clip })?;
                (self.phase_s, self.busy) = if listens { (self.phase_s, self.busy) } else { (0.0, 1.0) };
            }
        }
        if listens || !gesture.seated {
            let to = match see.feet.filter(|_| listens && !gesture.seated) {
                Some(feet) => flat::yaw_to(self.place.w_axis.truncate(), feet),
                None => self.home_deg,
            };
            let before = self.heading.deg();
            if self.heading.turn(to, see.dt) != before {
                let at = self.place.w_axis.truncate();
                world.set_place(self.body, Place::new(at.x, at.y, at.z).with_yaw_deg(self.heading.deg()).with_scale(self.scale))?;
            }
        }
        world.set_look_at(self.body, head.filter(|_| listens).map(LookAt::at))?;
        self.work(world, gesture, seconds, see)
    }

    /// The hands' own clock, and what they handle.
    fn work(&mut self, world: &mut World, gesture: &Gesture, seconds: Option<f32>, see: &Onlooker) -> EngineResult<()> {
        if self.listens && gesture.listens != gesture.clip {
            self.busy = (self.busy - see.dt / TURNS_S).max(0.0);
        } else {
            // A friend sees the same: they hurry or dawdle a little until
            // they are where the world's clock has them.
            let ahead = (see.now_s - f64::from(self.phase_s)).rem_euclid(f64::from(self.round_s)) as f32;
            let late = if ahead > 0.5 * self.round_s { ahead - self.round_s } else { ahead };
            let speed = match see.unseen {
                true if late < -1.0 => 16.0,
                true => 1.0 + (late * 3.0).clamp(-1.0, 15.0),
                false => 1.0 + (late * 0.1).clamp(-0.06, 0.06),
            };
            world.set_animation_speed(self.body, speed)?;
            self.phase_s += see.dt * speed;
        }
        let Some(seconds) = seconds.filter(|_| world.camera().eye().distance(self.post.w_axis.truncate()) < SEEN_M) else {
            return Ok(());
        };
        let second = self.phase_s.rem_euclid(self.round_s) / self.round_s * seconds;
        let turned = Mat4::from_rotation_y((self.heading.deg() - self.home_deg).to_radians());
        let foot = Mat4::from_translation(self.place.w_axis.truncate());
        let carried = foot * turned * foot.inverse() * self.place;
        for (thing, id) in gesture.things.iter().zip(&self.things) {
            if !(thing.moves.is_empty() && thing.gives.is_empty()) {
                let at = thing_place(thing, second, seconds, engine::ease::ease(self.busy));
                let frame = if thing.carried { carried } else { self.place };
                world.set_place(*id, placed(frame * at))?;
            }
        }
        Ok(())
    }
}

/// All who are at work, by who they are.
#[derive(Default)]
pub(super) struct Workers {
    // Mutate only via Workers::step.
    at_work: BTreeMap<String, Work>,
}

impl Workers {
    pub fn step(
        &mut self,
        world: &mut World,
        spec: &FolkSpec,
        givers: &mut [Giver],
        dressed: &BTreeMap<String, Vec<BuiltGiver>>,
        things: &BTreeMap<String, BTreeMap<String, PreparedMesh>>,
        see: &Onlooker,
    ) -> EngineResult<()> {
        // Who left takes their things along.
        let bodies: BTreeSet<EntityId> = givers.iter().filter_map(|g| g.entity).collect();
        self.at_work.retain(|_, work| {
            let here = bodies.contains(&work.body);
            if !here {
                work.end(world);
            }
            here
        });
        for g in givers {
            let Some(first) = spec.givers.get(&g.id).and_then(|look| look.gesture.as_ref()) else { continue };
            let Some(body) = g.entity else {
                g.seen = g.feet;
                continue;
            };
            let after = first.after.as_ref().filter(|a| see.quests.is_some_and(|log| log.done.contains(&a.quest)));
            let gesture = after.map_or(first, |a| &a.gesture);
            let was = self.at_work.get_mut(&g.id);
            let fresh = was.is_none();
            if was.is_none_or(|work| work.later != after.is_some()) {
                if let Some(mut old) = self.at_work.remove(&g.id) {
                    old.end(world);
                }
                let built = dressed.get(&g.town).and_then(|all| all.iter().find(|b| b.id == g.id));
                let (Some(built), Some(meshes)) = (built, things.get(&g.town)) else { continue };
                world.set_animation_blend(body, if fresh { 0.0 } else { TURNS_S })?;
                let work = Work::begin(world, g, body, gesture, after.is_some(), (built, meshes, &spec.made), see)?;
                self.at_work.insert(g.id.clone(), work);
            }
            if let Some(work) = self.at_work.get_mut(&g.id) {
                let seconds = spec.made.get(&gesture.clip).map(|m| m.seconds);
                work.step(world, gesture, seconds, see, see.talks_to == Some(g.id.as_str()))?;
                g.seen = work.stands();
            }
        }
        Ok(())
    }
}

/// The names of all clips a gesture can be made of.
pub fn clip_names(game: &Path) -> Result<Vec<String>, String> {
    let assets = crate::bodies::assets(game);
    let mut names = vec![];
    for pack in [super::WORK_CLIPS, crate::cliplib::PACK] {
        names.extend(super::library(&assets.join(pack))?.defs.iter().map(|d| d.name.clone()));
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::super::Folk;
    use super::*;
    use crate::roaming::{Watched, DT};
    use solvane_rules::quests::QuestBook;
    use std::sync::Arc;

    fn book() -> QuestBook {
        QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), solvane_rules::test_rules()).unwrap()
    }

    /// Somebody visits each of them, talks to them for a while and leaves.
    /// No body and no bone of one is elsewhere from one frame to the next.
    fn visited(done: Option<&str>) {
        let game = solvane_base::repo::game();
        let spec = FolkSpec::load(game).unwrap();
        let ids = spec.givers.iter().filter(|(_, look)| look.gesture.is_some()).map(|(id, _)| id.clone());
        let who: Vec<_> = ids.enumerate().map(|(i, id)| (id, Vec3::X * 40.0 * i as f32, 0.0)).collect();
        assert!(who.len() > 11);
        let mut folk = Folk::new(game, spec, Arc::new(book())).unwrap();
        folk.stand("palace", &who).unwrap();
        let mut seen = Watched::new();
        let eyes: Vec<Vec3> = who.iter().map(|(_, at, _)| *at).collect();
        while !eyes.iter().all(|e| folk.ready_near(*e)) {
            folk.tick(&mut seen.world, &eyes, false, &|_, _| 0.0).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let mut quests = QuestLog::default();
        quests.done.extend(done.map(String::from));
        let mut now_s = 100.0;
        for (id, at, _) in &who {
            for i in 0..60 * 24 {
                // (Up to them, there for eleven seconds, and off again.)
                let t = i as f32 * DT;
                let feet = *at + Vec3::new(1.0, 0.0, 1.8 + 1.4 * ((5.0 - t).max(t - 16.0)).max(0.0));
                now_s += f64::from(DT);
                let talks_to = (6.0..15.0).contains(&t).then_some(id.as_str());
                seen.from(feet + Vec3::new(0.0, 1.7, 0.0));
                let see = Onlooker { dt: DT, now_s, feet: Some(feet), talks_to, quests: Some(&quests), unseen: false };
                folk.perform(&mut seen.world, &see).unwrap();
                seen.frame();
            }
        }
        seen.calm(&format!("the palace's people, done {done:?}"), 0);
    }

    #[test]
    #[ignore = "slow: dresses thirteen people"]
    fn no_resident_of_the_palace_jumps_or_shakes() {
        visited(None);
        visited(Some("th_supper"));
    }

    #[test]
    fn what_follows_a_gesture_follows_a_quest_of_the_book() {
        let (spec, book) = (FolkSpec::load(solvane_base::repo::game()).unwrap(), book());
        let after = spec.givers.values().filter_map(|look| look.gesture.as_ref()?.after.as_ref());
        let quests: Vec<_> = after.map(|a| a.quest.as_str()).collect();
        assert!(quests.len() > 2 && quests.iter().all(|q| book.quest(q).is_some()), "{quests:?}");
        // A living soul stands at their post like everybody else in the world.
        for (id, look) in &spec.givers {
            let busy = look.gesture.as_ref().is_some_and(|g| g.clip != "idle" || g.swims.is_some());
            assert!(!busy || look.ghost.is_some(), "{id} is no ghost and must stand still");
        }
    }

    #[test]
    fn what_one_puts_down_is_where_it_lay_when_a_round_began() {
        let thing: Thing = serde_json::from_str(
            r#"{"model": "x", "at": [0, 1, 0.4], "pivot": [0, 0, -0.1], "moves": [[0, 0, 1, 0.4, 0, 0, 0], [1, 0, 1.2, 0.4, -90, 0, 0], [2, 0, 1, 0.4, -180, 0, 0]]}"#,
        )
        .unwrap();
        let hinge = |second, busy| thing_place(&thing, second, 4.0, busy).transform_point3(Vec3::new(0.0, 0.0, -0.1));
        // It turns about its edge, and comes to rest when nobody handles it.
        assert!(hinge(1.0, 1.0).distance(Vec3::new(0.0, 1.2, 0.4)) < 1e-5);
        assert!(hinge(1.0, 0.0).distance(Vec3::new(0.0, 1.0, 0.4)) < 1e-5);
        assert!(thing_place(&thing, 2.0, 4.0, 0.0).abs_diff_eq(thing_place(&thing, 0.0, 4.0, 1.0), 1e-5));
    }
}
