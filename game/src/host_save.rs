//! Saves on the host: a saved character joins with its own things, and the
//! host writes back what changed (its things, where it stands, time played);
//! the host's world (which mobs are dead, the clock) is saved and put back
//! (`data/session.json` ownership: the character is its player's, the world
//! is the host's).

use super::{Host, Kit};
use crate::dungeon::ladder;
use crate::intent::PlayerId;
use solvane_rules::save::{CharacterSave, DeadMob, Whereabouts, WorldSave};

impl Host {
    /// A party offset can put a guest in solid rock beside the leader's
    /// ladder, or over the opening while the leader stands on the street.
    /// The caller still owns ordinary arrivals outside those two cases.
    pub fn guest_landing(&self, lead: PlayerId, [x, z]: [f32; 2]) -> Option<[f32; 3]> {
        if let Some(at) = self.hoist_landing(lead) {
            return Some(at);
        }
        let feet = self.player(lead)?.feet;
        self.town_landing(feet)
            .or_else(|| self.town_landing([x, feet[1], z]))
    }

    /// Keep a bind or new arrival on a permanent floor. A shut hatch
    /// separates the inn from the upper rungs, even close to the lid.
    pub(super) fn town_landing(&self, feet: [f32; 3]) -> Option<[f32; 3]> {
        for e in self.town_entries() {
            let at_top = ladder::at_lip(e, feet);
            let in_shaft = feet[1] > e.landing()[1] + 0.5
                && feet[1] < e.at[1] - 0.5
                && e.contains(feet[0], feet[2]);
            if !at_top && !in_shaft {
                continue;
            }
            let upper = at_top || (feet[1] > e.at[1] - e.drop_m * 0.5
                && (!e.barred || self.town_hatch_open(&e.pin)));
            let [x, y, z] = if upper { ladder::exit(e) } else { e.landing() };
            // The inn floor is above the terrain and may still be streaming.
            let floor = if upper && e.building.is_some() {
                y
            } else {
                self.fixture_floor([x, y, z])
            };
            return Some([x, floor + 0.05, z]);
        }
        None
    }

    /// A saved character joins at `feet` (where it stood, or the map's start).
    pub fn join_saved(
        &mut self,
        save: &CharacterSave,
        feet: [f32; 3],
        yaw_deg: f32,
    ) -> Result<PlayerId, String> {
        let who = self.free_id();
        self.join_saved_as(who, save, feet, yaw_deg)
    }

    /// A saved character joins as `who` (a co-op guest: its seat).
    pub fn join_saved_as(
        &mut self,
        who: PlayerId,
        save: &CharacterSave,
        feet: [f32; 3],
        yaw_deg: f32,
    ) -> Result<PlayerId, String> {
        if self.players.contains_key(&who) {
            return Err(format!("player {} is already in the world", who.0));
        }
        let mut kit = Kit::new(save.class.clone(), save.people.clone(), save.level);
        kit.xp = save.xp as f32;
        kit.debt = save.debt;
        kit.discovered = save.discovered.clone();
        kit.mount = save.mount.clone();
        kit.boss_rewards = super::items::BossRewards::from_save(save);
        kit.quests = save.quests.clone();
        kit.standing = super::factions::Standings::from_save(save);
        kit.gm = save.gm;
        // Picks a rule change made misfits come off (their points go back,
        // their runes to the bags); an old learned book becomes runes.
        let (picks, runes) = super::host_augments::joined_picks(self.rules, save);
        kit.restore_mastery(self.rules, save);
        kit.augments = picks;
        kit.owed_runes = runes;
        kit.bars = save.bars.clone();
        // Before the first sheet: what is not learned yet goes on no bar.
        kit.untrained = save.untrained.clone();
        if !save.utility_lessons {
            // Before 0.413 every utility came free with its level.
            let class = self.rules.classes.get(&save.class);
            kit.untrained.extend(
                (class.into_iter().flat_map(|c| &c.utility_spells))
                    .filter(|a| a.level > 1 && a.level <= save.level)
                    .map(|a| a.id.clone()),
            );
        }
        let now = solvane_rules::save::now_s();
        let rest = save.home_stone_rest_at(now);
        if rest > 0.0 {
            kit.home_stone_ready_s = self.time_s() + rest;
        }
        if save.inventory.owner.class != save.class {
            return Err(format!(
                "{}'s things belong to a {}, not a {}",
                save.name, save.inventory.owner.class, save.class
            ));
        }
        let who = self.join_with(
            who,
            save.name.clone(),
            kit,
            save.inventory.clone(),
            feet,
            yaw_deg,
        )?;
        // A pre-opening bind may now be over a shaft. Retain the actual
        // saved position, including a climber partway down the ladder.
        let home = save.bind.as_ref().map_or(feet, |b| b.feet);
        let home = match (&save.bind, self.continent()) {
            (Some(b), Some(map)) if b.map != map => home,
            _ => self.town_landing(home).unwrap_or(home),
        };
        if let Some(p) = self.players.get_mut(&who) {
            p.look = Some(super::PlayerLook {
                people: save.people.clone(),
                look: save.look.clone(),
            });
            p.home = home;
            p.kit.gravestone = save.gravestone.clone();
            p.kit.gate_debts = save.gate_debts.clone();
            p.buyback = save.buyback.clone();
            p.buyback.truncate(super::trade::BUYBACK_KEPT);
        }
        if who == PlayerId(0) && !self.is_mirror() {
            self.fight.set_difficulty(save.difficulty);
        }
        // A stone left in another world is recalled; one here keeps the echo.
        self.recall_foreign_stone(who);
        self.refit(who);
        self.fight.restore_cooldowns(self.players[&who].unit, &save.cooldowns_until, now);
        // Validate after refit: a guest can only bring a summon they have
        // actually learned. A stale pet id must not strand the character.
        let p = &self.players[&who];
        // Bound work on guest-provided lists even if every entry is invalid.
        let spells = self.fight.unit(p.unit).sheet().abilities.iter().filter(|a| a.effects.summon.is_some()).count();
        for kind in save.earlier_pets.iter().take(spells).chain(&save.pet) {
            match self.fight.restore_pet(p.unit, kind) {
                Ok(id) => {
                    let place = self.pet_side(p, id);
                    self.fight.set_pos(id, place);
                }
                Err(e) => crate::glog!("solvane: cannot restore summon for {}: {e}", p.name),
            }
        }
        if let Some(stance) = save.pet_stance {
            self.fight.command_pet(p.unit, solvane_rules::fight::PetCommand::Stance(stance));
        }
        Ok(who)
    }

