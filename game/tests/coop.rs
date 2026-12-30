//! Co-op in the game without a GPU: a host and guests in one process over
//! gamehub's in-memory relay. The host runs the world; each guest's copy of
//! it must show the same fight, and what a guest asks for must happen.

use solvane_game::coop::{memory_hub, BotGuest, GuestSide, HostSide, Notice, Relay};
use solvane_game::host::{Event, Host, Kit, OpenGround};
use solvane_game::intent::{Intent, PlayerId};
use solvane_rules::fight::FightEvent;
use solvane_rules::save::{Body, CharacterSave, Look, NewCharacter};
use solvane_rules::UnitId;

const BUILD: &str = "test";

use solvane_rules::test_rules as rules;

fn character(name: &str, people: &str, class: &str, level: u32) -> CharacterSave {
    let r = rules();
    let deity = r.deities_of(people, class).unwrap()[0].clone();
    let mut c = r
        .new_character(
            &NewCharacter {
                name: name.into(),
                people: people.into(),
                class: class.into(),
                deity,
                look: Look {
                    body: Body::F,
                    // Humans stand 1.60 to 1.95 m (character.json).
                    height_m: 1.75,
                    face_seed: 1,
                    persona: Default::default(),
                    face: Default::default(),
                    skin_tone: 0.0,
                    hair: String::new(),
                    beard: String::new(),
                    hair_colour: Some(engine::srgb::Srgb([0x6b, 0x4a, 0x2f])),
                    skin_colour: None,
                    brows: String::new(),
                    complexion: String::new(),
                    eye_colour: Some(engine::srgb::Srgb([0x4a, 0x6b, 0x8a])),
                },
                world: "Veridia".into(),
                seed: 7,
            },
            BUILD,
            0,
        )
        .unwrap();
    // Bring it to `level` with the kit of that level.
    if level != c.level {
        let kit = solvane_game::host::starting_inventory(r, class, level, PlayerId(1), 7).unwrap();
        c.inventory = kit;
        c.level = level;
    }
    c
}

/// The host's world: one gnoll camp-mate, the host's paladin far off.
fn world() -> (Host, UnitId) {
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    let gnoll = h
        .spawn_mob("redjaw_scout", 4, [20.0, 0.0, 0.0], 270.0, 0, 0)
        .unwrap();
    h.join_as("Hostling", Kit::default(), [-60.0, 0.0, 0.0], 90.0)
        .unwrap();
    (h, gnoll)
}

fn make(snap: &solvane_game::host::WorldSnap, me: PlayerId) -> Result<Host, String> {
    Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, snap, me)
}

/// A guest's world before the host's arrives.
fn stand_in() -> Host {
    Host::new(rules(), OpenGround, "Downs", vec![])
}

struct Table {
    relay: Relay,
    host: Host,
    side: HostSide,
    ticks: u64,
}

impl Table {
    fn new() -> (Table, UnitId) {
        let relay = Relay::new();
        let (mut host, gnoll) = world();
        let opts = solvane_game::coop::host_options(rules(), BUILD, "Veridia", "Hostling");
        let side = HostSide::open(memory_hub(&relay, "Hostling"), opts, &mut host);
        (
            Table {
                relay,
                host,
                side,
                ticks: 0,
            },
            gnoll,
        )
    }

    /// One rules tick on the host and a frame on every guest.
    fn step(&mut self, guests: &mut [(&mut GuestSide, &mut Host)]) -> Vec<Notice> {
        let mut out = self.side.poll(&mut self.host, |h, _| {
            let p = h.player(PlayerId(0)).unwrap();
            ([p.feet[0] + 2.0, p.feet[1], p.feet[2]], p.yaw_deg)
        });
        self.host.tick();
        self.ticks += 1;
        // Mobs walk where the fight puts them (no Engine here).
        let units: Vec<UnitId> = self.host.mobs().map(|m| m.unit).collect();
        for u in units {
            if let Some(o) = self.host.mob_order(u, 0.05) {
                let m = self.host.mob(u).unwrap().feet;
                let f = [
                    m[0] + o.velocity[0] * 0.05,
                    m[1],
                    m[2] + o.velocity[2] * 0.05,
                ];
                self.host.report_mob(u, o.teleport.unwrap_or(f), false);
            }
        }
        self.side.publish(&mut self.host, 1000.0).unwrap();
        for (g, copy) in guests.iter_mut() {
            out.extend(g.poll(copy, make));
            // A guest moves itself: it stays where it is and says so.
            if copy.is_mirror() {
                if let Some(me) = g.me() {
                    let _ = copy.move_order(me);
                }
                g.report(copy, self.ticks as f32 / 20.0);
            }
        }
        out
    }
}

