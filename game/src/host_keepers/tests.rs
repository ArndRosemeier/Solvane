use super::*;
use crate::host::{Intent, OpenGround, Publisher, ServiceOp, TravelNode};
use solvane_rules::death::Gravestone;
use solvane_rules::fight::{Depths, Pos, Space};
use solvane_rules::quests::{QuestBook, QuestFile};
use std::sync::Arc;

const PRICE: u64 = 100;
/// Where the graves of these tests lie.
const GRAVE: Pos = [300.0, 0.0, 0.0];

fn rules() -> &'static solvane_rules::Rules {
    solvane_rules::test_rules()
}

/// Two wizards at spires of their own; the first also keeps a free way to `far`.
fn stations() -> QuestFile {
    let wizard = |id: &str, post: &str, gate: serde_json::Value| {
        serde_json::json!({"id":id,"name":id,"people":"human","body":"f","town":"port",
            "post":post,"hail":"Where to?","serves":"way_keeper","gate":gate})
    };
    serde_json::from_value(serde_json::json!({
        "lines":{"too_low":"","not_yet":"","on_it":"","unknown":""},
        "people":[
            wizard("ell", "station:home", serde_json::json!({"yaw_deg":90,"to":"far"})),
            wizard("siv", "station:north", serde_json::json!({"yaw_deg":90})),
        ],
        "quests":[]
    }))
    .unwrap()
}

fn node(id: &str, at: [f32; 2]) -> TravelNode {
    TravelNode {
        id: id.into(),
        name: format!("The {id} spire"),
        network: TravelNetwork::WaySpires,
        at,
        door: [at[0], 0.0, at[1] + 40.0],
        door_yaw: 180.0,
        broken: false,
    }
}

fn nodes() -> Vec<TravelNode> {
    vec![node("home", [-8.0, -46.0]), node("north", [-8.0, -146.0]), node("far", [900.0, 0.0])]
}

/// A traveller between the two wizards with an empty purse.
fn at_the_spires(space: impl Space + 'static) -> (Host, PlayerId) {
    let mut h = Host::new(rules(), space, "Port", vec![]);
    h.set_quests(Arc::new(QuestBook::new(stations(), rules()).unwrap()));
    h.set_quest_person("ell", [1.0, 0.0, 0.0]);
    h.set_quest_person("siv", [1.0, 0.0, 2.0]);
    h.set_travel_nodes(nodes()).unwrap();
    let me = h.join("Traveler", [0.0, 0.0, 1.0], 0.0);
    purse(&mut h, me, 0);
    (h, me)
}

fn purse(h: &mut Host, who: PlayerId, coin: u64) {
    let had = h.player(who).unwrap().inventory.coin();
    if had > 0 {
        h.player_mut_for_test(who).inventory.apply(rules(), ItemOp::Pay(had)).unwrap();
    }
    h.grant_coin(who, coin);
}

fn bury(h: &mut Host, who: PlayerId, feet: Pos) {
    let world = h.world_name().to_string();
    h.player_mut_for_test(who).kit.gravestone = Some(Gravestone { world, feet, coin: 7 });
}

fn ask(h: &mut Host, who: PlayerId, person: &str, offer: Offer) {
    h.apply_intent(who, Intent::Service(ServiceOp { person: person.into(), offer, ability: None }));
}

fn quote(h: &Host, who: PlayerId, person: &str, offer: Offer) -> Option<DeskOffer> {
    h.desk(who, person).unwrap().offers.into_iter().find(|o| o.offer == offer)
}

fn coin(h: &Host, who: PlayerId) -> u64 {
    h.player(who).unwrap().inventory.coin()
}

fn debts(h: &Host, who: PlayerId) -> Vec<(String, u64)> {
    h.player(who).unwrap().kit.gate_debts.clone().into_iter().collect()
}

/// Let every doorway close.
fn wait(h: &mut Host) {
    let last = h.doorways().iter().filter_map(|d| d.until).fold(0.0, f32::max);
    h.portal_tick(last);
    assert!(h.doorways().is_empty());
}