    /// Save progress everywhere. Only the player's own world sets their return and bind points.
    #[allow(clippy::too_many_arguments)]
    pub fn character_save(
        &self,
        who: PlayerId,
        save: &CharacterSave,
        world: &str,
        map: &str,
        played_s: f64,
        now: u64,
        game: &str,
    ) -> Option<CharacterSave> {
        let p = self.players.get(&who)?;
        let mut out = save.clone();
        if who == PlayerId(0) && !self.is_mirror() {
            out.difficulty = self.fight.difficulty();
        }
        out.inventory = p.inventory.to_save();
        out.mount = p.kit.mount.clone();
        out.level = p.kit.level;
        out.xp = p.kit.xp.round().max(0.0) as u64;
        out.debt = p.kit.debt;
        out.discovered = p.kit.discovered.clone();
        p.kit.boss_rewards.write_to(&mut out);
        out.quests = p.kit.quests.clone();
        p.kit.standing.write_to(&mut out);
        out.gm = p.kit.gm;
        out.mastery = p.kit.mastery().map(str::to_owned);
        out.augments = p.kit.augments.clone();
        out.learned_augments = Default::default();
        out.owed_runes = p.kit.owed_runes.clone();
        out.bars = p.kit.bars.clone();
        out.gravestone = p.kit.gravestone.clone();
        out.gate_debts = p.kit.gate_debts.clone();
        out.untrained = p.kit.untrained.clone();
        out.utility_lessons = true;
        out.buyback = p.buyback.clone();
        out.cooldowns_until = self.fight.saved_cooldowns(p.unit, now);
        out.home_stone_rest_s = (p.kit.home_stone_ready_s - self.time_s()).max(0.0);
        out.earlier_pets = self.fight.major_pets(p.unit)
            .filter_map(|id| self.fight.unit(id).pet_kind().map(str::to_owned))
            .collect();
        out.pet = out.earlier_pets.pop();
        out.pet_stance = out.pet.as_ref().map(|_| self.fight.pet_stance(p.unit));
        // A guest's mirror contains the host's coordinates, even if both maps
        // have the same name. Keep the cloned home locations through every save.
        if !self.is_mirror() {
            let here = |feet| Whereabouts {
                world: world.into(),
                map: map.into(),
                feet,
                yaw_deg: p.yaw_deg,
            };
            out.bind = Some(here(p.home));
            // A dead player is saved where they get up.
            out.place = Some(here(if p.dead_since.is_some() {
                p.home
            } else {
                self.hoist_landing(who).unwrap_or(p.feet)
            }));
        }
        out.played_s = played_s;
        out.saved_at = now;
        out.game = game.into();
        Some(out)
    }

    /// The host's world as a save: the clock and the dead mobs with the time
    /// left until they are back (a corpse still lying counts its full wait).
    pub fn world_save(&self, mut base: WorldSave, clock_s: f64, now: u64, game: &str) -> WorldSave {
        let t = self.time_s();
        let respawn = &self.rules.ai.respawn;
        let mut seen = std::collections::BTreeSet::new();
        let mut dead: Vec<DeadMob> = self
            .mobs
            .values()
            .filter(|m| {
                m.wild.is_none() && !self.dozing.contains(&m.unit) && !self.held.contains(&m.unit)
            })
            .filter_map(|m| {
                let died = m.dead_since?;
                let camp = self.camps.get(m.camp)?;
                let (slot, left) = if let Some(p_slot) = self.lazy_named_placeholder(m.camp, m.variant) {
                    let wait = self.slot_respawn_wait(m.camp, p_slot);
                    let left = if m.gone() { m.respawn_at - t } else { died + wait - t };
                    (p_slot, left)
                } else {
                    let next = &self.mobs[&self.respawn_slot(m.unit)];
                    let left = if m.gone() {
                        m.respawn_at - t
                    } else {
                        let wait = next.respawn_wait(respawn, Some(camp));
                        died + wait - t
                    };
                    (next.variant, left)
                };
                if !seen.insert((camp.id.clone(), slot)) {
                    return None;
                }
                Some(DeadMob {
                    camp: camp.id.clone(),
                    slot,
                    respawn_in_s: left.max(1.0),
                })
            })
            .collect();
        for ((camp_id, slot), &respawn_at) in self.dead_timers.iter().chain(&self.cold_dead) {
            if respawn_at <= t || !seen.insert((camp_id.clone(), *slot)) {
                continue;
            }
            dead.push(DeadMob {
                camp: camp_id.clone(),
                slot: *slot,
                respawn_in_s: (respawn_at - t).max(1.0),
            });
        }
        base.dead = dead;
        base.sold_off = self.sold_off();
        base.events = self.events().clone();
        base.opened_fixtures = self.fixtures_to_keep();
        base.doors.clone_from(self.door_stands());
        base.sides = self.sides_to_keep();
        base.sluice = self.sluice();
        base.crews = self.saved_crews();
        base.pyre_ticks = self.saved_pyres();
        base.clock_s = clock_s;
        base.saved_at = now;
        base.game = game.into();
        base
    }

    /// Puts a saved world back: the mobs that were dead stay dead (gone, no
    /// corpse) until their time is up. Returns how many were laid down.
    pub fn restore_world(&mut self, w: &WorldSave) -> usize {
        // Vendors' tables of the saved day keep what was bought off them.
        self.set_clock(w.clock_s);
        self.restore_sold_off(&w.sold_off);
        self.restore_sluice(w.sluice);
        self.restore_crews(&w.crews);
        self.restore_pyres(&w.pyre_ticks);
        self.sync_door_stands(&w.doors);
        self.restore_sides(&w.sides);
        self.holders_anew();
        self.restore_fixtures(&w.opened_fixtures);
        let caches: Vec<String> = w.opened_fixtures.iter().filter_map(|m| m.strip_suffix("#1")).map(str::to_owned).collect();
        self.settle_half_taken(&caches);
        self.pocket_fallen_keys();
        self.restore_events(&w.events);
        let t = self.time_s();
        let mut n = 0;
        for d in &w.dead {
            let Some(&c) = self.camp_ids.get(&d.camp) else {
                // Both generated and fixed camps can be cold at restore time.
                if (self.cold_ids.contains(&d.camp) || d.camp.starts_with("watch_") || d.camp.starts_with(super::trails::CAMP_PREFIX)
                    || d.camp.starts_with(super::great::CAMP_PREFIX)
                    || d.camp.starts_with(solvane_areas::overland_cells::OVERLAND_CAMP_PREFIX))
                    && d.respawn_in_s > 0.0
                {
                    self.cold_dead
                        .insert((d.camp.clone(), d.slot), t + d.respawn_in_s);
                    n += 1;
                }
                continue;
            };
            if self.is_lazy_camp(c) {
                if self.restore_lazy_dead(c, d.slot, t, d.respawn_in_s) {
                    n += 1;
                }
                continue;
            }
            let Some(u) = self.camp_mobs.get(&c).and_then(|units| {
                units
                    .iter()
                    .copied()
                    .find(|u| self.mobs.get(u).is_some_and(|m| m.variant == d.slot))
            }) else {
                continue;
            };
            let u = self.settle_pair(u);
            // Dead, not put away: its time runs (and it dozes when it is up
            // while its camp sleeps).
            self.dozing.remove(&u);
            self.fight.lay_dead(u);
            if let Some(m) = self.mobs.get_mut(&u) {
                m.dead_since = Some(t);
                m.respawn_at = t + d.respawn_in_s;
            }
            self.mobs.set_gone(u, true);
            n += 1;
        }
        n
    }

