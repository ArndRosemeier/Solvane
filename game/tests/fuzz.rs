//! A random party plays the real rules for a while, and three things must hold all along:
//! nothing panics, a co-op guest's copy (over the relay's ticks and over the game server's
//! view) shows what the host's world holds, and a character saved and loaded is the same one.
//!
//! Slow suite only: `cargo test -p solvane_game --test fuzz -- --ignored --nocapture`.
//! `FUZZ_SEED=<n>` plays one seed again (a failure names its seed), `FUZZ_SEEDS=<n>` plays
//! more of them, `FUZZ_TICKS=<n>` plays longer, `FUZZ_TELL=1` prints what everyone does.

use engine::rng::SplitMix64;
use solvane_game::encounters::{Camp, CampMob};
use solvane_game::host::server::{Brought, HostWorld, Seats, Solvane};
use solvane_game::host::view::world_snap;
use solvane_game::host::{
    starting_inventory, ExchangeOp, Host, LifeLook, Motion, OpenGround, Publisher, WorldSnap,
};
use solvane_game::intent::{Cheat, Intent, PlayerId};
use solvane_rules::fight::PetCommand;
use solvane_rules::inventory::{ItemOp, Loc};
use solvane_rules::save::{Body, CharacterSave, Look, NewCharacter, WorldSave};
use solvane_rules::Rules;
use solvane_server::transport::memory::{self, ClientEnd, ServerEnd};
use solvane_server::{Server, Settings, Standing, View};
use std::path::PathBuf;
use std::sync::OnceLock;

const BUILD: &str = "test";
const CLOCK_S: f64 = 3600.0;

fn rules() -> &'static Rules {
    static R: OnceLock<Rules> = OnceLock::new();
    R.get_or_init(|| Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap())
}

fn env(name: &str, usual: u64) -> u64 {
    std::env::var(name).map_or(usual, |v| v.parse().unwrap_or_else(|e| panic!("{name}={v}: {e}")))
}

fn below(rng: &mut SplitMix64, n: usize) -> usize {
    (rng.next_u64() % n.max(1) as u64) as usize
}

fn pick<'a, T>(rng: &mut SplitMix64, of: &'a [T]) -> Option<&'a T> {
    of.get(below(rng, of.len()))
}

fn character(rng: &mut SplitMix64, seat: u8) -> CharacterSave {
    let r = rules();
    let pairs: Vec<(String, String)> = (r.races.keys())
        .flat_map(|p| r.classes.keys().map(move |c| (p.clone(), c.clone())))
        .filter(|(p, c)| r.creation(p).unwrap().classes.contains(c))
        .collect();
    let (people, class) = pick(rng, &pairs).expect("some people has a class").clone();
    let [lo, hi] = r.creation(&people).unwrap().height_m;
    let level = [1, 4, 10, 20, 35, 60][below(rng, 6)];
    let new = NewCharacter {
        name: ["Arn", "Bea", "Cole", "Dara"][seat as usize].into(),
        deity: r.deities_of(&people, &class).unwrap()[0].clone(),
        people,
        class: class.clone(),
        look: Look {
            body: Body::F,
            height_m: (lo + hi) / 2.0,
            face_seed: 1,
            persona: Default::default(),
            face: Default::default(),
            skin_tone: 0.0,
            hair: String::new(),
            beard: String::new(),
            hair_colour: Some(engine::srgb::Srgb([0x5a, 0x3c, 0x26])),
            skin_colour: None,
            eye_colour: Some(engine::srgb::Srgb([0x4a, 0x6b, 0x8a])),
        },
        world: "Veridia".into(),
        seed: rng.next_u64() >> 12,
    };
    let mut c = r.new_character(&new, BUILD, 0).unwrap();
    c.level = level.max(c.level);
    c.inventory = starting_inventory(r, &class, c.level, PlayerId(seat), new.seed).unwrap();
    c
}

/// Every creature and boss of the bestiary, with a level it is met at.
fn bestiary() -> Vec<(String, u32)> {
    let b = &rules().bestiary;
    (b.creatures.iter().map(|c| (c.id.clone(), c.levels[0])))
        .chain(b.bosses.iter().map(|x| (x.id.clone(), x.level)))
        .collect()
}