#[test]
#[ignore = "slow: 156 ms here, over the 100 ms fast-test limit"]
fn a_guest_joins_fights_and_sees_the_same_fight() {
    let (mut t, gnoll) = Table::new();
    let mut copy = stand_in();
    // Open, then join with the code.
    let mut code = None;
    for _ in 0..3 {
        for n in t.step(&mut []) {
            if let Notice::Opened { code: c } = n {
                code = Some(c);
            }
        }
    }
    let code = code.expect("the world opened");
    let mut g = GuestSide::join(
        memory_hub(&t.relay, "Bram"),
        &code,
        BUILD,
        character("Bram", "human", "warrior", 10),
    );
    let mut notices = vec![];
    for _ in 0..5 {
        notices.extend(t.step(&mut [(&mut g, &mut copy)]));
    }
    assert!(
        notices.iter().any(|n| matches!(
            n,
            Notice::Joined {
                who: PlayerId(1),
                ..
            }
        )),
        "the host saw Bram join: {notices:?}"
    );
    assert!(
        notices
            .iter()
            .any(|n| matches!(n, Notice::Welcome { who: PlayerId(1) })),
        "Bram is in: {notices:?}"
    );
    let me = g.me().unwrap();
    assert!(copy.is_mirror(), "the guest has the world");
    let c = &mut copy;
    assert_eq!(c.fight().units().len(), t.host.fight().units().len());
    assert_eq!(c.player(me).unwrap().name, "Bram");
    // Bram stands beside the host, as the host put him.
    let feet = t.host.player(me).unwrap().feet;
    assert!((feet[0] - -58.0).abs() < 0.01, "{feet:?}");

    // Bram walks up to the gnoll (he moves himself), targets it and fights.
    c.report_motion(
        me,
        solvane_game::host::Motion {
            feet: [18.5, 0.0, 0.0],
            grounded: true,
            velocity: [0.0; 3],
            ..Default::default()
        },
    );
    g.act(c, Intent::Target(Some(gnoll as u32)));
    g.act(c, Intent::AutoAttack(true));
    let mut died = false;
    let mut hits = 0;
    for _ in 0..6000 {
        t.step(&mut [(&mut g, &mut copy)]);
        let c = &mut copy;
        for e in c.take_events() {
            match e.event {
                Event::Fight(FightEvent::Hit { user, .. })
                    if user == c.player(me).unwrap().unit =>
                {
                    hits += 1
                }
                Event::Fight(FightEvent::Died { unit, .. }) if unit == gnoll => died = true,
                _ => {}
            }
        }
        if died {
            break;
        }
    }
    let c = &copy;
    assert!(hits > 0, "Bram's blows show on his screen");
    assert!(died, "the gnoll died, and Bram saw it");
    assert!(!c.fight().unit(gnoll).alive());
    // The kill paid Bram (the host's word, on his copy).
    let xp = c.player(me).unwrap().kit.xp;
    assert!(xp > 0.0 || c.player(me).unwrap().kit.level > 10, "xp {xp}");
    assert_eq!(xp, t.host.player(me).unwrap().kit.xp);
    // Every unit is as the host has it.
    for u in 0..t.host.fight().units().len() {
        let mut a = t.host.fight().mirror(u);
        let mut b = c.fight().mirror(u);
        if c.player(me).is_some_and(|p| p.unit == u) {
            // Bram's own place is his own.
            a.pos = b.pos;
        }
        a.ready_at.clear();
        b.ready_at.clear();
        assert_eq!(a, b, "unit {u}");
    }
    // Inside the bandwidth budget (session.json: 16 KB/s per guest).
    let seconds = t.ticks as f32 / 20.0;
    let kb_s = t.side.bytes_out() as f32 / 1024.0 / seconds;
    eprintln!("host sent {kb_s:.2} KB/s over {seconds:.0} s");
    assert!(kb_s < 16.0, "{kb_s:.1} KB/s");

    // Bram goes home; the host's world goes on without him.
    g.leave();
    let mut left = false;
    for _ in 0..3 {
        for n in t.step(&mut []) {
            left |= matches!(
                n,
                Notice::Left {
                    who: PlayerId(1),
                    ..
                }
            );
        }
    }
    assert!(left);
    assert!(t.host.player(me).is_none());

    // A second friend arrives later: the world she gets has Bram's old unit.
    let mut g2 = GuestSide::join(
        memory_hub(&t.relay, "Wren"),
        &code,
        BUILD,
        character("Wren", "human", "cleric", 10),
    );
    let mut copy2 = stand_in();
    for _ in 0..5 {
        t.step(&mut [(&mut g2, &mut copy2)]);
    }
    assert!(copy2.is_mirror(), "Wren has the world");
    let c2 = &copy2;
    assert_eq!(g2.me(), Some(PlayerId(1)));
    assert_eq!(c2.fight().units().len(), t.host.fight().units().len());
    assert_eq!(c2.player(PlayerId(1)).unwrap().name, "Wren");
}

