//! One facial performance for the creator, saved portraits and players.
//! Only temperament lives in Look. Gestures and their clocks belong to the actor.
use engine::prelude::*;
use solvane_rules::save::{Disposition, Persona};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Expression {
    Blink,
    Smile,
    Laugh,
    Speak,
    Surprise,
    Fear,
    Angry,
    Disgust,
    Sad,
    Pain,
    Shout,
    Smirk,
}
use Expression::*;
const NAMES: [&str; 12] = [
    "blink",
    "smile",
    "laugh",
    "mouthOpen",
    "surprise",
    "fear",
    "angry",
    "disgust",
    "sad",
    "pain",
    "shout",
    "smirk",
];
type Pose = [f32; NAMES.len()];
const CLEAR: Pose = [0.; NAMES.len()];

pub(crate) const PREVIEWS: [(Expression, &str); 10] = [
    (Smile, "Smile"),
    (Laugh, "Laugh"),
    (Speak, "Speak"),
    (Surprise, "Surprise"),
    (Angry, "Anger"),
    (Disgust, "Disgust"),
    (Fear, "Fear"),
    (Sad, "Sadness"),
    (Pain, "Pain"),
    (Shout, "Shout"),
];

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Derive a crooked smile from the authored one after dressing. Use the same
/// mask on the skin and fitted beard so the lip corners move together.
pub(crate) fn add_smirk(model: &mut AnimatedModel) {
    let Some(smile) = model.morph_targets.iter().position(|s| s == "smile") else {
        return;
    };
    if model.morph_targets.iter().any(|s| s == "smirk") {
        return;
    }
    let target = model.morph_targets.len();
    model.morph_targets.push("smirk".into());
    for mesh in &mut model.meshes {
        let Some(mut delta) = mesh.morphs.iter().find(|m| m.target == smile).cloned() else {
            continue;
        };
        delta.target = target;
        for (i, &v) in delta.vertices.iter().enumerate() {
            let w = 0.16 + 0.84 * ease(0.5 + mesh.positions[v as usize].x / 0.058);
            delta.positions[i] *= w;
            if let Some(n) = delta.normals.get_mut(i) {
                *n *= w;
            }
        }
        mesh.morphs.push(delta);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Still,
    Idle,
    Portrait,
    Conversation,
    Combat,
    Meditating,
    Dead,
}
impl Activity {
    pub fn in_game(dead: bool, combat: bool, meditating: bool, talking: bool) -> Self {
        if dead {
            Self::Dead
        } else if combat {
            Self::Combat
        } else if meditating {
            Self::Meditating
        } else if talking {
            Self::Conversation
        } else {
            Self::Idle
        }
    }
}

/// Seconds into a blink. Closing is quicker than opening.
pub fn lid(t: f32) -> Option<f32> {
    if t < 0.20 {
        Some(ease(t / 0.06) * ease((0.20 - t) / 0.10))
    } else {
        None
    }
}

#[derive(Debug)]
struct Preview {
    gesture: Expression,
    time: f32,
    held: bool,
}

fn syllables(t: f32) -> f32 {
    // Uneven vowel lengths, with closed lips between phrases.
    let t = t.rem_euclid(1.82);
    [
        (0.12, 0.12, 0.34),
        (0.37, 0.19, 0.58),
        (0.69, 0.115, 0.31),
        (1.07, 0.15, 0.49),
        (1.36, 0.20, 0.37),
    ]
    .into_iter()
    .map(|(at, width, weight)| weight * ease(1. - (t - at).abs() / width))
    .sum()
}

impl Preview {
    fn sample(&self, pose: &mut Pose) -> bool {
        let t = self.time;
        let (rise, fall, peak) = match self.gesture {
            Laugh => (0.30, 1.88, 0.57),
            Speak => (0.08, 1.65, 1.0),
            Pain | Shout | Surprise => (0.14, 0.85, 0.79),
            Sad => (0.58, 1.7, 0.78),
            _ => (0.32, 1.34, 0.81),
        };
        let fade = if self.held {
            1.
        } else {
            ease((fall + 0.48 - t) / 0.48)
        };
        if fade <= 0. {
            return false;
        }
        let amount = ease(t / rise) * fade;
        for w in pose.iter_mut() {
            *w *= 1. - amount;
        }
        let motion = match self.gesture {
            Speak => syllables(t),
            Laugh => 0.92 + 0.08 * (t * 17.).sin(),
            _ => 1. - 0.08 * ease((t - rise) / 0.45),
        };
        pose[self.gesture as usize] += peak * motion * amount;
        if self.gesture == Speak {
            pose[Smile as usize] += 0.09 * amount;
        }
        if self.gesture == Laugh {
            // The cheeks stay up through a burst. The jaw opens on each breath.
            let beat = 0.5 + 0.5 * (t * 17. + 0.65 * (t * 6.).sin()).sin();
            pose[Speak as usize] += (0.05 + 0.22 * beat) * amount;
        }
        true
    }
}

#[derive(Debug)]
pub struct Face {
    alive: Option<bool>,
    seed: u64,
    time: f32,
    next_blink: f32,
    pain: f32,
    speaking: Option<f32>,
    activity: Option<Activity>,
    preview: Option<Preview>,
    pose: Pose,
    applied: Pose,
}
impl Default for Face {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Face {
    pub fn new(seed: u64) -> Self {
        let mut seed = seed ^ 0x5EED_F00D;
        let phase = engine::rng::unit_of_u64(engine::rng::splitmix64(&mut seed));
        Self {
            alive: None,
            seed,
            time: phase * 12.,
            next_blink: 1.55 + phase * 2.,
            pain: 0.,
            speaking: None,
            activity: None,
            preview: None,
            pose: CLEAR,
            applied: CLEAR,
        }
    }
    /// Only accepted chat events reach here. No animation data goes over the wire.
    pub fn speak(&mut self) {
        self.speaking = Some(0.);
    }

    pub fn hit(&mut self, damage: f32, max_hp: f32) {
        if damage > 0. {
            self.hurt(0.35 + 6. * damage / max_hp.max(1.));
        }
    }

    fn hurt(&mut self, amount: f32) {
        self.pain = self.pain.max(amount.clamp(0., 1.));
    }
    pub fn has_faces(&self) -> bool {
        self.alive == Some(true)
    }
    pub(crate) fn active(&self) -> Option<Expression> {
        self.preview.as_ref().map(|p| p.gesture)
    }
    pub(crate) fn cancel(&mut self) {
        self.preview = None;
    }
    /// Called once per panel frame. A tap plays through. Releasing a long
    /// hold goes straight into recovery even if the pointer slid outside.
    pub(crate) fn input(&mut self, pressed: Option<Expression>, clicked: Option<Expression>) {
        if let Some(p) = &mut self.preview {
            if p.held {
                if pressed == Some(p.gesture) {
                    return;
                }
                p.held = false;
                if p.time > 0.42 {
                    self.cancel();
                }
                if pressed.is_none() {
                    return;
                }
            }
        }
        if let Some(gesture) = pressed.or(clicked) {
            self.preview = Some(Preview {
                gesture,
                time: 0.,
                held: pressed.is_some(),
            });
        }
    }

    fn gap(&mut self) -> f32 {
        let u = engine::rng::unit_of_u64(engine::rng::splitmix64(&mut self.seed));
        if u < 0.12 {
            0.35
        } else {
            2. + 4. * u
        }
    }

    fn sample(&mut self, dt: f32, persona: Persona, activity: Activity) -> Pose {
        use Disposition::*;
        if activity == Activity::Still {
            self.cancel();
            self.pose = CLEAR;
            self.pain = 0.;
            self.speaking = None;
            self.next_blink = self.next_blink.max(0.6);
            return CLEAR;
        }
        self.time += dt;
        let t = self.time;
        let mut goal = CLEAR;
        let strength = f32::from(persona.expressiveness.min(100)) / 100.;
        // The small secondary accent comes and goes independently of breathing.
        let accent = ease(((t * 1.41).sin() + 0.28 * (t * 2.39).sin() - 0.20) * 1.24);
        let (tone, base, lift, reaction) = match persona.disposition {
            Balanced => (Smile, 0.045, 0.14, 1.),
            Warm => (Smile, 0.28, 0.36, 1.08),
            Stoic => (Angry, 0.035, 0.055, 0.48),
            Stern => (Angry, 0.24, 0.22, 0.85),
            Mischievous => (Smirk, 0.35, 0.43, 1.1),
            Melancholic => (Sad, 0.24, 0.30, 0.93),
            Fierce => (Angry, 0.31, 0.36, 1.24),
        };
        let mut blink = 0.;
        let resting = matches!(activity, Activity::Dead | Activity::Meditating);
        if resting {
            self.pain = 0.;
            self.speaking = None;
            self.next_blink = self.next_blink.max(0.8);
            goal[Blink as usize] = 0.86;
        } else {
            self.next_blink -= dt;
            if self.next_blink <= 0. {
                if let Some(w) = lid(-self.next_blink) {
                    blink = w;
                } else {
                    self.next_blink = self.gap();
                }
            }
            goal[tone as usize] = (base + lift * accent) * strength;
            if persona.disposition == Mischievous {
                goal[Surprise as usize] = 0.09 * accent * strength;
            }
            if persona.disposition == Fierce {
                goal[Disgust as usize] = 0.13 * accent * strength;
            }
            match activity {
                Activity::Combat => {
                    for w in &mut goal {
                        *w *= 0.45;
                    }
                    goal[Angry as usize] += (0.26 + 0.22 * accent) * strength * reaction;
                }
                Activity::Conversation => {
                    goal[tone as usize] += 0.12 * reaction * strength;
                    goal[Surprise as usize] += 0.15 * accent * reaction * strength;
                }
                _ => {}
            }
            if let Some(t) = self.speaking {
                goal[Speak as usize] = syllables(t) * strength * reaction;
                self.speaking = (t + dt < 1.82).then_some(t + dt);
            }
            if let Some(p) = &mut self.preview {
                p.time += dt;
                if !p.sample(&mut goal) {
                    self.preview = None;
                }
            }
            if self.pain > 0. {
                let w = (self.pain * strength * reaction * 1.2).min(0.78);
                for v in &mut goal {
                    *v *= 1. - w;
                }
                goal[Pain as usize] += w;
                self.pain = (self.pain - dt / 0.70).max(0.);
            }
        }
        let speed = if self.pain > 0. || self.preview.is_some() || self.speaking.is_some() {
            28.
        } else {
            9.
        };
        let rate = 1. - (-dt * speed).exp();
        for (v, g) in self.pose.iter_mut().zip(goal) {
            *v += (g - *v) * rate;
            if *v < 0.001 && g == 0. {
                *v = 0.;
            }
        }
        // Actors expressions include the lids (particularly pain). Never
        // stack a second full squeeze on top of them. Use the remaining
        // range for a blink, keeping the mouth steady during speech.
        let mut pose = self.pose;
        let total: f32 = pose.iter().sum();
        let k = 0.88 / total.max(0.88);
        for w in &mut pose {
            *w *= k;
        }
        pose[Blink as usize] += blink * (0.88 - total).max(0.);
        pose
    }

    pub fn update(
        &mut self,
        world: &mut World,
        id: EntityId,
        dt: f32,
        persona: Persona,
        activity: Activity,
    ) -> EngineResult<()> {
        if self.alive == Some(false) {
            return Ok(());
        }
        let pose = self.sample(dt, persona, activity);
        for (i, (&name, &w)) in NAMES.iter().zip(&pose).enumerate() {
            if self.applied[i] == w && (self.alive.is_some() || i != 0) {
                continue;
            }
            // Legacy bodies without facial morphs are valid stand-ins.
            if world.set_morph_weight(id, name, w).is_err() && i == 0 {
                self.alive = Some(false);
                return Ok(());
            }
        }
        self.applied = pose;
        self.alive = Some(true);
        if self.activity != Some(activity) {
            let eyes = match activity {
                Activity::Still | Activity::Dead | Activity::Meditating => None,
                _ => {
                    let eyes = engine::Eyes::new()
                        .seed(self.seed)
                        .blinks_per_minute(0.)
                        .lid_follow(0.)
                        .limits(12., 2.)
                        .darts(1.6);
                    Some(if activity == Activity::Portrait {
                        eyes.look_at(world.camera().eye())
                    } else {
                        eyes
                    })
                }
            };
            world.set_eyes(id, eyes)?;
            self.activity = Some(activity);
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blink_closes_and_opens_within_a_fifth_of_a_second() {
        assert_eq!(lid(0.0), Some(0.0));
        assert_eq!(lid(0.07), Some(1.0));
        assert!(lid(0.15).is_some_and(|w| w > 0.0 && w < 1.0));
        assert_eq!(lid(0.21), None);
        let mut f = Face::default();
        let gaps: Vec<f32> = (0..50).map(|_| f.gap()).collect();
        assert!(gaps.iter().all(|g| (0.3..=6.0).contains(g)));
        assert!(gaps.iter().any(|g| *g < 1.0) && gaps.iter().any(|g| *g > 4.0));
    }

    #[test]
    fn tap_hold_release_and_still_never_latch_an_expression() {
        let p = Persona::default();
        for (gesture, _) in PREVIEWS {
            let mut f = Face::new(4);
            f.input(Some(gesture), None);
            f.sample(0.05, p, Activity::Portrait);
            f.input(None, Some(gesture));
            let mut peak = 0.0_f32;
            for _ in 0..180 {
                let pose = f.sample(1. / 60., p, Activity::Portrait);
                peak = peak.max(pose[gesture as usize]);
            }
            assert!(peak > 0.35, "{gesture:?} peaked at {peak}");
            assert_eq!(f.active(), None);
            f.input(Some(gesture), None);
            for _ in 0..60 {
                f.sample(0.06, p, Activity::Portrait);
                f.input(Some(gesture), None);
            }
            assert_eq!(f.active(), Some(gesture));
            f.input(None, Some(gesture));
            assert_eq!(f.active(), None);
            f.input(None, Some(gesture));
            assert_eq!(f.sample(0.01, p, Activity::Still), CLEAR);
            assert_eq!(f.active(), None);
        }
    }

    #[test]
    fn a_wince_never_stacks_a_full_blink_or_survives_death() {
        let p = Persona {
            disposition: Disposition::Fierce,
            expressiveness: 100,
        };
        let mut f = Face::new(11);
        f.next_blink = 0.01;
        f.hurt(1.);
        let w = f.sample(0.09, p, Activity::Combat);
        assert!(w[Pain as usize] > 0.6 && w[Blink as usize] < 0.2);
        for activity in [Activity::Combat, Activity::Dead, Activity::Idle] {
            for _ in 0..60 {
                let weights = f.sample(0.02, p, activity);
                assert!(weights.iter().all(|v| *v >= 0.) && weights.iter().sum::<f32>() <= 0.881);
            }
            assert_eq!(f.pose[Pain as usize], 0.);
            assert_eq!(f.pose[Blink as usize] > 0.8, activity == Activity::Dead);
        }
    }

    #[test]
    fn chat_opens_and_closes_the_mouth_only_for_one_phrase() {
        let mut f = Face::default();
        f.speak();
        let p = Persona::default();
        let mut peaks = 0;
        let mut open = false;
        for _ in 0..180 {
            let pose = f.sample(1. / 60., p, Activity::Idle);
            let now = pose[Speak as usize] > 0.12;
            if now && !open {
                peaks += 1;
            }
            open = now;
        }
        assert!(peaks >= 3);
        assert!(f.speaking.is_none());
        assert_eq!(f.pose[Speak as usize], 0.);
    }

    #[test]
    fn resting_conversation_and_combat_share_the_chosen_temperament() {
        let mut p = Persona {
            disposition: Disposition::Mischievous,
            expressiveness: 100,
        };
        let at = |p, a| Face::new(42).sample(0.4, p, a);
        let idle = at(p, Activity::Idle);
        assert!(idle[Smirk as usize] > 0.3);
        assert!(at(p, Activity::Conversation)[Smirk as usize] > idle[Smirk as usize]);
        assert!(at(p, Activity::Combat)[Angry as usize] > idle[Angry as usize]);
        p.expressiveness = 0;
        assert_eq!(at(p, Activity::Conversation), CLEAR);
        assert_eq!(Activity::in_game(true, true, false, true), Activity::Dead);
    }

    #[test]
    #[ignore = "slow: loads a real head and fitted beard and binds Engine's eye joints"]
    fn a_bearded_dwarf_can_smirk_and_make_eye_contact() {
        use crate::character::Base;
        use solvane_rules::save::Body;
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let base = Base::find(root, "dwarf", Body::M).unwrap();
        let mut model = base.model().unwrap();
        let beard = crate::character::load_model(
            base.dir.join("hair/Beard_Dwarf_FullSculpted.glb"),
            &base.dir,
        )
        .unwrap();
        model.attach_meshes(&beard).unwrap();
        let index = model.morph_targets.len();
        add_smirk(&mut model);
        add_smirk(&mut model);
        assert_eq!(model.morph_targets.len(), index + 1);
        for mat in ["head", "beard"] {
            let mesh = model.meshes.iter().find(|m| m.material == mat).unwrap();
            let delta = mesh.morphs.iter().find(|d| d.target == index).unwrap();
            assert!(delta.positions.iter().any(|d| d.length() > 0.0001));
        }
        let mut world = World::new();
        let id = world.spawn_animated(model, Place::new(0., 0., 0.)).unwrap();
        let mut f = Face::default();
        let p = Persona {
            disposition: Disposition::Mischievous,
            expressiveness: 90,
        };
        f.update(&mut world, id, 0.2, p, Activity::Portrait)
            .unwrap();
        assert_eq!(world.eyes(id).unwrap().eye_joints, 2);
        f.update(&mut world, id, 0.1, p, Activity::Still).unwrap();
        assert!(world.eyes(id).is_none());
    }
}