fn camps(rng: &mut SplitMix64, host: &mut Host) {
    let all = bestiary();
    for n in 0..14 {
        let at = [below(rng, 700) as f32 - 100.0, below(rng, 160) as f32 - 80.0];
        let mobs: Vec<CampMob> = (0..1 + below(rng, 4))
            .map(|i| {
                let (creature, level) = pick(rng, &all).unwrap().clone();
                serde_json::from_value(serde_json::json!({
                    "creature": creature, "level": level, "at": [i as f32 * 3.0, 0.0], "yaw_deg": 90.0,
                }))
                .unwrap()
            })
            .collect();
        let looks = vec![LifeLook { can: vec![], walk_mps: 1.4 }; mobs.len()];
        let mut camp: Camp = serde_json::from_value(serde_json::json!({
            "id": format!("fuzz_{n}"), "name": format!("Camp {n}"), "at": at, "mobs": [],
        }))
        .unwrap();
        camp.mobs = mobs;
        camp.sleeps = true;
        host.register_sleepy_camp(camp, None, looks, |_, _, _| Ok(0.0)).unwrap();
    }
}

fn places(rng: &mut SplitMix64, host: &Host, who: PlayerId) -> Loc {
    let inv = host.inventory(who).unwrap();
    let mut all: Vec<Loc> = inv.cells().into_iter().map(|(l, _)| l).collect();
    all.extend((0..19).map(Loc::Worn));
    all.extend((0..4).map(Loc::BagSlot));
    *pick(rng, &all).unwrap()
}

/// Something a player may do now.
fn intent(rng: &mut SplitMix64, host: &Host, who: PlayerId) -> Intent {
    let p = host.player(who).unwrap();
    let near: Vec<u32> = (host.fight().units().iter().enumerate())
        .filter(|(_, u)| u.alive() && (u.pos()[0] - p.feet[0]).hypot(u.pos()[2] - p.feet[2]) < 40.0)
        .map(|(i, _)| i as u32)
        .collect();
    let known: Vec<String> =
        (host.fight().unit(p.unit).sheet().abilities.iter()).map(|a| a.id.clone()).collect();
    let others: Vec<PlayerId> = host.players().map(|(w, _)| w).filter(|w| *w != who).collect();
    match below(rng, 100) {
        0..=39 => pick(rng, &known).map_or(Intent::TabTarget, |a| Intent::UseAbility(a.clone())),
        40..=49 => Intent::TabTarget,
        50..=56 => Intent::Target(pick(rng, &near).copied()),
        57..=62 => Intent::AutoAttack(below(rng, 4) != 0),
        63..=66 => Intent::Pet(
            [
                PetCommand::Attack,
                PetCommand::Stay,
                PetCommand::Dismiss,
                PetCommand::Stance(solvane_rules::fight::PetStance::Aggressive),
            ][below(rng, 4)],
        ),
        67..=72 => match host.corpses().find(|(_, c)| c.owner == who) {
            Some((u, _)) => Intent::Loot { corpse: u as u32, index: None },
            None => Intent::StopCast,
        },
        73..=79 => {
            let (from, to) = (places(rng, host, who), places(rng, host, who));
            Intent::Item(match below(rng, 5) {
                0 => ItemOp::Move { from, to },
                1 => ItemOp::Split { from, count: 1, to },
                2 => ItemOp::Destroy { from },
                3 => ItemOp::Unequip { slot: below(rng, 19) as u8 },
                _ => ItemOp::Equip { from },
            })
        }
        80..=85 => Intent::Exchange(match below(rng, 6) {
            0 => pick(rng, &others).map_or(ExchangeOp::Cancel, |w| ExchangeOp::Ask { with: *w }),
            1 => ExchangeOp::Answer { accept: true },
            2 => ExchangeOp::Put { from: places(rng, host, who), count: 1 },
            3 => ExchangeOp::Coin(5),
            _ => ExchangeOp::Accept(true),
        }),
        86 => Intent::Meditate,
        87 => Intent::Cheat(Cheat::Heal),
        88 => Intent::Cheat(Cheat::KillTarget),
        89 => Intent::Cheat(Cheat::ClassRunes),
        90 => Intent::Cheat(Cheat::SetLevel(1 + below(rng, 60) as u32)),
        91 => Intent::Cheat(Cheat::Die),
        92..=94 => Intent::Release,
        95 => Intent::Cheat(Cheat::PutAt {
            feet: [below(rng, 700) as f32 - 100.0, 0.0, 0.0],
            yaw_deg: 90.0,
        }),
        96 => pick(rng, &bestiary()).map_or(Intent::StopCast, |(c, l)| {
            Intent::Cheat(Cheat::Spawn { creature: c.clone(), level: *l })
        }),
        _ => Intent::Face { yaw_deg: below(rng, 360) as f32 },
    }
}