#[test]
fn a_guest_of_another_build_is_refused() {
    let (mut t, _) = Table::new();
    let mut code = None;
    for _ in 0..3 {
        for n in t.step(&mut []) {
            if let Notice::Opened { code: c } = n {
                code = Some(c);
            }
        }
    }
    let mut g = GuestSide::join(
        memory_hub(&t.relay, "Old"),
        &code.unwrap(),
        "0.001",
        character("Old", "human", "warrior", 1),
    );
    let mut copy = stand_in();
    let mut notices = vec![];
    for _ in 0..5 {
        notices.extend(t.step(&mut [(&mut g, &mut copy)]));
    }
    assert!(g.is_over());
    assert!(
        notices
            .iter()
            .any(|n| matches!(n, Notice::Over { reason } if reason.contains("version"))),
        "{notices:?}"
    );
    assert!(t.host.player(PlayerId(1)).is_none());
}

/// A friend whose character the world cannot take is told so and leaves the
/// seat free, rather than waiting before a world that never comes.
#[test]
fn a_guest_the_world_cannot_take_is_told_why() {
    let (mut t, _) = Table::new();
    t.step(&mut []);
    let mut odd = character("Odd", "human", "warrior", 1);
    odd.class = "ratcatcher".into();
    let mut g = GuestSide::join(
        memory_hub(&t.relay, "Odd"),
        t.side.code().unwrap(),
        BUILD,
        odd,
    );
    let mut copy = stand_in();
    let mut notices = vec![];
    for _ in 0..5 {
        notices.extend(t.step(&mut [(&mut g, &mut copy)]));
    }
    assert!(g.is_over());
    let told = |n: &Notice| matches!(n, Notice::Over { reason } if reason.contains("ratcatcher"));
    assert!(notices.iter().any(told), "{notices:?}");
    assert!(t.host.player(PlayerId(1)).is_none());
}

/// The friend of the co-op demo (`SOLVANE_DEMO=coop`): it joins beside the
/// host, takes the host's foe and lands blows of its own, though the gnoll
/// is busy with the host and never noticed it.
#[test]
#[ignore = "slow: 1484 ms here, over the 100 ms fast-test limit"]
fn the_demo_friend_joins_the_hosts_fight() {
    let (mut t, gnoll) = Table::new();
    let mut code = None;
    for _ in 0..3 {
        for n in t.step(&mut []) {
            if let Notice::Opened { code: c } = n {
                code = Some(c);
            }
        }
    }
    // The host fights the gnoll.
    let lead = PlayerId(0);
    t.host.report_motion(
        lead,
        solvane_game::host::Motion {
            feet: [18.5, 0.0, 0.0],
            grounded: true,
            velocity: [0.0; 3],
            ..Default::default()
        },
    );
    t.host
        .apply_intent(lead, Intent::Target(Some(gnoll as u32)));
    t.host.apply_intent(lead, Intent::AutoAttack(true));
    let mut bot = BotGuest::join(
        memory_hub(&t.relay, "Bram"),
        &code.unwrap(),
        BUILD,
        character("Bram", "human", "warrior", 10),
        stand_in(),
    );
    for tick in 0..2400 {
        t.step(&mut []);
        for _ in 0..3 {
            bot.step(1.0 / 60.0, |_, _| 0.0, make);
        }
        // Guests send at most 30 times a second by the clock on the wall:
        // real time passes while the friend joins and picks its foe.
        if tick < 40 {
            std::thread::sleep(std::time::Duration::from_millis(35));
        }
        if bot.kills_seen > 0 {
            break;
        }
    }
    assert!(bot.hits_seen > 0, "the friend landed blows");
    assert_eq!(bot.kills_seen, 1, "and saw the gnoll die");
}