#[test]
fn who_can_pay_pays_one_silver_and_the_gate_stands_by_the_stone() {
    let (mut h, me) = at_the_spires(OpenGround);
    purse(&mut h, me, 250);
    assert_eq!(quote(&h, me, "ell", Offer::GraveGate).unwrap().not_now.as_deref(), Some("You have no gravestone"));
    ask(&mut h, me, "ell", Offer::GraveGate);
    assert!(h.doorways().is_empty());

    bury(&mut h, me, GRAVE);
    let o = quote(&h, me, "ell", Offer::GraveGate).unwrap();
    assert_eq!((o.price, o.on_credit, o.not_now), (PRICE, false, None));
    // Twice: the second finds the gate already open.
    ask(&mut h, me, "ell", Offer::GraveGate);
    ask(&mut h, me, "ell", Offer::GraveGate);
    assert_eq!(coin(&h, me), 250 - PRICE);
    assert!(debts(&h, me).is_empty() && quote(&h, me, "ell", Offer::SettleGate).is_none());
    let [door] = h.doorways() else { panic!("{:?}", h.doorways()) };
    assert_eq!((door.to.as_deref(), door.by), (Some(TO_GRAVE), Some(me)));
    assert_eq!(door.near.at[0], 1.0 + DOOR_AHEAD_M);
    assert!((flat::dist(door.far.at, GRAVE) - STONE_AHEAD_M).abs() < 0.01, "{:?}", door.far);
    let out = flat::ahead(door.far.at, door.far.yaw_deg, STONE_AHEAD_M);
    assert!(flat::dist(out, GRAVE) < 0.01, "it faces the stone: {:?}", door.far);
}

/// Arnd (2026-12-29): on credit if needed, but only once until they get paid, and per wizard.
#[test]
fn each_wizard_gives_one_gate_on_credit_until_paid() {
    let (mut h, me) = at_the_spires(OpenGround);
    purse(&mut h, me, 30);
    bury(&mut h, me, GRAVE);
    assert!(quote(&h, me, "ell", Offer::GraveGate).unwrap().on_credit);
    ask(&mut h, me, "ell", Offer::GraveGate);
    assert_eq!((h.doorways().len(), coin(&h, me)), (1, 30), "the purse is left alone");
    assert_eq!(debts(&h, me), [("ell".to_string(), PRICE)]);
    wait(&mut h);

    // Not again here, not even for coin, but the other wizard has a tab of their own.
    purse(&mut h, me, PRICE);
    let o = quote(&h, me, "ell", Offer::GraveGate).unwrap();
    assert_eq!(o.not_now.as_deref(), Some("Pay what you owe first"));
    ask(&mut h, me, "ell", Offer::GraveGate);
    assert!(h.doorways().is_empty());
    purse(&mut h, me, 0);
    ask(&mut h, me, "siv", Offer::GraveGate);
    assert_eq!(h.doorways().len(), 1);
    assert_eq!(debts(&h, me).len(), 2);
    wait(&mut h);

    // It cannot be paid from an empty purse, and paying one leaves the other.
    ask(&mut h, me, "ell", Offer::SettleGate);
    assert_eq!(debts(&h, me).len(), 2);
    purse(&mut h, me, PRICE + 5);
    ask(&mut h, me, "ell", Offer::SettleGate);
    assert_eq!((coin(&h, me), debts(&h, me)), (5, vec![("siv".to_string(), PRICE)]));
    assert!(quote(&h, me, "ell", Offer::GraveGate).unwrap().not_now.is_none());
}

#[test]
fn a_debt_is_ones_own_and_reaches_a_guest() {
    let (mut h, me) = at_the_spires(OpenGround);
    let friend = h.join("Friend", [0.0, 0.0, 1.5], 0.0);
    purse(&mut h, friend, 0);
    bury(&mut h, me, GRAVE);
    let mut publisher = Publisher::new();
    let snap = publisher.snapshot(&h, 0.0);
    let mut mirror = Host::from_snapshot(rules(), OpenGround, "Port", vec![], None, &snap, me).unwrap();
    h.take_events();
    ask(&mut h, me, "ell", Offer::GraveGate);
    let news = h.take_events();
    assert!(news.iter().any(|e| matches!(&e.event, Event::Served { owed: PRICE, paid: 0, .. })), "{news:?}");
    mirror.apply_tick(&publisher.tick(&h, &news, 0.0), me).unwrap();
    assert_eq!(mirror.doorways(), h.doorways());
    assert_eq!(debts(&mirror, me), debts(&h, me));
    assert!(debts(&h, friend).is_empty());
    assert_eq!(quote(&h, friend, "ell", Offer::GraveGate).unwrap().not_now.as_deref(), Some("You have no gravestone"));
}

