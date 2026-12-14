//! A full local party uses the same guest seats and host as remote players.
use solvane_game::coop::{
    host_options, memory_hub, BotGuest, HeadlessHost, HostSide, Notice, Relay,
};
use solvane_game::host::{starting_inventory, Event, Host, Kit, Motion, OpenGround};
use solvane_game::intent::{Intent, PlayerId};
use solvane_rules::fight::FightEvent;
use solvane_rules::save::{Body, CharacterSave, Look, NewCharacter};
use solvane_rules::Rules;
use std::path::PathBuf;
use std::time::Duration;

fn recruit(r: &Rules, name: &str, people: &str, class: &str, body: Body) -> CharacterSave {
    let mut c = r
        .new_character(
            &NewCharacter {
                name: name.into(),
                people: people.into(),
                class: class.into(),
                deity: r.deities_of(people, class).unwrap()[0].clone(),
                look: Look {
                    body,
                    height_m: 1.72,
                    face_seed: 3,
                    face: Default::default(),
                    skin_tone: 0.0,
                    hair: String::new(),
                    beard: String::new(),
                    hair_colour: "#5a3c26".into(),
                    skin_colour: String::new(),
                    eye_colour: "#4a6b8a".into(),
                },
                world: "Veridia".into(),
                seed: 11,
            },
            "test",
            0,
        )
        .unwrap();
    c.level = 10;
    c.inventory = starting_inventory(r, class, c.level, PlayerId(1), 11).unwrap();
    c
}

#[test]
#[ignore = "slow: three co-op guests send their own motion and combat intents in real time"]
fn three_recruits_follow_party_requests_and_the_magician_assists() {
    static RULES: std::sync::OnceLock<Rules> = std::sync::OnceLock::new();
    let r = RULES.get_or_init(|| {
        Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
    });
    let relay = Relay::new();
    let world = || Host::new(r, OpenGround, "Downs", vec![]);
    let mut host = world();
    let foe = host
        .spawn_mob("redjaw_guard", 11, [25., 0., 0.], 270., 0, 0)
        .unwrap();
    let lead = host
        .join_as("Hostling", Kit::default(), [-12., 0., 0.], 90.)
        .unwrap();
    let side = HostSide::open(
        memory_hub(&relay, "Hostling"),
        host_options(r, "test", "Veridia", "Hostling"),
        &mut host,
    );
    let mut server = HeadlessHost { host, side };
    for _ in 0..3 {
        server.step(1, 0.05, 1000., |_, _| 0.);
    }
    let code = server.side.code().unwrap();
    let mut bots = [
        ("Bram", "human", "warrior", Body::M),
        ("Nessa", "human", "cleric", Body::F),
        ("Orin", "elf", "magician", Body::M),
    ]
    .map(|(name, people, class, body)| {
        BotGuest::join(
            memory_hub(&relay, name),
            code,
            "test",
            recruit(r, name, people, class, body),
            world(),
        )
    });

    let advance = |server: &mut HeadlessHost, bots: &mut [BotGuest], ticks| {
        for _ in 0..ticks {
            // Gamehub caps guest sends at 30 Hz by the wall clock.
            std::thread::sleep(Duration::from_millis(35));
            let mut notices = server.step(1, 0.05, 1000., |_, _| 0.);
            for bot in &mut *bots {
                notices.extend(bot.step(
                    0.05,
                    |_, _| 0.,
                    |snap, me| Host::from_snapshot(r, OpenGround, "Downs", vec![], None, snap, me),
                ));
            }
            for n in notices {
                assert!(
                    !matches!(
                        n,
                        Notice::Failed { .. } | Notice::Over { .. } | Notice::Left { .. }
                    ),
                    "{n:?}"
                );
            }
        }
    };
    advance(&mut server, &mut bots, 10);
    assert_eq!(server.host.players().count(), 4);
    let [bram, nessa, orin] = bots.each_ref().map(|b| b.side.me().unwrap());
    let mage = server.host.player(orin).unwrap().unit;
    let x = |s: &HeadlessHost, who| s.host.player(who).unwrap().feet[0];
    let move_leader = |s: &mut HeadlessHost, x| {
        s.host.report_motion(
            lead,
            Motion {
                feet: [x, 0., 0.],
                grounded: true,
                ..Default::default()
            },
        )
    };

    server
        .host
        .apply_intent(lead, Intent::PartyChat("Orin, wait here".into()));
    advance(&mut server, &mut bots, 6);
    let start = [bram, nessa, orin].map(|id| x(&server, id));
    move_leader(&mut server, 0.);
    advance(&mut server, &mut bots, 28);
    assert!((x(&server, orin) - start[2]).abs() < 0.3);
    for (who, from) in [bram, nessa].into_iter().zip(start) {
        assert!(x(&server, who) > from + 3., "only Orin should wait");
    }
    server
        .host
        .apply_intent(lead, Intent::PartyChat("Orin, follow me".into()));
    advance(&mut server, &mut bots, 35);
    assert!(x(&server, orin) > start[2] + 3., "Orin should follow again");

    // Steer only the leader. Require Orin himself to finish a spell on
    // the guard. Starting a cast or summoning a pet is insufficient.
    assert!(!server.host.fight().unit(foe).engaged());
    move_leader(&mut server, 23.5);
    server
        .host
        .apply_intent(lead, Intent::Target(Some(foe as u32)));
    server.host.apply_intent(lead, Intent::AutoAttack(true));
    for _ in 0..240 {
        advance(&mut server, &mut bots, 1);
        // The summon takes 3 s and its cooldown exceeds this entire pull.
        // Repeated starts here mean Orin kept breaking the cast on approach.
        let uses = &server.host.fight().unit(mage).metrics.uses;
        assert!(
            uses.get("summon_elemental").copied().unwrap_or(0) <= 1,
            "{uses:?}"
        );
        for e in server.host.recent_events() {
            if let Event::Fight(FightEvent::Used {
                unit,
                target,
                ability,
                ..
            }) = &e.event
            {
                if *unit == mage && *target == foe {
                    eprintln!("Orin assisted with {ability}");
                    // Count only results replicated back to the authoritative host.
                    for who in [lead, bram, nessa, orin] {
                        let p = server.host.player(who).unwrap();
                        let metrics = &server.host.fight().unit(p.unit).metrics;
                        eprintln!(
                            "{} at {:.2}s, damage {:.0}, healed {:.0}, taken {:.0}, abilities {:?}",
                            p.name,
                            server.host.time_s(),
                            metrics.damage_done,
                            metrics.healing_done,
                            metrics.damage_taken,
                            metrics.uses
                        );
                    }
                    assert!(bots.iter().all(|b| b.world().players().count() == 4));
                    return;
                }
            }
        }
        if !server.host.fight().unit(foe).alive() {
            break;
        }
    }
    panic!("Orin never finished a spell on the leader's target");
}
