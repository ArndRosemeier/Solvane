//! Camps that sleep while nobody is near (W4 "only mobs near players
//! awake"): the camps the world plan put over the land are many and far
//! apart, so a camp only has living mobs, bodies and a fight unit at work
//! while a player is within [`WAKE_M`]. Past [`SLEEP_M`] from every player,
//! and with none of its own fighting, it is put away again.
//!
//! A sleeping camp's living mobs are *dozing*: gone from the world like a
//! faded corpse (no body, `MobGone`), with no time to come back. Its dead
//! keep their own respawn time; one whose time comes while the camp sleeps
//! dozes too. Waking puts every dozing mob back at its home (its spot, or
//! its place in a patrol's file, which waits while it sleeps).

use super::{flat, Event, Host};
use solvane_rules::fight::UnitId;
use solvane_rules::world_rules::LifeAct;

/// A player this near (m) wakes a sleeping camp.
pub const WAKE_M: f32 = 220.0;
/// A camp with no player this near (m) goes to sleep.
pub const SLEEP_M: f32 = 300.0;
/// Out of its hours (a night haunt at noon), an awake camp goes once no
/// player is this near (m): far enough not to see it vanish.
pub const OFF_HOURS_M: f32 = 150.0;

const WATCH_WAKE: f32 = 145.;
const WATCH_SLEEP: f32 = 195.;
/// Vertical distance weight for camps with an explicit floor height (`camp.y`).
/// Riding 50 m directly above a deep dungeon chamber leaves it asleep
/// (`50 * 4.5 = 225 > WAKE_M`), while entering any dungeon mouth wakes the
/// chambers ahead smoothly.
const VERTICAL_WEIGHT: f32 = 4.5;

fn camp_dist(player: [f32; 3], at: [f32; 3], has_y: bool) -> f32 {
    let h = flat(player, at);
    if has_y {
        h.hypot((player[1] - at[1]) * VERTICAL_WEIGHT)
    } else {
        h
    }
}

impl Host {
    /// Camps `camps` (indexes into the host's camps) sleep while no player
    /// is near; they start asleep.
    pub fn let_camps_sleep(&mut self, camps: impl IntoIterator<Item = usize>) {
        for c in camps {
            self.sleepy.insert(c, false);
        }
        self.sleep_tick();
    }

    /// Camp `camp` stays awake wherever the players are (a shot that
    /// follows a patrol, and the patrols it is to meet).
    pub fn keep_awake(&mut self, camp: usize) {
        if self.sleepy.contains_key(&camp) {
            self.wake_camp(camp);
            self.sleepy.remove(&camp);
        }
    }

    /// Whether camp `camp` may sleep (not one kept awake).
    pub fn may_sleep(&self, camp: usize) -> bool {
        self.sleepy.contains_key(&camp)
    }

    /// Whether camp `camp` sleeps now.
    pub fn camp_asleep(&self, camp: usize) -> bool {
        self.sleepy.get(&camp).copied().unwrap_or(false)
    }

    /// How many of the camps that may sleep are awake now, of how many.
    pub fn camps_awake(&self) -> (usize, usize) {
        (
            self.sleepy.values().filter(|a| !**a).count(),
            self.sleepy.len(),
        )
    }

    /// Whether mob `unit` is put away with its sleeping camp.
    pub fn dozing(&self, unit: UnitId) -> bool {
        self.dozing.contains(&unit)
    }

    /// Wakes the camps a player came near and puts to sleep those nobody
    /// is near any more.
    pub(super) fn sleep_tick(&mut self) {
        if self.sleepy.is_empty() {
            return;
        }
        let players: Vec<[f32; 3]> = self
            .players
            .values()
            .filter(|p| p.dead_since.is_none())
            .map(|p| p.feet)
            .collect();
        let camps: Vec<(usize, bool)> = self.sleepy.iter().map(|(c, a)| (*c, *a)).collect();
        for (c, asleep) in camps {
            let Some(camp) = self.camps.get(c) else {
                continue;
            };
            let has_y = camp.y.is_some();
            let at = self
                .patrols
                .get(&c)
                .map_or([camp.at[0], camp.y.unwrap_or(0.0), camp.at[1]], |p| p.at);
            let near = players
                .iter()
                .map(|p| {
                    // A watch can span a whole city. Its first gate can be far
                    // outside the sleep radius of a player at another post.
                    if camp.watch.is_some() {
                        camp.mobs
                            .iter()
                            .map(|m| flat(*p, [at[0] + m.at[0], 0.0, at[2] + m.at[1]]))
                            .fold(f32::INFINITY, f32::min)
                    } else {
                        camp_dist(*p, at, has_y)
                    }
                })
                .fold(f32::INFINITY, f32::min);
            let out = camp.out(self.hour, self.time_s());
            if camp.watch.is_some() && out {
                // Keep one persistent camp and its save IDs. Each post can
                // sleep independently, even with a player at another gate.
                if !asleep || near < WATCH_WAKE {
                    self.watch_posts(c, &players, near);
                }
                continue;
            }
            if asleep && near < WAKE_M && out {
                self.wake_camp(c);
            } else if !asleep
                && (near > SLEEP_M || (!out && near > OFF_HOURS_M))
                && self.camp_at_rest(c)
            {
                self.put_camp_to_sleep(c);
            }
        }
    }