#[test]
fn a_grave_close_by_or_a_fight_needs_no_gate() {
    let (mut h, me) = at_the_spires(OpenGround);
    bury(&mut h, me, [12.0, 0.0, 0.0]);
    ask(&mut h, me, "ell", Offer::GraveGate);
    bury(&mut h, me, GRAVE);
    h.player_mut_for_test(me).dead_since = Some(0.0);
    ask(&mut h, me, "ell", Offer::GraveGate);
    h.player_mut_for_test(me).dead_since = None;
    for at in [[25.0, 0.0, 0.0], [1.0, 4.0, 0.0]] {
        h.set_quest_person("ell", at);
        ask(&mut h, me, "ell", Offer::GraveGate);
    }
    assert!(h.doorways().is_empty() && debts(&h, me).is_empty());
}

/// Flat ground with what lies round the grave.
#[derive(Clone, Copy)]
struct Round {
    /// A lake about the grave, so wide.
    lake_m: f32,
    /// Lava on the grave's side of a wall along z = 5, with one opening at the grave's x.
    cell: bool,
}

impl Space for Round {
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        flat::dist(a, b)
    }
    fn ground_y(&self, p: Pos) -> f32 {
        self.depths(p, 1.7).float
    }
    fn depths(&self, p: Pos, _: f32) -> Depths {
        if flat::dist(p, GRAVE) < self.lake_m {
            Depths { ground: -9.0, float: -1.2 }
        } else {
            Depths::dry(0.0)
        }
    }
    fn sees(&self, a: Pos, b: Pos) -> bool {
        !self.cell || (a[2] < 5.0) == (b[2] < 5.0) || (a[0] - GRAVE[0]).abs().max((b[0] - GRAVE[0]).abs()) < 1.4
    }
    fn in_lava(&self, p: Pos) -> bool {
        self.cell && p[0] > 100.0 && p[2] < 5.0
    }
}

#[test]
fn a_grave_under_water_is_reached_from_its_shore() {
    let (mut h, me) = at_the_spires(Round { lake_m: 60.0, cell: false });
    bury(&mut h, me, [GRAVE[0], -9.0, GRAVE[2]]);
    ask(&mut h, me, "ell", Offer::GraveGate);
    let far = h.doorways()[0].far.at;
    let gap = flat::dist(far, GRAVE);
    assert!((60.0..80.0).contains(&gap), "{far:?} is {gap} m off");
}

#[test]
fn no_gate_leads_behind_a_shut_door_and_none_is_charged_for() {
    use solvane_areas::dungeon::{DoorLook, DoorOpens, DoorSpec};
    let (mut h, me) = at_the_spires(Round { lake_m: 0.0, cell: true });
    let spec = DoorSpec {
        opens: DoorOpens::Hand { from: None, blows: 1 },
        open: "Cut".into(),
        shut: String::new(),
        says: "It swings in".into(),
        look: DoorLook::Withies,
        rouses: None,
        close: String::new(),
        bar: None,
    };
    let at = [GRAVE[0], 0.0, 5.0];
    let door = crate::host::Mechanism::door("door", at, 0.0, [2.8, 3.2], &spec, false);
    h.install_mechanism(door.across(Some([8.0, 6.0]))).unwrap();
    bury(&mut h, me, GRAVE);
    h.take_events();
    ask(&mut h, me, "ell", Offer::GraveGate);
    let news = h.take_events();
    assert!(news.iter().any(|e| matches!(&e.event, Event::ServiceRefused { why, .. } if why.contains("no firm ground"))), "{news:?}");
    assert!(h.doorways().is_empty() && debts(&h, me).is_empty());
    h.restore_fixtures(&["door".to_owned()]);
    ask(&mut h, me, "ell", Offer::GraveGate);
    assert!(h.doorways()[0].far.at[2] > 5.0);
}

