//! A left-side mount. The same poses play backwards for a controlled descent.
//! The blend parameter is the host's phase, so a late observer can join mid-step.
use super::{bake::*, *};

const KEYS: [(&str, f32); 9] = [
    ("beside_start", 0.),
    ("step_left", 0.15),
    ("reach_saddle", 0.26),
    ("boot_up", 0.38),
    ("push_off", 0.54),
    ("leg_back", 0.66),
    ("clear_cantle", 0.75),
    ("leg_down", 0.86),
    ("settle", 1.),
];

pub(super) fn state() -> AnimState {
    let mut poses = BlendSpace::new("stirrup");
    for (name, t) in KEYS {
        poses = poses.clip(name, t);
    }
    AnimState::blend("mount_step", poses)
}

// Solve the knee or elbow in the plane through the requested pole.
// Preserve the model's bone lengths even for short arms or long boots.
fn limb(m: &AnimatedModel, p: &mut Pose, bones: [usize; 3], goal: Vec3, pole: Vec3, tip: Quat) {
    let [a, b, c] = bones;
    let origin = p.point(a);
    let upper = origin.distance(p.point(b));
    let lower = p.point(b).distance(p.point(c));
    let d = (goal - origin)
        .length()
        .clamp((upper - lower).abs() + 0.001, upper + lower - 0.001);
    let dir = (goal - origin).normalize();
    let along = (upper * upper - lower * lower + d * d) / (2. * d);
    let across = (upper * upper - along * along).max(0.).sqrt();
    let bend = (pole - dir * pole.dot(dir)).normalize();
    p.aim(m, a, b, dir * along + bend * across);
    p.aim(m, b, c, origin + dir * d - p.point(b));
    p.rotate(m, c, tip * rotation(p.global[c]).inverse());
}

// Reins are skinned to the horse's back at the grip. Fit each wrist to
// that moving point as the spine leans forward, once on the body worker.
pub(super) fn hold_reins(m: &mut AnimatedModel, gaits: &[Gait], scale: f32) -> EngineResult<()> {
    let rest = gaits[0].reins[0].inverse();
    let seat = m.clips.len() - gaits.len();
    let seated = Pose::sample(m, seat, 0.);
    for (side, sign) in [("l", 1.), ("r", -1.)] {
        let bone = |s: &str| joint(m, &format!("{s}_{side}"));
        let arm = [bone("upperarm")?, bone("lowerarm")?, bone("hand")?];
        let hand = rotation(seated.global[arm[2]]);
        let grip = rest.transform_point3(tack::grip(sign));
        for (i, gait) in gaits.iter().enumerate() {
            let k = seat + i;
            let mut rotations = [const { Vec::new() }; 3];
            for (&time, back) in gait.times.iter().zip(&gait.reins) {
                let mut p = Pose::sample(m, k, time);
                let wrist = back.transform_point3(grip) + Vec3::new(0., 0.035, -0.07);
                limb(
                    m,
                    &mut p,
                    arm,
                    wrist * scale,
                    Vec3::new(0.38 * sign, -1., -0.8),
                    hand,
                );
                for (track, j) in rotations.iter_mut().zip(arm) {
                    track.push(p.local[j].1);
                }
            }
            for (values, j) in rotations.into_iter().zip(arm) {
                m.clips[k].channels[j].rotation = Some(QuatTrack {
                    times: gait.times.clone().into(),
                    values: values.into(),
                });
            }
        }
    }
    Ok(())
}

