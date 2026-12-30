//! A random party plays the real rules for a while, and three things must hold all along:
//! nothing panics, a co-op guest's copy (over the relay's ticks and over the game server's
//! view) shows what the host's world holds, and a character saved and loaded is the same one.
//!
//! Slow suite only: `cargo test -p solvane_game --test fuzz -- --ignored --nocapture`.
//! `FUZZ_SEED=<n>` plays one seed again (a failure names its seed), `FUZZ_SEEDS=<n>` plays
//! more of them, `FUZZ_TICKS=<n>` plays longer, `FUZZ_TELL=1` prints what everyone does.

use engine::rng::SplitMix64;
use solvane_areas::fronts::Front;
use solvane_areas::world::WorldMap;
use solvane_game::encounters::{Camp, CampMob};
use solvane_game::host::front;
use solvane_game::host::server::{Brought, HostWorld, Seats, Solvane};
use solvane_game::host::view::world_snap;
use solvane_game::host::{
    starting_inventory, Books, ExchangeOp, Host, LifeLook, Motion, OpenGround, Publisher,
    ServiceOp, TradeOp, TravelNode, WorldSnap,
};
use solvane_game::intent::{Cheat, Intent, PlayerId};
use solvane_game::portals::{travel_nodes, PortalLooks};
use solvane_rules::fight::PetCommand;
use solvane_rules::inventory::{ItemOp, Loc};
use solvane_rules::quests::QuestBook;
use solvane_rules::save::{Body, CharacterSave, Look, NewCharacter, WorldSave};
use solvane_rules::services::Offer;
use solvane_server::transport::memory::{self, ClientEnd, ServerEnd};
use solvane_server::{Server, Settings, Standing, View};
use std::sync::{Arc, OnceLock};

const BUILD: &str = "test";
const CLOCK_S: f64 = 3600.0;

use solvane_rules::test_rules as rules;

/// Veridia's people, towns and travel nodes. The nodes stand near the party.
struct Veridia {
    map: Arc<WorldMap>,
    books: Books,
    fronts: Arc<Vec<Front>>,
    nodes: Vec<TravelNode>,
}

fn veridia() -> &'static Veridia {
    static V: OnceLock<Veridia> = OnceLock::new();
    V.get_or_init(|| {
        let data = solvane_base::repo::data();
        let map = WorldMap::load(&data, "Veridia").unwrap();
        let quests = QuestBook::load(data.join("world/veridia/quests.json"), rules()).unwrap();
        let looks = PortalLooks::load(&data.join("looks/portals.json")).unwrap();
        let mut nodes = travel_nodes(&map, rules(), &looks, |_, _| 0.0);
        for (i, n) in nodes.iter_mut().enumerate() {
            let off = [i as f32 * 37.0 - n.at[0], 25.0 - n.at[1]];
            n.at = [n.at[0] + off[0], n.at[1] + off[1]];
            n.door = [n.door[0] + off[0], 0.0, n.door[2] + off[1]];
        }
        // The war fronts lie across the party's way.
        // The other stretches lie far off.
        let mut fronts = Front::load_all(&data.join("world/veridia"), &map).unwrap();
        for (i, f) in fronts.iter_mut().enumerate() {
            let z = if f.id == "korrath_line" { -20.0 } else { 3000.0 + 500.0 * i as f32 };
            f.at = [[60.0, z], [264.0, z]];
            f.works.clear();
        }
        let fronts = Arc::new(fronts);
        let books = Books::of(&map, Arc::new(quests), |_, _| 0.).unwrap().with_fronts(fronts.clone());
        Veridia { map: Arc::new(map), books, fronts, nodes }
    })
}

/// Every named person, a few steps apart in two rows along the party's way.
fn people() -> impl Iterator<Item = (&'static str, [f32; 3])> {
    (veridia().books.quests.file.people.iter().enumerate())
        .map(|(i, p)| (p.id.as_str(), [(i / 2) as f32 * 4.0, 0.0, (i % 2) as f32 * 6.0 - 3.0]))
}

/// What the game gives a host's world and a guest's copy alike.
fn furnished(host: Host) -> Host {
    let v = veridia();
    let mut host = host.with_world_map(v.map.clone());
    host.set_travel_nodes(v.nodes.clone()).unwrap();
    host.set_books(&v.books);
    people().for_each(|(id, feet)| host.set_quest_person(id, feet));
    host
}