#[test]
fn the_free_way_costs_nothing_and_only_its_keeper_opens_it() {
    let (mut h, me) = at_the_spires(OpenGround);
    h.validate_keepers().unwrap();
    assert!(quote(&h, me, "siv", Offer::Passage).is_none());
    let o = quote(&h, me, "ell", Offer::Passage).unwrap();
    assert_eq!((o.price, o.to.as_deref(), o.not_now), (0, Some("The far spire"), None));
    ask(&mut h, me, "siv", Offer::Passage);
    assert!(h.doorways().is_empty());
    ask(&mut h, me, "ell", Offer::Passage);
    ask(&mut h, me, "ell", Offer::Passage);
    let [door] = h.doorways() else { panic!("{:?}", h.doorways()) };
    assert_eq!((door.far.at, door.look), (nodes()[2].door, DoorLook::Ley));
    wait(&mut h);
    let mut broken = nodes();
    broken[2].broken = true;
    h.set_travel_nodes(broken).unwrap();
    ask(&mut h, me, "ell", Offer::Passage);
    assert!(h.doorways().is_empty());
}

#[test]
fn a_keeper_opens_nothing_through_a_wall_or_over_a_drop() {
    struct Apron {
        wall: bool,
        height: f32,
    }
    impl Space for Apron {
        fn distance(&self, a: Pos, b: Pos) -> f32 {
            flat::dist(a, b)
        }
        fn ground_y(&self, p: Pos) -> f32 {
            if p[0] > 2.0 { self.height } else { 0.0 }
        }
        fn sees(&self, _: Pos, b: Pos) -> bool {
            !self.wall || b[0] < 2.0
        }
    }
    for (wall, height) in [(true, 0.0), (false, -4.0), (false, 0.1)] {
        let (mut h, me) = at_the_spires(Apron { wall, height });
        bury(&mut h, me, [-300.0, 0.0, 0.0]);
        ask(&mut h, me, "ell", Offer::GraveGate);
        if wall || height < 0.0 {
            assert!(h.desk(me, "ell").is_err());
            assert!(h.doorways().is_empty() && debts(&h, me).is_empty());
        } else {
            assert_eq!(h.doorways()[0].near.at[1], height);
        }
    }
}

#[test]
fn public_keepers_need_a_neutral_post_at_a_working_home_node() {
    let refused = |change: &dyn Fn(&mut Person)| {
        let mut file = stations();
        change(&mut file.people[0]);
        assert!(QuestBook::new(file, rules()).is_err());
    };
    for post in ["market", "station:", "station:gate:port", "station:far"] {
        refused(&|p| p.post = post.into());
    }
    refused(&|p| p.faction = Some(rules().factions.factions[0].id.clone()));
    refused(&|p| p.gate = None);
    refused(&|p| p.serves = Some("innkeeper".into()));
    let (mut h, me) = at_the_spires(OpenGround);
    bury(&mut h, me, GRAVE);
    let mut broken = nodes();
    broken[0].broken = true;
    for nodes in [nodes()[1..].to_vec(), broken] {
        h.set_travel_nodes(nodes).unwrap();
        assert!(h.validate_keepers().is_err() && h.desk(me, "ell").is_err());
        ask(&mut h, me, "ell", Offer::GraveGate);
        assert!(h.doorways().is_empty());
    }
}

#[test]
fn every_inhabited_island_has_a_public_way_there_and_back() {
    let data = solvane_base::repo::data();
    let map = Arc::new(solvane_areas::world::WorldMap::load(&data, "veridia").unwrap());
    let looks = crate::portals::PortalLooks::load(&data.join("looks/portals.json")).unwrap();
    let nodes = crate::portals::travel_nodes(&map, rules(), &looks, |_, _| 0.0);
    // Verdant Landing has no embassy gate: only its keepers join it to the world.
    for broken in ["", "verdant_way_spire", "cinderwick_way_spire"] {
        let mut h = Host::new(rules(), OpenGround, "Port", vec![]).with_world_map(map.clone());
        let mut route = nodes.clone();
        for node in &mut route {
            node.broken |= node.id == broken;
        }
        h.set_travel_nodes(route).unwrap();
        h.set_quests(book());
        let result = h.validate_keepers();
        assert_eq!(result.is_ok(), broken.is_empty(), "{broken} {result:?}");
    }
}