    fn restore_lazy_dead(&mut self, c: usize, saved_slot: usize, t: f32, left: f32) -> bool {
        if saved_slot >= self.camps[c].mobs.len() {
            return false;
        }
        let camp_id = self.camps[c].id.clone();
        let slot = self.lazy_named_placeholder(c, saved_slot).unwrap_or(saved_slot);
        let named_twin = self.lazy_placeholder_named(c, slot);
        if let Some(spec) = self.camp_specs.get_mut(&c) {
            if let Some(pair) = spec
                .named_pairs
                .iter_mut()
                .find(|p| p.placeholder_slot == slot)
            {
                pair.active_is_named = false;
            }
        }
        let live_twin = named_twin.and_then(|ns| {
            self.camp_mobs.get(&c).and_then(|units| {
                units
                    .iter()
                    .copied()
                    .find(|u| self.mobs.get(u).is_some_and(|m| m.variant == ns))
            })
        });
        if let Some(twin_u) = live_twin {
            self.dematerialize_unit(c, twin_u, false);
            self.dead_timers.insert((camp_id, slot), t + left);
            return true;
        }
        let live_slot = self.camp_mobs.get(&c).and_then(|units| {
            units
                .iter()
                .copied()
                .find(|u| self.mobs.get(u).is_some_and(|m| m.variant == slot))
        });
        if let Some(u) = live_slot {
            self.dozing.remove(&u);
            self.fight.lay_dead(u);
            if let Some(m) = self.mobs.get_mut(&u) {
                m.dead_since = Some(t);
                m.respawn_at = t + left;
            }
            self.mobs.set_gone(u, true);
        } else {
            self.dead_timers.insert((camp_id, slot), t + left);
        }
        true
    }

    pub fn choose_difficulty(&mut self, mode: solvane_rules::data::Challenge) -> bool {
        if self.is_mirror() || !self.calm() {
            return false;
        }
        self.fight.set_difficulty(mode);
        true
    }

    /// Nobody is fighting. Manual saves and roster changes require calm.
    /// Automatic checkpoints and Save and Quit must work even during combat.
    pub fn calm(&self) -> bool {
        !self.fight.engaged()
    }

