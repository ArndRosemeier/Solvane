//! Camps that sleep while nobody is near (W4 "only mobs near players
//! awake"): the camps the world plan put over the land are many and far
//! apart, so a camp only has living mobs, bodies and a fight unit at work
//! while a player is within [`WAKE_M`]. Past [`SLEEP_M`] from every player,
//! once no player can see a chase, it is put away again.
//!
//! A sleeping camp's living mobs are *dozing*: gone from the world like a
//! faded corpse (no body, `MobGone`), with no time to come back. Its dead
//! keep their own respawn time; one whose time comes while the camp sleeps
//! dozes too. Waking puts every dozing mob back at its home (its spot, or
//! its place in a patrol's file, which waits while it sleeps).

use super::{Event, Host};
use solvane_base::flat;
use solvane_rules::fight::UnitId;
use solvane_rules::world_rules::LifeAct;

/// A player this near (m) wakes a sleeping camp.
pub const WAKE_M: f32 = 220.0;
/// A camp with no player this near (m) goes to sleep.
pub const SLEEP_M: f32 = 300.0;
/// Out of its hours (a night haunt at noon), an awake camp goes once no
/// player is this near (m): far enough not to see it vanish.
pub const OFF_HOURS_M: f32 = 150.0;

pub(super) const WATCH_WAKE: f32 = 145.;
const WATCH_SLEEP: f32 = 195.;
/// Vertical distance weight for camps with an explicit floor height (`camp.y`).
/// Riding 50 m directly above a deep dungeon chamber leaves it asleep
/// (`50 * 4.5 = 225 > WAKE_M`), while entering any dungeon mouth wakes the
/// chambers ahead smoothly.
const VERTICAL_WEIGHT: f32 = 4.5;

pub(super) fn camp_dist(player: [f32; 3], at: [f32; 3], has_y: bool) -> f32 {
    let h = flat::dist(player, at);
    if has_y {
        h.hypot((player[1] - at[1]) * VERTICAL_WEIGHT)
    } else {
        h
    }
}

impl Host {
    /// The one set of observers used for spawn, wake and retirement.
    /// A disconnected hero's followers cannot keep a region alive.
    pub fn population_players(&self) -> impl Iterator<Item = (super::PlayerId, &super::Avatar)> {
        self.players()
            .filter(|(who, p)| p.dead_since.is_none() && !self.is_companion(*who))
    }

    /// Canonical updater for `self.sleepy` and `self.awake_camps`.
    pub(super) fn set_camp_asleep(&mut self, camp: usize, asleep: bool) {
        self.sleepy.insert(camp, asleep);
        if asleep {
            self.awake_camps.remove(&camp);
        } else {
            self.awake_camps.insert(camp);
        }
    }

    /// Camps `camps` (indexes into the host's camps) sleep while no player
    /// is near; they start asleep.
    pub fn let_camps_sleep(&mut self, camps: impl IntoIterator<Item = usize>) {
        for c in camps {
            if let Some(camp) = self.camps.get(c) {
                let cells = if camp.watch.is_some() {
                    let at = camp.at;
                    camp.mobs
                        .iter()
                        .map(|m| super::spawner::camp_cell(at[0] + m.at[0], at[1] + m.at[1]))
                        .collect()
                } else if let Some(p) = self.patrols.get(&c) {
                    vec![super::spawner::camp_cell(p.at[0], p.at[2])]
                } else {
                    vec![super::spawner::camp_cell(camp.at[0], camp.at[1])]
                };
                self.index_camp_cells(c, cells);
            }
            self.set_camp_asleep(c, false);
        }
        self.sleep_tick();
    }