    fn watch_posts(&mut self, c: usize, players: &[[f32; 3]], nearest: f32) {
        let now = self.time_s();
        let mut awake = nearest < WATCH_WAKE;
        let mut changes = Vec::new();
        for m in self.mobs.values().filter(|m| m.camp == c) {
            let d = players
                .iter()
                .map(|p| flat(*p, m.home))
                .fold(f32::INFINITY, f32::min);
            if self.dozing.contains(&m.unit) {
                if d < WATCH_WAKE {
                    changes.push((m.unit, true));
                    awake = true;
                }
            } else if m.dead_since.is_none() {
                if d > WATCH_SLEEP && !m.returning && !self.fight.unit(m.unit).engaged() {
                    changes.push((m.unit, false));
                } else {
                    awake = true;
                }
            }
        }
        for (unit, wake) in changes {
            if wake {
                self.wake_unit(unit);
            } else {
                self.doze(unit, now);
            }
        }
        self.sleepy.insert(c, !awake);
    }

    /// None of camp `c`'s living mobs is fighting or walking back.
    fn camp_at_rest(&self, c: usize) -> bool {
        self.awake_mobs
            .iter()
            .filter_map(|u| self.mobs.get(u))
            .filter(|m| m.camp == c && m.dead_since.is_none())
            .all(|m| !m.returning && !self.fight.unit(m.unit).engaged())
    }

    fn put_camp_to_sleep(&mut self, c: usize) {
        let now = self.time_s();
        let units: Vec<UnitId> = self
            .awake_mobs
            .iter()
            .copied()
            .filter(|u| {
                self.mobs
                    .get(u)
                    .is_some_and(|m| m.camp == c && m.dead_since.is_none())
            })
            .collect();
        for unit in units {
            self.doze(unit, now);
        }
        self.sleepy.insert(c, true);
    }

    /// Puts mob `unit` away until its camp wakes.
    pub(super) fn doze(&mut self, unit: UnitId, now: f32) {
        let Some(m) = self.mobs.get_mut(&unit) else {
            return;
        };
        m.gone = true;
        m.dead_since = Some(now);
        m.respawn_at = f32::INFINITY;
        m.returning = false;
        m.act = LifeAct::Idle;
        if let Some(life) = &mut m.life {
            life.reset_for_sleep(now);
        }
        if let Some(roam) = self.roams.get_mut(&unit) {
            roam.reset_for_sleep();
        }
        self.routes.clear(unit);
        self.corpses.remove(&unit);
        self.fight.lay_dead(unit);
        self.dozing.insert(unit);
        self.sync_mob_awake(unit);
        self.emit(Event::MobGone { unit });
    }

    fn wake_camp(&mut self, c: usize) {
        self.named_wake(c);
        let units: Vec<UnitId> = self
            .dozing
            .iter()
            .copied()
            .filter(|u| self.mobs.get(u).is_some_and(|m| m.camp == c))
            .collect();
        for unit in units {
            self.wake_unit(unit);
        }
        self.sleepy.insert(c, false);
    }