    /// No player and no player's pet is fighting. A fight elsewhere in the
    /// world (a guard and a wolf, two feuding camps) does not count: this is
    /// what recruiting and parting with companions ask for.
    pub fn party_calm(&self) -> bool {
        self.players.values().all(|p| {
            let engaged = |u| self.fight.unit(u).engaged();
            !engaged(p.unit) && !self.fight.pets_of(p.unit).any(engaged)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::OpenGround;
    use crate::encounters::{Camp, CampMob};
    use crate::host::{Host, Publisher, XpFrom};
    use solvane_rules::inventory::{ItemOp, Thing};
    use solvane_rules::save::{Body, CharacterSave, Look, NewCharacter, Whereabouts, WorldSave};
    
    
    

    use solvane_rules::test_rules as rules;

    fn camp() -> Camp {
        Camp {
            id: "redjaw_lookout".into(),
            name: "Redjaw lookout".into(),
            at: [40.0, 0.0],
            site: None,
            y: None,
            patrol: None,
            sleeps: false,
            front: None,
            side: None,
            crew: None,
            haul: None,
            nest: None,
            captive: None,
            prey: Vec::new(),
            warns: None,
            active: Vec::new(),
            named: Vec::new(),
            watch: None,
            beat: None,
            lantern: false,
            starter: false,
            window: None,
            crosses: false,
            flies: vec![],
            poses_as: None,
            perches: Vec::new(),
            roam: Vec::new(),
            mobs: vec![CampMob {
                creature: "redjaw_scout".into(),
                level: 9,
                at: [0.0, 0.0],
                yaw_deg: 0.0,
                role: "folk".into(),
                perch_y: None,
                hangs: None,
                statue: None, lies: None,
                from: None,
            }],
        }
    }

    fn grakka() -> CharacterSave {
        let n = NewCharacter {
            name: "Grakka".into(),
            people: "orc".into(),
            class: "shaman".into(),
            deity: Some("korrath".into()),
            look: Look {
                body: Body::F,
                height_m: 1.9,
                face_seed: 1,
                persona: Default::default(),
                face: Default::default(),
                skin_tone: 0.0,
                hair: String::new(),
                beard: String::new(),
                hair_colour: Some(engine::srgb::Srgb([0x14, 0x12, 0x12])),
                eye_colour: Some(engine::srgb::Srgb([0xe0, 0xb0, 0x20])),
                skin_colour: None,
                brows: String::new(),
                complexion: String::new(),
            },
            world: "Veridia".into(),
            seed: 5,
        };
        rules().new_character(&n, "test", 1).unwrap()
    }

    #[test]
    fn underways_old_bind_moves_to_the_lip_without_moving_a_saved_climber() {
        let map = "Veridia";
        let dir = crate::game_root().join("../data/dungeons");
        let w = solvane_areas::dungeon::Warren::load(&dir, "underways").unwrap();
        for e in w.town_entries() {
            let mut h = Host::new(rules(), OpenGround, "Cinderwick", vec![])
                .with_continent(Some(map.into()));
            h.install_town_entries(w.town_entries()).unwrap();
            let [x, y, z] = e.at;
            let rung = [x, y - 4., z];
            let mut c = grakka();
            c.bind = Some(Whereabouts {
                map: map.into(),
                world: map.into(),
                feet: e.at,
                yaw_deg: 0.,
            });
            let me = h.join_saved(&c, rung, 0.).unwrap();
            let saved = h.character_save(me, &c, map, map, 0., 1, "test").unwrap();
            assert_eq!(saved.place.unwrap().feet, rung);
            let mut safe = crate::dungeon::ladder::exit(e);
            safe[1] += 0.05;
            assert_eq!(saved.bind.unwrap().feet, safe);
            // Keep binds outside the cut, including on another floor or map.
            for (area, at) in [(map, safe), (map, [x, y + 3., z]), ("Elsewhere", e.at)] {
                c.bind.as_mut().unwrap().map = area.into();
                c.bind.as_mut().unwrap().feet = at;
                let guest = h.join_saved(&c, safe, 0.).unwrap();
                assert_eq!(h.player(guest).unwrap().home, at);
            }
        }
    }

    #[test]
    #[ignore = "reload an orc from a moving cage onto the last dry station"]
    fn hoist_save_from_mid_descent() {
        let data = crate::game_root().join("../data");
        let id = "sunken_forge_of_bel_khaz";
        let w = solvane_areas::dungeon::Warren::load(&data.join("dungeons"), id).unwrap();
        let look = crate::dungeon::DungeonLooks::load(&data.join("looks/dungeons"), id).unwrap();
        let site = crate::dungeon::hoist::Shaft::new(&w, &look).unwrap();
        let mut host = Host::new(rules(), OpenGround, "Forge", vec![]);
        site.register(&mut host);
        let c = grakka();
        let who = host.join_saved(&c, [9766., 113., -145.], 0.).unwrap();
        host.tick();
        host.tick();
        host.put_player(who, [9772., 106., -145.], 0.);
        let saved = host
            .character_save(who, &c, "Veridia", "forge", 0., 2, "test")
            .unwrap();
        let feet = saved.place.as_ref().unwrap().feet;
        assert_eq!(feet, [9729., 113., -140.]);
        assert!(w.open([feet[0], feet[1] + 1., feet[2]]) > 0.8);
        let mut cold = Host::new(rules(), OpenGround, "Forge", vec![]);
        let back = cold.join_saved(&saved, feet, 0.).unwrap();
        assert_eq!(cold.player(back).unwrap().feet, feet);
    }

    fn magician(level: u32) -> CharacterSave {
        let mut n = grakka();
        n.class = "magician".into();
        n.inventory.owner.class = "magician".into();
        n.level = level;
        n.inventory.owner.level = level;
        n
    }

    #[test]
    fn weight_discipline_is_active_without_a_cast_or_a_slot() {
        let r = rules();
        let mut hero = grakka();
        hero.class = "monk".into();
        hero.inventory.owner.class = hero.class.clone();
        let mut host = Host::new(r, OpenGround, "Downs", vec![]);
        let who = host.join_saved(&hero, [0.; 3], 0.).unwrap();
        let p = host.player(who).unwrap();
        let unit = host.fight().unit(p.unit);
        let id = "weight_discipline";
        assert!(unit.statuses(host.fight().time()).any(|(s, ..)| s.id == id));
        assert!(!unit.sheet().abilities.iter().any(|a| a.id == id));
        assert!(p.kit.bars.find(id).is_none());
    }

    #[test]
    fn old_saves_wait_for_the_field_lesson_until_the_quest_is_done() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let data = solvane_base::repo::data().join("world/veridia/quests.json");
        h.set_quests(solvane_rules::quests::QuestBook::load(data, rules()).unwrap().into());
        let mut hero = magician(12);
        let (ability, q) = h.quests().unwrap().field_lessons("magician").next().unwrap();
        let (ability, quest) = (ability.to_owned(), q.id.clone());
        hero.untrained.clear();
        let me = h.join_saved(&hero, [0.; 3], 0.).unwrap();
        let first = h.player(me).unwrap();
        assert!(first.kit.untrained.contains(&ability));
        assert!(h.fight().unit(first.unit).ability(&ability).is_none());
        hero.quests.done.insert(quest);
        let guest = h.join_saved(&hero, [1., 0., 0.], 0.).unwrap();
        assert!(h.fight().unit(h.player(guest).unwrap().unit).ability(&ability).is_some());
    }

    #[test]
    fn utilities_wait_at_the_hall_master_and_old_free_ones_go_back() {
        let r = rules();
        let on_sheet = |h: &Host, who| {
            let unit = h.player(who).unwrap().unit;
            h.fight()
                .unit(unit)
                .sheet()
                .abilities
                .iter()
                .any(|a| a.id == "phantom_lantern")
        };
        // Levelling to 3 queues Phantom Lantern for the trainer, never on the sheet.
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let who = h.join_saved(&magician(2), [0.0; 3], 0.0).unwrap();
        h.grant_xp(who, r.xp_to_next(2), XpFrom::Quest { id: "test".into() });
        assert_eq!(h.player(who).unwrap().kit.level, 3);
        assert!(h
            .player(who)
            .unwrap()
            .kit
            .untrained
            .contains("phantom_lantern"));
        assert!(!on_sheet(&h, who), "a utility is not given with the level");
        // A save from before 0.413 had it free: it goes back to the trainer once.
        let mut old = magician(5);
        old.utility_lessons = false;
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let who = h.join_saved(&old, [0.0; 3], 0.0).unwrap();
        assert!(!on_sheet(&h, who));
        let bars = &h.player(who).unwrap().kit.bars;
        assert!(bars.find("phantom_lantern").is_none(), "nor on a bar before it is learned");
        let mut again = magician(5);
        again.untrained.clear();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let who = h.join_saved(&again, [0.0; 3], 0.0).unwrap();
        assert!(on_sheet(&h, who), "a learned utility stays learned");
    }

    #[test]
    fn a_trick_an_old_character_knows_is_listed_goes_on_a_bar_and_stays_there() {
        use crate::intent::Intent;
        // Saved before Hedge Mouse existed: known at its level, never placed.
        let mut old = magician(10);
        old.class = "druid".into();
        old.inventory.owner.class = old.class.clone();
        old.untrained.clear();
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join_saved(&old, [0.; 3], 0.).unwrap();
        let listed = |h: &Host, who| {
            let p = h.player(who).unwrap();
            let sheet = h.fight().unit(p.unit).sheet();
            crate::bar_ui::off_the_bars(&sheet.abilities, &p.kit.bars)
                .iter()
                .any(|l| l.starts_with("Not on a bar:") && l.contains("Hedge Mouse"))
        };
        let mut bars = h.player(me).unwrap().kit.bars.clone();
        let (bar, slot) = bars.find("hedge_mouse").expect("fills a free slot like any power");
        assert!(!listed(&h, me));
        bars.clear(bar, slot);
        h.apply_intent(me, Intent::SetBars(Box::new(bars.clone())));
        h.settle_bars(me);
        assert!(listed(&h, me), "a power deliberately removed stays off the bars");
        bars.place("hedge_mouse", 1, 7);
        h.apply_intent(me, Intent::SetBars(Box::new(bars)));
        assert_eq!(h.player(me).unwrap().kit.bars.find("hedge_mouse"), Some((1, 7)));
        assert!(!listed(&h, me));
        let save = h.character_save(me, &old, "Veridia", "veridia", 0., 1, "test").unwrap();
        let mut again = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = again.join_saved(&save, [0.; 3], 0.).unwrap();
        assert_eq!(again.player(me).unwrap().kit.bars.find("hedge_mouse"), Some((1, 7)));
    }

    #[test]
    fn what_a_wizard_is_owed_is_still_owed_after_a_reload() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let old = magician(10);
        let me = h.join_saved(&old, [0.; 3], 0.).unwrap();
        h.player_mut_for_test(me).kit.gate_debts.insert("ell_quayside".into(), 100);
        let save = h.character_save(me, &old, "Veridia", "veridia", 0., 1, "test").unwrap();
        let save: CharacterSave = serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap();
        let mut again = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = again.join_saved(&save, [0.; 3], 0.).unwrap();
        assert_eq!(again.player(me).unwrap().kit.gate_debts, h.player(me).unwrap().kit.gate_debts);
    }

    #[test]
    fn mastery_changes_reach_the_guest_and_survive_a_character_save() {
        use crate::intent::Intent;
        let r = rules();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let mut base = magician(50);
        assert!(!base.to_json().contains("\"mastery\""), "old save needs no path");
        base.mastery = Some("frost_binder".into());
        let who = h.join_saved(&base, [0.; 3], 0.).unwrap();
        assert_eq!(h.player(who).unwrap().kit.mastery(), None, "foreign path ignored");
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.);
        let mut guest = Host::from_snapshot(r, OpenGround, "Downs", vec![], None, &snap, who).unwrap();
        let request = serde_json::to_vec(&Intent::Mastery("stone_binder".into())).unwrap();
        h.apply_intent(who, serde_json::from_slice(&request).unwrap());
        let delta = publisher.tick(&h, &[], 0.);
        guest.apply_tick(&delta, who).unwrap();
        let check = |host: &Host| {
            let p = host.player(who).unwrap();
            assert_eq!(p.kit.mastery(), Some("stone_binder"));
            let unit = host.fight().unit(p.unit);
            assert!(unit.statuses(host.time_s()).any(|(s, ..)| s.id == "binder_bond"));
            assert!(unit.sheet().augments.contains_key("mend_elemental"));
        };
        check(&h);
        check(&guest);
        let snap = publisher.snapshot(&h, 0.);
        check(&Host::from_snapshot(r, OpenGround, "Downs", vec![], None, &snap, who).unwrap());
        let save = guest.character_save(who, &base, "Veridia", "veridia", 3., 7, "test").unwrap();
        let saved = CharacterSave::from_json(&save.to_json(), "test").unwrap();
        let mut back = Host::new(r, OpenGround, "Downs", vec![]);
        back.join_saved(&saved, [0.; 3], 0.).unwrap();
        check(&back);
    }

