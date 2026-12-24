//! Levelling on the host: XP from kills and discoveries (quests call
//! [`Host::grant_xp`]), level-ups that rebuild the sheet, and the Ashen XP
//! Debt of a death. The numbers are the rules' ([`solvane_rules::progress`]);
//! this file only decides who gets them and tells the world.

use super::{Event, Host};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
use solvane_areas::SiteKind;
use solvane_rules::UnitId;

/// Where XP came from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum XpFrom {
    /// A kill (the mob's unit), shared by the party within range.
    Kill { unit: UnitId },
    /// A quest (its id).
    Quest { id: String },
    /// The first arrival at a named place.
    Discovery { site: String },
}

/// The `progression.json` discovery key of a place's kind.
pub fn site_kind_key(kind: SiteKind) -> &'static str {
    match kind {
        SiteKind::Landmark => "landmark",
        SiteKind::Spot => "spot",
        SiteKind::Poi => "poi",
        SiteKind::Town => "town",
    }
}

impl Host {
    /// Multiplies every XP gain from now on (1 = the curve as designed): the
    /// host's choice on the title (`solvane_rules::XpRate`), a standalone
    /// server's `--xp`, or a test's
    /// `SOLVANE_XP_RATE`.
    pub fn set_xp_rate(&mut self, rate: f32) {
        self.xp_rate = rate.max(0.0);
    }

    /// What every XP gain in this world is multiplied by.
    pub fn xp_rate(&self) -> f32 {
        self.xp_rate
    }

    /// Gives `who` `amount` XP: debt takes its share, the rest fills the
    /// bar, and every level reached rebuilds the sheet (stats grow, new
    /// abilities go on the bar) and, by `progression.json` level_up, refills
    /// health and pools.
    pub fn grant_xp(&mut self, who: PlayerId, amount: f32, from: XpFrom) {
        let amount = amount * self.xp_rate;
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if amount <= 0.0 {
            return;
        }
        let mut prog = p.kit.progress();
        let gain = self.rules.gain_xp(&mut prog, amount);
        p.kit.set_progress(prog);
        p.inventory.owner.level = prog.level;
        let (class, unit) = (p.kit.class.clone(), p.unit);
        self.emit(Event::Xp {
            who,
            earned: gain.earned,
            paid: gain.paid,
            from,
        });
        if gain.levels.is_empty() {
            return;
        }
        // New abilities wait at the hall master (services.json halls).
        let mut unlocks = Vec::new();
        for level in gain.levels {
            // Bots cannot interact with a trainer. Refit unlocks their new actions.
            let (learned, to_train) = if self.companions.contains(&who) {
                (self.rules.unlocked_at(&class, level), vec![])
            } else {
                (vec![], self.rules.unlocked_at(&class, level))
            };
            if let Some(p) = self.players.get_mut(&who) {
                p.kit.untrained.extend(to_train.iter().cloned());
            }
            unlocks.push((level, learned, to_train));
        }
        let before = self.fight.max_hp(unit);
        self.refit(who);
        let gained = self.fight.max_hp(unit) - before;
        for (level, learned, to_train) in unlocks {
            self.emit(Event::LevelUp {
                who,
                level,
                learned,
                to_train,
                hp_gain: if level == prog.level { gained } else { 0.0 },
            });
        }
        if self.rules.progression.level_up.refill {
            self.fight.refill(unit);
        }
    }

    /// A mob died: everyone in the party within `session.json` xp.range of
    /// the corpse shares its XP, if a player (or a pet) had a hand in it.
    pub(super) fn kill_xp(&mut self, credit: &super::items::KillCredit) {
        let (unit, sharers) = (credit.unit(), credit.sharers());
        let Some(m) = self.mobs.get(&unit) else {
            return;
        };
        let levels: Vec<u32> = sharers.iter().map(|w| self.players[w].kit.level).collect();
        let shares = match self.rules.kill_shares(m.level, m.rank, &levels) {
            Ok(shares) => shares,
            Err(e) => {
                crate::glog!("solvane: no experience for {}: {e}", m.creature);
                return;
            }
        };
        for (&who, xp) in sharers.iter().zip(shares) {
            if xp > 0.0 {
                self.grant_xp(who, xp * credit.pay(), XpFrom::Kill { unit });
            }
        }
    }

    /// `who` arrived at `site`: the first time pays discovery XP.
    pub(super) fn discover(&mut self, who: PlayerId, site: &str, kind: SiteKind) {
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if !p.kit.discovered.insert(site.to_string()) {
            return;
        }
        let xp = self.rules.discovery_xp(site_kind_key(kind), p.kit.level);
        self.grant_xp(
            who,
            xp,
            XpFrom::Discovery {
                site: site.to_string(),
            },
        );
    }

    /// `who` discovered a named world pocket or landmark with an authored
    /// one-time XP award (`pockets.json` `lore.discovery_xp`). Cannot be
    /// re-earned on revisit or reload because `kit.discovered` is saved.
    pub fn discover_with_xp(
        &mut self,
        who: PlayerId,
        site_id: &str,
        site_name: &str,
        xp: f32,
    ) -> bool {
        let Some(p) = self.players.get_mut(&who) else {
            return false;
        };
        if !p.kit.discovered.insert(site_id.to_string()) {
            return false;
        }
        if xp > 0.0 {
            self.grant_xp(
                who,
                xp,
                XpFrom::Discovery {
                    site: site_name.to_string(),
                },
            );
        }
        true
    }