/// Wild animals are the host's: a guest gets the ones the host has as
/// units, and a parked unit made over into another animal arrives as that.
fn party_lines(h: &Host) -> Vec<(PlayerId, &str, &str)> {
    h.recent_events()
        .iter()
        .filter_map(|s| match &s.event {
            Event::PartyChat { who, name, text } => Some((*who, name.as_str(), text.as_str())),
            _ => None,
        })
        .collect()
}

#[test]
fn party_chat_reaches_the_companion_and_its_reply_returns_through_the_host() {
    let (mut t, _) = Table::new();
    t.step(&mut []);
    assert!(!t.host.in_party());
    t.host
        .apply_intent(PlayerId(0), Intent::PartyChat("Anyone there?".into()));
    let mut bram = BotGuest::join(
        memory_hub(&t.relay, "Bram"),
        t.side.code().unwrap(),
        BUILD,
        character("Bram", "human", "warrior", 10),
        stand_in(),
    );
    // Finish joining before taking a step. The first reply can then be
    // sent immediately, without sleeping for the real-time send throttle.
    for _ in 0..2 {
        t.step(&mut []);
        bram.side.poll(&mut bram.copy, make);
    }
    let me = bram.side.me().unwrap();
    t.host.keep_log();
    bram.copy.keep_log();
    assert!(t.host.in_party() && bram.world().in_party());
    bram.copy
        .apply_intent(PlayerId(0), Intent::PartyChat("Bram, follow me".into()));
    let start = bram.world().player(me).unwrap().feet;
    let host = PlayerId(0);
    let send = |h: &mut Host, who, line: &str| h.apply_intent(who, Intent::PartyChat(line.into()));
    send(&mut t.host, PlayerId(99), "Bram, wait here");
    send(&mut t.host, host, "fake\nBram, follow me");
    send(&mut t.host, host, " Bram, wait here ");
    send(&mut t.host, host, "Bram, follow me");
    for _ in 0..2 {
        t.step(&mut []);
        bram.step(0.05, |_, _| 0.0, make);
    }
    let stopped = bram.world().player(me).unwrap().feet;
    assert_eq!(stopped, start);
    for h in [&t.host, bram.world()] {
        assert_eq!(
            party_lines(h),
            [
                (host, "Hostling", "Bram, wait here"),
                (me, "Bram", "I'll wait here unless I have to fight."),
            ]
        );
        assert!(!h
            .log()
            .unwrap()
            .iter()
            .any(|e| matches!(e.intent, Intent::PartyChat(_))));
    }
    send(&mut t.host, host, "Bram, follow me");
    t.step(&mut []);
    bram.step(0.05, |_, _| 0.0, make);
    assert_ne!(bram.world().player(me).unwrap().feet, stopped);
    // Leaving flushes pending guest intents even in a sub-frame test.
    bram.side.leave();
    t.step(&mut []);
    assert!(t.host.player(me).is_none());
    assert!(!t.host.in_party());
    assert!(t.host.recent_events().iter().any(|e| matches!(
        &e.event, Event::PartyChat { who, text, .. }
            if *who == me && text == "Right behind you."
    )));
}

#[test]
fn party_chat_guests_see_the_same_sender_once() {
    let (mut t, _) = Table::new();
    t.step(&mut []);
    let join = |name| {
        GuestSide::join(
            memory_hub(&t.relay, name),
            t.side.code().unwrap(),
            BUILD,
            character(name, "human", "warrior", 10),
        )
    };
    let (mut a, mut b) = (join("Wren"), join("Bram"));
    let (mut first, mut second) = (stand_in(), stand_in());
    for _ in 0..3 {
        t.step(&mut []);
        a.poll(&mut first, make);
        b.poll(&mut second, make);
    }
    let sender = a.me().unwrap();
    assert_ne!(sender, b.me().unwrap());
    // The sender waits for the host's echo just like the other guest.
    let line = "Arnd, let's cross the river.";
    a.act(&mut first, Intent::PartyChat(line.into()));
    assert!(party_lines(&first).is_empty());
    t.step(&mut [(&mut a, &mut first), (&mut b, &mut second)]);
    for h in [&t.host, &first, &second] {
        assert_eq!(party_lines(h), [(sender, "Wren", line)]);
    }
}

