use super::*;

#[test]
fn riding_gait_tracks_ground_speed() {
    assert_eq!(GAITS[gait(0.)], "seat");
    assert_eq!(GAITS[gait(2.)], "ride_walk");
    assert_eq!(GAITS[gait(4.)], "ride_trot");
    assert_eq!(GAITS[gait(10.)], "ride_gallop");
    // The sound book gives every moving gait a hoofbeat volume.
    assert_eq!(&GAITS[1..], crate::sounds::HOOF_GAITS);
}

#[test]
#[ignore = "slow: load and skin the WildMesh horse across a full cycle"]
fn riding_gallop_plants_each_hoof_in_turn_and_lifts_all_four() {
    let horse = Horse::load(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let m = &horse.model;
    assert_eq!(m.clips[0].name, "seat");
    let clip = m
        .clips
        .iter()
        .position(|c| c.name == "ride_gallop")
        .unwrap();
    let duration = m.clips[clip].duration;
    let points = |phase| {
        let p = bake::Pose::sample(m, clip, duration * phase);
        ["toes_02_l", "toes_02_r", "fingers_02_l", "fingers_02_r"]
            .map(|name| p.point(joint(m, name).unwrap()))
    };
    assert_eq!(points(0.), points(1.));
    // A hoofbeat where each hoof plants, and every moving gait has beats.
    // The hoof meets the ground as it eases in, a little before the stance
    // above starts pushing back at full stride.
    let beats = &horse.gaits[3].hooves;
    assert_eq!(beats.len(), 4, "gallop beats {beats:?}");
    for want in [0., 0.14, 0.36, 0.5] {
        let near = |t: &f32| (-0.07..0.02).contains(&((t / duration - want + 0.5).rem_euclid(1.) - 0.5));
        assert!(beats.iter().any(near), "gallop beats {beats:?}");
    }
    for g in &horse.gaits[1..3] {
        assert!((2..=4).contains(&g.hooves.len()), "beats {:?}", g.hooves);
    }
    for (i, t) in [0., 0.14, 0.36, 0.5].into_iter().enumerate() {
        let a = points(t + 0.02)[i];
        let b = points(t + 0.10)[i];
        assert!((a.y - 0.1).abs() < 0.01 && (b.y - 0.1).abs() < 0.01);
        assert!(
            (a.z - b.z - 0.08 * duration * gallop::SPEED).abs() < 0.018,
            "hoof {i} slides"
        );
    }
    let mut clearance: f32 = 0.;
    for i in 0..96 {
        let skin = sample_joint_matrices(m, clip, duration * i as f32 / 96.);
        assert!(skin.iter().all(|p| p.is_finite()));
        let mut bottom = f32::INFINITY;
        for mesh in &m.meshes {
            for (v, &point) in mesh.positions.iter().enumerate().filter(|(_, p)| p.y < 0.4) {
                let mut y = 0.;
                for k in 0..4 {
                    y += skin[mesh.joints[v][k] as usize].transform_point3(point).y
                        * mesh.weights[v][k];
                }
                bottom = bottom.min(y);
            }
        }
        assert!(bottom > -0.015, "hoof below ground at sample {i}: {bottom}");
        clearance = clearance.max(bottom);
    }
    assert!(
        clearance > 0.05 && clearance < 0.16,
        "suspension {clearance}"
    );
}

#[test]
#[ignore = "slow: fit the saddle and mounting poses on different character bases"]
fn riding_boot_crosses_above_the_saddle_for_different_builds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for body in ["halfling-f", "dwarf-m", "human-f", "giantkin-m"] {
        let dir = super::super::metahumans(root).join("peoples").join(body);
        let mut m = crate::character::load_model(dir.join("character.glb"), &dir).unwrap();
        let saddle = Saddle::fit(root, &mut m).unwrap();
        let rest = saddle.horse.gaits[0].reins[0].inverse();
        for (name, gait) in GAITS.into_iter().zip(&saddle.horse.gaits) {
            let k = m.clips.iter().position(|c| c.name == name).unwrap();
            for (&time, back) in gait.times.iter().zip(&gait.reins) {
                let pose = bake::Pose::sample(&m, k, time);
                for (hand, sign) in [("hand_l", 1.), ("hand_r", -1.)] {
                    let wrist = pose.point(joint(&m, hand).unwrap()) / saddle.scale;
                    let grip = (*back * rest).transform_point3(tack::grip(sign));
                    let distance = wrist.distance(grip);
                    assert!(
                        distance < 0.13,
                        "{body} {name} {hand} wrist to rein {distance}"
                    );
                }
            }
        }
        let pos = |name: &str, part: &str| {
            let k = m.clips.iter().position(|c| c.name == name).unwrap();
            let p = bake::Pose::sample(&m, k, 0.);
            assert!(p.global.iter().all(|mat| mat.is_finite()), "{body}: {name}");
            p.point(joint(&m, part).unwrap()) / saddle.scale
        };
        let boot = |name| pos(name, "foot_r");
        assert!(boot("boot_up").x > 0.45, "{body}");
        assert!(boot("leg_back").x > 0.3, "{body}");
        let top = boot("clear_cantle");
        assert!(
            top.y > pos("seat", "pelvis").y && top.z < -0.5,
            "{body}: {top:?}"
        );
        assert!(boot("leg_down").x < -0.3, "{body}");
        assert!(boot("settle").distance(boot("seat")) < 0.001, "{body}");
    }
}