fn open_ground() -> Host {
    furnished(Host::new(rules(), OpenGround, "Downs", vec![]))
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
            brows: String::new(),
            complexion: String::new(),
            eye_colour: Some(engine::srgb::Srgb([0x4a, 0x6b, 0x8a])),
        },
        world: "Veridia".into(),
        seed: rng.next_u64() >> 12,
    };
    let mut c = r.new_character(&new, BUILD, 0).unwrap();
    c.level = level.max(c.level);
    c.inventory = starting_inventory(r, &class, c.level, PlayerId(seat), new.seed).unwrap();
    c.inventory.apply(r, ItemOp::Coin(200_000)).unwrap();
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
    for (n, front) in veridia().fronts.iter().enumerate() {
        for mut camp in front::camps(n, front) {
            camp.sleeps = true;
            let looks = vec![LifeLook { can: vec![], walk_mps: 1.4 }; camp.mobs.len()];
            host.register_sleepy_camp(camp, None, looks, |_, _, _| Ok(0.0)).unwrap();
        }
    }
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

/// Something a player may do with the people near, the roads and their own book.
fn errand(rng: &mut SplitMix64, host: &Host, who: PlayerId) -> Intent {
    let r = rules();
    let p = host.player(who).unwrap();
    let book = &veridia().books.quests;
    let known: Vec<String> =
        (host.fight().unit(p.unit).sheet().abilities.iter()).map(|a| a.id.clone()).collect();
    let quests: Vec<&str> = book.file.quests.iter().map(|q| q.id.as_str()).collect();
    // Someone who can do it, near; else to one of them first.
    let what = below(rng, 24);
    let able: Vec<(&str, [f32; 3])> = people()
        .filter(|(id, _)| {
            let np = book.person(id).unwrap();
            match what {
                5..=7 => book.file.quests.iter().any(|q| q.giver == *id),
                10..=13 => np.trade.is_some(),
                14 | 15 => np.serves.is_some(),
                16 => np.gate.is_some(),
                _ => true,
            }
        })
        .collect();
    let near = |at: &[f32; 3]| (at[0] - p.feet[0]).hypot(at[2] - p.feet[2]) < 4.5;
    let here: Vec<&str> = able.iter().filter(|(_, at)| near(at)).map(|(id, _)| *id).collect();
    let Some(person) = pick(rng, &here).copied() else {
        let (_, at) = pick(rng, &able).unwrap();
        return Intent::Cheat(Cheat::PutAt { feet: [at[0], 0.0, at[2] + 2.0], yaw_deg: 0.0 });
    };
    let np = book.person(person).unwrap();
    let person = person.to_string();
    let vendor = person.clone();
    match what {
        0..=2 => Intent::Hail { person },
        3 | 4 => {
            let words: Vec<&String> = np.topics.keys().collect();
            let keyword = pick(rng, &words).map_or("work".into(), |w| w.to_string());
            Intent::Ask { person, keyword }
        }
        5 | 6 => {
            let own: Vec<&str> = (book.file.quests.iter())
                .filter(|q| q.giver == person)
                .map(|q| q.id.as_str())
                .collect();
            Intent::AcceptQuest(pick(rng, &own).or(pick(rng, &quests)).unwrap().to_string())
        }
        7 => Intent::AbandonQuest(
            p.kit.quests.active.keys().next().cloned().unwrap_or_else(|| quests[0].into()),
        ),
        8 | 9 => {
            // Everything that can be handed in to them now.
            let choices = (book.file.quests.iter())
                .filter(|q| p.kit.quests.active.contains_key(&q.id) && below(rng, 2) == 0)
                .map(|q| (q.id.clone(), 0))
                .collect();
            Intent::Converse { person, keyword: None, choices }
        }
        10..=13 => Intent::Trade(match below(rng, 5) {
            0 | 1 => TradeOp::Buy { vendor, ware: below(rng, 12) as u32, count: 1 },
            2 => TradeOp::Sell { vendor, from: places(rng, host, who), count: 1 },
            3 => TradeOp::BuyBack { vendor, index: 0 },
            _ => TradeOp::Repair { vendor, at: None },
        }),
        14 | 15 => {
            let desk = host.desk(who, &person).map_or(vec![], |d| d.offers);
            let offer = pick(rng, &desk).map_or(Offer::Room, |o| o.offer);
            let class: Vec<&String> =
                r.classes[&p.kit.class].abilities.iter().map(|a| &a.id).collect();
            let ability = (offer == Offer::Train).then(|| pick(rng, &class).unwrap().to_string());
            Intent::Service(ServiceOp { person, offer, ability })
        }
        16 => match host.desk(who, &person).ok().and_then(|d| pick(rng, &d.offers).map(|o| o.offer)) {
            Some(offer) => Intent::Service(ServiceOp { person, offer, ability: None }),
            None if below(rng, 2) == 0 => Intent::StepIntoPicture("sky_roost_of_vaelryx".into()),
            None => Intent::HomeStone,
        },
        17 => Intent::Ride,
        18 => Intent::Portal {
            ability: pick(rng, &known).unwrap().clone(),
            to: pick(rng, &veridia().nodes).unwrap().id.clone(),
        },
        19 => Intent::Illusion {
            ability: pick(rng, &known).unwrap().clone(),
            people: r.races.keys().nth(below(rng, r.races.len())).unwrap().clone(),
        },
        20 => {
            let on = host.fight().unit(p.unit).status_ids();
            pick(rng, &on).map_or(Intent::PortalArrived, |s| Intent::CancelBuff(s.clone()))
        }
        21 => {
            let all: Vec<&String> = r.augments.augments.iter().map(|a| &a.id).collect();
            let picks = (0..below(rng, 3)).map(|_| pick(rng, &all).unwrap().to_string()).collect();
            Intent::Augment { ability: pick(rng, &known).unwrap().clone(), picks }
        }
        22 => Intent::Scribe { from: places(rng, host, who) },
        _ => Intent::PartyChat("Over here".into()),
    }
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
    if p.dead_since.is_some() && below(rng, 2) == 0 {
        return Intent::Release;
    }
    match below(rng, 186) {
        // Things laid on the ground and taken up again, by the owner or by another.
        170..=172 => {
            let from = places(rng, host, who);
            match host.inventory(who).unwrap().get(from) {
                Some(s) => Intent::DropItem { from, id: s.id, count: s.count },
                None => Intent::PickUp { id: None },
            }
        }
        173 | 174 => Intent::PickUp { id: None },
        175 | 176 => {
            let paths = &rules().classes[&p.kit.class].masteries;
            Intent::Mastery(pick(rng, paths).unwrap().id.clone())
        }
        177 => Intent::Shelter(below(rng, 2) == 0),
        178 => Intent::Rise([1.0, 0.0, -1.0][below(rng, 3)]),
        179 => Intent::Cheat(Cheat::VeteranTarget),
        180 => Intent::Cheat(Cheat::AggroOff(below(rng, 2) == 0)),
        181 => Intent::Cheat(Cheat::Respawn),
        182 => Intent::Interact("cinderwick_hatch".into()),
        183 => Intent::OpenDoor([p.feet[0], 0.0, p.feet[2] + 1.0]),
        184 => Intent::Jump,
        185 => Intent::DismissLead(
            pick(rng, &veridia().books.quests.file.quests).unwrap().id.clone(),
        ),
        100.. => errand(rng, host, who),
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
        // A stretch of the way is deep water: they swim, and dive now and then.
        let swimming = (340.0..380.0).contains(&feet[0]);
        host.report_motion(
            who,
            Motion {
                feet,
                grounded: !swimming,
                velocity: [step * 20.0, 0.0, 0.0],
                swimming,
                under: swimming && host.tick_count() / 200 % 2 == 0,
                ..Default::default()
            },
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
    let copy =
        Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &wired("a snapshot", snap), me);
    furnished(copy.unwrap_or_else(|e| panic!("a copy for {me:?}: {e}")))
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
        if let Some(mob) = born.pointer_mut("/mob").and_then(|m| m.as_object_mut()) {
            // (When it comes back is the host's business: a copy never brings one back.)
            mob.retain(|k, _| !k.starts_with("home") && k != "respawn_at");
        }
        units.insert(u.to_string(), serde_json::json!({ "born": born, "fight": fight }));
    }
    let corpses: Vec<_> = s.corpses.iter().filter(|(u, _)| sees(*u)).collect();
    // The tables of the vendors by the party's way, as laid out for a customer.
    serde_json::json!({
        "units": units, "corpses": corpses, "sold_off": s.sold_off, "doorways": s.doorways,
        "fronts": s.fronts,
    })
}

