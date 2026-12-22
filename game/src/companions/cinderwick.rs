//! Exercise the real solo roster alongside host-side town access. We
//! place the player next to each post, without testing pathfinding or rendering.
use super::*;
use crate::test_rules as rules;
use solvane_base::flat;
use solvane_game::field_guide::BadgeLead;
use solvane_game::host::{services::Lore, DoorEnd, OpenGround, Stance, XpFrom};
use solvane_rules::{quests::Reply, services::Offer, trade::Market};

const TOWN: &str = "cinderwick";
const RISSA: &str = "rissa_brass";
const BORO: &str = "boro_rivet";
const ME: PlayerId = PlayerId(0);

fn lead(h: &Host, yaw: f32, near: Option<&str>) -> Option<(&'static str, [String; 2])> {
    let keys = solvane_game::options::Controls::default().keys();
    Some(BadgeLead::sample(h, h.quests()?, ME, yaw, near)?.copy(&keys))
}

// Sample the player's floor beside each post independently of the NPC.
struct Visits(BTreeMap<String, [f32; 3]>);

impl Visits {
    fn new(posts: &[Giver], towns: &solvane_game::towns::MapTowns) -> Self {
        Self(
            posts
                .iter()
                .map(|g| {
                    let [x, y, z] = g.feet.to_array();
                    let at = [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)]
                        .into_iter()
                        .map(|(dx, dz)| [x + dx, towns.restore_floor([x + dx, y, z + dz]), z + dz])
                        .find(|at| solvane_rules::fight::same_floor(*at, g.feet.to_array()))
                        .unwrap_or_else(|| panic!("No matching player floor beside {}", g.id));
                    (g.id.clone(), at)
                })
                .collect(),
        )
    }

    fn visit(&self, h: &mut Host, id: &str) {
        h.put_player(ME, self.0[id], 0.);
    }

    fn talk(&self, h: &mut Host, id: &str, word: Option<&str>, hand_in: Option<&str>) -> Reply {
        self.visit(h, id);
        h.apply_intent(
            ME,
            Intent::Converse {
                person: id.into(),
                keyword: word.map(str::to_owned),
                choices: hand_in.into_iter().map(|q| (q.into(), 0)).collect(),
            },
        );
        h.take_events()
            .into_iter()
            .find_map(|e| match e.event {
                Event::Said { reply, .. } => Some(reply),
                _ => None,
            })
            .unwrap()
    }

    fn claim(&self, h: &mut Host, word: &str, quest: &str, faction: &str) {
        let badge = "one_badge_two_owners";
        let (_, lines) = lead(h, 0., Some(RISSA)).unwrap();
        assert!(lines[0].contains("Press F") && lines[1].contains("badge"));
        assert!(lead(h, 0., Some(BORO)).unwrap().1[0].contains("Click Rissa Brass"));
        let hello = self.talk(h, RISSA, None, None);
        let race = &h.player(ME).unwrap().kit.race;
        let rissa = h.quests().unwrap().person(RISSA).unwrap();
        let welcome = rissa
            .greetings
            .iter()
            .find(|g| g.race.as_ref() == Some(race))
            .unwrap();
        assert!(hello.text.starts_with(&welcome.say));
        assert_eq!(hello.keywords[0], "badge");
        assert!(self
            .talk(h, RISSA, Some("passage"), None)
            .text
            .contains("Circle of Nations"));
        assert_eq!(
            self.talk(h, RISSA, Some("badge"), None).offer.as_deref(),
            Some(badge)
        );
        h.apply_intent(ME, Intent::AcceptQuest(badge.into()));
        assert!(lead(h, 0., None).unwrap().0.contains("Boro Rivet"));
        self.talk(h, BORO, None, None);
        assert!(lead(h, 0., None).unwrap().0.contains("Return to Rissa"));
        assert_eq!(self.talk(h, RISSA, None, None).review, [badge]);
        assert!(lead(h, 0., Some(RISSA)).unwrap().1[1].contains("Hand in"));
        self.talk(h, RISSA, None, Some(badge));
        assert!(lead(h, 0., Some(RISSA)).is_none());
        assert!(h.player(ME).unwrap().kit.quests.done.contains(badge));
        let inv = h.inventory(ME).unwrap();
        assert!(inv
            .cells()
            .into_iter()
            .filter_map(|(_, s)| s?.thing.gear())
            .any(|item| inv.is_upgrade(h.rules(), item)));

        let before = h.standing_of(ME, faction);
        assert_eq!(
            self.talk(h, RISSA, Some(word), None).offer.as_deref(),
            Some(quest)
        );
        h.apply_intent(ME, Intent::AcceptQuest(quest.into()));
        self.talk(h, BORO, Some(word), Some(quest));
        assert!(h.player(ME).unwrap().kit.quests.done.contains(quest));
        assert!(h.standing_of(ME, faction) > before);
        let remembered = self.talk(h, RISSA, None, None);
        let rissa = h.quests().unwrap().person(RISSA).unwrap();
        let claim = rissa
            .greetings
            .iter()
            .find(|g| g.after.as_deref() == Some(quest))
            .unwrap();
        assert!(remembered.text.starts_with(&claim.say));
        assert_eq!(remembered.keywords[0], "beach");
        assert_eq!(
            self.talk(h, BORO, Some("crabs"), None).offer.as_deref(),
            Some("teeth_of_the_comb")
        );
    }

    fn services(&self, h: &mut Host, roster: &Roster, posts: &[Giver], guard: UnitId) {
        assert!(matches!(h.stance(guard, ME), Stance::Friend | Stance::Calm));
        let r = h.rules();
        let class = h.player(ME).unwrap().kit.class.clone();
        let mut supplied = false;
        for id in [
            "old_tav",
            "mili_tongs",
            "nip_scale",
            "cora_cork",
            "tally_needle",
        ] {
            self.visit(h, id);
            h.counter(ME, id).unwrap();
            let stock = &h.stall(id).unwrap().wares;
            assert!(!stock.is_empty());
            supplied |= stock
                .iter()
                .filter_map(|w| w.thing.gear())
                .any(|item| r.can_use(&class, r.base(&item.base).unwrap()).unwrap());
        }
        assert!(supplied, "no equipment for {class}");
        for (id, offer) in [("pax_bell", Offer::Bind), ("kiri_lowtide", Offer::Recall)] {
            self.visit(h, id);
            assert!(h
                .desk(ME, id)
                .unwrap()
                .offers
                .iter()
                .any(|o| o.offer == offer));
        }
        self.visit(h, "vix_seal");
        h.bank_counter(ME, "vix_seal").unwrap();

        let hall = r.hall_of(&class).unwrap().0;
        let master = h
            .quests()
            .unwrap()
            .people_of(TOWN)
            .find(|p| p.hall.as_deref() == Some(hall))
            .unwrap()
            .id
            .clone();
        let [x, y, z] = h.quest_person(&master).unwrap();
        // In range horizontally and vertically, but a storey below.
        h.put_player(ME, [x, y - 3., z], 0.);
        assert!(h.desk(ME, &master).is_err());
        self.visit(h, &master);
        let desk = h.desk(ME, &master).unwrap();
        assert!(desk.not_yours.is_none() && !desk.lessons.is_empty());

        let recruit = &roster.people[roster.meeting.unwrap()].post;
        self.visit(h, recruit);
        assert!(roster.check(h, posts, 0.).is_err());
        round_trip(h);
        self.visit(h, recruit);
        // Isolate eligibility from route XP and purse size, audited by first_hour.
        h.grant_xp(ME, r.xp_to_next(1), XpFrom::Discovery { site: TOWN.into() });
        h.grant_coin(ME, 10_000);
        assert_eq!(h.player(ME).unwrap().kit.level, 2);
        roster.check(h, posts, 0.).unwrap();
        // Several callings receive their first new lesson after level two.
        let first = r
            .class_spells(&class)
            .map(|a| a.level)
            .filter(|&n| n > 1)
            .min()
            .unwrap();
        for level in 2..first {
            h.grant_xp(
                ME,
                r.xp_to_next(level),
                XpFrom::Discovery { site: TOWN.into() },
            );
        }
        let lead = h.training_lead(ME).unwrap();
        assert_eq!(lead.lesson.level, first);
        assert_eq!(lead.master, master);
        assert_eq!(lead.feet, h.quest_person(&master).unwrap());
        assert_eq!(lead.lesson.lore, Lore::Learn);
        assert!(lead.lesson.not_now.is_none());
        self.visit(h, &master);
        assert!(h.desk(ME, &master).unwrap().lessons.contains(&lead.lesson));
    }
}