fn book() -> Arc<QuestBook> {
    let path = solvane_base::repo::data().join("world/veridia/quests.json");
    Arc::new(QuestBook::load(path, rules()).unwrap())
}

/// Veridia as it is played: its land, towns, nodes and shut doors.
struct Veridia {
    land: Arc<solvane_areas::continent::Continent>,
    towns: Arc<crate::towns::MapTowns>,
    nodes: Vec<TravelNode>,
}

impl Veridia {
    fn get() -> &'static Self {
        static V: std::sync::OnceLock<Veridia> = std::sync::OnceLock::new();
        V.get_or_init(|| {
            let data = solvane_base::repo::data();
            let area = crate::land::game_area().unwrap();
            let land = Arc::new(crate::land::game_continent(&data, area, 8.0).unwrap());
            let looks = crate::portals::PortalLooks::load(&data.join("looks/portals.json")).unwrap();
            let nodes = crate::portals::travel_nodes(&land.map, rules(), &looks, |x, z| land.height(x, z));
            Veridia { towns: Arc::new(crate::towns::MapTowns::new(land.clone())), nodes, land }
        })
    }

    fn host(&self) -> Host {
        let area = crate::land::game_area().unwrap();
        let space = crate::space::LandSpace { area, continent: Some(self.land.clone()) }.with_towns(self.towns.clone());
        let mut h = Host::new(rules(), space, "Port", vec![]).with_world_map(Arc::new(self.land.map.clone()));
        h.set_travel_nodes(self.nodes.clone()).unwrap();
        h.set_quests(book());
        crate::dungeon::delves::DelveRules::from_warrens(&self.land.dungeons).install(&mut h).unwrap();
        h
    }
}

#[test]
#[ignore = "slow: builds the continent and towns to inspect the keepers' posts"]
fn public_keepers_clear_the_real_stations() {
    let v = Veridia::get();
    let spec = crate::townsfolk::FolkSpec::load(solvane_base::repo::game()).unwrap();
    let book = book();
    let keepers: Vec<_> = book.file.people.iter().filter(|p| p.gate.is_some()).collect();
    assert_eq!(keepers.len(), 6);
    for keeper in keepers {
        let yaw = keeper.gate.as_ref().unwrap().yaw_deg;
        let plan = v.towns.plan_of(&keeper.town).unwrap();
        let posts = crate::townsfolk::town_posts(&plan.plan, &book, &keeper.town, &v.land.map).unwrap();
        let (_, post) = posts.iter().find(|(p, _)| p.id == keeper.id).unwrap();
        let home = v.nodes.iter().find(|n| Some(n.id.as_str()) == keeper.station()).unwrap();
        let [x, z] = [post.spot[0] as f32, post.spot[1] as f32];
        if let Some(watch) = spec.watch.get(&keeper.town) {
            let taken: Vec<_> = posts.iter().map(|(_, p)| [p.spot[0], p.spot[1]]).collect();
            let (guards, _, _) =
                crate::townsfolk::watch_places(&plan.plan, &keeper.town, watch, &taken).unwrap();
            let ai = &rules().ai;
            let rank = rules().creature(&watch.creature).unwrap().rank;
            let reach = ai.aggro.radius[&rank]
                * ai.aggro.max_mult
                * ai.camp_life.aggro_mult[&solvane_rules::world_rules::LifeAct::Watch];
            // The arrival sill, the walk to the keeper and the departure apron: even an
            // enemy of the local watch can go home.
            for ([gx, gz], _) in guards {
                for j in 0..=48 {
                    let t = j as f32 / 48.0;
                    let at = [home.door[0] + (x - home.door[0]) * t, home.door[2] + (z - home.door[2]) * t];
                    let gap = flat::dist([gx as f32, gz as f32], at);
                    assert!(gap > reach + DOOR_AHEAD_M, "{}: guard {gap} m away", keeper.id);
                }
            }
        }
        let mut h = v.host();
        h.validate_keepers().unwrap();
        let ground = |x: f32, z: f32| [x, v.land.height(x, z), z];
        h.set_quest_person(&keeper.id, ground(x, z));
        let [u, _, w] = flat::ahead([x, 0.0, z], yaw, 1.4);
        let me = h.join("Brin", ground(u, w), yaw);
        purse(&mut h, me, 0);
        // A grave at another spire.
        let other = v.nodes.iter().find(|n| n.id != home.id && !n.broken).unwrap();
        bury(&mut h, me, other.door);
        for offer in [Some(Offer::GraveGate), keeper.gate.as_ref().unwrap().to.as_ref().map(|_| Offer::Passage)] {
            let Some(offer) = offer else { continue };
            let o = quote(&h, me, &keeper.id, offer).unwrap();
            assert_eq!(o.not_now, None, "{}", keeper.id);
            ask(&mut h, me, &keeper.id, offer);
            let door = h.doorways().first().unwrap_or_else(|| panic!("{} opened no {offer:?}", keeper.id));
            println!("{} {:?} to {:?}", keeper.id, door.near.at, door.far.at);
            wait(&mut h);
        }
    }
}