#[test]
fn wild_animals_reach_a_guest() {
    use solvane_game::host::WildWay;
    let (mut t, _) = Table::new();
    let mut code = None;
    for _ in 0..3 {
        for n in t.step(&mut []) {
            if let Notice::Opened { code: c } = n {
                code = Some(c);
            }
        }
    }
    // Real camps contain permanent passives, even far from the guest.
    // One infinite duration used to drop the entire JSON snapshot.
    let chief = t
        .host
        .spawn_mob("war_chief_ironmaw", 16, [400.0, 0.0, 1.0], 0.0, 55, 0)
        .unwrap();
    let hind = t
        .host
        .spawn_wild("red_deer_hind", 8, [-50.0, 0.0, 5.0], 10.0, WildWay::Flee)
        .unwrap();
    let mut g = GuestSide::join(
        memory_hub(&t.relay, "Bram"),
        &code.unwrap(),
        BUILD,
        character("Bram", "human", "warrior", 10),
    );
    let mut copy = stand_in();
    for _ in 0..5 {
        t.step(&mut [(&mut g, &mut copy)]);
    }
    assert!(copy.is_mirror());
    let passives = t.host.fight().mirror(chief).statuses;
    assert!(passives.iter().any(|s| s.ends == f32::INFINITY));
    assert_eq!(copy.fight().mirror(chief).statuses, passives);
    let m = copy.mob(hind).expect("the hind is in the guest's world");
    assert_eq!(m.creature, "red_deer_hind");
    assert_eq!(m.wild, Some(WildWay::Flee));
    // The herd walks it (the game's report on the host); the guest sees where.
    t.host.report_wild(hind, [-44.0, 0.0, 9.0], 80.0);
    for _ in 0..6 {
        t.step(&mut [(&mut g, &mut copy)]);
    }
    assert_eq!(copy.mob(hind).unwrap().feet, [-44.0, 0.0, 9.0]);
    // Its herd goes out of reach: parked. Then a boar takes the unit, and
    // a second animal gets a new one.
    t.host.park_wild(hind);
    for _ in 0..3 {
        t.step(&mut [(&mut g, &mut copy)]);
    }
    assert!(copy.mob(hind).unwrap().gone());
    let boar = t
        .host
        .spawn_wild("razorback_boar", 9, [-40.0, 0.0, 0.0], 0.0, WildWay::Defend)
        .unwrap();
    assert_eq!(boar, hind, "the parked unit is used again");
    let fox = t
        .host
        .spawn_wild("red_fox", 6, [-30.0, 0.0, 0.0], 0.0, WildWay::Flee)
        .unwrap();
    for _ in 0..6 {
        t.step(&mut [(&mut g, &mut copy)]);
    }
    let m = copy.mob(boar).unwrap();
    assert_eq!(
        (m.creature.as_str(), m.level, m.gone()),
        ("razorback_boar", 9, false)
    );
    assert_eq!(m.wild, Some(WildWay::Defend));
    assert!(copy.fight().unit(boar).alive());
    assert_eq!(
        copy.fight().unit(boar).sheet().name,
        t.host.fight().unit(boar).sheet().name
    );
    assert_eq!(copy.mob(fox).unwrap().creature, "red_fox");
    for u in [boar, fox] {
        let mut a = t.host.fight().mirror(u);
        let mut b = copy.fight().mirror(u);
        a.ready_at.clear();
        b.ready_at.clear();
        assert_eq!(a, b, "unit {u}");
    }
}

