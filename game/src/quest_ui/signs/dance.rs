//! All accents have a beginning and an end. Most of the time the sign
//! breathes, with just enough yaw to catch light on the chamfer.
use super::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub(super) struct Beat {
    pub mark: QuestMark,
    pub phase: f32,
    pub time: f32,
    pub approach: f32,
    pub farewell: f32,
}

fn wave(t: f32, duration: f32) -> f32 {
    if (0.0..duration).contains(&t) {
        (PI * t / duration).sin().powi(2)
    } else {
        0.
    }
}

fn bounce(t: f32) -> f32 {
    let arc = |start: f32, len: f32| {
        let v = ((t - start) / len).clamp(0., 1.);
        4. * v * (1. - v)
    };
    -0.035 * wave(t, 0.18) + 0.155 * arc(0.14, 0.43) - 0.02 * wave(t - 0.55, 0.1)
        + 0.084 * arc(0.64, 0.32)
        + 0.022 * arc(0.96, 0.19)
}

impl Beat {
    pub fn draw(self, anchor: Place, mut put: impl FnMut(Part, Place)) {
        let Self {
            mark,
            phase,
            time,
            approach,
            farewell,
        } = self;
        let hook = hook(mark);
        let period = 5.2 + phase * 2.7;
        let cycle = time / period + phase * 7.;
        let age = cycle.fract() * period;
        let turn = cycle.floor() as i32;
        let side = if turn % 2 == 0 { 1. } else { -1. };
        let playful = mark != QuestMark::Locked;
        let gesture = if !playful || approach < 1. || farewell < 1. {
            -2.
        } else {
            age
        };
        let hop = if mark == QuestMark::Offer && turn % 3 != 1 {
            gesture
        } else {
            -2.
        };
        let tilt = if hook || turn % 3 == 1 {
            wave(gesture, 1.48)
        } else {
            0.
        };
        let theta = time * (1.65 + phase * 0.52) + TAU * phase;
        let greet = if playful { wave(approach, 0.8) } else { 0. };
        let nod = if mark == QuestMark::Talk {
            wave(gesture - 0.25, 0.55) + wave(approach - 0.10, 0.5)
        } else {
            0.
        };
        let exit = if farewell < 1. { farewell.max(0.) } else { 0. };
        let spin = exit * exit;
        let lift = |delay: f32| {
            0.035 * (theta - delay * 2.).sin()
                + bounce(hop - delay)
                + 0.104 * wave(approach - delay, 0.81) * if playful { 1. } else { 0. }
                + 0.18 * exit
        };
        let bank =
            4. * (theta * 0.73).sin() + side * (19. * tilt - 9. * greet) + 7. * bounce(hop) * side;
        let world = anchor.to_matrix();
        let size = anchor.scale * (1. - spin).max(0.001);
        let base = Place {
            scale: size,
            position: world.transform_point3(Vec3::new(0., lift(0.), 0.)),
            yaw_degrees: anchor.yaw_degrees + 17. * theta.sin() + 360. * spin,
            pitch_degrees: anchor.pitch_degrees + 4. * (theta * 0.8).cos() + 22. * nod,
            roll_degrees: bank,
            ..Place::default()
        };
        let gem = Place {
            position: world.transform_point3(Vec3::new(
                0.035 * theta.sin() + side * tilt * 0.036,
                lift(0.095) - 0.36 * (1. - spin),
                0.,
            )),
            roll_degrees: time * 31. + phase * 360. - exit * 220.,
            yaw_degrees: anchor.yaw_degrees + 17. * (theta * 1.6).cos(),
            ..base
        };
        if farewell >= 1. || exit < 0.975 {
            put(Part::Stem(mark), base);
            put(Part::Gem(mark), gem);
        }
        let light = if mark == QuestMark::Talk {
            rgb(135, 239, 255)
        } else {
            rgb(255, 235, 142)
        };
        let mut spark = |p: Vec3, r: f32| {
            if r > 0.001 {
                put(
                    Part::Spark,
                    Place {
                        position: p,
                        scale: r * anchor.scale,
                        roll_degrees: time * 86.,
                        tint: light,
                        ..anchor
                    },
                );
            }
        };
        if farewell < 1. {
            for j in 0..19 {
                let t = (exit * 1.46 - 0.36 - 0.018 * j as f32).clamp(0., 1.);
                let (s, c) = (j as f32 * 2.4 + phase * TAU).sin_cos();
                let d = (0.32 + (j % 5) as f32 * 0.086) * t.sqrt();
                let p = Vec3::new(c * d, 0.15 + s * d + t * (0.62 - 0.89 * t), 0.04);
                spark(world.transform_point3(p), 0.043 * wave(t, 1.));
            }
        } else if playful {
            let shine = if approach < 1. {
                approach
            } else {
                gesture - 0.25
            };
            for j in 0..9 {
                let i = j as f32;
                let t = shine - i * 0.033;
                if !(0.0..1.).contains(&t) {
                    continue;
                }
                let (mut p, r) = art::spine(hook, (1. - t * 1.25).max(0.));
                if !hook {
                    p.x += r * 0.79;
                }
                p.z = 0.11;
                let mut at = base.to_matrix().transform_point3(p);
                if t > 0.8 {
                    at = at.lerp(
                        gem.to_matrix().transform_point3(Vec3::Z * 0.095),
                        5. * (t - 0.8),
                    );
                }
                if mark == QuestMark::Return {
                    at += world.transform_vector3(Vec3::X * (i * 2.4).sin() * i * 0.013);
                }
                spark(
                    at,
                    (1. - i * 0.102) * if j == 0 { 0.061 } else { 0.025 } * wave(t, 1.).sqrt(),
                );
            }
            spark(
                gem.to_matrix()
                    .transform_point3(Vec3::new(-0.04, 0.045, 0.09)),
                0.057 * wave(shine - 0.83, 0.53),
            );
        }
    }
}
