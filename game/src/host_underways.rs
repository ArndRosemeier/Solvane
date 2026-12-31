//! The court can be repaired before anyone takes Cora's errand. The party
//! changes the world once. Each journal reads the bell stamp at the repair.
use super::{Host, Mechanism};
use crate::dungeon::underways::{
    cheese::{
        BENCH, BUNG, BUNG_AT, KING, KING_AT, NEST, OUTLET_KEY, PIPE, RING, RING_AT, THRONE, WHEEL,
        WHEEL_AT,
    },
    fixtures::*,
    sluice, ID,
};
use crate::encounters::UNDERWAYS_GUARD;
use engine::prelude::Vec3;
use solvane_areas::dungeon::Warren;

const REGENT: &str = "uw_pressure_regent";
const GOVERNOR: &str = "underways/governor";

impl Host {
    /// Each seated catch stays down. A later party can read the lit
    /// plinths and carry on, even after the host reloads the world.
    fn install_finger_lock(&mut self) -> Result<(), String> {
        use procession::{ONE, STATUES, THREE, TWO};
        let [one, two, three] = STATUES.map(|w| {
            let at = w.button();
            Mechanism::key_source(w.id, at.to_array(), w.hint, "brass catch")
                .displayed_at(at + Vec3::Y * 0.96)
                .pulled()
        });
        let g = STRONGROOM;
        self.register_fixtures(
            [
                two,
                three.after_any(&[(TWO, STATUES[2].hint)]),
                one.after_any(&[(THREE, STATUES[0].hint)]),
                Mechanism::progress_door(
                    g.id,
                    g.sill.to_array(),
                    g.yaw,
                    g.half.x * 2.,
                    g.half.y * 2.,
                    ONE,
                    "the Buried City procession order",
                )
                .opens_from_behind(),
            ],
            None,
        )
    }

    fn install_deep_works(&mut self) -> Result<(), String> {
        for gate in GATES {
            let hint = if gate.id == FREIGHT {
                "Restart freight to the cellars"
            } else {
                "Release the stair to Below Market"
            };
            self.install_mechanism(
                Mechanism::barred(
                    gate.id,
                    gate.sill.to_array(),
                    gate.yaw,
                    gate.half.x * 2.,
                    gate.half.y * 2.,
                    gate.lever.to_array(),
                )
                .with_hint(hint),
            )?;
        }
        self.install_key_drop(REGENT, GOVERNOR, "Pressure Regent’s governor")?;
        // Closing either relief valve after the diversion would flood the
        // district again. Both handles write one common, permanent gauge.
        let valve = |id, at, label, name| {
            Mechanism::key_source(id, at, label, name)
                .displayed_at(Vec3::from_array(at) + Vec3::Y)
                .pulled()
                .records(
                    HEART,
                    &[
                        (SHUTTER, "Repair the warning shutter at the Keeper’s window"),
                        (GOVERNOR, "Defeat the Pressure Regent for its governor"),
                    ],
                )
        };
        self.register_fixtures(
            [
                Mechanism::key_source(
                    BLOOM,
                    BLOOM_AT,
                    "Examine the bloom beside the vent",
                    "vent bloom",
                )
                .displayed_at(Vec3::from_array(BLOOM_AT) + Vec3::Y),
                Mechanism::key_source(
                    FERRY,
                    FERRY_AT,
                    "Read the ferry landing mark",
                    "second ferry landing",
                )
                .displayed_at(Vec3::from_array(FERRY_AT) + Vec3::Y),
                Mechanism::evidence(SIGNAL, SIGNAL_AT),
                Mechanism::key_source(
                    SHUTTER,
                    SHUTTER_AT,
                    "Free the second stroke of the warning shutter",
                    "warning shutter",
                )
                .displayed_at(shutter_centre())
                .pulled()
                .records(SIGNAL, &[]),
                Mechanism::evidence(HEART, HEART_AT),
                valve(
                    FLUMES,
                    FLUMES_AT,
                    "Divert to the engineers’ flumes permanently",
                    "flume lever",
                ),
                valve(
                    GROWERS,
                    GROWERS_AT,
                    "Divert to the growers’ overflow permanently",
                    "overflow lever",
                ),
            ],
            None,
        )
    }
}

