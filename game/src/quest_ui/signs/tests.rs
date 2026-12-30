use super::*;

#[test]
#[ignore = "slow: export a studio turntable of the in-game meshes and animation"]
fn quest_sign_studio() {
    use std::fmt::Write;
    let Some(path) = engine::env::path("SOLVANE_SIGN_STUDIO") else {
        return;
    };
    let mut out = String::new();
    writeln!(out, "{}", PARTS.len()).unwrap();
    for part in PARTS {
        let mesh = art::make(part).unwrap();
        let m = mesh.built();
        writeln!(out, "{} {}", m.positions.len(), m.indices.len()).unwrap();
        for (i, p) in m.positions.iter().enumerate() {
            let c = m.colors[i];
            let n = m.normals[i];
            let mat = m.surface_overrides.at_or(i, m.surface);
            writeln!(
                out,
                "{} {} {} {} {} {} {} {} {} {} {} {}",
                p.x,
                p.y,
                p.z,
                n.x,
                n.y,
                n.z,
                c.x,
                c.y,
                c.z,
                mat.metallic,
                mat.roughness,
                mat.emission
            )
            .unwrap();
        }
        for i in &m.indices {
            write!(out, "{i} ").unwrap();
        }
        writeln!(out).unwrap();
    }
    for i in 0..240 {
        let t = i as f32 / 30.;
        let mut places = vec![];
        for (k, mark) in [Offer(Con::White), Return, Talk].into_iter().enumerate() {
            let phase = [0.28, 0.68, 0.39][k];
            let period = 5.2 + phase * 2.7;
            let start = [0.35, 1.68, 2.95][k];
            let time = (8. - 7. * phase) * period + t - start;
            let elapsed = t - 4.58 - k as f32 * 0.36;
            let approach = if (0.0..1.).contains(&elapsed) {
                elapsed
            } else {
                2.
            };
            let farewell = if k == 0 && t >= 6.40 {
                (t - 6.40) / 1.61
            } else {
                2.
            };
            let beat = Beat {
                mark,
                phase,
                time,
                approach,
                farewell,
            };
            beat.draw(Place::new((k as f32 - 1.) * 1.04, 0., 0.), |part, place| {
                places.push((k, part, place))
            });
        }
        writeln!(out, "{}", places.len()).unwrap();
        for (k, part, place) in places {
            let id = PARTS.iter().position(|p| *p == part).unwrap();
            let c = place.tint;
            write!(out, "{k} {id} {} {} {} ", c.r, c.g, c.b).unwrap();
            for f in place.to_matrix().to_cols_array() {
                write!(out, "{f} ").unwrap();
            }
            writeln!(out).unwrap();
        }
    }
    solvane_base::files::write_whole(&path, &out, 0).unwrap();
}

#[test]
fn the_dot_follows_the_hop_and_acceptance_ends_even_with_another_offer() {
    let mut actor = Actor::default();
    let mut beat = actor.beat(Some(Offer(Con::Green)), 0., 0.3, 10., false).unwrap();
    let mut parts = vec![];
    beat.draw(Place::default(), |p, place| parts.push((p, place)));
    assert_eq!(parts[0].0, Part::Stem(Offer(Con::Green)));
    assert_eq!(parts[1].0, Part::Gem(Offer(Con::Green)));
    assert!(parts[0].1.position.y - parts[1].1.position.y > 0.37);
    beat = actor.beat(Some(Talk), 0., 1., 4., false).unwrap();
    assert_eq!(beat.approach, 0.);
    assert_eq!(
        actor.beat(Some(Talk), 0., 2., 6., false).unwrap().approach,
        1.
    );
    assert_eq!(
        actor.beat(Some(Talk), 0., 3., 4., false).unwrap().approach,
        2.
    );
    actor.beat(Some(Talk), 0., 4., 9., false);
    assert_eq!(
        actor.beat(Some(Talk), 0., 5., 4., false).unwrap().approach,
        0.
    );
    assert_eq!(actor.beat(None, 0., 6., 4., true).unwrap().farewell, 0.);
    beat = actor.beat(Some(Return), 0., 7., 4., false).unwrap();
    assert_eq!(beat.mark, Offer(Con::Green));
    parts.clear();
    beat.draw(Place::default(), |p, place| parts.push((p, place)));
    assert!(parts.iter().any(|(part, _)| *part == Part::Spark));
    assert_eq!(
        actor.beat(Some(Return), 0., 8., 4., false).unwrap().mark,
        Return
    );
    assert!(actor.beat(None, 0., 9., 4., false).is_none());
    let locked = actor.beat(Some(Locked), 0., 10.9, 4., false).unwrap();
    locked.draw(Place::default(), |p, _| assert_ne!(p, Part::Spark));
}