#[test]
#[ignore = "slow: builds the continent and buries somebody all over it"]
fn a_gate_finds_firm_ground_by_graves_all_over_the_world() {
    use solvane_areas::dungeon::PieceKind;
    let v = Veridia::get();
    let mut h = v.host();
    let me = h.join("Brin", v.nodes[0].door, 0.0);
    let mut graves: Vec<(String, Pos)> = Vec::new();
    for w in &v.land.dungeons {
        for piece in &w.file().pieces {
            match &piece.kind {
                PieceKind::Chamber { .. } => {
                    for spot in [[0.0, 0.0], [0.7, 0.3]] {
                        if let Ok((at, _)) = w.chamber_spot(&piece.id, spot) {
                            graves.push((format!("{}/{}", w.id(), piece.id), at));
                        }
                    }
                }
                PieceKind::Tunnel { points, .. } => {
                    graves.push((format!("{}/{}", w.id(), piece.id), points[points.len() / 2]));
                }
                _ => {}
            }
        }
    }
    let below = graves.len();
    // The open land and the sea on a coarse lattice, the drowned on the bottom.
    let [x0, z0, x1, z1] = v.land.map.bounds;
    let step = (x1 - x0) / 30.0;
    for i in 0..900 {
        let [x, z] = [x0 + (i % 30) as f32 * step, z0 + (i / 30) as f32 * step];
        if z < z1 {
            graves.push((format!("land {x:.0} {z:.0}"), [x, v.land.height(x, z), z]));
        }
    }
    let (mut none, mut times) = (Vec::new(), Vec::new());
    for (i, (name, at)) in graves.iter().enumerate() {
        bury(&mut h, me, *at);
        let began = std::time::Instant::now();
        let end = h.grave_end(me);
        times.push((began.elapsed().as_secs_f32() * 1000.0, name));
        match end {
            Ok(end) => assert!(h.dry(end.at) && !h.harmful(end.at), "{name}: {end:?}"),
            Err(_) => none.push((i < below, name, h.dry(*at))),
        }
    }
    times.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{} graves, {below} in dungeons; slowest {:?}", graves.len(), &times[..8]);
    println!("median {:.2} ms", times[times.len() / 2].0);
    println!("none in dungeons: {:?}", none.iter().filter(|n| n.0).collect::<Vec<_>>());
    println!("none on dry land: {:?}", none.iter().filter(|n| !n.0 && n.2).collect::<Vec<_>>());
    println!("none at sea: {}", none.iter().filter(|n| !n.0 && !n.2).count());
    // What is left are pools with no way out for a swimmer, and points inside a shut door's leaf.
    assert!(none.iter().filter(|n| n.0).count() * 50 < below);
    assert!(times[0].0 < 200.0);
}