impl Host {
    /// The same installation runs for a solo host, dedicated server and mirrors.
    pub fn install_underways(&mut self, w: &Warren) -> Result<(), String> {
        if w.id() != ID {
            return Err(format!("{} is not the Underways", w.id()));
        }
        self.install_below_market(w)?;
        self.install_deep_works()?;
        self.install_finger_lock()?;
        sluice::install(self, w)?;
        self.enable_hunt();
        self.register_fixtures(
            [
                Mechanism::key_source(
                    RING,
                    RING_AT,
                    "Pick up the blue ring",
                    "blue ring from the fork",
                )
                .displayed_at(NEST + Vec3::Y * 0.66),
                Mechanism::key_source(BUNG, BUNG_AT, "Take the cooper’s bung", "cooper’s bung")
                    .displayed_at(BENCH + Vec3::Y * 1.075),
                Mechanism::key_source(
                    KING,
                    KING_AT,
                    "The throne is empty. Its spoon waits for a blue ring, like the one at the fork",
                    "King’s seal",
                )
                .displayed_at(THRONE + Vec3::Y * 1.3)
                .after_any(&[(RING, "Leave the blue ring and take the King’s seal")]),
                Mechanism::key_source(
                    WHEEL,
                    WHEEL_AT,
                    "Find the loft bung, the King’s seal or the guard’s key",
                    "missing wheel",
                )
                .displayed_at(PIPE + Vec3::Y * 0.51 - Vec3::Z * 0.26)
                .after_any(&[
                    (KING, "Fit the King’s seal and free the cheese"),
                    (BUNG, "Plug the leak with the bung and free the cheese"),
                    (
                        OUTLET_KEY,
                        "Seal the outlet with the key and free the cheese",
                    ),
                ]),
            ],
            None,
        )?;
        self.mechanisms.camp_keys.insert(
            UNDERWAYS_GUARD,
            (OUTLET_KEY.into(), "guard’s outlet key".into()),
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounters::EncountersFile;
    use crate::host::{Event, Kit, OpenGround, Publisher};
    use crate::intent::{Intent, PlayerId};
    use solvane_rules::{quests::QuestBook, save::WorldSave};
    use std::sync::Arc;

    const QUEST: &str = "great_cheese_robbery";
    const MARKET: [f32; 3] = [-1497., 8.4, 3469.];
    const INN: [f32; 3] = [-1495., 2.2, 3584.];

    /// Read once for all these tests: the place is large.
    fn site() -> &'static Warren {
        static SITE: std::sync::LazyLock<Warren> = std::sync::LazyLock::new(|| Warren::load(&solvane_base::repo::data().join("dungeons"), ID).unwrap());
        &SITE
    }

    fn host() -> Host {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Veridia", vec![]);
        h.install_underways(site()).unwrap();
        h
    }

    fn use_at(h: &mut Host, who: PlayerId, at: [f32; 3], id: &str) {
        h.put_player(who, at, 0.);
        assert_eq!(h.near_mechanism(who), Some(id));
        h.apply_intent(who, Intent::Interact(id.into()));
    }

    #[test]
    fn both_shortcuts_open_from_inside_and_stay_readable_from_either_side() {
        let w = site();
        let mut h = host();
        let who = h.join("Ash", MARKET, 0.);
        for gate in GATES {
            let at = gate.sill + Vec3::Y * 0.5;
            let inside = (at + Vec3::X).to_array();
            let outside = (at - Vec3::X).to_array();
            for point in [inside, outside, (gate.lever - Vec3::Y).to_array()] {
                let [x, y, z] = point;
                let floor = w.dry_floor_below([x, y + 1., z], 2.).unwrap();
                assert!((y - floor).abs() < 0.5);
            }
            // No second opening above or beside the bars within this cut.
            for s in [-1., 1.] {
                let jamb = at + s * Vec3::Z * gate.half.x;
                assert!(w.open((jamb + Vec3::Y).to_array()) < 0.);
            }
            assert!(w.open((gate.sill + Vec3::Y * gate.half.y * 2.).to_array()) < 0.);
            h.put_player(who, outside, 0.);
            assert_eq!(h.near_mechanism(who), None);
            assert!(!h.fixture_clear(inside, outside));
            h.apply_intent(who, Intent::Interact(gate.id.into()));
            assert!(!h.mechanism_open(gate.id));
            use_at(&mut h, who, inside, gate.id);
            assert!(h.mechanism_open(gate.id));
            assert!(h.fixture_clear(inside, outside) && h.fixture_clear(outside, inside));
            assert!(h.can_study(who, gate.id));
            h.put_player(who, outside, 0.);
            assert!(h.can_study(who, gate.id));
        }
    }

    #[test]
    fn the_finger_lock_follows_the_procession_and_can_be_shared() {
        use procession::{ONE, STATUES, THREE, TWO};
        let mut h = host();
        let a = h.join("Ash", MARKET, 0.);
        let b = h.join("Ben", MARKET, 0.);
        let outside = [-1577., -74., 3520.];
        let inside = [-1575., -74., 3520.];
        let press = |h: &mut Host, who, number: usize| {
            let w = STATUES[number - 1];
            use_at(h, who, [w.button().x, -74., 3520.], w.id);
        };
        use_at(&mut h, a, outside, TOLL_GATE);
        assert!(!h.fixture_clear(outside, inside));
        h.apply_intent(b, Intent::Interact(TWO.into()));
        press(&mut h, a, 3);
        press(&mut h, b, 1);
        assert!(!h.mechanism_open(ONE) && !h.mechanism_open(THREE));
        press(&mut h, b, 2);
        press(&mut h, a, 1);
        assert!(h.mechanism_open(TWO) && !h.mechanism_open(ONE));
        let save = h.world_save(WorldSave::new("Veridia", "test", 0), 0., 0, "test");
        let mut resumed = host();
        resumed.restore_world(&save);
        let a = resumed.join("Ash", MARKET, 0.);
        let b = resumed.join("Ben", MARKET, 0.);
        press(&mut resumed, b, 3);
        use_at(&mut resumed, a, outside, TOLL_GATE);
        assert!(!resumed.mechanism_open(TOLL_GATE));
        press(&mut resumed, a, 1);
        assert!(resumed.mechanism_open(ONE));
        use_at(&mut resumed, b, outside, TOLL_GATE);
        assert!(resumed.fixture_clear(outside, inside));
        // A stranded traveller can always lift the door from the vault side.
        let mut stranded = host();
        let c = stranded.join("Ada", inside, 0.);
        use_at(&mut stranded, c, inside, TOLL_GATE);
        assert!(stranded.fixture_clear(inside, outside));
    }

    #[test]
    fn the_keepers_warning_reaches_the_market_but_evidence_requires_a_visit() {
        let mut h = host();
        let a = h.join("Ash", MARKET, 0.);
        let b = h.join("Ben", SIGNAL_AT, 0.);
        h.apply_intent(b, Intent::Interact(SIGNAL.into()));
        assert!(!h.can_study(b, SIGNAL));
        assert_eq!(h.mechanism_at(b, SIGNAL_AT), None);
        let mut net = Publisher::new();
        let mut copy = Host::from_snapshot(
            h.rules,
            OpenGround,
            "Veridia",
            vec![],
            None,
            &net.snapshot(&h, 0.),
            b,
        )
        .unwrap();
        copy.install_underways(site()).unwrap();
        for (id, at) in [(BLOOM, BLOOM_AT), (FERRY, FERRY_AT), (SHUTTER, SHUTTER_AT)] {
            h.apply_intent(a, Intent::Interact(id.into()));
            assert!(!h.mechanism_open(id));
            if id == SHUTTER {
                let vane = shutter_centre().to_array();
                assert_eq!(h.mechanism_at(a, vane), Some((SHUTTER, false)));
                h.put_player(a, at, 0.);
                assert_eq!(h.mechanism_at(a, vane), Some((SHUTTER, true)));
            }
            use_at(&mut h, a, at, id);
            assert!(h.can_study(a, id));
            assert!(!h.can_study(b, id));
        }
        assert!(!h.can_study(a, SIGNAL));
        assert!(h.can_study(b, SIGNAL));
        assert!(!copy.mechanism_open(SIGNAL));
        copy.apply_tick(&net.tick(&h, &[], 0.), b).unwrap();
        assert!(copy.mechanism_open(SIGNAL) && copy.mechanism_open(SHUTTER));
        for (id, [x, y, z]) in [(BLOOM, BLOOM_AT), (FERRY, FERRY_AT), (SHUTTER, SHUTTER_AT)] {
            h.put_player(b, [x, y + 5., z], 0.);
            assert!(!h.can_study(b, id));
            h.put_player(b, [x, y, z], 0.);
            assert!(h.can_study(b, id));
        }
    }

    #[test]
    fn the_heart_accepts_exactly_one_diversion_even_when_two_players_act_together() {
        use solvane_rules::fight::Cause;
        for ((id, at), (other, there)) in [
            ((FLUMES, FLUMES_AT), (GROWERS, GROWERS_AT)),
            ((GROWERS, GROWERS_AT), (FLUMES, FLUMES_AT)),
        ] {
            let mut h = host();
            let a = h.join("Ash", at, 0.);
            let b = h.join("Ben", there, 0.);
            h.apply_intent(a, Intent::Interact(HEART.into()));
            use_at(&mut h, a, at, id);
            assert!(!h.mechanism_open(HEART) && !h.mechanism_open(id));
            let kill = |h: &mut Host| {
                let mob = h
                    .spawn_mob(REGENT, 26, HEART_AT, 0., usize::MAX, 0)
                    .unwrap();
                let by = h.player(b).unwrap().unit;
                h.fight
                    .harm_from(Some(by), mob, 1e8, Cause::Status("test".into()));
                h.drain_fight();
                assert!(!h.fight.unit(mob).alive() && h.mechanism_open(GOVERNOR));
            };
            // Both orders work, even if the Regent fell before finding the Keeper.
            if id == FLUMES {
                kill(&mut h);
                use_at(&mut h, b, there, other);
                assert!(!h.mechanism_open(HEART));
            }
            use_at(&mut h, a, SHUTTER_AT, SHUTTER);
            if id == GROWERS {
                use_at(&mut h, b, there, other);
                assert!(!h.mechanism_open(HEART));
                kill(&mut h);
            }
            h.put_player(a, at, 0.);
            assert!(h.mechanism_hint(a).unwrap().contains("permanently"));
            h.apply_intent(a, Intent::Interact(id.into()));
            h.apply_intent(b, Intent::Interact(other.into()));
            assert_eq!(h.near_mechanism(b), None);
            assert_eq!(h.mechanism_at(b, there), None);
            assert!(h.can_study(a, HEART) && h.can_study(b, HEART));
            let save = h.world_save(WorldSave::new("Veridia", "test", 0), 0., 0, "test");
            let mut reload = host();
            reload.restore_world(&WorldSave::from_json(&save.to_json(), "test").unwrap());
            let guest = reload.join("Dia", MARKET, 0.);
            assert!(!reload.can_study(guest, HEART));
            reload.put_player(guest, there, 0.);
            reload.apply_intent(guest, Intent::Interact(other.into()));
            assert!(reload.can_study(guest, HEART));
            let snap = Publisher::new().snapshot(&reload, 0.);
            let mut mirror =
                Host::from_snapshot(h.rules, OpenGround, "Veridia", vec![], None, &snap, guest)
                    .unwrap();
            mirror.install_underways(site()).unwrap();
            for world in [&h, &reload, &mirror] {
                assert!(world.mechanism_open(SIGNAL) && world.mechanism_open(GOVERNOR));
                assert!(world.mechanism_open(HEART) && world.mechanism_open(id));
                assert!(!world.mechanism_open(other));
            }
        }
    }

    #[test]
    fn a_late_guest_reads_the_silent_bell_and_the_heart_in_person() {
        use solvane_rules::quests::below_market::KEEPER;
        const BELL: &str = "the_second_stroke";
        const DIVERSION: &str = "where_the_pressure_goes";
        let mut h = host();
        let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), h.rules).unwrap();
        h.set_quests(Arc::new(book));
        h.set_quest_person("pax_bell", INN);
        h.restore_fixtures(&[
            SHUTTER.into(),
            SIGNAL.into(),
            GOVERNOR.into(),
            HEART.into(),
            FLUMES.into(),
        ]);
        let (_, keeper, _) = crate::townsfolk::below_market::POSTS
            .into_iter()
            .find(|(id, ..)| *id == KEEPER)
            .unwrap();
        let who = h
            .join_as("Guest", Kit::new("warrior", "goblin", 26), keeper, 0.)
            .unwrap();
        let accept = |h: &mut Host, topic: &str, quest: &str| {
            h.apply_intent(who, Intent::converse(KEEPER, Some(topic.into())));
            h.apply_intent(who, Intent::AcceptQuest(quest.into()));
            h.tick();
            assert_eq!(h.player(who).unwrap().kit.quests.active[quest].step, 0);
        };
        accept(&mut h, "shutter", BELL);
        for (at, step) in [(SIGNAL_AT, 0), (SHUTTER_AT, 1), (SIGNAL_AT, 2)] {
            h.put_player(who, at, 0.);
            h.tick();
            assert_eq!(h.player(who).unwrap().kit.quests.active[BELL].step, step);
        }
        h.put_player(who, INN, 0.);
        h.apply_intent(
            who,
            Intent::Converse {
                person: "pax_bell".into(),
                keyword: None,
                choices: vec![(BELL.into(), 0)],
            },
        );
        assert!(h.player(who).unwrap().kit.quests.done.contains(BELL));
        h.put_player(who, keeper, 0.);
        accept(&mut h, "heart", DIVERSION);
        h.put_player(who, HEART_AT, 0.);
        h.tick();
        assert_eq!(h.player(who).unwrap().kit.quests.active[DIVERSION].step, 1);
        assert!(h.mechanism_open(FLUMES) && !h.mechanism_open(GROWERS));
    }

    #[test]
    fn picking_visible_props_still_requires_reach_at_the_approach() {
        let mut h = host();
        let who = h.join("Ash", MARKET, 0.);
        for (id, at, hit) in [
            (KING, KING_AT, THRONE + Vec3::Y * 1.7),
            (BUNG, BUNG_AT, BENCH + Vec3::Y * 1.12),
            (RING, RING_AT, NEST + Vec3::Y * 0.85),
            (WHEEL, WHEEL_AT, PIPE + Vec3::Y * 0.51 - Vec3::Z * 0.45),
        ] {
            h.put_player(who, MARKET, 0.);
            assert_eq!(h.mechanism_at(who, hit.to_array()), Some((id, false)));
            h.put_player(who, at, 0.);
            assert_eq!(h.mechanism_at(who, hit.to_array()), Some((id, true)));
        }
    }

    #[test]
    fn bargain_requires_a_ring_and_shared_repair_survives_reload() {
        let mut h = host();
        let a = h.join("Ash", MARKET, 0.);
        let b = h.join("Bea", KING_AT, 0.);
        h.apply_intent(a, Intent::Interact(RING.into()));
        use_at(&mut h, b, KING_AT, KING);
        use_at(&mut h, b, WHEEL_AT, WHEEL);
        assert!(!h.mechanism_open(RING) && !h.mechanism_open(KING) && !h.mechanism_open(WHEEL));
        use_at(&mut h, a, RING_AT, RING);
        use_at(&mut h, b, WHEEL_AT, WHEEL);
        assert!(
            !h.mechanism_open(WHEEL),
            "a trinket alone cannot stop a leak"
        );
        use_at(&mut h, b, KING_AT, KING);
        assert!(h.mechanism_open(KING));
        let messages: Vec<_> = h
            .take_events()
            .iter()
            .filter_map(|e| crate::view::log_line(&h, b, &e.event).map(|line| line.0))
            .collect();
        assert!(messages.iter().any(|line| line.contains("royal seal")));
        use_at(&mut h, a, WHEEL_AT, WHEEL);
        assert!(h.mechanism_open(WHEEL));
        assert!(!h.mechanism_open(BUNG) && !h.mechanism_open(OUTLET_KEY));

        let save = h.world_save(WorldSave::new("Veridia", "test", 0), 0., 0, "test");
        let mut reload = host();
        reload.restore_world(&WorldSave::from_json(&save.to_json(), "test").unwrap());
        let snap = Publisher::new().snapshot(&h, 0.);
        let mut late =
            Host::from_snapshot(h.rules, OpenGround, "Veridia", vec![], None, &snap, b).unwrap();
        late.install_underways(site()).unwrap();
        let visitor = reload.join("Cai", BUNG_AT, 0.);
        assert_eq!(reload.mechanism_hint(visitor), None);
        for world in [&h, &late] {
            assert_eq!(world.mechanism_at(b, (BENCH + Vec3::Y).to_array()), None);
        }
        for id in [KING, RING, WHEEL] {
            assert!(late.mechanism_open(id) && reload.mechanism_open(id));
        }
    }

    fn shelf_guard() -> crate::encounters::Camp {
        EncountersFile::load(&solvane_base::repo::data().join("encounters.json"))
            .unwrap()
            .sources(ID)
            .into_iter()
            .find(|c| c.id == UNDERWAYS_GUARD)
            .unwrap()
    }

    #[test]
    fn repairing_the_outlet_retires_spare_parts_and_late_interactions() {
        let mut h = host();
        let a = h.join("Ash", BUNG_AT, 0.);
        let b = h.join("Bea", RING_AT, 0.);
        use_at(&mut h, a, BUNG_AT, BUNG);
        assert_eq!(h.near_mechanism(b), Some(RING));
        use_at(&mut h, a, WHEEL_AT, WHEEL);
        // A guest may already have pressed Use before seeing the repair.
        for (id, at, prop) in [
            (RING, RING_AT, NEST + Vec3::Y * 0.66),
            (KING, KING_AT, THRONE + Vec3::Y * 1.7),
        ] {
            h.put_player(b, at, 0.);
            assert_eq!(h.mechanism_hint(b), None);
            assert_eq!(h.mechanism_at(b, prop.to_array()), None);
            h.apply_intent(b, Intent::Interact(id.into()));
            assert!(!h.mechanism_open(id));
        }
        h.spawn_camps(vec![shelf_guard()], |_, _, y| Ok(y.unwrap()))
            .unwrap();
        let keeper = h.mobs().next().unwrap().unit;
        h.drop_progress_key(keeper, b);
        assert!(!h.mechanism_open(OUTLET_KEY));
    }

    #[test]
    fn the_key_is_carried_by_the_shelf_guard_and_survives_a_pre_quest_kill() {
        let guard = shelf_guard();
        assert_eq!(guard.mobs.len(), 1);
        // The three test characters start in melee range with their level 3
        // abilities. This probes the optional fight, not navigation or training.
        for class in ["warrior", "wizard", "enchanter"] {
            let mut h = host();
            let mut other = guard.clone();
            other.id = "unrelated_camp".into();
            other.at[0] += 60.;
            h.spawn_camps(vec![other, guard.clone()], |_, _, y| Ok(y.unwrap()))
                .unwrap();
            let unit = |index| h.mobs().find(|m| m.camp == index).unwrap().unit;
            let (decoy, keeper) = (unit(0), unit(1));
            let [x, y, z] = h.mobs[&keeper].feet;
            let who = h
                .join_as("Ava", Kit::new(class, "goblin", 3), [x, y, z - 1.], 0.)
                .unwrap();
            h.drop_progress_key(decoy, who);
            assert!(!h.mechanism_open(OUTLET_KEY));
            h.apply_intent(who, Intent::Target(Some(keeper as u32)));
            h.apply_intent(who, Intent::AutoAttack(true));
            let me = h.player(who).unwrap().unit;
            for _ in 0..1200 {
                if !h.fight().unit(me).casting() {
                    if let Some(id) = h.fight().suggested_ability(me).map(str::to_owned) {
                        h.apply_intent(who, Intent::UseAbility(id));
                    }
                }
                h.tick();
                if h.mechanism_open(OUTLET_KEY) || !h.fight().unit(me).alive() {
                    break;
                }
            }
            assert!(h.fight().unit(me).alive(), "{class}");
            assert!(!h.fight().unit(keeper).alive(), "{class}");
            assert!(h.mechanism_open(OUTLET_KEY));
            use_at(&mut h, who, WHEEL_AT, WHEEL);
            assert!(h.mechanism_open(WHEEL));
        }
    }

    fn take_job(h: &mut Host, name: &str) -> PlayerId {
        let who = h
            .join_as(name, Kit::new("warrior", "goblin", 3), MARKET, 0.)
            .unwrap();
        h.apply_intent(who, Intent::converse("cora_cork", Some("cheese".into())));
        assert!(h
            .take_events()
            .iter()
            .any(|e| matches!(&e.event, Event::Said { reply, .. }
            if reply.offer.as_deref() == Some(QUEST))));
        h.apply_intent(who, Intent::AcceptQuest(QUEST.into()));
        who
    }

    #[test]
    fn each_traveller_can_read_the_bung_repair_then_claim_gear_once() {
        let mut h = host();
        let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), h.rules).unwrap();
        h.set_quests(Arc::new(book));
        h.set_quest_person("cora_cork", MARKET);
        h.set_quest_person("pax_bell", INN);
        let a = take_job(&mut h, "Ada");
        let b = take_job(&mut h, "Ben");
        let c = take_job(&mut h, "Cai");
        h.put_player(b, WHEEL_AT, 0.);
        h.put_player(c, [WHEEL_AT[0], 5., WHEEL_AT[2]], 0.);
        use_at(&mut h, a, BUNG_AT, BUNG);
        use_at(&mut h, a, WHEEL_AT, WHEEL);
        h.tick();
        let d = take_job(&mut h, "Dia");
        for who in [c, d] {
            assert_eq!(h.players[&who].kit.quests.active[QUEST].step, 0);
            h.put_player(who, WHEEL_AT, 0.);
        }
        h.tick();
        for who in [a, b, c, d] {
            assert_eq!(h.players[&who].kit.quests.active[QUEST].step, 1);
            h.put_player(who, INN, 0.);
            h.apply_intent(who, Intent::converse("pax_bell", Some("wheel".into())));
            h.put_player(who, MARKET, 0.);
            h.apply_intent(who, Intent::converse("cora_cork", None));
            let preview = h.take_events();
            assert!(preview
                .iter()
                .any(|e| matches!(&e.event, Event::Said {reply, ..} if reply.review == [QUEST])));
            let confirm = Intent::Converse {
                person: "cora_cork".into(),
                keyword: None,
                choices: vec![(QUEST.into(), 0)],
            };
            let before = h.inventory(who).unwrap().clone();
            h.apply_intent(who, confirm.clone());
            assert!(h.players[&who].kit.quests.done.contains(QUEST));
            let paid = h.inventory(who).unwrap().clone();
            assert_ne!(before, paid);
            h.apply_intent(who, confirm);
            assert_eq!(h.inventory(who).unwrap(), &paid);
        }
    }
}