    fn wake_unit(&mut self, unit: UnitId) {
        self.dozing.remove(&unit);
        let now = self.time_s();
        let home = self.mobs[&unit].home;
        self.fight.revive(unit, 1.0);
        self.fight.set_pos(unit, home);
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.dead_since = None;
            m.gone = false;
            m.respawn_at = 0.0;
            m.feet = home;
            m.yaw_deg = m.home_yaw;
            if let Some(life) = &mut m.life {
                life.reset_for_wake(now);
            }
        }
        self.sync_mob_awake(unit);
        self.respawned.push(unit);
        self.emit(Event::MobSpawned { unit });
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Host, OpenGround, WildWay};
    use crate::camps;
    use crate::encounters::{Camp, CreatureLooks};
    use solvane_rules::save::WorldSave;
    use solvane_rules::world_rules::LifeAct;
    use solvane_rules::{Rules, UnitId};
    use std::collections::BTreeSet;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    fn data() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
    }

    fn rules() -> &'static Rules {
        crate::dungeon::host_rules()
    }

    fn looks() -> &'static CreatureLooks {
        static L: OnceLock<CreatureLooks> = OnceLock::new();
        L.get_or_init(|| CreatureLooks::load(&data().join("looks/creatures.json")).unwrap())
    }

    fn assert_awake_sync(h: &Host) {
        let expected: BTreeSet<UnitId> = h.mobs().filter(|m| !m.gone).map(|m| m.unit).collect();
        assert_eq!(h.awake_mobs(), &expected, "awake_mobs out of sync with !m.gone");
    }

    #[test]
    fn awake_mobs_stays_synced_across_lifecycle_and_coop() {
        let mut c: Camp = serde_json::from_str(
            r#"{ "id": "pack", "name": "Pack", "at": [0.0, 0.0],
                 "mobs": [ { "creature": "grey_timber_wolf", "level": 5 },
                           { "creature": "grey_timber_wolf", "level": 5, "at": [2.0, 1.0] } ] }"#,
        )
        .unwrap();
        c.sleeps = true;
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        camps::spawn(&mut h, vec![c], looks(), |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
        assert_awake_sync(&h);
        assert!(h.awake_mobs().is_empty(), "sleepy camp starts dozing");

        // Player arrives -> camp wakes.
        let me = h.join("Ava", [50.0, 0.0, 0.0], 0.0);
        h.tick();
        assert_awake_sync(&h);
        assert_eq!(h.awake_mobs().len(), 2);

        // Kill one mob: lying corpse stays in awake_mobs until it fades.
        let u0 = *h.awake_mobs().iter().next().unwrap();
        let hp = h.fight().unit(u0).hp();
        h.fight_mut_for_test()
            .harm(u0, hp + 10.0, solvane_rules::Cause::Swing);
        h.tick();
        assert_awake_sync(&h);
        assert!(h.awake_mobs().contains(&u0), "lying corpse stays present");

        // Force corpse fade (past CORPSE_S, before respawn_wait) -> leaves awake_mobs.
        let now = h.time_s();
        h.mobs.get_mut(&u0).unwrap().dead_since = Some(now - 35.0);
        h.tick();
        assert_awake_sync(&h);
        assert!(!h.awake_mobs().contains(&u0), "faded corpse leaves awake_mobs");

        // Force respawn -> returns to awake_mobs.
        h.mobs.get_mut(&u0).unwrap().respawn_at = h.time_s();
        h.tick();
        assert_awake_sync(&h);
        assert!(h.awake_mobs().contains(&u0), "respawned mob re-enters awake_mobs");

        // Wild spawn, park, and reuse.
        let deer = h
            .spawn_wild("red_deer_hind", 8, [10.0, 0.0, 10.0], 0.0, WildWay::Flee)
            .unwrap();
        assert_awake_sync(&h);
        assert!(h.awake_mobs().contains(&deer));
        h.park_wild(deer);
        assert_awake_sync(&h);
        assert!(!h.awake_mobs().contains(&deer));
        let boar = h
            .spawn_wild("razorback_boar", 9, [12.0, 0.0, 10.0], 0.0, WildWay::Defend)
            .unwrap();
        assert_eq!(boar, deer);
        assert_awake_sync(&h);
        assert!(h.awake_mobs().contains(&boar));

        // Co-op mirror stays synced across snapshot and sleep/wake ticks.
        let mut pub_net = super::super::Publisher::new();
        let snap = pub_net.snapshot(&h, 0.0);
        let mut guest =
            Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, me).unwrap();
        assert_awake_sync(&guest);
        assert_eq!(guest.awake_mobs(), h.awake_mobs());

        h.put_player(me, [500.0, 0.0, 0.0], 0.0);
        h.tick();
        assert_awake_sync(&h);
        let t = pub_net.tick(&h, &[], 0.0);
        guest.apply_tick(&t, me).unwrap();
        assert_awake_sync(&guest);
        assert_eq!(guest.awake_mobs(), h.awake_mobs());

        // Restore dead mobs from a world save keeps awake_mobs synced.
        h.put_player(me, [50.0, 0.0, 0.0], 0.0);
        h.tick();
        let mut save = WorldSave::new("test", "test", 0);
        save.dead.push(solvane_rules::save::DeadMob {
            camp: "pack".into(),
            slot: 0,
            respawn_in_s: 60.0,
        });
        assert_eq!(h.restore_world(&save), 1);
        assert_awake_sync(&h);
        assert!(!h.awake_mobs().contains(&u0));
    }

    #[test]
    fn underground_camp_uses_vertical_gating_for_wake_and_sleep() {
        let mut deep: Camp = serde_json::from_str(
            r#"{ "id": "deep_vault", "name": "Deep vault", "at": [0.0, 0.0], "y": -60.0,
                 "mobs": [ { "creature": "grey_timber_wolf", "level": 5 } ] }"#,
        )
        .unwrap();
        deep.sleeps = true;
        let mut surface: Camp = serde_json::from_str(
            r#"{ "id": "crossing", "name": "Crossing", "at": [500.0, 0.0], "y": 75.0,
                 "mobs": [ { "creature": "grey_timber_wolf", "level": 5 } ] }"#,
        )
        .unwrap();
        surface.sleeps = true;
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        camps::spawn(
            &mut h,
            vec![deep, surface],
            looks(),
            |_, _| 0.0,
            |_, _, y| Ok(y.unwrap_or(0.0)),
        )
        .unwrap();
        assert!(h.camp_asleep(0) && h.camp_asleep(1));

        // Riding directly above the deep chamber (dy = 60 m): stays asleep!
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.tick();
        assert!(h.camp_asleep(0), "60 m above underground camp must not wake it");
        assert!(h.awake_mobs().is_empty());

        // Descending into the dungeon entrance (dy = 30 m): wakes cleanly!
        h.put_player(me, [0.0, -30.0, 0.0], 0.0);
        h.tick();
        assert!(!h.camp_asleep(0), "descending within vertical reach wakes the chamber");
        assert_eq!(h.awake_mobs().len(), 1);

        // Returning to a high ridge above (dy = 70 m): goes back to sleep!
        h.put_player(me, [0.0, 10.0, 0.0], 0.0);
        h.tick();
        assert!(h.camp_asleep(0), "70 m above underground camp puts it back to sleep");
        assert!(h.awake_mobs().is_empty());

        // Surface camp with explicit camp.y wakes normally at surface height.
        h.put_player(me, [400.0, 75.0, 0.0], 0.0);
        h.tick();
        assert!(!h.camp_asleep(1), "surface camp with y wakes at surface height");
        h.put_player(me, [850.0, 75.0, 0.0], 0.0);
        h.tick();
        assert!(h.camp_asleep(1), "surface camp with y sleeps once player leaves");
    }

    #[test]
    fn sleeping_camps_skip_life_and_patrol_ticks() {
        let mut site: Camp = serde_json::from_str(
            r#"{ "id": "bivouac", "name": "Bivouac", "at": [0.0, 0.0],
                 "site": { "kind": "bivouac", "seed": 5, "shelters": 2, "totem": true },
                 "mobs": [ { "creature": "redjaw_scout", "level": 9, "role": "folk" } ] }"#,
        )
        .unwrap();
        site.sleeps = true;
        let mut patrol: Camp = serde_json::from_str(
            r#"{ "id": "prowl", "name": "Prowl", "at": [10.0, 0.0],
                 "patrol": { "route": [[0.0, 0.0], [30.0, 0.0]], "pause_s": [1.0, 2.0] },
                 "mobs": [ { "creature": "redjaw_scout", "level": 9 } ] }"#,
        )
        .unwrap();
        patrol.sleeps = true;
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        camps::spawn(&mut h, vec![site, patrol], looks(), |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
        assert!(h.camp_asleep(0) && h.camp_asleep(1));

        let site_unit = h.mobs().find(|m| m.camp == 0).unwrap().unit;
        let patrol_unit = h.mobs().find(|m| m.camp == 1).unwrap().unit;
        let life_before = h.mob(site_unit).unwrap().life.clone();
        let patrol_before = h.patrol(1).unwrap().at;

        for _ in 0..100 {
            h.tick();
        }
        assert_eq!(
            h.mob(site_unit).unwrap().life,
            life_before,
            "sleeping camp life must not be cloned or rewritten"
        );
        assert_eq!(h.mob(site_unit).unwrap().act, LifeAct::Idle);
        assert_eq!(
            h.patrol(1).unwrap().at,
            patrol_before,
            "sleeping patrol must stay completely static"
        );
        assert_eq!(
            crate::far_life::spot(&h, patrol_unit).2,
            0.0,
            "sleeping patrol far body must report zero speed"
        );

        // Player arrives within WAKE_M (outside aggro radius): both wake and resume.
        h.join("Ava", [80.0, 0.0, 0.0], 0.0);
        for _ in 0..20 {
            h.tick();
        }
        assert!(!h.camp_asleep(0) && !h.camp_asleep(1));
        assert!(
            super::super::flat(h.patrol(1).unwrap().at, patrol_before) > 0.5,
            "woken patrol resumes walking"
        );
    }
}