/// Everyone walks along the camps; mobs walk where the fight sends them.
fn walk(rng: &mut SplitMix64, host: &mut Host) {
    let players: Vec<PlayerId> = host.players().map(|(w, _)| w).collect();
    for who in players {
        let order = host.move_order(who);
        let p = host.player(who).unwrap();
        if p.dead_since.is_some() {
            continue;
        }
        let step = if below(rng, 3) == 0 { 0.3 } else { 0.0 };
        let feet = order
            .and_then(|o| o.teleport)
            .unwrap_or([p.feet[0] + step * (1.0 - 2.0 * (below(rng, 5) == 0) as u8 as f32), 0.0, p.feet[2]]);
        host.report_motion(
            who,
            Motion { feet, grounded: true, velocity: [step * 20.0, 0.0, 0.0], ..Default::default() },
        );
    }
    let units: Vec<usize> = host.mobs().map(|m| m.unit).collect();
    for u in units {
        if let Some(o) = host.mob_order(u, 0.05) {
            let m = host.mob(u).unwrap().feet;
            let to = [m[0] + o.velocity[0] * 0.05, m[1], m[2] + o.velocity[2] * 0.05];
            host.report_mob(u, o.teleport.unwrap_or(to), false);
        }
    }
}

/// Where two worlds differ, as `path: here / there` lines.
fn differ(at: &str, a: &serde_json::Value, b: &serde_json::Value, out: &mut Vec<String>) {
    use serde_json::Value::{Array, Number, Object};
    match (a, b) {
        (Object(x), Object(y)) => {
            let keys: std::collections::BTreeSet<_> = x.keys().chain(y.keys()).collect();
            for k in keys {
                let none = serde_json::Value::Null;
                differ(&format!("{at}.{k}"), x.get(k).unwrap_or(&none), y.get(k).unwrap_or(&none), out);
            }
        }
        (Array(x), Array(y)) if x.len() == y.len() => {
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                differ(&format!("{at}[{i}]"), p, q, out);
            }
        }
        (Number(x), Number(y))
            if (x.as_f64().unwrap() - y.as_f64().unwrap()).abs()
                <= 1e-3 * (1.0 + x.as_f64().unwrap().abs()) => {}
        _ if a == b => {}
        _ => {
            let short = |v: &serde_json::Value| v.to_string().chars().take(160).collect::<String>();
            out.push(format!("{at}: {} / {}", short(a), short(b)));
        }
    }
}

fn snap_of(host: &Host) -> WorldSnap {
    Publisher::new().snapshot(host, CLOCK_S)
}

/// What the wire makes of a value.
fn wired<T: serde::Serialize + serde::de::DeserializeOwned>(what: &str, v: &T) -> T {
    let bytes = serde_json::to_vec(v).unwrap();
    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{what} does not come back off the wire: {e}"))
}

fn copy_of(snap: &WorldSnap, me: PlayerId) -> Host {
    Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &wired("a snapshot", snap), me)
        .unwrap_or_else(|e| panic!("a copy for {me:?}: {e}"))
}

/// The things a copy must have right, as JSON: each unit's fight state and recipe, corpses.
/// `sees`: the units the copy is told about.
fn facts(host: &Host, now: f32, sees: &dyn Fn(usize) -> bool) -> serde_json::Value {
    let s = snap_of(host);
    let mut units = serde_json::Map::new();
    for (u, (b, m)) in s.born.iter().zip(&s.units).enumerate().filter(|(u, _)| sees(*u)) {
        let mut born = serde_json::to_value(b).unwrap();
        let mut fight = serde_json::to_value(m).unwrap();
        // Places travel on their own, eased; a sleeping patrol's home is not sent.
        let fight_map = fight.as_object_mut().unwrap();
        fight_map.remove("x");
        // What ran out within the last moment may still stand on one side: the
        // server's guests keep their own clock, a step to a side.
        // The order of the statuses says nothing.
        if let Some(on) = fight_map.get_mut("s").and_then(|l| l.as_array_mut()) {
            on.sort_by_key(|s| (s["id"].to_string(), s["f"].to_string()));
        }
        let over = |t: &serde_json::Value| t.as_f64().is_some_and(|t| t <= f64::from(now) + 0.12);
        if fight_map.get("g").is_some_and(over) {
            fight_map.remove("g");
        }
        if let Some(cd) = fight_map.get_mut("cd").and_then(|c| c.as_array_mut()) {
            cd.retain(|c| !over(&c[1]));
            if cd.is_empty() {
                fight_map.remove("cd");
            }
        }
        if let Some(mob) = born.pointer_mut("/Mob/mob").and_then(|m| m.as_object_mut()) {
            mob.retain(|k, _| !k.starts_with("home"));
        }
        units.insert(u.to_string(), serde_json::json!({ "born": born, "fight": fight }));
    }
    let corpses: Vec<_> = s.corpses.iter().filter(|(u, _)| sees(*u)).collect();
    serde_json::json!({ "units": units, "corpses": corpses })
}