#[test]
#[ignore = "slow: builds a host and uploads the complete sign set to a headless world"]
fn signs_follow_the_local_log_and_clear_on_hide_or_stream_out() {
    use crate::host::{Kit, OpenGround};
    use solvane_rules::test_rules;
    let rules = test_rules();
    let book = QuestBook::load(
        solvane_base::repo::data().join("world/veridia/quests.json"),
        rules,
    )
    .unwrap();
    let mut host = Host::new(rules, OpenGround, "Cinderwick", vec![]);
    let mut kit = Kit::new("enchanter", "human", 1);
    let mark = |kit: &Kit, who, locked| {
        let mark = book.quest_mark(&kit.quests, kit.quest_access(1), who, locked);
        mark.map(|m| Sign::of(m, rules, kit.level))
    };
    assert_eq!(mark(&kit, "lix_shade", false), None);
    assert_eq!(mark(&kit, "lix_shade", true), Some(Locked));
    assert_eq!(mark(&kit, "rissa_brass", true), Some(Offer(Con::White)));
    // Bim has only follow-ups: no sign before the first of them is open.
    assert_eq!(mark(&kit, "bim_bright", true), None);
    kit.quests
        .active
        .insert("the_cold_seal".into(), Default::default());
    assert_eq!(mark(&kit, "rissa_brass", false), Some(Talk));
    kit.class = "warrior".into();
    assert_eq!(mark(&kit, "rissa_brass", false), Some(Offer(Con::White)));
    // Her open work is all of level 1.
    for (level, con) in [(4, Con::LightBlue), (5, Con::Green), (9, Con::Grey), (1, Con::White)] {
        kit.level = level;
        assert_eq!(mark(&kit, "rissa_brass", false), Some(Offer(con)));
    }
    kit.quests
        .active
        .insert("one_badge_two_owners".into(), Default::default());
    assert_eq!(mark(&kit, "boro_rivet", false), Some(Talk));
    kit.quests
        .active
        .get_mut("one_badge_two_owners")
        .unwrap()
        .step = 1;
    kit.class = "enchanter".into();
    assert_eq!(mark(&kit, "rissa_brass", false), Some(Return));
    host.set_quests(std::sync::Arc::new(book));
    let who = host.join_as("Reader", kit, [0.; 3], 0.).unwrap();
    let mut ui = QuestUi::new(
        &solvane_base::repo::game().join("ui"),
        rules,
        Default::default(),
    )
    .unwrap();
    let mut world = World::new();
    let me = world.spawn(Mesh::new());
    let mut g = crate::townsfolk::Giver {
        id: "rissa_brass".into(),
        entity: Some(world.spawn(Mesh::new())),
        name: "Rissa Brass".into(),
        town: "cinderwick".into(),
        feet: Vec3::Z * 3.,
        seen: Vec3::Z * 3.,
        yaw_deg: 0.,
        in_dungeon: false,
    };
    let mut draw = |ui: &mut QuestUi, giver, hidden| {
        ui.world_signs(
            &mut world,
            &host,
            who,
            &[giver],
            me,
            1.,
            &Default::default(),
            hidden,
        )
        .unwrap();
    };
    for _ in 0..500 {
        draw(&mut ui, g.clone(), false);
        if ui.signs.batches.len() == PARTS.len() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let showing = |ui: &QuestUi| {
        ui.signs
            .batches
            .iter()
            .zip(PARTS)
            .filter_map(|(b, p)| b.visible.then_some(p))
            .collect::<Vec<_>>()
    };
    assert_eq!(showing(&ui), [Part::Stem(Return), Part::Gem(Return)]);
    draw(&mut ui, g.clone(), true);
    assert!(showing(&ui).is_empty());
    draw(&mut ui, g.clone(), false);
    assert_eq!(showing(&ui).len(), 2);
    g.entity = None;
    draw(&mut ui, g, false);
    assert!(showing(&ui).is_empty());
}
