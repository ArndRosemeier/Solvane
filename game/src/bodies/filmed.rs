//! Filmed moves for creatures on two legs: a move of the players' clip library
//! read as what a body does (where the trunk turns, where the arms and the
//! weapon point, how the feet step), so Engine's `anim_moves::lend` can give
//! it to a gnoll, a skeleton or a giant with bones of quite another length.
//! A blow is lent as a part of a clip, a stand or a walk as the whole of it.
use actors_core::retarget::Clip;
use actors_core::ClipLibraryClips;
use engine::anim_moves::{ArmPosture, FootPosture, Posture};
use engine::glam::{Quat, Vec3};
use std::sync::Arc;

/// The library's hand bones lie in a T-pose, palms down and thumbs ahead, so
/// what a fist holds points ahead there.
const GRIP: Vec3 = Vec3::Z;
/// Shares of a blow in which a creature goes over from its own stand into the
/// actor's, and back.
const GATHER: f32 = 0.18;
const SETTLE: f32 = 0.3;
/// Hips to knee to ankle and half the hips' width, in leg lengths.
const SHIN: f32 = 0.5;
const HALF_HIPS: f32 = 0.1;
/// Ankle to ball of the foot, and how far the heel is behind the ankle.
const FOOT: f32 = 0.17;
const HEEL: f32 = 0.06;

/// The part of a filmed clip that is one blow (seconds).
pub struct Film {
    clip: Arc<Clip>,
    bones: Bones,
    from: f32,
    to: f32,
    /// How high the actor's lowest sole is where a foot stands (leg lengths).
    floor: f32,
}

/// Where the bones a posture is read from are in the clip.
struct Bones {
    hips: usize,
    chest: usize,
    neck: usize,
    head: usize,
    /// Left and right: upper arm, forearm, hand.
    arms: [[usize; 3]; 2],
    /// Left and right: thigh, calf, foot.
    legs: [[usize; 3]; 2],
}

impl Bones {
    fn of(clip: &Clip) -> Result<Bones, String> {
        let find = |name: &str| {
            clip.def
                .bones
                .iter()
                .position(|b| b == name)
                .ok_or_else(|| format!("clip {} has no bone {name}", clip.def.name))
        };
        let limb = |bones: [&str; 3], side: &str| -> Result<[usize; 3], String> {
            let [a, b, c] = bones.map(|b| find(&format!("{b}_{side}")));
            Ok([a?, b?, c?])
        };
        let arm = ["upperarm", "lowerarm", "hand"];
        let leg = ["thigh", "calf", "foot"];
        Ok(Bones {
            hips: find("pelvis")?,
            chest: find("spine_03")?,
            neck: find("neck_01")?,
            head: find("head")?,
            arms: [limb(arm, "l")?, limb(arm, "r")?],
            legs: [limb(leg, "l")?, limb(leg, "r")?],
        })
    }
}

impl Film {
    /// Loads `clip` and keeps the blow between `from` and `to` seconds.
    pub fn load(
        library: &mut ClipLibraryClips,
        clip: &str,
        [from, to]: [f32; 2],
    ) -> Result<Film, String> {
        let clip = library.load_clip(clip).map_err(|e| e.to_string())?;
        let long = (clip.def.frame_count.max(1) - 1) as f32 / clip.def.fps as f32;
        if !(from >= 0.0 && from < to && to <= long + 0.05) {
            return Err(format!(
                "clip {} is {long:.2} s long, {from} to {to} s is no part of it",
                clip.def.name
            ));
        }
        let bones = Bones::of(&clip)?;
        let mut film = Film {
            clip,
            bones,
            from,
            to,
            floor: 0.0,
        };
        // An actor stands on one foot or the other some time in every clip.
        let lowest = |t: usize| {
            let feet = film.body(t as f32 / 48.0).feet;
            feet[0].clear.min(feet[1].clear)
        };
        film.floor = (0..=48).map(lowest).fold(f32::MAX, f32::min);
        Ok(film)
    }

    /// How far bone `k` has turned from its rest at `s` seconds.
    fn turned(&self, k: usize, s: f32) -> Quat {
        let (a, b, u) = self.frames(s);
        let at = |f: usize| {
            let o = f * self.clip.stride() + k * 4;
            Quat::from_slice(&self.clip.data[o..o + 4]).normalize()
        };
        at(a).slerp(at(b), u)
    }

    fn frames(&self, s: f32) -> (usize, usize, f32) {
        let last = self.clip.def.frame_count.max(1) - 1;
        let t = (s * self.clip.def.fps as f32).clamp(0.0, last as f32);
        let a = t.floor() as usize;
        (a, (a + 1).min(last), t.fract())
    }

    /// The hips' way from their rest, in leg lengths.
    fn hips(&self, s: f32) -> Vec3 {
        let (a, b, u) = self.frames(s);
        let at = |f: usize| {
            let o = f * self.clip.stride() + self.clip.def.bones.len() * 4;
            Vec3::from_slice(&self.clip.data[o..o + 3])
        };
        at(a).lerp(at(b), u)
    }