fn same(what: &str, host: &Host, copy: &Host, sees: &dyn Fn(usize) -> bool) {
    let mut out = vec![];
    let now = host.fight().time();
    differ("", &facts(host, now, sees), &facts(copy, now, sees), &mut out);
    assert!(out.is_empty(), "{what} differs from the host (host / copy):\n{}", out.join("\n"));
}

/// A character saved, loaded into a new world and saved again is the same.
fn save_and_load(host: &Host, who: PlayerId, base: &CharacterSave) {
    let save = |h: &Host, w, from: &CharacterSave| {
        h.character_save(w, from, "Veridia", "veridia", 1.0, solvane_rules::save::now_s(), BUILD).unwrap()
    };
    let once = save(host, who, base);
    let read: CharacterSave = wired("a character", &once);
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    let feet = once.place.as_ref().unwrap().feet;
    let me = h.join_saved_as(who, &read, feet, 0.0).unwrap_or_else(|e| panic!("{} cannot come back: {e}", once.name));
    let twice = save(&h, me, &read);
    let mut out = vec![];
    let json = |c: &CharacterSave| {
        let mut v = serde_json::to_value(c).unwrap();
        for k in ["saved_at", "home_stone_rest_s", "place", "difficulty"] {
            v.as_object_mut().unwrap().remove(k);
        }
        v
    };
    differ("", &json(&once), &json(&twice), &mut out);
    // A stone in another world is recalled on arrival: this one is the same world by name only.
    // A bind point is a place without a facing.
    out.retain(|l| {
        !["gravestone", ".coin", ".debt", ".bind.yaw_deg"].iter().any(|k| l.contains(k))
    });
    assert!(out.is_empty(), "{} changed by saving and loading:\n{}", once.name, out.join("\n"));
}

struct Party {
    rng: SplitMix64,
    host: Host,
    saves: Vec<CharacterSave>,
}

impl Party {
    fn new(seed: u64) -> Self {
        let mut rng = SplitMix64::new(seed);
        let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
        host.enable_net_events();
        camps(&mut rng, &mut host);
        let saves = (0..3).map(|i| character(&mut rng, i)).collect();
        Party { rng, host, saves }
    }

    fn join(&mut self, seat: u8) {
        let at = [seat as f32 * 1.5, 0.0, 0.0];
        self.host.join_saved_as(PlayerId(seat), &self.saves[seat as usize], at, 90.0).unwrap();
    }

    fn act(&mut self) {
        let players: Vec<PlayerId> = self.host.players().map(|(w, _)| w).collect();
        for who in players {
            if below(&mut self.rng, 6) == 0 {
                let i = intent(&mut self.rng, &self.host, who);
                if std::env::var_os("FUZZ_TELL").is_some() {
                    eprintln!("{}: {who:?} {i:?}", self.host.tick_count());
                }
                self.host.apply_intent(who, i);
            }
        }
        walk(&mut self.rng, &mut self.host);
    }
}

