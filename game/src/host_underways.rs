//! The court can be repaired before anyone takes Cora's errand. The party
//! changes the world once. Each journal reads the bell stamp at the repair.
use super::{Host, Mechanism};
use crate::dungeon::underways::{
    cheese::{
        BENCH, BUNG, BUNG_AT, KING, KING_AT, NEST, PIPE, RING, RING_AT, THRONE, WHEEL, WHEEL_AT,
    },
    sluice, ID,
};
use crate::encounters::UNDERWAYS_GUARD;
use engine::prelude::Vec3;
use solvane_areas::dungeon::Warren;

const OUTLET_KEY: &str = "underways/outlet_key";

impl Host {
    /// The same installation runs for a solo host, dedicated server and mirrors.
    pub fn install_underways(&mut self, w: &Warren) -> Result<(), String> {
        if w.id() != ID {
            return Err(format!("{} is not the Underways", w.id()));
        }
        sluice::install(self, w)?;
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
                    "His Majesty wants the blue ring from the fork",
                    "King’s seal",
                )
                .displayed_at(THRONE + Vec3::Y * 1.3)
                .after_any(&[(RING, "Trade the blue ring for the King’s seal")]),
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
    use std::{path::Path, sync::Arc};

    const QUEST: &str = "great_cheese_robbery";
    const MARKET: [f32; 3] = [-1497., 8.4, 3469.];
    const INN: [f32; 3] = [-1495., 2.2, 3584.];

    fn data() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
    }

    fn site() -> Warren {
        Warren::load(&data().join("world/veridia"), ID).unwrap()
    }

    fn host() -> Host {
        let mut h = Host::new(crate::dungeon::host_rules(), OpenGround, "Veridia", vec![]);
        h.install_underways(&site()).unwrap();
        h
    }

    fn use_at(h: &mut Host, who: PlayerId, at: [f32; 3], id: &str) {
        h.put_player(who, at, 0.);
        assert_eq!(h.near_mechanism(who), Some(id));
        h.apply_intent(who, Intent::Interact(id.into()));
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
        late.install_underways(&site()).unwrap();
        for id in [KING, RING, WHEEL] {
            assert!(late.mechanism_open(id) && reload.mechanism_open(id));
        }
    }

    #[test]
    fn the_key_is_carried_by_the_shelf_guard_and_survives_a_pre_quest_kill() {
        let w = site();
        let file =
            EncountersFile::load_for_dungeons(&data().join("encounters.json"), std::iter::once(&w))
                .unwrap();
        let guard = file
            .sources(ID)
            .into_iter()
            .find(|c| c.id == UNDERWAYS_GUARD)
            .unwrap();
        assert_eq!(guard.mobs.len(), 1);
        // The three opening pilots start in melee range with their level 3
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
        let book =
            QuestBook::load_with_underways(data().join("world/veridia/quests.json"), h.rules)
                .unwrap();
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