    #[test]
    fn riding_persists_ownership_and_replicates_without_inventory_churn() {
        use crate::intent::Intent;
        let r = rules();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let mut base = magician(r.world.mounts.from_level);
        base.mount = Some(crate::host::riding::COB.into());
        let observer = h.join("Observer", [0.0; 3], 90.0);
        let who = h.join_saved(&base, [0.0; 3], 0.0).unwrap();
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.0);
        let mut guest = Host::from_snapshot(r, OpenGround, "Downs", vec![], None, &snap, who).unwrap();
        h.apply_intent(who, Intent::Ride);
        let delta = publisher.tick(&h, &[], 0.0);
        assert_eq!(delta.rides.len(), 1);
        assert!(delta.players.is_empty());
        guest.apply_tick(&delta, who).unwrap();
        assert!(guest.player(who).unwrap().ride.mounted);
        assert!(!guest.player(observer).unwrap().ride.mounted);
        for _ in 0..crate::host::riding::MOUNT_TICKS {
            h.tick();
            let delta = publisher.tick(&h, &[], 0.);
            assert!(delta.players.is_empty());
            guest.apply_tick(&delta, who).unwrap();
            assert_eq!(guest.player(who).unwrap().ride, h.player(who).unwrap().ride);
        }
        assert!(!guest.player(who).unwrap().ride.changing());
        h.player_mut_for_test(who).speed_mps = h.speeds().run_mps;
        h.tick();
        let delta = publisher.tick(&h, &[], 0.);
        guest.apply_tick(&delta, who).unwrap();
        assert!(delta.rides.is_empty(), "a steady gallop needs no ride updates");
        assert_eq!(guest.player(who).unwrap().ride, h.player(who).unwrap().ride);
        let saved = h
            .character_save(who, &base, "Veridia", "veridia", 3.0, 7, "test")
            .unwrap();
        let saved = serde_json::from_slice(&serde_json::to_vec(&saved).unwrap()).unwrap();
        let mut fresh = Host::new(r, OpenGround, "Downs", vec![]);
        let who = fresh.join_saved(&saved, [0.; 3], 0.).unwrap();
        assert!(!fresh.player(who).unwrap().ride.mounted);
        fresh.apply_intent(who, Intent::Ride);
        assert!(fresh.player(who).unwrap().ride.mounted);
    }

    #[test]
    fn reserve_expiry_round_trips_with_the_guest_character() {
        let r = rules();
        let base = magician(12);
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let who = h.join_saved(&base, [0.; 3], 0.).unwrap();
        let power = "elemental_font";
        h.apply_intent(who, crate::intent::Intent::UseAbility(power.into()));
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.);
        let guest = Host::from_snapshot(r, OpenGround, "Downs", vec![], None, &snap, who).unwrap();
        let now = solvane_rules::save::now_s();
        let saved = guest.character_save(who, &base, "Veridia", "veridia", 0., now, "test").unwrap();
        assert_eq!(saved.cooldowns_until[power], now + 600);
        let saved = CharacterSave::from_json(&saved.to_json(), "test").unwrap();
        let mut back = Host::new(r, OpenGround, "Downs", vec![]);
        let id = back.join_saved(&saved, [0.; 3], 0.).unwrap();
        let me = back.player(id).unwrap().unit;
        assert!(back.fight.unit(me).cooldown_left(power, back.fight.time()) > 590.);
    }

    #[test]
    fn guest_controls_and_saves_the_living_group_in_cast_order() {
        use crate::intent::Intent;
        use solvane_rules::fight::{PetCommand, PetStance};

        let r = rules();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let mut base = magician(12);
        base.pet = Some("fire_elemental".into());
        // A guest cannot restore duplicates, a spell of another class or a temporary minion.
        base.earlier_pets = ["earth_elemental", "earth_elemental", "bone_servant", "minion:pebble_parade"]
            .map(str::to_owned).into();
        let other = h.join_saved(&base, [8., 0., 0.], 0.).unwrap();
        let who = h.join_saved(&base, [0.; 3], 0.).unwrap();
        let owner = h.player(who).unwrap().unit;
        let all = |host: &Host| host.fight.pets_of(owner).collect::<Vec<_>>();
        let [earth, fire] = all(&h)[..] else { panic!("unexpected summons") };
        assert_eq!(h.fight.unit(earth).pet_kind(), Some("earth_elemental"));
        assert_eq!(h.fight.unit(fire).pet_kind(), Some("fire_elemental"));
        h.apply_intent(who, Intent::Pet(PetCommand::Stance(PetStance::Passive)));
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.);
        let mut guest = Host::from_snapshot(r, OpenGround, "Downs", vec![], None, &snap, who).unwrap();
        assert_eq!(all(&guest), [earth, fire]);

        h.apply_intent(who, Intent::UseAbility("pebble_parade".into()));
        h.fight.set_time(2.);
        h.tick();
        let [_, _, first, second] = all(&h)[..] else { panic!("two minions should join both elementals") };
        assert!(h.fight.unit(first).minion());
        h.put_player(who, [80., 0., 5.], 90.);
        h.tick();
        let wire = serde_json::to_vec(&publisher.tick(&h, &[], 0.)).unwrap();
        guest.apply_tick(&serde_json::from_slice(&wire).unwrap(), who).unwrap();
        assert_eq!(all(&guest), all(&h));
        for id in all(&h) {
            let at = h.fight.unit(id).pos();
            assert!(h.fight.distance(id, owner) < 4.);
            assert_eq!(guest.fight.unit(id).pos(), h.fight.mirror(id).pos);
            assert!(all(&h).iter().all(|&other| id == other || at != h.fight.unit(other).pos()));
        }

        let order = Intent::Pet(PetCommand::DismissOne(first));
        h.apply_intent(other, order.clone());
        assert_eq!(all(&h), [earth, fire, first, second]);
        let wire = serde_json::to_vec(&order).unwrap();
        for _ in 0..2 {
            h.apply_intent(who, serde_json::from_slice(&wire).unwrap());
        }
        guest.apply_tick(&publisher.tick(&h, &[], 0.), who).unwrap();
        assert_eq!(all(&guest), [earth, fire, second]);
        let saved = guest.character_save(who, &base, "Veridia", "veridia", 0., 1, "test").unwrap();
        let saved = CharacterSave::from_json(&saved.to_json(), "test").unwrap();
        assert_eq!(saved.earlier_pets, ["earth_elemental"]);
        assert_eq!(saved.pet.as_deref(), Some("fire_elemental"));
        // A minion still has its own dismissal when there is no major pet.
        for id in [earth, fire] {
            h.apply_intent(who, Intent::Pet(PetCommand::DismissOne(id)));
        }
        assert_eq!(all(&h), [second]);
        assert!(h.fight.status_remaining(owner, "pebble_parade").is_some());
        h.apply_intent(who, Intent::Pet(PetCommand::DismissOne(second)));
        guest.apply_tick(&publisher.tick(&h, &[], 0.), who).unwrap();
        assert!(all(&guest).is_empty());
        assert!(guest.fight.status_remaining(owner, "pebble_parade").is_none());
        let empty = guest.character_save(who, &saved, "Veridia", "veridia", 0., 2, "test").unwrap();
        assert!(empty.earlier_pets.is_empty() && empty.pet.is_none() && empty.pet_stance.is_none());

        let mut back = Host::new(r, OpenGround, "Downs", vec![]);
        let me = back.join_saved(&saved, [0.; 3], 0.).unwrap();
        let id = back.player(me).unwrap().unit;
        assert_eq!(back.fight.pets_of(id).count(), 2);
        assert_eq!(back.fight.pet_stance(id), PetStance::Passive);
        assert_eq!(back.fight.unit(back.fight.pet_of(id).unwrap()).pet_kind(), Some("fire_elemental"));
    }

    #[test]
    fn pet_save_restores_only_the_current_living_summon() {
        use crate::intent::Intent;
        use solvane_rules::fight::Cause;

        let r = rules();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let mut base = grakka();
        base.level = 16;
        base.inventory.owner.level = 16;
        h.join("Observer", [0.0; 3], 90.0);
        let who = h.join_saved(&base, [0.0; 3], 0.0).unwrap();
        let owner = h.player(who).unwrap().unit;
        let cast = Intent::UseAbility("call_spirit_wolf".into());
        h.apply_intent(who, cast.clone());
        h.fight.set_time(4.0);
        h.tick();
        let first = h.fight.pet_of(owner).unwrap();
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.0);
        let mut guest =
            Host::from_snapshot(r, OpenGround, "Downs", vec![], None, &snap, who).unwrap();
        // The old pet remains on both peers until the new summon finishes.
        use crate::host::{Event, Refused};
        h.fight.refill(owner);
        h.apply_intent(who, cast.clone());
        let start = h.fight.time();
        let (_, _, _, duration) = h.fight.unit(owner).cast_bar(start).unwrap();
        h.fight.set_time(start + duration * 0.5);
        h.tick();
        h.apply_intent(who, cast.clone());
        assert!(h.take_events().iter().any(|e| matches!(
            e.event, Event::Refused { who: id, why: Refused::Casting } if id == who
        )));
        assert_eq!(h.fight.pet_of(owner), Some(first));
        guest
            .apply_tick(&publisher.tick(&h, &[], 0.0), who)
            .unwrap();
        assert_eq!(guest.fight.pet_of(owner), Some(first));
        h.fight.set_time(start + duration);
        h.tick();
        let second = h.fight.pet_of(owner).unwrap();
        assert_ne!(first, second);
        use solvane_rules::fight::{PetCommand, PetStance};
        h.apply_intent(
            who,
            crate::intent::Intent::Pet(PetCommand::Stance(PetStance::Passive)),
        );
        h.apply_intent(who, crate::intent::Intent::Pet(PetCommand::Stay));
        h.fight.harm(second, 5.0, Cause::Swing);
        guest
            .apply_tick(&publisher.tick(&h, &[], 0.0), who)
            .unwrap();
        assert_eq!(guest.fight.pet_of(owner), Some(second));
        assert!(!guest.fight.unit(first).alive());
        assert!(guest.fight.unit(second).hp() < guest.fight.max_hp(second));
        let save = |host: &Host, who, base: &CharacterSave| {
            host.character_save(who, base, "Veridia", "veridia", 0.0, 0, "test")
                .unwrap()
        };
        let saved = CharacterSave::from_json(&save(&guest, who, &base).to_json(), "test").unwrap();
        assert_eq!(saved.pet.as_deref(), Some("spirit_wolf"));
        assert_eq!(saved.pet_stance, Some(PetStance::Passive));
        assert!(guest.fight.pet_staying(owner));

        // Another summon can start as soon as the previous one releases.
        h.fight.refill(owner);
        h.apply_intent(who, cast);
        assert!(h.fight.unit(owner).casting());
        assert_eq!(h.fight.pet_of(owner), Some(second));

        let mut back = Host::new(r, OpenGround, "Downs", vec![]);
        let who = back.join_saved(&saved, [80.0, 3.0, 5.0], 90.0).unwrap();
        let p = back.player(who).unwrap();
        let wolf = back.fight.pet_of(p.unit).unwrap();
        assert_eq!(back.fight.unit(wolf).pos(), back.pet_side(p, wolf));
        assert_eq!(back.fight.pet_stance(p.unit), PetStance::Passive);
        assert!(!back.fight.pet_staying(p.unit));
        assert_eq!(back.fight.unit(wolf).hp(), back.fight.max_hp(wolf));
        back.fight.harm(wolf, back.fight.max_hp(wolf), Cause::Swing);
        assert_eq!(save(&back, who, &saved).pet, None);
        assert_eq!(save(&back, who, &saved).pet_stance, None);
    }

    #[test]
    fn guest_keeps_home_and_progress_across_autosave_and_exit() {
        let r = rules();
        let mut original = grakka();
        let home = |feet, yaw_deg| Whereabouts {
            world: "Veridia".into(),
            map: "veridia".into(),
            feet,
            yaw_deg,
        };
        original.place = Some(home([101., 4., -103.], 52.));
        original.bind = Some(home([8., 7., 6.], -31.));

        // The two worlds can have identical map names.
        let mut host = Host::new(r, OpenGround, "Downs", vec![]);
        host.join("Ava", [500., 2., 300.], 45.);
        let guest = host.join_saved(&original, [502., 2., 300.], 180.).unwrap();
        host.player_mut_for_test(guest).home = [800., 3., 600.];
        let mut publisher = Publisher::new();
        let snapshot = publisher.snapshot(&host, 0.);
        let mut mirror =
            Host::from_snapshot(r, OpenGround, "Downs", vec![], None, &snapshot, guest).unwrap();
        let save = |h: &Host, base: &CharacterSave, now| {
            h.character_save(guest, base, "Veridia", "veridia", now as f64, now, "test")
                .unwrap()
        };
        let auto = save(&mirror, &original, 30);
        assert_eq!(auto.place, original.place);
        assert_eq!(auto.bind, original.bind);

        host.grant_xp(guest, 9., XpFrom::Quest { id: "test".into() });
        host.player_mut_for_test(guest)
            .inventory
            .apply(
                r,
                ItemOp::Take {
                    thing: Thing::Goods(r.trophy("gnoll", 2)),
                    count: 1,
                },
            )
            .unwrap();
        mirror
            .apply_tick(&publisher.tick(&host, &[], 0.), guest)
            .unwrap();
        let back = save(&mirror, &auto, 41);
        let back = CharacterSave::from_json(&back.to_json(), "test").unwrap();
        assert_eq!(back.place, original.place);
        assert_eq!(back.bind, original.bind);
        assert_eq!((back.xp, back.saved_at), (original.xp + 9, 41));
        assert_ne!(back.inventory, original.inventory);
        assert_eq!(back.inventory, host.player(guest).unwrap().inventory);

        // A character whose first session was a visit still needs its town start.
        let first = save(&mirror, &grakka(), 42);
        assert!(first.place.is_none() && first.bind.is_none());
    }

    #[test]
    fn difficulty_follows_host_across_camps_mirrors_and_character_saves() {
        use solvane_rules::data::Challenge;
        let mut c = grakka();
        c.difficulty = Challenge::Legend;
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let spawn = |h: &mut Host| {
            h.spawn_mob("redjaw_scout", 3, [8., 0., 0.], 0., 0, 0)
                .unwrap()
        };
        let before = spawn(&mut h);
        let normal_hp = h.fight.max_hp(before);
        let me = h.join_saved(&c, [0.; 3], 0.).unwrap();
        let after = spawn(&mut h);
        assert!(h.fight.max_hp(before) > normal_hp);
        assert_eq!(h.fight.max_hp(before), h.fight.max_hp(after));
        let mut visitor = grakka();
        visitor.name = "Lina".into();
        let other = h.join_saved(&visitor, [1.; 3], 0.).unwrap();
        h.set_xp_rate(solvane_rules::XpRate::Fast.times());
        let mut net = Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut mirror =
            Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, other).unwrap();
        assert_eq!(mirror.xp_rate(), 1.5);
        assert_eq!(mirror.fight.difficulty(), Challenge::Legend);
        assert!(!mirror.choose_difficulty(Challenge::Normal));
        assert!(h.choose_difficulty(Challenge::Veteran));
        mirror.apply_tick(&net.tick(&h, &[], 0.), other).unwrap();
        assert_eq!(mirror.fight.difficulty(), Challenge::Veteran);
        assert_eq!(
            h.character_save(me, &c, "world", "map", 2., 1, "test")
                .unwrap()
                .difficulty,
            Challenge::Veteran
        );
        assert_eq!(
            mirror
                .character_save(other, &visitor, "world", "map", 2., 1, "test")
                .unwrap()
                .difficulty,
            Challenge::Normal
        );
    }

    #[test]
    fn a_save_with_the_heirloom_chest_open_equals_the_save_read_back() {
        // The front demo found a new character never matched its own file:
        // the chest (the machine's, never saved) rode along in memory.
        let r = rules();
        let c = grakka();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let me = h.join_saved(&c, [3.0, 0.0, 4.0], 90.0).unwrap();
        h.set_heirloom(me, vec![]);
        let saved = h
            .character_save(me, &c, "Veridia", "suncoast_patch", 1.0, 2, "test")
            .unwrap();
        let back: CharacterSave =
            serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
        assert_eq!(back, saved);
    }

    #[test]
    fn a_saved_character_joins_with_its_things_and_saves_back() {
        let r = rules();
        let mut c = grakka();
        c.look.persona.disposition = solvane_rules::save::Disposition::Warm;
        c.look.persona.expressiveness = 84;
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let me = h.join_saved(&c, [3.0, 0.0, 4.0], 90.0).unwrap();
        assert_eq!(h.player(me).unwrap().inventory, c.inventory);
        assert_eq!(h.player(me).unwrap().kit.race, "orc");
        let back = h
            .character_save(me, &c, "Veridia", "suncoast_patch", 12.5, 2, "test")
            .unwrap();
        let place = back.place.clone().unwrap();
        assert_eq!(place.feet, [3.0, 0.0, 4.0]);
        assert_eq!(place.map, "suncoast_patch");
        assert_eq!(back.played_s, 12.5);
        assert_eq!(back.inventory, c.inventory);
        assert_eq!(back.look.persona, c.look.persona);
        let shown = h.player(me).unwrap().look.as_ref().unwrap();
        assert_eq!(shown.look.persona, c.look.persona);

        // Level, XP and debt go into the save and come back with it.
        let need = r.xp_to_next(c.level);
        h.grant_xp(
            me,
            need + 7.0,
            crate::host::XpFrom::Quest { id: "test".into() },
        );
        // A Lv 2 death leaves no debt (debt starts at Lv 5), so owe some by hand.
        h.player_mut_for_test(me).kit.debt = 40.0;
        let back = h
            .character_save(me, &c, "Veridia", "suncoast_patch", 13.0, 3, "test")
            .unwrap();
        assert_eq!((back.level, back.xp), (c.level + 1, 7));
        assert!(back.debt > 0.0);
        let mut h2 = Host::new(r, OpenGround, "Downs", vec![]);
        let again = h2.join_saved(&back, [3.0, 0.0, 4.0], 90.0).unwrap();
        let k = &h2.player(again).unwrap().kit;
        assert_eq!((k.level, k.xp, k.debt), (c.level + 1, 7.0, back.debt));
        assert_eq!(
            h2.fight()
                .unit(h2.player(again).unwrap().unit)
                .sheet()
                .level,
            c.level + 1
        );
    }

    /// A save from before runes were things (0.495): a priced augment put
    /// on becomes a rune of the grade it had learned, set in the same place;
    /// learned augments not on any ability come back as runes in the bags.
    /// Guests and a reload see the same pet.
    #[test]
    fn old_learned_runes_become_runes_and_survive_guest_and_reload() {
        use solvane_rules::data::Rarity::{Rare, Uncommon};

        let r = rules();
        let mut base = grakka();
        base.level = 16;
        base.inventory.owner.level = 16;
        base.pet = Some("spirit_wolf".into());
        let ability = "call_spirit_wolf";
        let bond = "vigorous_bond";
        let pool = &r.augments.pools["shaman"];
        let loose = (pool.iter())
            .find(|a| r.needs_rune(a).unwrap() && a.as_str() != bond)
            .unwrap()
            .clone();
        let rare = r.graded_rune(bond, 16, Rare).unwrap();
        let mut new = base.clone();
        new.augments.insert(ability.into(), vec![rare.id.clone()]);
        let pet_hp = |save: &CharacterSave| {
            let mut h = Host::new(r, OpenGround, "Downs", vec![]);
            let who = h.join_saved(save, [0.; 3], 0.).unwrap();
            let pet = h.fight.pet_of(h.player(who).unwrap().unit).unwrap();
            h.fight.max_hp(pet)
        };
        let plain = pet_hp(&base);

        let mut old = base.clone();
        old.augments.insert(ability.into(), vec![bond.into()]);
        old.learned_augments = serde_json::from_value(serde_json::json!({
            bond: "rare",
            loose.as_str(): "uncommon",
        }))
        .unwrap();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        h.join("Observer", [0.; 3], 0.);
        let who = h.join_saved(&old, [0.; 3], 0.).unwrap();
        let k = &h.player(who).unwrap().kit;
        assert_eq!(k.augments[ability], vec![rare.id.clone()]);
        let owed = r.graded_rune(&loose, 16, Uncommon).unwrap();
        assert_eq!(k.owed_runes, vec![owed.clone()]);
        h.augment_tick(h.time_s());
        assert!(h.player(who).unwrap().kit.owed_runes.is_empty());
        let in_bags = (h.inventory(who).unwrap().cells().into_iter())
            .any(|(_, s)| s.is_some_and(|s| matches!(&s.thing, Thing::Goods(g) if *g == owed)));
        assert!(in_bags, "the loose learned rune is in the bags");
        let pet = h.fight.pet_of(h.player(who).unwrap().unit).unwrap();
        let improved = h.fight.max_hp(pet);
        assert!(improved > plain);
        assert_eq!(improved, pet_hp(&new), "the same as a save with the rune set");

        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.);
        let mut guest =
            Host::from_snapshot(r, OpenGround, "Downs", vec![], None, &snap, who).unwrap();
        let wire = serde_json::to_vec(&publisher.tick(&h, &[], 0.)).unwrap();
        guest
            .apply_tick(&serde_json::from_slice(&wire).unwrap(), who)
            .unwrap();
        assert_eq!(guest.fight.max_hp(pet), improved);
        let saved = guest
            .character_save(who, &old, "Veridia", "veridia", 1., 1, "test")
            .unwrap();
        let saved = CharacterSave::from_json(&saved.to_json(), "test").unwrap();
        assert!(saved.learned_augments.is_empty());
        assert_eq!(saved.augments[ability], vec![rare.id.clone()]);
        assert_eq!(pet_hp(&saved), improved);
    }

    /// A rune set where a rule change no longer lets it go comes off and
    /// back to the bags; runes still waiting for room stay owed in the save.
    #[test]
    fn misfit_runes_go_back_to_the_bags() {
        let r = rules();
        let mut c = grakka();
        c.level = 12;
        c.inventory.owner.level = 12;
        let pool = &r.augments.pools["shaman"];
        let wrong = (pool.iter())
            .find(|a| r.needs_rune(a).unwrap() && !a.ends_with("_bond"))
            .unwrap();
        let rune = r.graded_rune(wrong, 12, solvane_rules::data::Rarity::Rare).unwrap();
        c.augments.insert("call_spirit_wolf".into(), vec![rune.id.clone()]);
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let me = h.join_saved(&c, [0.0; 3], 0.0).unwrap();
        let k = &h.player(me).unwrap().kit;
        assert!(!k.augments.contains_key("call_spirit_wolf"));
        assert_eq!(k.owed_runes, vec![rune.clone()]);
        let back = h
            .character_save(me, &c, "Veridia", "suncoast_patch", 1.0, 1, "test")
            .unwrap();
        assert_eq!(back.owed_runes, vec![rune]);
    }

    #[test]
    fn dead_mobs_stay_dead_across_a_save() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        h.spawn_camps(vec![camp()], |_, _, _| Ok(0.0)).unwrap();
        let mut w = WorldSave::new("Veridia", "test", 1);
        w.dead.push(solvane_rules::save::DeadMob {
            camp: "redjaw_lookout".into(),
            slot: 0,
            respawn_in_s: 1.0,
        });
        assert_eq!(h.restore_world(&w), 1);
        let unit = h.mobs().next().unwrap().unit;
        assert!(!h.fight().unit(unit).alive());
        assert!(h.mob(unit).unwrap().gone());
        let again = h.world_save(WorldSave::new("Veridia", "test", 1), 7.0, 2, "test");
        assert_eq!(again.dead.len(), 1, "still dead when saved again");
        assert_eq!(again.clock_s, 7.0);
        // One second later (20 ticks) it is back.
        for _ in 0..21 {
            h.tick();
        }
        assert!(h.fight().unit(unit).alive(), "respawned on time");
        assert!(h
            .world_save(WorldSave::new("Veridia", "test", 1), 8.0, 3, "test")
            .dead
            .is_empty());
    }

    #[test]
    fn an_old_character_gets_its_home_stone_and_the_stone_rests_on_while_away() {
        use crate::host::Event;
        let r = rules();
        // A save from before the home stone: its inventory has none.
        let mut old = grakka();
        let mut inv = serde_json::to_value(&old.inventory).unwrap();
        inv.as_object_mut().unwrap().remove("home_stone");
        old.inventory = serde_json::from_value(inv).unwrap();
        assert!(!old.inventory.has_home_stone());
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let who = h.join_saved(&old, [0.0; 3], 0.0).unwrap();
        assert!(h.inventory(who).unwrap().has_home_stone());
        assert!(h
            .take_events()
            .iter()
            .any(|e| e.event == Event::HomeStoneGiven { who }));
        // Used 100 s ago: saved with 1700 s to rest.
        let rest = r.world.bind.home_stone.rest_s;
        h.player_mut_for_test(who).kit.home_stone_ready_s = h.time_s() + rest - 100.0;
        let now = solvane_rules::save::now_s();
        let saved = h
            .character_save(who, &old, "Veridia", "veridia", 1.0, now, "t")
            .unwrap();
        assert!(saved.inventory.has_home_stone(), "kept in the save");
        assert!((saved.home_stone_rest_s - (rest - 100.0)).abs() < 0.1);
        // Loaded at once: it rests on. Loaded after 20 minutes away: 20 fewer.
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let who = h.join_saved(&saved, [0.0; 3], 0.0).unwrap();
        assert!(h
            .take_events()
            .iter()
            .all(|e| !matches!(e.event, Event::HomeStoneGiven { .. })));
        assert!((h.home_stone_rest(who) - (rest - 100.0)).abs() < 5.0);
        let mut away = saved.clone();
        away.saved_at -= 1200;
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let who = h.join_saved(&away, [0.0; 3], 0.0).unwrap();
        assert!((h.home_stone_rest(who) - (rest - 1300.0)).abs() < 5.0);
        away.saved_at -= 3600;
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let who = h.join_saved(&away, [0.0; 3], 0.0).unwrap();
        assert_eq!(h.home_stone_rest(who), 0.0, "rested out while away");
    }
}