pub(super) fn add(m: &mut AnimatedModel, scale: f32) -> EngineResult<()> {
    let index = |name: &str| {
        m.clips
            .iter()
            .position(|c| c.name == name)
            .ok_or_else(|| bad(format!("Missing {name}")))
    };
    let ground = Pose::sample(m, index("idle")?, 0.);
    let seat = Pose::sample(m, index("seat")?, 0.);
    let pelvis = joint(m, "pelvis")?;
    let spine = joint(m, "spine_01")?;
    let head = joint(m, "head")?;
    let mut frames = vec![];
    for (i, &(_, t)) in KEYS.iter().enumerate() {
        if i == 0 {
            frames.push(ground.local.clone());
            continue;
        }
        if i == 8 {
            frames.push(seat.local.clone());
            continue;
        }
        let f = ease(t, 0.2, 0.92);
        let mut p = Pose {
            local: ground
                .local
                .iter()
                .zip(&seat.local)
                .map(|(&(a, q, s), &(b, r, z))| (a.lerp(b, f), q.slerp(r, f), s.lerp(z, f)))
                .collect(),
            global: ground.global.clone(),
        };
        let (x, y, z, turn, lean) = [
            (0., 0., 0., 0., 0.),
            (0.54, -0.05, 0., -0.20, 0.05),
            (0.77, -0.05, -0.06, -0.85, 0.22),
            (0.66, -0.09, -0.06, -1.05, 0.38),
            (0.50, 0.32, -0.12, -0.86, 0.51),
            (0.32, 0.78, -0.07, -0.44, 0.63),
            (0.04, 0.94, 0., -0.10, 0.66),
            (0., 0.83, 0., 0., 0.28),
        ][i];
        let hip = ground.point(pelvis) + Vec3::new(x, y, z) * scale;
        p.local[pelvis].0 = p.parent(m, pelvis).inverse().transform_point3(hip);
        let yaw = Quat::from_rotation_y(turn);
        p.rotate(m, pelvis, yaw);
        p.refresh(m);
        p.rotate(m, spine, yaw * Quat::from_rotation_x(lean) * yaw.inverse());
        p.refresh(m);
        p.rotate(
            m,
            head,
            yaw * Quat::from_rotation_x(-0.55 * lean) * yaw.inverse(),
        );
        for (side, sign) in [("l", 1.), ("r", -1.)] {
            let bone = |s: &str| joint(m, &format!("{s}_{side}"));
            let foot = bone("foot")?;
            let stand = ground.point(foot);
            let near = seat.point(foot);
            let left = sign > 0.;
            let point = if left {
                [
                    stand,
                    Vec3::new(0.82, 0.13, 0.10) * scale,
                    Vec3::new(0.82, 0.17, 0.10) * scale,
                    Vec3::new(0.41, 0.75, 0.13) * scale,
                    near,
                    near,
                    near,
                    near,
                ][i]
            } else {
                [
                    stand,
                    stand,
                    Vec3::new(0.71, 0.10, -0.23) * scale,
                    Vec3::new(0.71, 0.10, -0.23) * scale,
                    Vec3::new(0.78, 0.51, -0.53) * scale,
                    Vec3::new(0.56, 1.35, -0.89) * scale,
                    Vec3::new(-0.05, 1.99, -0.91) * scale,
                    Vec3::new(-0.55, 1.22, -0.49) * scale,
                ][i]
            };
            let foot_q = rotation(ground.global[foot]).slerp(rotation(seat.global[foot]), f);
            let pole = if !left && i >= 5 {
                Vec3::new(-0.9, -0.4, 0.48)
            } else {
                yaw * Vec3::new(0.36 * sign, 0., 1.)
            };
            limb(
                m,
                &mut p,
                [bone("thigh")?, bone("calf")?, foot],
                point,
                pole,
                foot_q,
            );
            let hand = bone("hand")?;
            let grip = Vec3::new(0.22, 1.70, if left { 0.20 } else { -0.21 }) * scale;
            let reach = (ground.point(hand) + Vec3::X * x * scale).lerp(grip, ease(t, 0.03, 0.34));
            let target = reach.lerp(seat.point(hand), ease(t, 0.55, 0.94));
            limb(
                m,
                &mut p,
                [bone("upperarm")?, bone("lowerarm")?, hand],
                target,
                yaw * Vec3::new(0.65 * sign, -1., -0.6),
                rotation(seat.global[hand]),
            );
        }
        frames.push(p.local);
    }
    for ((name, _), pose) in KEYS.into_iter().zip(frames) {
        m.clips.push(clip(name, 1., &[pose.clone(), pose], m));
    }
    Ok(())
}