/// A real level-one spell on the host. A joining guest must see a distinct
/// creature at its owner's side, not a second body hidden inside the owner.
#[test]
#[ignore = "slow: loads the combat rules, casts over 80 host ticks and builds a guest"]
fn summoned_elemental_follows_and_replicates() {
    let mut host = stand_in();
    let who = host
        .join_as("Ava", Kit::new("magician", "elf", 1), [0.0; 3], 0.0)
        .unwrap();
    let owner = host.player(who).unwrap().unit;
    let cast = Intent::UseAbility("summon_elemental".into());
    host.apply_intent(who, cast.clone());
    assert!(host.fight().pet_of(owner).is_none());
    for _ in 0..80 {
        host.tick();
    }
    let id = host
        .fight()
        .pet_of(owner)
        .expect("a new magician can summon");
    assert_eq!(host.fight().unit(id).pet_kind(), Some("earth_elemental"));
    assert!(host.fight().distance(owner, id) > 1.0);
    // Fight::summon replaces a living summon when the new cast completes.
    // A joining guest must see only the replacement alive.
    let first = id;
    host.apply_intent(who, cast);
    assert_eq!(host.fight().pet_of(owner), Some(first));
    for _ in 0..80 {
        host.tick();
    }
    let id = host.fight().pet_of(owner).unwrap();
    assert_ne!(id, first);
    assert!(!host.fight().unit(first).alive());
    host.put_player(who, [60., 4., 0.], 0.0);
    host.tick();
    assert!(host.fight().distance(owner, id) < 2.0);
    let snap = solvane_game::host::Publisher::new().snapshot(&host, 0.0);
    let copy = make(&snap, who).unwrap();
    assert_eq!(copy.fight().pet_of(owner), Some(id));
    assert!(!copy.fight().unit(first).alive());
    assert_eq!(copy.fight().unit(id).pet_kind(), Some("earth_elemental"));
    // The guest protocol packs positions in centimetres.
    for (a, b) in copy
        .fight()
        .unit(id)
        .pos()
        .into_iter()
        .zip(host.fight().unit(id).pos())
    {
        assert!((a - b).abs() <= 0.0051);
    }
    let looks = solvane_game::encounters::CreatureLooks::load(
        &solvane_base::repo::data().join("looks/creatures.json"),
    )
    .unwrap();
    for p in &rules().mobs.pets {
        assert!(!looks.models_of(&p.id).unwrap().is_empty());
    }
    host.leave(who);
    assert!(!host.fight().unit(id).alive());
}

/// With SOLVANE_TEST_LIVE_HUB=1 this also checks the configured relay, in a
/// private room with disposable characters. Normally the test stays offline.
#[test]
#[ignore = "slow: a complete 4096-mob world through both snapshot workers"]
fn a_full_world_opens_once_and_a_late_guest_keeps_up() {
    use solvane_game::coop::{host_options, HubConfig};
    use std::time::{Duration, Instant};

    let relay = Relay::new();
    let live = engine::env::flag("SOLVANE_TEST_LIVE_HUB", false);
    let config =
        live.then(|| HubConfig::load(solvane_base::repo::game()).unwrap());
    let connect = |name| match &config {
        Some(cfg) => cfg.connect(name),
        None => memory_hub(&relay, name),
    };
    let (mut h, _) = world();
    for i in 1..4096 {
        let feet = [200.0 + i as f32 * 0.317, 0.0, (i % 79) as f32 * 1.71];
        h.spawn_mob("redjaw_scout", 4, feet, i as f32 * 0.071, i, 0)
            .unwrap();
    }
    let raw = solvane_game::host::Publisher::new().snapshot(&h, 0.0);
    assert!(serde_json::to_value(&raw).unwrap().to_string().len() > 1 << 20);
    let mut options = host_options(rules(), BUILD, "Veridia", "Test host");
    options.public = false;
    let mut side = HostSide::open(connect("Test host"), options, &mut h);
    let mut guest: Option<GuestSide> = None;
    let mut copy = stand_in();
    let start = Instant::now();
    let mut welcome = None;
    while start.elapsed() < Duration::from_secs(30) {
        for notice in side.poll(&mut h, |_, _| ([-58.0, 0.0, 0.0], 90.0)) {
            if let Notice::Failed { reason } = notice {
                panic!("{reason}");
            }
        }
        if side.code().is_some() {
            h.tick();
            side.publish(&mut h, 1000.0).unwrap();
            if h.tick_count() == 1 {
                assert_eq!(side.bytes_out(), 0, "birth delta sent before opening state");
            }
        }
        if guest.is_none() && side.bytes_by_part().get("snap").copied().unwrap_or(0) > 0 {
            let bytes = side.bytes_by_part()["snap"];
            assert!((16384..(1 << 20) - 128).contains(&bytes));
            eprintln!("opening snapshot: {bytes} bytes");
            guest = Some(GuestSide::join(
                connect("Bram"),
                side.code().unwrap(),
                BUILD,
                character("Bram", "human", "warrior", 10),
            ));
        }
        if let Some(g) = &mut guest {
            for notice in g.poll(&mut copy, make) {
                match notice {
                    Notice::Over { reason } => panic!("{reason}"),
                    Notice::Welcome { .. } => welcome = Some(copy.tick_count()),
                    _ => {}
                }
            }
            if welcome.is_some_and(|t| copy.tick_count() >= t + 5) {
                assert_eq!(copy.mobs().count(), 4096);
                assert_eq!(copy.player(PlayerId(1)).unwrap().name, "Bram");
                side.leave();
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(if live { 50 } else { 2 }));
    }
    panic!("guest did not receive the world and five subsequent ticks");
}