    /// Where bone `k` points at `s` seconds.
    fn points(&self, k: usize, s: f32) -> Vec3 {
        let r = &self.clip.def.ref_dirs[k * 3..k * 3 + 3];
        self.turned(k, s) * Vec3::new(r[0] as f32, r[1] as f32, r[2] as f32)
    }

    /// The body at `t` (0 to 1) of the blow. A creature fights where it
    /// stands, so the way the actor covers over the whole blow is left out.
    pub fn posture(&self, t: f32) -> Posture {
        let eased = |x: f32| engine::ease::smoothstep(0.0, 1.0, x);
        Posture {
            weight: eased(t / GATHER) * eased((1.0 - t) / SETTLE),
            ..self.body(t)
        }
    }

    /// The whole clip as it goes round: a stand, a walk on the spot.
    pub fn round(library: &mut ClipLibraryClips, clip: &str) -> Result<Film, String> {
        let film = library.load_clip(clip).map_err(|e| e.to_string())?;
        let long = (film.def.frame_count.max(1) - 1) as f32 / film.def.fps as f32;
        Film::load(library, clip, [0.0, long])
    }

    pub fn seconds(&self) -> f32 {
        self.to - self.from
    }

    /// A clip on a wall as it goes round: the actor stays where they hang.
    /// Also says how fast they climbed (leg lengths a second).
    pub fn on_wall(library: &mut ClipLibraryClips, clip: &str) -> Result<(Film, f32), String> {
        let mut film = Film::round(library, clip)?;
        let mut held = Clip::clone(&film.clip);
        let (stride, hips) = (held.stride(), held.def.bones.len() * 4);
        let place = |f: usize| f * stride + hips;
        let mut root: Vec<Vec3> = (0..held.def.frame_count).map(|f| Vec3::from_slice(&held.data[place(f)..place(f) + 3])).collect();
        let went = crate::clipbake::take_out_travel(crate::clipbake::Travel::Wall, &mut root, 0.0).unwrap_or(0.0);
        for (f, p) in root.iter().enumerate() {
            held.data[place(f)..place(f) + 3].copy_from_slice(&p.to_array());
        }
        film.clip = Arc::new(held);
        let mps = went / film.seconds();
        Ok((film, mps))
    }

    /// How fast the actor goes, in leg lengths a second.
    pub fn pace(&self) -> f32 {
        let went = self.hips(self.to) - self.hips(self.from);
        went.with_y(0.0).length() / self.seconds()
    }

    /// How far up the actor has to go for the hips to be `hips` leg lengths
    /// over the feet of the body it is lent to, on the average of the clip.
    pub fn lift_to(&self, hips: f32) -> f32 {
        const TIMES: usize = 24;
        let at = |k: usize| self.hips(self.from + self.seconds() * k as f32 / TIMES as f32).y;
        hips - 1.0 - (0..TIMES).map(at).sum::<f32>() / TIMES as f32
    }

    /// The body at `t` (0 to 1) of a clip in water: no sole finds a ground, all
    /// of it is `lift` leg lengths higher than it was filmed.
    pub fn afloat(&self, t: f32, lift: f32) -> Posture {
        self.over(t, lift, 0.0)
    }

    /// The body at `t` (0 to 1) of the clip, on the spot.
    pub fn body(&self, t: f32) -> Posture {
        self.over(t, 0.0, self.floor)
    }

    fn over(&self, t: f32, lift: f32, floor: f32) -> Posture {
        let s = self.from + (self.to - self.from) * t;
        let b = &self.bones;
        let flat = Vec3::new(1.0, 0.0, 1.0);
        let went = (self.hips(self.from) * flat).lerp(self.hips(self.to) * flat, t);
        let shift = self.hips(s) - went + Vec3::Y * lift;
        let hips = self.turned(b.hips, s);
        let rest = |k: usize| {
            let r = &self.clip.def.ref_dirs[k * 3..k * 3 + 3];
            Vec3::new(r[0] as f32, r[1] as f32, r[2] as f32)
        };
        let foot = |[thigh, calf, foot]: [usize; 3], side: f32| {
            let socket = Vec3::X * (side * HALF_HIPS);
            let stood = socket + rest(thigh) * (1.0 - SHIN) + rest(calf) * SHIN;
            let is = shift
                + hips * socket
                + self.points(thigh, s) * (1.0 - SHIN)
                + self.points(calf, s) * SHIN;
            let turned = self.turned(foot, s);
            let ball = rest(foot) * FOOT;
            let heel = Vec3::new(0.0, ball.y, -HEEL);
            let sole = (turned * ball).y.min((turned * heel).y) - ball.y;
            let moved = is - stood;
            FootPosture {
                moved,
                turned,
                clear: moved.y + sole - floor,
            }
        };
        let arm = |[upper, lower, hand]: [usize; 3]| ArmPosture {
            upper: self.points(upper, s),
            lower: self.points(lower, s),
            held: Some(self.turned(hand, s) * GRIP),
        };
        Posture {
            weight: 1.0,
            shift,
            hips,
            chest: self.turned(b.chest, s),
            neck: self.turned(b.neck, s),
            head: self.turned(b.head, s),
            arms: [arm(b.arms[0]), arm(b.arms[1])],
            feet: [foot(b.legs[0], 1.0), foot(b.legs[1], -1.0)],
        }
    }
}