    /// Camp `camp` stays awake wherever the players are (a shot that
    /// follows a patrol, and the patrols it is to meet).
    pub fn keep_awake(&mut self, camp: usize) {
        if self.sleepy.contains_key(&camp) {
            self.wake_camp(camp);
            self.sleepy.remove(&camp);
            self.awake_camps.remove(&camp);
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
        (self.awake_camps.len(), self.sleepy.len())
    }

    /// Whether mob `unit` is put away with its sleeping camp.
    pub fn dozing(&self, unit: UnitId) -> bool {
        self.dozing.contains(&unit)
    }

    /// Wakes the camps a player came near and puts to sleep those nobody
    /// is near any more, checking only awake camps and 128 m cells within
    /// [`WAKE_M`] of living players. Dematerializations always run before
    /// materializations so freed `UnitId` slots are immediately recycled even
    /// on a single-tick teleport.
    pub(super) fn sleep_tick(&mut self) {
        if self.sleepy.is_empty() {
            return;
        }
        let players: Vec<_> = self.population_players().map(|(_, p)| p.feet).collect();
        let candidates = self.camps_in_bubble(&players, WAKE_M);
        let visible = self.rooms.visible(&players);
        let mut to_sleep = Vec::new();
        let mut to_watch = Vec::new();
        let mut to_wake = Vec::new();
        for c in candidates {
            let Some(&asleep) = self.sleepy.get(&c) else {
                continue;
            };
            let Some(camp) = self.camps.get(c) else {
                continue;
            };
            let has_y = camp.y.is_some();
            let at = self
                .patrols
                .get(&c)
                .map_or([camp.at[0], camp.y.unwrap_or(0.0), camp.at[1]], |p| p.at);
            let near = if has_y && !visible.allows(&camp.id) {
                f32::INFINITY
            } else {
                players
                    .iter()
                    .map(|p| {
                        // A watch can span a whole city. Its first gate can be far
                        // outside the sleep radius of a player at another post.
                        if camp.watch.is_some() {
                            camp.mobs
                                .iter()
                                .map(|m| flat::dist(*p, [at[0] + m.at[0], 0.0, at[2] + m.at[1]]))
                                .fold(f32::INFINITY, f32::min)
                        } else {
                            camp_dist(*p, at, has_y)
                        }
                    })
                    .fold(f32::INFINITY, f32::min)
            };
            let out = camp.out(self.hour, self.time_s());
            if camp.watch.is_some() && out {
                // Keep one persistent camp and its save IDs. Each post can
                // sleep independently, even with a player at another gate.
                if !asleep || near < WATCH_WAKE {
                    to_watch.push((c, near));
                }
                continue;
            }
            // The denser wilderness already has cheap sleeping silhouettes.
            // Keep full combat bodies near players. Fixed encounters, starter
            // hunts and dungeons keep their existing activation distances.
            let (wake, sleep) = if camp
                .id
                .starts_with(solvane_areas::overland_cells::OVERLAND_CAMP_PREFIX)
            {
                (140., 190.)
            } else {
                (WAKE_M, SLEEP_M)
            };
            if asleep && near < wake && out {
                to_wake.push(c);
            } else if !asleep
                && (near > sleep || (!out && near > OFF_HOURS_M))
                && self.camp_can_sleep(c, &players, sleep, near > sleep)
            {
                to_sleep.push(c);
            }
        }
        for c in to_sleep {
            self.put_camp_to_sleep(c);
        }
        for (c, near) in to_watch {
            if self.is_lazy_camp(c) {
                self.watch_posts_lazy(c, &players);
            } else {
                self.watch_posts(c, &players, near);
            }
        }
        for c in to_wake {
            self.wake_camp(c);
        }
    }

    fn watch_posts_lazy(&mut self, c: usize, players: &[[f32; 3]]) {
        let now = self.time_s();
        let Some(camp_id) = self.camps.get(c).map(|camp| camp.id.clone()) else {
            return;
        };
        self.dead_timers
            .retain(|(cid, _), &mut due| cid != &camp_id || due > now);
        let Some(homes) = self.camp_specs.get(&c).map(|s| s.homes.clone()) else {
            return;
        };
        let mut wake_slots = Vec::new();
        let mut sleep_units = Vec::new();
        for (variant, home) in homes.into_iter().enumerate() {
            let d = players
                .iter()
                .map(|p| flat::dist(*p, home))
                .fold(f32::INFINITY, f32::min);
            let existing = self.camp_mobs.get(&c).and_then(|units| {
                units
                    .iter()
                    .copied()
                    .find(|u| self.mobs.get(u).is_some_and(|m| m.variant == variant))
            });
            match existing {
                None if d < WATCH_WAKE && !self.camp_slot_dead(c, variant) => {
                    wake_slots.push(variant);
                }
                Some(u) if d > WATCH_SLEEP && !self.corpses.contains_key(&u) => {
                    if self.slot_can_sleep(u, players, WATCH_SLEEP, true) {
                        sleep_units.push(u);
                    }
                }
                _ => {}
            }
        }
        for u in sleep_units {
            self.dematerialize_unit(c, u, true);
        }
        for variant in wake_slots {
            self.materialize_slot(c, variant);
        }
        let any_awake = self
            .camp_mobs
            .get(&c)
            .is_some_and(|v| v.iter().any(|u| !self.corpses.contains_key(u)));
        self.set_camp_asleep(c, !any_awake);
    }

    fn watch_posts(&mut self, c: usize, players: &[[f32; 3]], nearest: f32) {
        let now = self.time_s();
        let mut awake = nearest < WATCH_WAKE;
        let mut changes = Vec::new();
        let units = self.camp_mobs.get(&c).cloned().unwrap_or_default();
        for u in units {
            let Some(m) = self.mobs.get(&u) else {
                continue;
            };
            let d = players
                .iter()
                .map(|p| flat::dist(*p, m.home))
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
        self.set_camp_asleep(c, !awake);
    }

    fn camp_can_sleep(&self, c: usize, players: &[[f32; 3]], radius: f32, distant: bool) -> bool {
        self.camp_mobs.get(&c).is_none_or(|units| {
            units
                .iter()
                .all(|&u| self.slot_can_sleep(u, players, radius, distant && self.is_lazy_camp(c)))
        })
    }

    /// Keep a chase where a player can see it. Once both the home and the
    /// actual encounter are distant, NPC fights cannot pin the area forever.
    /// Loot stays available until its normal expiry.
    fn slot_can_sleep(
        &self,
        u: solvane_rules::UnitId,
        players: &[[f32; 3]],
        radius: f32,
        distant: bool,
    ) -> bool {
        let Some(m) = self.mobs.get(&u) else {
            return true;
        };
        if self.corpses.contains_key(&u) {
            return distant;
        }
        if m.dead_since.is_some() {
            return true;
        }
        let fu = self.fight.unit(u);
        if !m.returning && !fu.engaged() && !fu.has_threat() && !fu.charmed() {
            return true;
        }
        distant
            && players
                .iter()
                .all(|&p| camp_dist(p, m.feet, m.underground) > radius)
    }

    fn put_camp_to_sleep(&mut self, c: usize) {
        if self.is_lazy_camp(c) {
            self.dematerialize_camp(c);
            self.set_camp_asleep(c, true);
            return;
        }
        let now = self.time_s();
        let units: Vec<UnitId> = self
            .camp_mobs
            .get(&c)
            .into_iter()
            .flatten()
            .copied()
            .filter(|u| {
                self.mobs
                    .get(u)
                    .is_some_and(|m| !m.gone && m.dead_since.is_none())
            })
            .collect();
        for unit in units {
            self.doze(unit, now);
        }
        self.set_camp_asleep(c, true);
    }

    /// Puts mob `unit` away until its camp wakes (for eager camps handed to
    /// `let_camps_sleep`).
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
        if self.is_lazy_camp(c) {
            self.materialize_camp(c);
            self.set_camp_asleep(c, false);
            return;
        }
        self.named_wake(c);
        let units: Vec<UnitId> = self
            .camp_mobs
            .get(&c)
            .into_iter()
            .flatten()
            .copied()
            .filter(|u| self.dozing.contains(u))
            .collect();
        for unit in units {
            self.wake_unit(unit);
        }
        self.set_camp_asleep(c, false);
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
        assert_eq!(
            h.awake_mobs(),
            &expected,
            "awake_mobs out of sync with !m.gone"
        );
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
        assert!(
            !h.awake_mobs().contains(&u0),
            "faded corpse leaves awake_mobs"
        );

        // Force respawn -> returns to awake_mobs.
        h.mobs.get_mut(&u0).unwrap().respawn_at = h.time_s();
        h.tick();
        assert_awake_sync(&h);
        assert!(
            h.awake_mobs().contains(&u0),
            "respawned mob re-enters awake_mobs"
        );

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
        let slot0_unit = h
            .mobs()
            .find(|m| m.camp == 0 && m.variant == 0)
            .unwrap()
            .unit;
        let mut save = WorldSave::new("test", "test", 0);
        save.dead.push(solvane_rules::save::DeadMob {
            camp: "pack".into(),
            slot: 0,
            respawn_in_s: 60.0,
        });
        assert_eq!(h.restore_world(&save), 1);
        assert_awake_sync(&h);
        assert!(!h.awake_mobs().contains(&slot0_unit));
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
        assert!(
            h.camp_asleep(0),
            "60 m above underground camp must not wake it"
        );
        assert!(h.awake_mobs().is_empty());

        // Descending into the dungeon entrance (dy = 30 m): wakes cleanly!
        h.put_player(me, [0.0, -30.0, 0.0], 0.0);
        h.tick();
        assert!(
            !h.camp_asleep(0),
            "descending within vertical reach wakes the chamber"
        );
        assert_eq!(h.awake_mobs().len(), 1);

        // Returning to a high ridge above (dy = 70 m): goes back to sleep!
        h.put_player(me, [0.0, 10.0, 0.0], 0.0);
        h.tick();
        assert!(
            h.camp_asleep(0),
            "70 m above underground camp puts it back to sleep"
        );
        assert!(h.awake_mobs().is_empty());

        // Surface camp with explicit camp.y wakes normally at surface height.
        h.put_player(me, [400.0, 75.0, 0.0], 0.0);
        h.tick();
        assert!(
            !h.camp_asleep(1),
            "surface camp with y wakes at surface height"
        );
        h.put_player(me, [850.0, 75.0, 0.0], 0.0);
        h.tick();
        assert!(
            h.camp_asleep(1),
            "surface camp with y sleeps once player leaves"
        );
    }

    /// A patrol's mobs are put where it walks them: at their places in its
    /// file, behind the head along the first leg. On a deck one metre wide a
    /// mob put two and a half metres to the side found no floor, and that
    /// one camp stopped every game from starting (Sylvaris, 0.701).
    #[test]
    fn a_patrol_on_a_narrow_deck_starts_in_its_file() {
        let mut camp: Camp = serde_json::from_str(
            r#"{ "id": "span", "name": "Span", "at": [100.0, 0.0], "y": 50.0,
                 "patrol": { "route": [[0.0, 0.0], [-30.0, 0.0]], "pause_s": [1.0, 2.0],
                             "floors": [50.0, 50.0] },
                 "mobs": [ { "creature": "redjaw_scout", "level": 9 },
                           { "creature": "redjaw_scout", "level": 9, "at": [0.0, 2.5] } ] }"#,
        )
        .unwrap();
        // Only the deck: a strip along the route, one metre wide.
        let deck = |x: f32, z: f32, near: Option<f32>| {
            let on = (60.0..=105.0).contains(&x) && z.abs() <= 0.5;
            match (on, near) {
                (true, Some(y)) => Ok(y),
                _ => Err(format!("no floor near ({x:.1}, {z:.1})")),
            }
        };
        let near = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(p, q)| (p - q).abs() < 1e-4);
        let ([x, z], y) = camp.home(1);
        assert!(
            near(&[x, z], &[102.5, 0.0]) && y == Some(50.0),
            "two steps behind, not beside"
        );
        for sleeps in [true, false] {
            camp.sleeps = sleeps;
            let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
            camps::spawn(&mut h, vec![camp.clone()], looks(), |_, _| 0.0, deck).unwrap();
            let home = h.camp_slot_home(0, 1).0;
            assert!(near(&home, &[102.5, 50.0, 0.0]), "{home:?}");
        }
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
        camps::spawn(
            &mut h,
            vec![site, patrol],
            looks(),
            |_, _| 0.0,
            |_, _, _| Ok(0.0),
        )
        .unwrap();
        assert!(h.camp_asleep(0) && h.camp_asleep(1));
        assert_eq!(h.mobs().count(), 0, "asleep camps hold zero Mob entries");
        assert!(
            h.fight().units().is_empty(),
            "asleep camps hold zero Fight units"
        );