fn same(what: &str, host: &Host, copy: &Host, me: PlayerId, sees: &dyn Fn(usize) -> bool) {
    let mut out = vec![];
    let now = host.fight().time();
    differ("", &facts(host, now, sees), &facts(copy, now, sees), &mut out);
    // Whose copy it is moves in it by themselves: nobody tells them whether they stand.
    let own = host.player(me).map(|p| format!(".units.{}.born.avatar.in_air", p.unit));
    out.retain(|l| own.as_ref().is_none_or(|o| !l.starts_with(o.as_str())));
    assert!(out.is_empty(), "{what} differs from the host (host / copy):\n{}", out.join("\n"));
}

/// A character saved, loaded into a new world and saved again is the same.
fn save_and_load(host: &Host, who: PlayerId, base: &CharacterSave) {
    let save = |h: &Host, w, from: &CharacterSave| {
        h.character_save(w, from, "Veridia", "veridia", 1.0, solvane_rules::save::now_s(), BUILD).unwrap()
    };
    let once = save(host, who, base);
    let read: CharacterSave = wired("a character", &once);
    let mut h = open_ground();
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
    // A bind point is a place without a facing. The level cheat teaches field lessons too,
    // which go back to their teacher on the next visit.
    out.retain(|l| {
        !["gravestone", ".coin", ".debt", ".bind.yaw_deg", ".untrained"].iter().any(|k| l.contains(k))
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
        let mut host = open_ground();
        host.enable_net_events();
        camps(&mut rng, &mut host);
        let saves = (0..4).map(|i| character(&mut rng, i)).collect();
        Party { rng, host, saves }
    }

    fn join(&mut self, seat: u8) {
        let at = [seat as f32 * 1.5, 0.0, 0.0];
        self.host.join_saved_as(PlayerId(seat), &self.saves[seat as usize], at, 90.0).unwrap();
    }

    /// Everyone does something now and then: here, or (`send` takes it) over the wire.
    fn act(&mut self, send: &mut dyn FnMut(PlayerId, Intent) -> Option<Intent>) {
        let players: Vec<PlayerId> = self.host.players().map(|(w, _)| w).collect();
        for who in players {
            if below(&mut self.rng, 6) == 0 {
                let i = intent(&mut self.rng, &self.host, who);
                if engine::env::flag("FUZZ_TELL", false) {
                    eprintln!("{}: {who:?} {i:?}", self.host.tick_count());
                }
                if let Some(i) = send(who, i) {
                    self.host.apply_intent(who, i);
                }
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
        p.act(&mut |_, i| Some(i));
        p.host.tick();
        let events = p.host.take_events();
        let tick = wired("a tick", &net.tick(&p.host, &events, CLOCK_S));
        copy.apply_tick(&tick, me).unwrap_or_else(|e| panic!("tick {t}: {e}"));
        copy.take_events();
        if p.host.tick_count() % 5 == 0 {
            same(&format!("tick {t}: the relay guest's copy"), &p.host, &copy, me, &|_| true);
        }
        if t % 97 == 0 {
            let late = copy_of(&snap_of(&p.host), me);
            same(&format!("tick {t}: a late copy"), &p.host, &late, me, &|_| true);
        }
        if t % 61 == 0 {
            for s in 0..3 {
                save_and_load(&p.host, PlayerId(s), &p.saves[s as usize]);
            }
            let w = p.host.world_save(WorldSave::new("Veridia", BUILD, 0), CLOCK_S, 0, BUILD);
            let w: WorldSave = wired("a world", &w);
            open_ground().restore_world(&w);
        }
    }
}

/// A friend at their own screen: the link, their copy, and the character they brought.
struct Friend {
    view: View<Solvane, ClientEnd>,
    copy: Option<Host>,
    brought: CharacterSave,
    me: Option<PlayerId>,
}

impl Friend {
    fn join(net: &ServerEnd, brought: CharacterSave) -> Self {
        let character = Brought(brought.clone());
        let view = View::join(net.connect(), BUILD, &brought.name, character);
        Friend { view, copy: None, brought, me: None }
    }

    /// One frame at their screen.
    fn frame(&mut self, t: u64) {
        let v = &mut self.view;
        let had = v.shared().cloned();
        v.poll(0.05).unwrap_or_else(|e| panic!("tick {t}: {e}"));
        self.me = match &v.standing {
            Standing::In { .. } => v.private().map(|s| s.0),
            Standing::Joining => None,
            Standing::Out(why) => panic!("tick {t}: a guest was put out: {why}"),
        };
        let Some(me) = self.me else { return };
        let (changes, events) = (v.take_changes(), v.take_events());
        match &mut self.copy {
            None => self.copy = world_snap(v).map(|s| copy_of(&s, me)),
            Some(c) => {
                c.apply_view(v, &changes, events, v.shared() != had.as_ref(), me)
                    .unwrap_or_else(|e| panic!("tick {t}: {e}"));
                c.take_events();
            }
        }
    }

    /// The character as this screen saves it, against what the host has of them.
    fn keeps(&self, t: u64, host: &Host) -> Option<CharacterSave> {
        let (copy, me) = (self.copy.as_ref()?, self.me?);
        let save = |h: &Host| h.character_save(me, &self.brought, "Veridia", "veridia", 1.0, 0, BUILD);
        let (here, there) = (save(host)?, save(copy)?);
        let json = |c: &CharacterSave| {
            let mut v = serde_json::to_value(c).unwrap();
            // Only at home is the place kept, and the clocks are a step apart.
            for k in ["home_stone_rest_s", "place", "bind", "difficulty"] {
                v.as_object_mut().unwrap().remove(k);
            }
            v
        };
        let mut out = vec![];
        differ("", &json(&here), &json(&there), &mut out);
        assert!(out.is_empty(), "tick {t}: {} is saved wrong by their own game (host / guest):\n{}", here.name, out.join("\n"));
        assert_eq!(
            (&there.place, &there.bind),
            (&self.brought.place, &self.brought.bind),
            "a visit moves nobody's home"
        );
        Some(there)
    }
}

/// The game server's way: each guest sees only what is in their circle. Friends come and
/// go: each leaves now and then with what they own, and comes back with it.
fn direct(seed: u64, ticks: u64) {
    let mut p = Party::new(seed);
    let mut doors = SplitMix64::new(seed ^ 0xD00F);
    p.join(0);
    let mut seats = Seats::default();
    let mut server: Server<Solvane, ServerEnd> = Server::new(memory::network(), Settings::new(BUILD));
    let mut friends: Vec<Friend> =
        (1..3).map(|s| Friend::join(&server.net, p.saves[s].clone())).collect();
    // The fourth comes late.
    let mut away = vec![(150, p.saves[3].clone())];
    let arrive = |_: &Host, _: PlayerId, _: &CharacterSave| ([3.0, 0.0, 0.0], 90.0);
    let mut visits = friends.len();
    for t in 1..=ticks {
        p.act(&mut |who, i| match friends.iter_mut().find(|f| f.me == Some(who)) {
            Some(f) => {
                f.view.act(i);
                None
            }
            None => Some(i),
        });
        let mut world = HostWorld {
            host: &mut p.host,
            seats: &mut seats,
            clock_s: CLOCK_S,
            arrive: &arrive,
            mover: None,
            server_tick: server.tick_count() + 1,
        };
        server.tick(&mut world);
        // As `ServerLoop::tick`: nobody at a screen reads the host's own news.
        p.host.take_events();
        p.host.take_fallen_companions();
        for f in &mut friends {
            f.frame(t);
            if let (Some(c), Some(me), true) = (&f.copy, f.me, t % 5 == 0) {
                let sees = |u: usize| f.view.unit(solvane_server::UnitId(u as u32)).is_some();
                same(&format!("tick {t}: the copy of guest {}", me.0), &p.host, c, me, &sees);
                f.keeps(t, &p.host);
            }
        }
        if t % 100 == 0 && !friends.is_empty() && below(&mut doors, 2) == 0 {
            let mut f = friends.remove(below(&mut doors, friends.len()));
            if let Some(c) = f.keeps(t, &p.host) {
                f.view.leave();
                away.push((t + 1 + below(&mut doors, 90) as u64, c));
            } else {
                friends.push(f);
            }
        }
        while let Some(i) = away.iter().position(|(back, _)| *back <= t) {
            friends.push(Friend::join(&server.net, away.remove(i).1));
            visits += 1;
        }
    }
    assert!(friends.iter().all(|f| f.copy.is_some() || f.me.is_none()), "every guest came in");
    assert!(visits > 3 || ticks < 400, "friends came and went");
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