// The gate suite checks every city. Here one round trip per character and
// standing verifies that both admission and the way home remain free.
fn round_trip(h: &mut Host) {
    let coin = h.inventory(ME).unwrap().coin();
    let door = &h.doorways()[0];
    let (near, far) = (door.near, door.far);
    let offset = |end: DoorEnd, m: f32| {
        let (s, c) = end.yaw_deg.to_radians().sin_cos();
        [end.at[0] + m * s, end.at[1], end.at[2] + m * c]
    };
    h.put_player(ME, offset(near, 0.2), 180.);
    h.move_order(ME);
    for (from, to) in [(near, far), (far, near)] {
        h.report_motion(
            ME,
            Motion {
                feet: offset(from, -0.1),
                grounded: true,
                ..Default::default()
            },
        );
        let at = h.move_order(ME).unwrap().teleport.unwrap();
        assert_eq!(at, offset(to, 2.));
        h.apply_intent(ME, Intent::PortalArrived);
        for _ in 0..=(TICK_HZ as usize) {
            h.tick();
        }
    }
    assert_eq!(h.inventory(ME).unwrap().coin(), coin);
}

// A returning elf can have both a position and a bind in Oakhaven.
// Use distinct spots so restoring either from the other would fail.
fn old_arrival(
    hero: &CharacterSave,
    map: &str,
    towns: &solvane_game::towns::MapTowns,
    homes: &BTreeMap<String, ([f32; 3], f32)>,
    spots: &solvane_game::gate::Land,
    regional: Starts,
) {
    let gate = spots.start(regional.of("elf").unwrap()).unwrap();
    let square = spots.start(regional.of("dwarf").unwrap()).unwrap();
    assert_eq!(
        regional.of("elf").unwrap().place.as_deref(),
        Some("oakhaven")
    );
    assert_ne!(gate.at, homes["elf"].0);
    assert_ne!(square.at, gate.at);
    let mut before = Host::new(rules(), OpenGround, "Oakhaven", vec![]);
    before.join_saved(hero, gate.at, gate.yaw_deg).unwrap();
    before.put_player(ME, square.at, square.yaw_deg);
    let saved = before
        .character_save(ME, hero, "Veridia", map, 0., 0, "test")
        .unwrap();
    let (feet, yaw) = server_mode::arrival(&saved, map, towns, homes);
    assert_eq!(
        [feet[0], feet[2], yaw],
        [square.at[0], square.at[2], square.yaw_deg]
    );
    let mut after = Host::new(rules(), OpenGround, "Oakhaven", vec![]);
    after.join_saved(&saved, feet, yaw).unwrap();
    assert_eq!(after.player(ME).unwrap().home, gate.at);
}