        let patrol_before = h.patrol(1).unwrap().at;
        for _ in 0..100 {
            h.tick();
        }
        assert_eq!(h.mobs().count(), 0);
        assert_eq!(
            h.patrol(1).unwrap().at,
            patrol_before,
            "sleeping patrol must stay completely static"
        );
        assert_eq!(
            crate::far_life::spot_slot(&h, 1, 0).2,
            0.0,
            "sleeping patrol far body must report zero speed"
        );

        // Player arrives within WAKE_M (outside aggro radius): both materialize and resume.
        h.join("Ava", [80.0, 0.0, 0.0], 0.0);
        for _ in 0..20 {
            h.tick();
        }
        assert!(!h.camp_asleep(0) && !h.camp_asleep(1));
        assert_eq!(h.mobs().count(), 2);
        let site_mob = h.mobs().find(|m| m.camp == 0).unwrap();
        assert!(site_mob.life.is_some(), "woken site camp settles its life");
        assert!(
            super::flat::dist(h.patrol(1).unwrap().at, patrol_before) > 0.5,
            "woken patrol resumes walking"
        );
    }

    #[test]
    fn lazy_camps_allocate_zero_units_upfront_and_dematerialize_cleanly() {
        let mut base: Camp = serde_json::from_str(
            r#"{ "id": "wild", "name": "Wild", "at": [0.0, 0.0],
                 "mobs": [ { "creature": "grey_timber_wolf", "level": 5 },
                           { "creature": "grey_timber_wolf", "level": 5, "at": [2.0, 0.0] } ] }"#,
        )
        .unwrap();
        base.sleeps = true;
        let all: Vec<Camp> = (0..500)
            .map(|i| {
                let mut c = base.clone();
                c.id = format!("wild_{i}");
                c.at = [(i as f32) * 400.0, 0.0];
                c
            })
            .collect();
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        camps::spawn(&mut h, all, looks(), |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
        assert_eq!(h.camps().len(), 500);
        assert_eq!(
            h.fight().units().len(),
            0,
            "0 Fight::units before any player arrives"
        );
        assert_eq!(
            h.mobs().count(),
            0,
            "0 Host::mobs before any player arrives"
        );

        // Player arrives far from all camps -> still 0 mobs.
        let me = h.join("Ava", [-1000.0, 0.0, 0.0], 0.0);
        h.tick();
        assert_eq!(h.mobs().count(), 0);
        assert_eq!(h.fight().units().len(), 1, "only the player unit exists");

        // Walk near camp 10 (at x = 4000) -> only camp 10 materializes.
        h.put_player(me, [4050.0, 0.0, 0.0], 0.0);
        h.tick();
        assert_eq!(h.mobs().count(), 2);
        assert!(h.mobs().all(|m| m.camp == 10));
        assert_eq!(h.camps_awake(), (1, 500));

        // Walk away from all 500 camps -> camp 10 dematerializes back to 0 live Host::mobs.
        h.put_player(me, [-1000.0, 0.0, 0.0], 0.0);
        h.tick();
        assert_eq!(h.mobs().count(), 0);
        assert_eq!(h.camps_awake(), (0, 500));
        assert_awake_sync(&h);
    }

    #[test]
    fn sequential_camps_recycle_exact_unit_slots_with_clean_combat_state() {
        let mut all = Vec::new();
        for (id, x, creature, lvl) in [
            ("camp_a", 0.0, "redjaw_scout", 3),
            ("camp_b", 1000.0, "grey_timber_wolf", 6),
            ("camp_c", 2000.0, "razorback_boar", 9),
        ] {
            let mut c: Camp = serde_json::from_str(&format!(
                r#"{{ "id": "{id}", "name": "{id}", "at": [{x}, 0.0],
                     "mobs": [ {{ "creature": "{creature}", "level": {lvl} }},
                               {{ "creature": "{creature}", "level": {lvl}, "at": [2.0, 0.0] }} ] }}"#
            ))
            .unwrap();
            c.sleeps = true;
            all.push(c);
        }
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        camps::spawn(&mut h, all, looks(), |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
        let me = h.join("Ava", [-1000.0, 0.0, 0.0], 0.0);

        for (camp_idx, x, expected_creature, expected_lvl) in [
            (0usize, 50.0f32, "redjaw_scout", 3u32),
            (1, 1050.0, "grey_timber_wolf", 6),
            (2, 2050.0, "razorback_boar", 9),
        ] {
            h.put_player(me, [x, 0.0, 0.0], 0.0);
            h.tick();
            assert_eq!(h.mobs().count(), 2);
            // 1 player + at most 2 recycled mob slots = 3 total Fight units!
            assert!(
                h.fight().units().len() <= 3,
                "Fight::units grew past peak concurrent mobs: {}",
                h.fight().units().len()
            );
            for m in h.mobs() {
                assert_eq!(m.camp, camp_idx);
                assert_eq!(m.creature, expected_creature);
                assert_eq!(m.level, expected_lvl);
                let fu = h.fight().unit(m.unit);
                assert!(fu.alive());
                assert!(!fu.engaged());
                assert!(!fu.has_threat());
                assert!((fu.hp() - fu.sheet().max_hp).abs() < 1e-3);
            }
            // Leave camp so it dematerializes back to the free pool.
            h.put_player(me, [x + 500.0, 0.0, 0.0], 0.0);
            h.tick();
            assert_eq!(h.mobs().count(), 0);
        }
    }

    #[test]
    fn tombstone_respawn_timers_survive_dematerialize_save_and_restore() {
        let make_host = || {
            let mut c: Camp = serde_json::from_str(
                r#"{ "id": "wolf_den", "name": "Wolf den", "at": [0.0, 0.0],
                     "mobs": [ { "creature": "grey_timber_wolf", "level": 5 },
                               { "creature": "grey_timber_wolf", "level": 5, "at": [2.0, 0.0] } ] }"#,
            )
            .unwrap();
            c.sleeps = true;
            let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
            camps::spawn(&mut h, vec![c], looks(), |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
            h
        };

        let mut h = make_host();
        let me = h.join("Ava", [50.0, 0.0, 0.0], 0.0);
        h.tick();
        assert_eq!(h.mobs().count(), 2);

        // Kill slot 0 and remove any lootable corpse so camp can dematerialize immediately.
        let u0 = h.mobs().find(|m| m.variant == 0).unwrap().unit;
        let hp = h.fight().unit(u0).hp();
        h.fight_mut_for_test()
            .harm(u0, hp + 10.0, solvane_rules::Cause::Swing);
        h.tick();
        h.corpses.remove(&u0);

        // Walk away: camp dematerializes and records slot 0's tombstone timer.
        h.put_player(me, [500.0, 0.0, 0.0], 0.0);
        h.tick();
        assert_eq!(h.mobs().count(), 0);
        assert!(h.camp_slot_dead(0, 0), "slot 0 tombstone must be recorded");
        assert!(!h.camp_slot_dead(0, 1));

        // Save while 0 mobs are materialized: WorldSave still contains slot 0!
        let save = h.world_save(WorldSave::new("t", "t", 0), 0.0, 0, "t");
        assert_eq!(save.dead.len(), 1);
        assert_eq!(save.dead[0].camp, "wolf_den");
        assert_eq!(save.dead[0].slot, 0);
        assert!(save.dead[0].respawn_in_s > 10.0);

        // Load into a fresh Host (0 camps materialized) and restore_world.
        let mut h2 = make_host();
        assert_eq!(h2.mobs().count(), 0);
        assert_eq!(h2.restore_world(&save), 1);
        assert_eq!(
            h2.mobs().count(),
            0,
            "restore_world does not materialize asleep camps"
        );

        // Walk near camp BEFORE respawn expires -> only slot 1 spawns!
        let me2 = h2.join("Ava", [50.0, 0.0, 0.0], 0.0);
        h2.tick();
        assert_eq!(h2.mobs().count(), 1, "dead slot 0 must stay dead on wake");
        assert_eq!(h2.mobs().next().unwrap().variant, 1);

        // Advance host time past slot 0's tombstone timer -> slot 0 materializes alive!
        let due = h2.dead_timers[&("wolf_den".into(), 0)];
        h2.tick = ((due + 1.0) * super::super::TICK_HZ).ceil() as u64;
        h2.tick();
        assert_eq!(
            h2.mobs().count(),
            2,
            "expired tombstone must materialize alive"
        );
        assert!(h2
            .mobs()
            .all(|m| !m.gone && h2.fight().unit(m.unit).alive()));
        let _ = me2;
    }

    #[test]
    fn fixture_actor_unbinds_and_rebinds_across_sleep_and_slot_recycling() {
        let mut keeper_camp: Camp = serde_json::from_str(
            r#"{ "id": "abbey_boss", "name": "Abbey", "at": [0.0, 0.0],
                 "mobs": [ { "creature": "abbot_veyn", "level": 35 } ] }"#,
        )
        .unwrap();
        keeper_camp.sleeps = true;
        let mut other_camp: Camp = serde_json::from_str(
            r#"{ "id": "wolf_camp", "name": "Wolves", "at": [1000.0, 0.0],
                 "mobs": [ { "creature": "grey_timber_wolf", "level": 5 } ] }"#,
        )
        .unwrap();
        other_camp.sleeps = true;

        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        camps::spawn(
            &mut h,
            vec![keeper_camp, other_camp],
            looks(),
            |_, _| 0.0,
            |_, _, _| Ok(0.0),
        )
        .unwrap();
        let me = h.join("Ava", [50.0, 0.0, 0.0], 0.0);
        h.tick();
        let abbot_u1 = h.mobs().find(|m| m.creature == "abbot_veyn").unwrap().unit;

        // Leave abbey -> abbot dematerializes and unbinds cleanly; walk to wolves -> same slot recycled.
        h.put_player(me, [1050.0, 0.0, 0.0], 0.0);
        h.tick();
        let wolf_u = h
            .mobs()
            .find(|m| m.creature == "grey_timber_wolf")
            .unwrap()
            .unit;
        assert_eq!(wolf_u, abbot_u1, "wolf reused the abbot's parked slot");
        // Verify ticking mechanisms does not treat the wolf as the abbot or panic.
        h.tick();

        // Return to abbey -> abbot re-materializes and re-binds cleanly.
        h.put_player(me, [50.0, 0.0, 0.0], 0.0);
        h.tick();
        let abbot_u2 = h.mobs().find(|m| m.creature == "abbot_veyn").unwrap().unit;
        assert_eq!(abbot_u2, abbot_u1);
        assert!(h.fight().unit(abbot_u2).alive());
    }
}