/// The relay's way: a snapshot, then a tick each tick; a new copy comes late now and then.
fn relay(seed: u64, ticks: u64) {
    let mut p = Party::new(seed);
    (0..3).for_each(|s| p.join(s));
    p.host.take_events();
    let me = PlayerId(1);
    let mut net = Publisher::new();
    let mut copy = copy_of(&net.snapshot(&p.host, CLOCK_S), me);
    for t in 1..=ticks {
        p.act();
        p.host.tick();
        let events = p.host.take_events();
        let tick = wired("a tick", &net.tick(&p.host, &events, CLOCK_S));
        copy.apply_tick(&tick, me).unwrap_or_else(|e| panic!("tick {t}: {e}"));
        copy.take_events();
        if p.host.tick_count() % 5 == 0 {
            same(&format!("tick {t}: the relay guest's copy"), &p.host, &copy, &|_| true);
        }
        if t % 97 == 0 {
            let late = copy_of(&snap_of(&p.host), me);
            same(&format!("tick {t}: a late copy"), &p.host, &late, &|_| true);
        }
        if t % 61 == 0 {
            for s in 0..3 {
                save_and_load(&p.host, PlayerId(s), &p.saves[s as usize]);
            }
            let w = p.host.world_save(WorldSave::new("Veridia", BUILD, 0), CLOCK_S, 0, BUILD);
            let w: WorldSave = wired("a world", &w);
            Host::new(rules(), OpenGround, "Downs", vec![]).restore_world(&w);
        }
    }
}

/// The game server's way: each guest sees only what is in their circle.
fn direct(seed: u64, ticks: u64) {
    let mut p = Party::new(seed);
    p.join(0);
    let mut seats = Seats::default();
    let mut server: Server<Solvane, ServerEnd> = Server::new(memory::network(), Settings::new(BUILD));
    let mut views: Vec<View<Solvane, ClientEnd>> = (1..3)
        .map(|s| {
            let c = p.saves[s].clone();
            View::join(server.net.connect(), BUILD, &c.name.clone(), Brought(c))
        })
        .collect();
    let mut copies: Vec<Option<Host>> = vec![None, None];
    let arrive = |_: &Host, _: PlayerId, _: &CharacterSave| ([3.0, 0.0, 0.0], 90.0);
    for t in 1..=ticks {
        p.act();
        let mut world = HostWorld {
            host: &mut p.host,
            seats: &mut seats,
            clock_s: CLOCK_S,
            arrive: &arrive,
            mover: None,
            server_tick: server.tick_count() + 1,
        };
        server.tick(&mut world);
        for (v, copy) in views.iter_mut().zip(&mut copies) {
            let had = v.shared().cloned();
            v.poll(0.05).unwrap_or_else(|e| panic!("tick {t}: {e}"));
            let me = match &v.standing {
                Standing::In { .. } => v.private().map(|s| s.0),
                Standing::Joining => None,
                Standing::Out(why) => panic!("tick {t}: a guest was put out: {why}"),
            };
            let Some(me) = me else { continue };
            let (changes, events) = (v.take_changes(), v.take_events());
            match copy {
                None => *copy = world_snap(v).map(|s| copy_of(&s, me)),
                Some(c) => {
                    let shared_changed = v.shared() != had.as_ref();
                    c.apply_view(v, &changes, events, shared_changed, me)
                        .unwrap_or_else(|e| panic!("tick {t}: {e}"));
                    c.take_events();
                }
            }
            if let Some(c) = copy.as_ref().filter(|_| t % 5 == 0) {
                let sees = |u: usize| v.unit(solvane_server::UnitId(u as u32)).is_some();
                same(&format!("tick {t}: the copy of guest {}", me.0), &p.host, c, &sees);
            }
        }
    }
    assert!(copies.iter().all(Option::is_some), "both guests came in");
}

fn every_seed(what: &str, run: fn(u64, u64)) {
    let ticks = env("FUZZ_TICKS", 1200);
    let seeds = match env("FUZZ_SEED", 0) {
        0 => 1..=env("FUZZ_SEEDS", 12),
        one => one..=one,
    };
    // One party to a core.
    let next = std::sync::Mutex::new(seeds);
    let bad = std::sync::Mutex::new(vec![]);
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            scope.spawn(|| loop {
                let Some(seed) = next.lock().unwrap().next() else { break };
                if std::panic::catch_unwind(|| run(seed, ticks)).is_err() {
                    eprintln!("^^^ {what}: FUZZ_SEED={seed}\n");
                    bad.lock().unwrap().push(seed);
                }
            });
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "{what}: seeds {bad:?} failed (play one again with FUZZ_SEED=<n>)");
}

#[test]
#[ignore = "slow: a random party over the relay, with late copies, saves and loads"]
fn a_random_party_stays_the_same_over_the_relay() {
    every_seed("relay", relay);
}

#[test]
#[ignore = "slow: a random party on the game server"]
fn a_random_party_stays_the_same_on_the_game_server() {
    every_seed("direct", direct);
}