fn recover_at_market(hero: &CharacterSave, home: ([f32; 3], f32), grave: [f32; 3]) {
    let mut h = Host::new(rules(), OpenGround, "Cinderwick", vec![]);
    h.set_world("Veridia");
    h.join_saved(hero, home.0, home.1).unwrap();
    h.grant_coin(ME, 50);
    let purse = h.inventory(ME).unwrap().coin();
    h.put_player(ME, grave, 0.);
    h.apply_intent(ME, Intent::Cheat(solvane_game::intent::Cheat::Die));
    h.apply_intent(ME, Intent::Release);
    assert_eq!(h.player(ME).unwrap().feet, home.0);
    assert!(h.player(ME).unwrap().kit.gravestone.is_none());
    assert_eq!(h.inventory(ME).unwrap().coin(), purse);

    // Check the same trip once the normal death rules apply.
    let xp = (hero.level..rules().death.xp_debt.from_level)
        .map(|level| rules().xp_to_next(level))
        .sum();
    h.grant_xp(ME, xp, XpFrom::Quest { id: "test".into() });
    h.put_player(ME, grave, 0.);
    h.apply_intent(ME, Intent::Cheat(solvane_game::intent::Cheat::Die));
    h.apply_intent(ME, Intent::Release);
    assert_eq!(h.player(ME).unwrap().feet, home.0);
    assert_eq!(h.inventory(ME).unwrap().coin(), 0);
    assert_eq!(
        h.player(ME).unwrap().kit.gravestone.as_ref().unwrap().feet,
        grave
    );
    h.put_player(ME, grave, 0.);
    h.tick();
    assert!(h.player(ME).unwrap().kit.gravestone.is_none());
    assert_eq!(h.inventory(ME).unwrap().coin(), purse);
}