    /// `who` died: Ashen XP Debt grows (never a lost level).
    pub(super) fn death_debt(&mut self, who: PlayerId) {
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        let mut prog = p.kit.progress();
        let added = self.rules.die_xp(&mut prog);
        p.kit.set_progress(prog);
        if added > 0.0 {
            self.emit(Event::Debt { who, added });
        }
    }
}

#[cfg(test)]
mod relic_visits {
    use solvane_base::flat;
    use crate::host::{Host, Kit, OpenGround};
    use solvane_areas::{dungeon::Warren, world::WorldMap};
    use std::sync::Arc;
    #[test]
    #[ignore = "slow: discover the Under-Vaults and open the tide clutch as a party"]
    fn cinderwick_pilot_and_clutch() {
        check_party(
            "cinderwick_under_vaults",
            ["rogue", "rogue"],
            &[("tide_pawl", "tide_clutch"), ("tide_drain", "tide_return")],
        );
    }

    #[test]
    #[ignore = "slow: discover Root-Maw from both openings and share its return gate"]
    fn root_maw_exploration_and_return() {
        check_party(
            "root_maw_abyss",
            ["druid", "ranger"],
            &[("maw_knot", "maw_return")],
        );
    }

    fn check_party(dungeon: &str, classes: [&str; 2], gates: &[(&str, &str)]) {
        let root = crate::game_root().join("../data");
        let w = Arc::new(Warren::load(&root.join("dungeons"), dungeon).unwrap());
        let rules = solvane_rules::test_rules();
        let map = Arc::new(WorldMap::load(&root, "veridia").unwrap());
        let fixtures = crate::dungeon::delves::DelveRules::from_warrens(std::slice::from_ref(&w));
        let mut h = Host::new(rules, OpenGround, dungeon, vec![w.arrival_site()])
            .with_world_map(map.clone());
        fixtures.install(&mut h).unwrap();
        let mut visitors = vec![];
        for (mouth, class) in w.mouths().zip(classes) {
            let line = rules
                .quests
                .relics
                .lines
                .iter()
                .find(|line| line.class == class)
                .unwrap();
            let step = &line.steps[0];
            assert_eq!(step.kind, "explore");
            assert_eq!(step.target, w.id());
            let site = map.places.iter().find(|p| p.id == step.target).unwrap();
            let who = h
                .join_as(
                    if visitors.is_empty() {
                        "Scout"
                    } else {
                        "Guard"
                    },
                    Kit::new(class, "human", 30),
                    mouth.at,
                    0.,
                )
                .unwrap();
            h.tick();
            assert!(h.player(who).unwrap().kit.discovered.contains(&site.name));
            visitors.push(who);
        }
        let (scout, guard) = (visitors[0], visitors[1]);
        for &(lever, door) in gates {
            let approach = |id: &str| {
                let f = w.fittings.fixtures.iter().find(|f| f.id == id).unwrap();
                // One metre in front of the handle. The leaf itself blocks reach.
                let [x, y, z] = f.at;
                let [s, c] = flat::toward(f.yaw_deg);
                [x + s, y, z + c]
            };
            h.put_player(guard, approach(door), 0.);
            h.interact(guard, door);
            assert!(!h.mechanism_open(door));
            h.put_player(scout, approach(lever), 0.);
            h.interact(scout, lever);
            assert!(h.mechanism_open(lever), "{lever}");
            h.interact(guard, door);
            assert!(h.mechanism_open(door), "{door}");
        }
        let mut restored = Host::new(rules, OpenGround, dungeon, vec![]);
        fixtures.install(&mut restored).unwrap();
        restored.restore_fixtures(h.opened_fixtures());
        for &(_, door) in gates {
            assert!(restored.mechanism_open(door));
        }
    }

    #[test]
    #[ignore = "loads the campaign and two class lines at the real forge entrance"]
    fn both_relic_lines_begin_at_the_ore_gantry() {
        let root = crate::game_root().join("../data");
        let w = Warren::load(&root.join("dungeons"), "sunken_forge_of_bel_khaz").unwrap();
        let rules = solvane_rules::test_rules();
        let map = Arc::new(WorldMap::load(&root, "veridia").unwrap());
        let mut h = Host::new(rules, OpenGround, "Forge", vec![w.arrival_site()])
            .with_world_map(map.clone());
        for class in ["warrior", "magician"] {
            let line = rules
                .quests
                .relics
                .lines
                .iter()
                .find(|line| line.class == class)
                .unwrap();
            let step = &line.steps[0];
            assert_eq!(step.kind, "explore");
            assert_eq!(step.target, w.id());
            let site = map.places.iter().find(|p| p.id == step.target).unwrap();
            let who = h
                .join_as(class, Kit::new(class, "human", 18), w.file.site.yard.at, 0.)
                .unwrap();
            h.tick();
            assert!(h.player(who).unwrap().kit.discovered.contains(&site.name));
        }
    }
}