#[test]
#[ignore = "slow: every legal creation and claim on Cinderwick's real town plan"]
fn every_new_character_is_welcome_on_both_sides_of_the_comb_claim() {
    let r = rules();
    let data = root().join("../data");
    let world = data.join("world/veridia");
    let hero = demo_character(r, "Rill", "elf", "magician", 1).unwrap();
    let saves = SaveDir::new(
        std::env::temp_dir().join(format!("solvane-comb-{}", std::process::id())),
        r,
    );
    let book = Arc::new(QuestBook::load(world.join("quests.json"), r).unwrap());
    let mut folk = Folk::new(&root(), FolkSpec::load(&root()).unwrap(), book.clone()).unwrap();
    let mut roster = Roster::load(r, &saves, &hero, &book, &mut folk, &world, false).unwrap();
    let land = Arc::new(land::game_continent(&data, land::game_area().unwrap(), 8.).unwrap());
    let map = Arc::new(land.map.clone());
    let towns = Arc::new(solvane_game::towns::MapTowns::new(land.clone()));
    let starts = opening_starts(&map.id).unwrap();
    assert!(starts
        .problems(&map, r.races.keys().map(String::as_str))
        .is_empty());
    let market = starts.of("elf").unwrap();
    assert_eq!(market.place.as_deref(), Some(TOWN));
    assert_eq!(market.spot.as_deref(), Some("market"));
    let encounters = EncountersFile::load(&data.join("encounters.json")).unwrap();
    let homes = server_mode::homes(r, &land, &towns, &encounters, &starts).unwrap();
    let spots = solvane_game::gate::Land::new(land.clone(), towns.clone(), &encounters);
    let at = spots.start(market).unwrap();
    for people in r.races.keys() {
        assert_eq!(starts.of(people).unwrap(), market);
        let ([x, _, z], yaw) = homes[people];
        assert_eq!([x, z, yaw], [at.at[0], at.at[2], at.yaw_deg]);
    }
    old_arrival(&hero, &map.id, &towns, &homes, &spots, starts.regional());
    let plan = towns.plan_of(TOWN).unwrap();
    let posts: Vec<_> = folk
        .posts(&plan.plan, TOWN, &map)
        .unwrap()
        .into_iter()
        .map(|(p, at)| {
            let mut giver = at.giver(p, &plan.plan, &|x, z| land.height(x, z)).unwrap();
            giver.entity = Some(EntityId::from_raw(1));
            giver
        })
        .collect();
    let visits = Visits::new(&posts, &towns);
    // Check the directions in the offer against the real, full-resolution town.
    let at = |id: &str| posts.iter().find(|p| p.id == id).unwrap().feet;
    let (rissa, boro, mili) = (at(RISSA), at(BORO), at("mili_tongs"));
    assert!((rissa.distance(boro) - 160.).abs() < 10. && rissa.x - boro.x > 145.);
    assert!(mili.distance(boro) < 5.);
    assert!(solvane_game::town_uses::uses_of(TOWN, &plan.plan)
        .iter()
        .any(|u| u.kind == "smithy" && u.major() && flat::dist(u.at, boro) < 20.));
    recover_at_market(&hero, homes["elf"], visits.0[RISSA]);
    let recruit = posts
        .iter()
        .filter_map(|p| roster.at(&p.id))
        .find(|&i| roster.people[i].spawn.level == 1)
        .unwrap();
    roster.show(recruit);
    // The local watch also patrols the roads here.
    let watch = &folk.spec().watch[TOWN];
    let taken = posts
        .iter()
        .map(|p| [p.feet.x as f64, p.feet.z as f64])
        .collect::<Vec<_>>();
    let (guards, _, _) =
        solvane_game::townsfolk::watch_places(&plan.plan, TOWN, watch, &taken).unwrap();
    let ([x, z], _) = guards[0];
    let guard_at = [
        x as f32,
        towns.camp_floor(x as f32, z as f32, None).unwrap(),
        z as f32,
    ];
    let place = map.places.iter().find(|p| p.id == TOWN).unwrap();
    let region = map.regions.iter().find(|r| r.id == place.region).unwrap();
    let market = Market {
        levels: region.levels,
        capital: place.size.as_deref() == Some("capital"),
    };
    let stations = solvane_game::embassies::stations(&land);
    let door = PortalLooks::load(&data.join("looks/portals.json"))
        .unwrap()
        .doorway;
    let mut count = 0;
    for people in r.races.keys() {
        for class in r.classes_of(people).unwrap() {
            for deity in r.deities_of(people, class).unwrap() {
                let hero = demo_character_with_faith(r, "Rill", people, class, 1, deity.as_deref())
                    .unwrap();
                assert_eq!(hero.deity, deity);
                for choice in [
                    None,
                    Some(("charter", "the_cartels_mark", "cinderwick_trade_cartels")),
                    Some(("crew", "the_crews_mark", "cinderwick_night_market")),
                ] {
                    let mut h =
                        Host::new(r, OpenGround, &region.name, vec![]).with_world_map(map.clone());
                    h.set_quests(book.clone());
                    h.set_markets(BTreeMap::from([(TOWN.into(), market)]));
                    h.install_embassies(&stations, [door.width_m, door.height_m])
                        .unwrap();
                    for g in &posts {
                        h.set_quest_person(&g.id, g.feet.to_array());
                    }
                    let (feet, yaw) = server_mode::arrival(&hero, &map.id, &towns, &homes);
                    h.join_saved(&hero, feet, yaw).unwrap();
                    assert_eq!(h.player(ME).unwrap().home, homes[people].0);
                    // Before visiting anyone or moving, the player needs a destination.
                    let (title, lines) = lead(&h, yaw, None).unwrap();
                    assert!(title.contains("Rissa Brass"));
                    assert!(lines[0].contains("Market scales") && lines[0].contains("left"));
                    assert!(lines[1].contains("Hold W"));
                    visits.visit(&mut h, RISSA);
                    let saved = h
                        .character_save(ME, &hero, "Veridia", &map.id, 0., 0, "test")
                        .unwrap();
                    let ([x, _, z], _) = server_mode::arrival(&saved, &map.id, &towns, &homes);
                    assert_eq!([x, z], [visits.0[RISSA][0], visits.0[RISSA][2]]);
                    assert_eq!(saved.bind.unwrap().feet, feet);
                    let guard = h.spawn_mob(&watch.creature, 1, guard_at, 0., 0, 0).unwrap();
                    if let Some((word, quest, faction)) = choice {
                        visits.claim(&mut h, word, quest, faction);
                    }
                    visits.services(&mut h, &roster, &posts, guard);
                }
                count += 1;
            }
        }
    }
    println!("Checked {count} legal characters before and after each claim");
}
