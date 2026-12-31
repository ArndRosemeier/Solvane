//! Factions acting in the world (`data/factions.json`, `ai.json` →
//! `factions`): a faction's mobs meet a player by the player's standing
//! with it (attack, warn, watch, ignore, aid), mobs of enemy factions fight
//! each other on sight, and kills move standing.
//!
//! Each faction is a team in the fight ([`Fight::set_team`]); two teams
//! feud when either faction lists the other among its enemies. Mobs without
//! a faction are team 0 and attack players as they always did.

use super::{Event, Host, Mob, PlayerId};
use solvane_base::flat;
use solvane_rules::society::Guards;
use solvane_rules::world_rules::LifeAct;
use solvane_rules::{Fight, Rules, UnitId};
use std::collections::BTreeMap;

/// Mutate only via Host::change_standing. Keep the existing wire map.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub(crate) struct Standings(BTreeMap<String, f32>);

impl super::Kit {
    /// Quest sponsors use lasting reputation. A temporary disguise does not
    /// change a character's identity or unlock class and faction stories.
    pub fn quest_access(&self, day: u64) -> solvane_rules::quests::Access<'_> {
        solvane_rules::quests::Access {
            day,
            class: &self.class,
            race: &self.race,
            level: self.level,
            standing: Some(&self.standing.0),
        }
    }
}

impl Standings {
    pub(super) fn from_save(save: &solvane_rules::save::CharacterSave) -> Self {
        Self(save.standing.clone())
    }

    pub(super) fn write_to(&self, save: &mut solvane_rules::save::CharacterSave) {
        save.standing.clone_from(&self.0);
    }
}

/// The alliance of monsters and outlaws (`factions.json` alliances): foes
/// of every town's watch.
const MONSTERS: &str = "monsters";

/// A guard this near its post (m) is at it.
pub(super) const WATCH_AT_POST_M: f32 = 0.8;

/// How far a town guard sees a foe come in, as a share over `feud_radius`.
const WATCH_SIGHT: f32 = 1.6;

/// Guards and feuding factions keep to the floor they stand on: a foe more
/// than this many metres above or below is on another floor (the sewers and
/// vaults under Cinderwick lie 15 m and more below its market), which they
/// can neither reach nor rightly see through the paving.
const FLOOR_M: f32 = 8.0;

/// Whether two feet stand on the same floor (see `FLOOR_M`).
pub(super) fn same_floor(a: [f32; 3], b: [f32; 3]) -> bool {
    (a[1] - b[1]).abs() <= FLOOR_M
}

/// How a unit stands to a player (the colour of the sign on a target).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    Hostile,
    Wary,
    Calm,
    Friend,
}

/// Every faction's fight team (1, 2, ...; 0 is "no faction"), with the
/// feuds between them set on `fight`.
pub(super) fn teams(rules: &Rules, fight: &mut Fight) -> BTreeMap<String, u16> {
    let fx = &rules.factions.factions;
    let teams: BTreeMap<String, u16> = fx
        .iter()
        .enumerate()
        .map(|(i, f)| (f.id.clone(), i as u16 + 1))
        .collect();
    for f in fx {
        for e in &f.enemies {
            fight.set_feud(teams[&f.id], teams[e], true);
        }
    }
    teams
}

impl Host {
    /// The fight team of faction `faction` (0: none).
    pub(super) fn team_of(&self, faction: Option<&str>) -> u16 {
        faction
            .and_then(|f| self.teams.get(f))
            .copied()
            .unwrap_or(0)
    }

    /// `who`'s standing with `faction` now.
    pub fn standing_of(&self, who: PlayerId, faction: &str) -> f32 {
        let Some(p) = self.players.get(&who) else {
            return 0.0;
        };
        let v = p.kit.standing.0.get(faction).copied().unwrap_or(0.0);
        // Under a Racial Illusion the faction sees the shown people.
        match p.disguise(self.rules) {
            Some(shown) => (self.rules)
                .illusion_standing(&p.kit.race, shown, faction, v)
                .unwrap_or(v),
            None => v,
        }
    }

    /// Fills in the standing a kit has no number for yet (a demo kit, an old
    /// save, a faction added since) from its people and class.
    pub(super) fn fill_standing(rules: &Rules, kit: &mut super::Kit) -> Result<(), String> {
        for f in &rules.factions.factions {
            if !kit.standing.0.contains_key(&f.id) {
                let v = rules
                    .starting_standing(&kit.race, &kit.class, None, &f.id)
                    .map_err(|e| e.to_string())?;
                kit.standing.0.insert(f.id.clone(), v);
            }
        }
        Ok(())
    }

    /// How mob `m` meets player `who`: by the player's standing with its
    /// faction; a mob without one attacks.
    pub fn guards_toward(&self, m: &Mob, who: PlayerId) -> Guards {
        if self.is_captive(m.unit) {
            return Guards::Ignore;
        }
        match self.side_calm(m.unit) {
            Some(false) => Guards::Attack,
            Some(true) => Guards::Ignore,
            None => self.guards_of(m.faction.as_deref(), m.feet, who),
        }
    }

    fn guards_of(&self, faction: Option<&str>, feet: [f32; 3], who: PlayerId) -> Guards {
        if let Some(guards) = self.front_guards(faction, feet, who) {
            return guards;
        }
        match faction {
            Some(f) => self.rules.tier_of(self.standing_of(who, f)).guards,
            None => Guards::Attack,
        }
    }

    /// How unit `unit` stands to player `who`, for the colour of the sign on
    /// a target: players are friends; a mob fighting a player is hostile; a
    /// wild animal is calm until it fights; a faction's mob meets `who` by
    /// their standing (attack: hostile, warn: wary, aid: friend, else calm).
    pub fn stance(&self, unit: UnitId, who: PlayerId) -> Stance {
        let Some(m) = self.mobs.get(&unit) else {
            return Stance::Friend;
        };
        let u = self.fight.unit(unit);
        let on_player = u
            .target()
            .is_some_and(|t| self.fight.unit(t).side() == solvane_rules::Side::Players);
        if u.engaged() && on_player {
            return Stance::Hostile;
        }
        if m.wild.is_some() {
            return Stance::Calm;
        }
        match self.guards_toward(m, who) {
            Guards::Attack => Stance::Hostile,
            Guards::Warn => Stance::Wary,
            Guards::Aid => Stance::Friend,
            Guards::Watch | Guards::Ignore => Stance::Calm,
        }
    }

    /// Whether `unit` is a guard of a town's watch that lets `who` be
    /// (read from its team, which a guest's copy knows too).
    pub fn keeps_watch_for(&self, unit: UnitId, who: PlayerId) -> bool {
        let watch = |f: &String| self.watch_teams.get(f) == Some(&self.fight.unit(unit).team());
        self.mobs.get(&unit).and_then(|m| m.faction.as_ref()).is_some_and(watch)
            && matches!(self.stance(unit, who), Stance::Calm | Stance::Friend)
    }

    /// Whether a mob that sees player `who` (unit `pu`) within its aggro
    /// radius `r` turns on them now. A warning mob warns once, and attacks
    /// one who is still close after `warn_s`.
    pub(super) fn turns_on(
        &mut self,
        mob: UnitId,
        faction: Option<&str>,
        who: PlayerId,
        pu: UnitId,
        r: f32,
    ) -> bool {
        let feet = self.mobs.get(&mob).map_or([f32::MAX; 3], |m| m.feet);
        if let Some(calm) = self.side_calm(mob) {
            return !calm;
        }
        match self.guards_of(faction, feet, who) {
            Guards::Attack => true,
            Guards::Warn => {
                let fa = &self.rules.ai.factions;
                if self.fight.distance(mob, pu) > r * fa.warn_mult {
                    return false;
                }
                let now = self.time_s();
                match self.warned.get(&(mob, pu)) {
                    Some(since) => now - since >= fa.warn_s,
                    None => {
                        self.warned.insert((mob, pu), now);
                        self.emit(Event::Warned { unit: mob, who });
                        false
                    }
                }
            }
            Guards::Watch | Guards::Ignore | Guards::Aid => false,
        }
    }

    /// Warnings of players who walked away again are forgotten.
    pub(super) fn forget_warnings(&mut self) {
        let fa = &self.rules.ai.factions;
        let keep_m = fa.feud_radius.max(30.0);
        let fight = &self.fight;
        self.warned.retain(|(mob, pu), _| {
            let mu = fight.unit(*mob);
            mu.alive() && !mu.engaged() && fight.distance(*mob, *pu) <= keep_m
        });
    }

    /// The team of `faction`'s town watch: foes of the faction's enemies,
    /// as its people are, and of every monster and outlaw (no faction, or
    /// one of the `monsters` alliance), which the faction's people out on
    /// the land leave alone. Made on first use.
    pub(super) fn watch_team(&mut self, faction: &str) -> u16 {
        if let Some(t) = self.watch_teams.get(faction) {
            return *t;
        }
        let t = (self.teams.len() + self.watch_teams.len()) as u16 + 1;
        // Two factions feud when either names the other an enemy.
        let feud = |a: &str, b: &str| {
            (self.rules.factions.factions.iter()).any(|f| {
                (f.id == a && f.enemies.iter().any(|e| e == b))
                    || (f.id == b && f.enemies.iter().any(|e| e == a))
            })
        };
        // Monsters and outlaws (that alliance) are every watch's foes.
        let outlaw = |f: &str| {
            (self.rules.factions.factions.iter()).any(|x| x.id == f && x.alliance == MONSTERS)
        };
        let mut foes = vec![0u16];
        for (f, team) in &self.teams {
            if f != faction && (feud(f, faction) || outlaw(f)) {
                foes.push(*team);
            }
        }
        for (f, team) in &self.watch_teams {
            if feud(f, faction) {
                foes.push(*team);
            }
        }
        for e in foes {
            self.fight.set_feud(t, e, true);
        }
        super::sides::watched_by(&mut self.fight, t, self.quarrels.len());
        self.watch_teams.insert(faction.to_string(), t);
        t
    }

    /// A town's watch (camps with a `TownWatch`) turns on every foe that
    /// comes into its town, road guards on every one near their road, and that a guard sees within `watch_sight`: a
    /// monster, a mob of an enemy faction. Wild animals (the game moves
    /// them) are let be.
    pub(super) fn watch_notice(&mut self) {
        if self.watch_teams.is_empty() {
            return;
        }
        let sight = self.rules.ai.factions.feud_radius * WATCH_SIGHT;
        // At its post and at peace a guard stands watch (its life map's
        // `watch` stance), not in its weapon's fighting stance.
        let units: Vec<UnitId> = self
            .mobs.awake()
            .iter()
            .copied()
            .filter(|u| {
                self.mobs
                    .get(u)
                    .and_then(|m| self.camps.get(m.camp))
                    .is_some_and(|c| c.watch.is_some())
            })
            .collect();
        for u in units {
            let busy = self.fight.unit(u).engaged() || !self.fight.unit(u).alive();
            let m = self.mobs.get_mut(&u).expect("listed");
            let at_post = flat::dist(m.feet, m.home) < WATCH_AT_POST_M;
            m.act = if !busy && !m.returning && !m.gone() && at_post {
                LifeAct::Watch
            } else {
                LifeAct::Idle
            };
        }
        let guards: Vec<(UnitId, [f32; 3], usize)> = self
            .mobs.awake()
            .iter()
            .filter_map(|u| {
                let m = self.mobs.get(u)?;
                self.camps.get(m.camp).filter(|c| c.is_watch())?;
                let fu = self.fight.unit(m.unit);
                (fu.alive() && !fu.engaged() && !fu.charmed() && !m.returning && !m.gone())
                    .then_some((m.unit, m.feet, m.camp))
            })
            .collect();
        let mut pulls = vec![];
        for (g, at, camp) in guards {
            let inside = |p: [f32; 3]| self.camps[camp].keeps(p);
            let foe = self
                .mobs.awake()
                .iter()
                .filter_map(|u| self.mobs.get(u))
                .filter(|o| {
                    let ou = self.fight.unit(o.unit);
                    o.wild.is_none()
                        && !o.gone()
                        && !o.returning
                        && ou.alive()
                        && !ou.charmed()
                        && inside(o.feet)
                        && flat::dist(o.feet, at) <= sight
                        && same_floor(o.feet, at)
                        && self.fight.foes(g, o.unit)
                        && self.fight.sees(g, o.unit)
                })
                .min_by(|a, b| flat::dist(a.feet, at).total_cmp(&flat::dist(b.feet, at)));
            if let Some(o) = foe {
                pulls.push((g, o.unit));
                if !self.fight.unit(o.unit).engaged() {
                    pulls.push((o.unit, g));
                }
            }
        }
        for (a, b) in pulls {
            self.fight.aggro(a, b);
        }
    }

    /// Mobs of enemy factions, or of the two sides of a place, that see each
    /// other within `feud_radius` fight (the two sides only where a player
    /// hears it); a faction's people with `aid` standing join a nearby
    /// player's fight against the faction's foes.
    pub(super) fn feud_notice(&mut self) {
        let fa = &self.rules.ai.factions;
        let (feud_m, aid_m) = (fa.feud_radius, fa.aid_radius);
        let awake: Vec<(UnitId, u16, [f32; 3], bool)> = self
            .mobs.awake()
            .iter()
            .filter_map(|u| self.mobs.get(u))
            .filter(|m| {
                self.fight.unit(m.unit).team() != 0
                    && !self.keeps_apart(m)
                    && !self.stays_out(m.unit)
                    && m.wild.is_none()
                    && !m.returning
                    && !m.gone()
                    && self.fight.unit(m.unit).alive()
                    // A charmed mob is its charmer's pet: no feud of its own.
                    && !self.fight.unit(m.unit).charmed()
            })
            .map(|m| {
                (
                    m.unit,
                    self.fight.unit(m.unit).team(),
                    m.feet,
                    self.fight.unit(m.unit).engaged(),
                )
            })
            .collect();
        let mut pulls = vec![];
        for (i, a) in awake.iter().enumerate() {
            for b in &awake[i + 1..] {
                if (a.3 && b.3)
                    || a.1 == b.1
                    || flat::dist(a.2, b.2) > feud_m
                    || !same_floor(a.2, b.2)
                    || !self.fight.foes(a.0, b.0)
                    || !self.fight.sees(a.0, b.0)
                    || self.gate_between(a.2, b.2)
                    || (self.side_of(a.0).is_some() && !self.heard(a.2) && !self.mobs.get(&a.0).is_some_and(|m| self.on_its_way(m.camp)))
                {
                    continue;
                }
                pulls.push((a.0, b.0));
                pulls.push((b.0, a.0));
            }
        }
        // Aid: people of a faction come to a player fighting its foes.
        let players: Vec<(PlayerId, UnitId, [f32; 3])> = self
            .players
            .iter()
            .filter(|(_, p)| p.dead_since.is_none() && self.fight.unit(p.unit).engaged())
            .map(|(w, p)| (*w, p.unit, p.feet))
            .collect();
        for (who, pu, at) in players {
            for &unit in self.mobs.awake() {
                let m = &self.mobs[&unit];
                let u = self.fight.unit(m.unit);
                if m.faction.is_none()
                    || m.wild.is_some()
                    || m.returning
                    || m.gone()
                    || !u.alive()
                    || u.engaged()
                    || flat::dist(m.feet, at) > aid_m
                    || self.guards_toward(m, who) != Guards::Aid
                {
                    continue;
                }
                // The player's foes that are this mob's foes too.
                let foe = self
                    .mobs.awake()
                    .iter()
                    .filter_map(|o| self.mobs.get(o))
                    .find(|o| {
                        let ou = self.fight.unit(o.unit);
                        ou.alive()
                            && ou.engaged()
                            && ou.target() == Some(pu)
                            && self.fight.foes(m.unit, o.unit)
                            && o.unit != m.unit
                    });
                if let Some(o) = foe {
                    pulls.push((m.unit, o.unit));
                }
            }
        }
        for (a, b) in pulls {
            self.fight.aggro(a, b);
        }
    }

    /// Faction reactions and local bounties go to everyone sharing the kill.
    pub(super) fn kill_standing(&mut self, credit: &super::items::KillCredit) {
        let Some(m) = self.mobs.get(&credit.unit()) else {
            return;
        };
        // Use the spawn site, so pulling across a border cannot switch sponsors.
        let zone = self.world_map.as_ref().map_or(self.region(), |map| {
            map.region_at([m.home[0], m.home[2]]).id.as_str()
        });
        // Nobody's standing hangs on the two sides of a place.
        let faction = m.faction.as_deref().filter(|_| self.side_of(m.unit).is_none());
        let changes = match self
            .rules
            .kill_standing(faction, m.rank, &m.creature, zone)
        {
            Ok(changes) => changes,
            Err(e) => {
                crate::glog!("solvane: standing for a slain {}: {e}", m.creature);
                return;
            }
        };
        for &who in credit.sharers() {
            self.change_standing(who, &changes);
        }
    }

    /// Apply both quest and kill ripples here. Report only the change that fit.
    pub(super) fn change_standing(&mut self, who: PlayerId, changes: &[(String, f32)]) {
        let (lo, hi) = (self.rules.factions.range.min, self.rules.factions.range.max);
        for (f, by) in changes {
            let Some(p) = self.players.get_mut(&who) else {
                return;
            };
            let v = p.kit.standing.0.entry(f.clone()).or_insert(0.0);
            let was = *v;
            *v = (*v + by).clamp(lo, hi);
            let by = *v - was;
            if by != 0.0 {
                self.emit(Event::Standing {
                    who,
                    faction: f.clone(),
                    by,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Intent, Motion, OpenGround, TICK_HZ};
    use crate::encounters::TownWatch;
    use super::*;
    use solvane_rules::society::FactionEvent;
    
    

    use solvane_rules::test_rules as rules;

    fn host() -> Host {
        Host::new(rules(), OpenGround, "Downs", vec![])
    }

    /// Moves every mob as its orders say, as Engine would.
    fn carry_out(h: &mut Host) {
        let dt = 1.0 / TICK_HZ;
        let units: Vec<UnitId> = h.mobs().map(|m| m.unit).collect();
        for u in units {
            if let Some(o) = h.mob_order(u, dt) {
                let m = h.mob(u).unwrap();
                let mut f = o.teleport.unwrap_or(m.feet);
                f[0] += o.velocity[0] * dt;
                f[2] += o.velocity[2] * dt;
                h.report_mob(u, f, false);
            }
        }
    }

    fn run(h: &mut Host, ticks: usize) {
        for _ in 0..ticks {
            h.tick();
            carry_out(h);
        }
    }

    fn stand(h: &mut Host, who: PlayerId, at: [f32; 3]) {
        h.report_motion(
            who,
            Motion {
                feet: at,
                grounded: true,
                velocity: [0.0; 3],
                ..Default::default()
            },
        );
    }

    /// Every skirmish of the open land has two sides, and they come to blows
    /// by themselves.
    #[test]
    fn a_skirmish_is_two_bands_that_feud() {
        let camps = solvane_base::repo::data().join("areas/camps");
        let files = std::fs::read_dir(camps).unwrap().map(|f| f.unwrap().path());
        let mut seen = 0;
        for path in files.filter(|p| p.file_stem().unwrap().to_string_lossy().starts_with("skirmish_")) {
            let recipe: solvane_areas::life::CampRecipe = solvane_base::files::read_json(&path).unwrap();
            let folk = recipe.mobs.iter().flat_map(|m| std::iter::repeat_n(&m.creature, m.count[1] as usize));
            let mobs: Vec<_> = (folk.enumerate())
                .map(|(i, c)| serde_json::json!({"creature": c, "level": 10, "at": [i % 3 * 4, i / 3 * 4]}))
                .collect();
            let camp = serde_json::json!({"id": recipe.id, "name": recipe.name, "at": [0, 0], "mobs": mobs});
            let mut h = host();
            h.spawn_camps(vec![serde_json::from_value(camp).unwrap()], &|_, _, _| Ok(0.0)).unwrap();
            let sides: std::collections::BTreeSet<_> = h.mobs().map(|m| m.faction.clone()).collect();
            assert_eq!(sides.len(), 2, "{}: {sides:?}", recipe.id);
            let blow = (0..90).any(|_| {
                run(&mut h, TICK_HZ as usize);
                h.take_events().iter().any(|e| matches!(e.event, Event::Fight(solvane_rules::FightEvent::Hit { .. })))
            });
            assert!(blow, "{}: no blow falls in 90 seconds", recipe.id);
            seen += 1;
        }
        assert!(seen > 0);
    }

    #[test]
    fn a_kit_gets_its_starting_standing_and_mobs_take_their_faction_team() {
        let mut h = host();
        let me = h.join("Ava", [0.0; 3], 0.0);
        // A human paladin: the bandits scowl, the Downs' yeomanry is warm.
        assert_eq!(
            h.rules.tier_of(h.standing_of(me, "cliff_bandits")).guards,
            Guards::Attack
        );
        assert!(h.standing_of(me, "valenport_yeomanry") >= 750.0);
        let bandit = h
            .spawn_mob("cliff_bandit_cutthroat", 8, [50.0, 0.0, 0.0], 0.0, 0, 0)
            .unwrap();
        let yeoman = h
            .spawn_mob("valenport_yeoman", 8, [-50.0, 0.0, 0.0], 0.0, 1, 0)
            .unwrap();
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 80.0], 0.0, 2, 0)
            .unwrap();
        assert!(h.fight.foes(bandit, yeoman), "bandits and yeomanry feud");
        assert!(!h.fight.foes(bandit, gnoll) && !h.fight.foes(yeoman, gnoll));
        assert_ne!(h.fight.unit(bandit).team(), 0);
    }

    #[test]
    fn standing_decides_who_attacks_the_player_on_sight() {
        let mut h = host();
        let me = h.join("Ava", [0.0; 3], 0.0);
        let yeoman = h
            .spawn_mob("valenport_yeoman", 9, [0.0, 0.0, 4.0], 180.0, 0, 0)
            .unwrap();
        let bandit = h
            .spawn_mob("cliff_bandit_cutthroat", 9, [60.0, 0.0, 4.0], 180.0, 1, 0)
            .unwrap();
        run(&mut h, 20);
        assert!(
            !h.fight.unit(yeoman).engaged(),
            "a warm yeoman lets the player stand beside him"
        );
        stand(&mut h, me, [60.0, 0.0, 0.0]);
        run(&mut h, 2);
        assert!(h.fight.unit(bandit).engaged(), "a bandit attacks on sight");
    }

    #[test]
    fn a_threatening_faction_warns_first_and_attacks_one_who_stays() {
        let mut h = host();
        let me = h.join("Ava", [0.0; 3], 0.0);
        h.change_standing(
            me,
            &[(
                "valenport_yeomanry".into(),
                -1000.0 - h.standing_of(me, "valenport_yeomanry"),
            )],
        );
        assert_eq!(
            h.rules
                .tier_of(h.standing_of(me, "valenport_yeomanry"))
                .guards,
            Guards::Warn
        );
        let yeoman = h
            .spawn_mob("valenport_yeoman", 9, [0.0, 0.0, 30.0], 180.0, 0, 0)
            .unwrap();
        run(&mut h, 5);
        // Inside the aggro radius but outside the warning distance: nothing.
        stand(&mut h, me, [0.0, 0.0, 19.0]);
        run(&mut h, 5);
        assert!(h.warned.is_empty() && !h.fight.unit(yeoman).engaged());
        // Close: a warning, then an attack after warn_s.
        stand(&mut h, me, [0.0, 0.0, 25.0]);
        h.tick();
        let warned = h
            .recent_events()
            .iter()
            .any(|e| matches!(e.event, Event::Warned { unit, .. } if unit == yeoman));
        assert!(warned, "the yeoman warns");
        assert!(!h.fight.unit(yeoman).engaged());
        let wait = (h.rules.ai.factions.warn_s * TICK_HZ) as usize + 2;
        for _ in 0..wait {
            h.tick();
        }
        assert!(h.fight.unit(yeoman).engaged(), "it attacks one who stays");
    }

    #[test]
    fn enemy_factions_fight_each_other_without_a_player() {
        let mut h = host();
        let yeoman = h
            .spawn_mob("valenport_yeoman", 9, [0.0, 0.0, 0.0], 90.0, 0, 0)
            .unwrap();
        let bandit = h
            .spawn_mob("cliff_bandit_cutthroat", 9, [15.0, 0.0, 0.0], 270.0, 1, 0)
            .unwrap();
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 10.0], 0.0, 2, 0)
            .unwrap();
        h.tick();
        assert!(h.fight.unit(yeoman).engaged() && h.fight.unit(bandit).engaged());
        assert_eq!(h.fight.unit(yeoman).target(), Some(bandit));
        for _ in 0..3000 {
            run(&mut h, 1);
            if !(h.fight.unit(yeoman).alive() && h.fight.unit(bandit).alive()) {
                break;
            }
        }
        let (y, b) = (h.fight.unit(yeoman).alive(), h.fight.unit(bandit).alive());
        assert!(y != b, "one of them won: yeoman {y}, bandit {b}");
        assert!(
            !h.fight.unit(gnoll).engaged() && h.fight.unit(gnoll).alive(),
            "the gnoll was never part of it"
        );
    }

    #[test]
    fn killing_a_bandit_moves_standing_and_allies_come_to_help() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        // Allied with the yeomanry: they aid the player against bandits.
        h.change_standing(
            me,
            &[(
                "valenport_yeomanry".into(),
                1200.0 - h.standing_of(me, "valenport_yeomanry"),
            )],
        );
        let before = (
            h.standing_of(me, "cliff_bandits"),
            h.standing_of(me, "valenport_yeomanry"),
        );
        let bandit = h
            .spawn_mob("cliff_bandit_cutthroat", 6, [0.0, 0.0, 3.0], 180.0, 0, 0)
            .unwrap();
        let yeoman = h
            .spawn_mob("valenport_yeoman", 9, [-10.0, 0.0, -30.0], 0.0, 1, 0)
            .unwrap();
        h.tick();
        assert!(h.fight.unit(bandit).engaged());
        // The yeoman, 30 m off, is too far to see the bandit himself.
        assert!(!h.fight.unit(yeoman).engaged());
        stand(&mut h, me, [-6.0, 0.0, -12.0]);
        h.tick();
        assert!(
            h.fight.unit(yeoman).engaged(),
            "an ally within aid_radius joins the player's fight"
        );
        h.apply_intent(me, Intent::Target(Some(bandit as u32)));
        h.apply_intent(me, Intent::AutoAttack(true));
        let mut t = 0;
        while h.fight.unit(bandit).alive() && t < 4000 {
            let at = h.mob(bandit).unwrap().feet;
            stand(&mut h, me, [at[0], 0.0, at[2] - 1.5]);
            h.tick();
            carry_out(&mut h);
            t += 1;
        }
        assert!(!h.fight.unit(bandit).alive());
        let after = (
            h.standing_of(me, "cliff_bandits"),
            h.standing_of(me, "valenport_yeomanry"),
        );
        assert!(
            after.0 < before.0,
            "bandits like the player less: {before:?} {after:?}"
        );
        assert!(after.1 > before.1, "their enemies like the player more");
        assert!(h
            .recent_events()
            .iter()
            .any(|e| matches!(&e.event, Event::Standing { who, faction, .. } if *who == me && faction == "cliff_bandits")));
    }

    /// A town's watch of one Valenport guard at the town's middle.
    fn watched_town(h: &mut Host) -> UnitId {
        watch_posts(h, false)
    }

    fn watch_posts(h: &mut Host, pair: bool) -> UnitId {
        let mut camp = crate::encounters::Camp {
            id: "watch_valenport".into(),
            name: "The watch".into(),
            at: [0.0, 0.0],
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
            active: vec![],
            named: vec![],
            starter: false,
            window: None,
            crosses: false,
            flies: vec![],
            poses_as: None,
            beat: None,
            lantern: false,
            watch: Some(TownWatch {
                centre: [0.0, 0.0],
                radius: 60.0,
            }),
            perches: Vec::new(),
            roam: Vec::new(),
            mobs: vec![crate::encounters::CampMob {
                creature: "valenport_town_guard".into(),
                level: 40,
                at: [0.0, 0.0],
                yaw_deg: 90.0,
                role: "guard".into(),
                perch_y: None,
                hangs: None,
                statue: None, lies: None,
                from: None,
            }],
        };
        if pair {
            let mut second = camp.mobs[0].clone();
            second.at = [600., 0.];
            camp.mobs.push(second);
        }
        h.spawn_camps(vec![camp], |_, _, _| Ok(0.0)).unwrap();
        h.mobs()
            .find(|m| m.camp == 0 && m.home[0] < 10.)
            .unwrap()
            .unit
    }

    #[test]
    fn local_threats_pay_once_and_pet_kills_report_each_actual_change() {
        use crate::view::{log_line, Tone};
        let senate = "valenport_merchant_senate";
        let guard = "valenport_guard";
        let mut h = Host::new(rules(), OpenGround, "valenport_the_harbor_wards", vec![]);
        let me = h
            .join_as(
                "Shade",
                super::super::Kit::new("necromancer", "umbral", 3),
                [0.; 3],
                0.,
            )
            .unwrap();
        let far = h.join("Far", [500.; 3], 0.);
        let owner = h.player(me).unwrap().unit;
        h.apply_intent(me, Intent::UseAbility("animate_bone_servant".into()));
        h.fight.set_time(4.);
        h.tick();
        let pet = h.fight.pet_of(owner).unwrap();
        for (creature, killer) in [
            ("cliff_bandit_footpad", owner),
            ("restless_bones", pet),
            ("drain_skeleton", pet),
        ] {
            let mob = h
                .spawn_mob(creature, 3, [0.; 3], 0., usize::MAX, 0)
                .unwrap();
            let before = [guard, senate].map(|id| h.standing_of(me, id));
            h.take_events();
            h.reward_kill(mob, killer);
            let events = h.take_events();
            for (id, was) in [guard, senate].into_iter().zip(before) {
                assert_eq!(h.standing_of(me, id) - was, 2.5, "{creature} {id}");
                assert_eq!(
                    events
                        .iter()
                        .filter(|e| matches!(&e.event,
                    Event::Standing { faction, .. } if faction == id))
                        .count(),
                    1
                );
            }
            for e in events {
                if let Event::Standing { faction, by, .. } = &e.event {
                    let (line, tone) = log_line(&h, me, &e.event).unwrap();
                    assert!(line.contains(&rules().faction(faction).unwrap().name));
                    assert!(line.contains(&format!("{by:+}")));
                    assert_eq!(tone, if *by > 0. { Tone::Reward } else { Tone::Taken });
                    assert!(log_line(&h, far, &e.event).is_none());
                }
            }
        }
        let rank = rules().creature("restless_bones").unwrap().rank;
        let away = rules()
            .kill_standing(
                Some("ossuary_court"),
                rank,
                "restless_bones",
                "brambleford_vale",
            )
            .unwrap();
        assert!(!away.iter().any(|(id, _)| id == senate));
        h.change_standing(
            me,
            &[(
                senate.into(),
                rules().factions.range.max - h.standing_of(me, senate) - 0.5,
            )],
        );
        h.take_events();
        h.change_standing(me, &[(senate.into(), 2.5), (senate.into(), 2.5)]);
        let events = h.take_events();
        assert_eq!(events.len(), 1);
        assert!(log_line(&h, me, &events[0].event)
            .unwrap()
            .0
            .contains("+0.5"));
    }

    #[test]
    fn faction_updates_stay_in_the_host_and_keep_the_wire_format() {
        let mut h = host();
        let me = h.join("Wren", [0.0; 3], 0.);
        h.change_standing(me, &[("valenport_guard".into(), -1e6)]);
        let saved = serde_json::to_value(&h.player(me).unwrap().kit).unwrap();
        assert_eq!(
            saved["standing"]["valenport_guard"],
            h.rules.factions.range.min
        );
        let back: super::super::Kit = serde_json::from_value(saved).unwrap();
        assert_eq!(back.standing, h.player(me).unwrap().kit.standing);
        for source in [
            include_str!("host_quests.rs"),
            include_str!("host_bank.rs"),
            include_str!("host_trade.rs"),
            include_str!("faction_ui.rs"),
        ] {
            assert!(!source.contains("kit.standing"));
        }
    }

    #[test]
    fn guard_walk_home_goes_around_a_house_and_stays_at_the_post() {
        use engine::glam::Vec3;
        use engine::prelude::{Place, World};
        use engine::settlement::solids::SolidBox;
        let mut h = host();
        let guard = watched_town(&mut h);
        let mut world = World::new();
        let house = SolidBox {
            center: [0., 2., 9.],
            half: [5., 2.5, 3.],
            yaw_deg: 23.,
            pitch_deg: 0.,
        };
        world
            .add_collider_box(
                Place::new(0., 2., 9.).with_yaw_deg(23.),
                Vec3::new(5., 2.5, 3.),
            )
            .unwrap();
        let walk = crate::nav::WalkMap::town(&[house], |_, _| 0.);
        h.set_walk_map(std::sync::Arc::new(walk), None);
        h.mobs.get_mut(&guard).unwrap().returning = true;
        let mut feet = Vec3::new(0., 0., 18.);
        h.report_mob(guard, feet.to_array(), false);
        let mut went_around = false;
        let dt = 1. / 60.;
        for frame in 0..600 {
            if frame % 3 == 0 {
                h.tick();
            }
            let order = h.mob_order(guard, dt).unwrap();
            assert!(order.teleport.is_none());
            let (next, held) = crate::land::walk_body(
                &world,
                feet,
                order.velocity,
                dt,
                crate::land::BODY_RADIUS_M,
            );
            feet = next;
            went_around |= feet.x.abs() > 4.;
            h.report_mob(guard, feet.to_array(), held);
        }
        let m = h.mob(guard).unwrap();
        assert!(
            went_around && flat::dist(m.feet, m.home) < WATCH_AT_POST_M,
            "{m:?}"
        );
        assert_eq!(h.fight.unit(guard).pos(), m.feet);
        assert_eq!(m.act, LifeAct::Watch);
        assert_eq!(m.speed_mps, 0.);
    }

    #[test]
    fn guard_at_a_distant_post_wakes_and_sleeps_with_nearby_players() {
        let mut h = host();
        let first = watch_posts(&mut h, true);
        let second = h
            .mobs()
            .find(|m| m.camp == 0 && m.unit != first)
            .unwrap()
            .unit;
        let who = h.join("Wren", [1200.0, 0.0, 0.0], 0.0);
        h.let_camps_sleep([0]);
        assert!(h.camp_asleep(0));
        h.put_player(who, [601.0, 0.0, 0.0], 0.0);
        h.tick();
        assert!(!h.camp_asleep(0));
        assert!(h.dozing(first), "distant post must stay asleep");
        assert!(!h.dozing(second));
        h.put_player(who, [1., 0., 0.], 0.);
        h.tick();
        assert!(!h.dozing(first));
        assert!(h.dozing(second));
        h.put_player(who, [1200.0, 0.0, 0.0], 0.0);
        h.tick();
        assert!(h.camp_asleep(0));
        h.put_player(who, [1., 0., 0.], 0.);
        h.tick();
        h.keep_awake(0);
        assert!(!h.dozing(second) && !h.may_sleep(0));
    }

    #[test]
    fn a_town_guard_cuts_down_a_monster_in_town_and_lets_one_outside_be() {
        let mut h = host();
        let guard = watched_town(&mut h);
        let outside = h
            .spawn_mob("redjaw_scout", 9, [90.0, 0.0, 0.0], 0.0, 5, 0)
            .unwrap();
        run(&mut h, 5);
        assert!(
            !h.fight.unit(guard).engaged(),
            "a gnoll out on the land is not the watch's"
        );
        let inside = h
            .spawn_mob("redjaw_scout", 9, [20.0, 0.0, 0.0], 0.0, 6, 0)
            .unwrap();
        run(&mut h, 2);
        assert!(
            h.fight.unit(guard).engaged(),
            "the guard turns on the gnoll in town"
        );
        assert_eq!(h.fight.unit(guard).target(), Some(inside));
        assert!(h.fight.unit(inside).engaged(), "and the gnoll fights back");
        assert!(!h.fight.unit(outside).engaged());
        // Out on the land the guard's faction leaves gnolls alone.
        let yeoman = h
            .spawn_mob("valenport_yeoman", 9, [0.0, 0.0, 300.0], 0.0, 7, 0)
            .unwrap();
        assert!(!h.fight.foes(yeoman, outside));
    }

    #[test]
    fn a_guard_at_peace_is_no_red_name_until_it_turns_on_the_newcomer() {
        use crate::bodies::Con;
        let mut h = host();
        let guard = watched_town(&mut h);
        let who = h.join_as("Ava", super::super::Kit::new("warrior", "human", 1), [2., 0., 0.], 0.).unwrap();
        assert_eq!(Con::seen(&h, who, 1, guard), Con::Watch);
        let me = h.player(who).unwrap().unit;
        h.fight.harm_from(Some(me), guard, 1., solvane_rules::Cause::Swing);
        h.fight.aggro(guard, me);
        assert_eq!(Con::seen(&h, who, 1, guard), Con::Red);
        let gnoll = h.spawn_mob("redjaw_scout", 9, [90., 0., 0.], 0., 5, 0).unwrap();
        assert_eq!(Con::seen(&h, who, 1, gnoll), Con::Red);
    }

    #[test]
    fn a_town_guard_leaves_the_monsters_in_the_sewers_below_alone() {
        let mut h = host();
        let guard = watched_town(&mut h);
        // Right under the market, in the sewers: not the watch's.
        let below = h
            .spawn_mob("redjaw_scout", 9, [6.0, -18.0, 0.0], 0.0, 5, 0)
            .unwrap();
        // As a camp in a dungeon is (its `y` in the encounters file).
        h.mobs.get_mut(&below).unwrap().underground = true;
        run(&mut h, 5);
        assert!(
            !h.fight.unit(guard).engaged() && !h.fight.unit(below).engaged(),
            "the guard chases nothing it cannot reach"
        );
        // Up the steps and onto the street it is.
        let up = h
            .spawn_mob("redjaw_scout", 9, [12.0, 3.0, 0.0], 0.0, 6, 0)
            .unwrap();
        run(&mut h, 2);
        assert_eq!(h.fight.unit(guard).target(), Some(up));
        assert!(!h.fight.unit(below).engaged());
    }

    #[test]
    fn every_new_character_can_pass_their_actual_watch_and_road_patrols() {
        let r = rules();
        let root = solvane_base::repo::game();
        let starts =
            solvane_areas::destinations::Starts::load(&root.join("../data"), "veridia").unwrap();
        let towns = crate::townsfolk::FolkSpec::load(&root).unwrap();
        for starts in [starts.clone().regional(), starts] {
            for people in r.races.keys() {
                let town = starts.of(people).unwrap().place.as_deref().unwrap();
                let guard = &towns.watch[town].creature;
                let mut defenders = vec![guard.as_str()];
                match town {
                    "valenport" => {
                        defenders.extend(["yeomanry_watchman", "valenport_yeoman", "yeoman_bowman"])
                    }
                    "oakhaven" => defenders.extend(["pineward_ranger", "oakhaven_militiaman"]),
                    "brambleford" => defenders.extend(["shire_warden", "shire_warden_bowman"]),
                    "grom_vash" => defenders.extend([
                        "iron_tusk_outrider",
                        "iron_tusk_bowman",
                        "iron_tusk_war_shaman",
                        "iron_tusk_war_drummer",
                    ]),
                    "cinderwick" | "solkara" => {} // Only the local watch patrols these markets.
                    _ => panic!("check the roads around new start {town}"),
                }
                for class in r.classes_of(people).unwrap() {
                    for deity in r.deities_of(people, class).unwrap() {
                        for &creature in &defenders {
                            let faction = r.creature(creature).unwrap().faction.as_deref().unwrap();
                            let v = r
                                .starting_standing(people, class, deity.as_deref(), faction)
                                .unwrap();
                            assert!(
                                matches!(
                                    r.tier_of(v).guards,
                                    Guards::Watch | Guards::Ignore | Guards::Aid
                                ),
                                "{people} {class} {deity:?} starts at {v} with {creature} near {town}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn human_necromancers_can_pass_the_watch_until_they_earn_hostility() {
        check_necromancer("human");
    }

    #[test]
    fn umbral_necromancers_can_pass_the_watch_until_they_earn_hostility() {
        check_necromancer("umbral");
    }

    fn check_necromancer(people: &str) {
        use super::super::Publisher;
        use solvane_rules::data::Rank;
        use solvane_rules::save::{Body, Look, NewCharacter};

        let r = rules();
        let gods = r.deities_of(people, "necromancer").unwrap();
        assert!(!gods.is_empty());
        for deity in gods {
            let character = NewCharacter {
                name: "Lorenzo".into(),
                people: people.into(),
                class: "necromancer".into(),
                deity,
                look: Look {
                    body: Body::F,
                    height_m: 1.75,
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
            let save = r.new_character(&character, "test", 1).unwrap();
            let mut h = host();
            let other = h.join("Ava", [400.0, 0.0, 0.0], 0.0);
            let who = h.join_saved(&save, [0.0, 0.0, 3.0], 0.0).unwrap();
            let guards = [
                watched_town(&mut h),
                h.spawn_mob("yeomanry_watchman", 40, [1.0, 0.0, 0.0], 0.0, 1, 0)
                    .unwrap(),
                h.spawn_mob("valenport_yeoman", 9, [2.0, 0.0, 0.0], 0.0, 2, 0)
                    .unwrap(),
            ];
            run(&mut h, 2);
            for id in guards {
                assert_eq!(
                    h.guards_toward(h.mob(id).unwrap(), who),
                    Guards::Watch,
                    "{:?} at {id}",
                    character.deity
                );
                assert!(!h.fight.unit(id).engaged());
            }

            let mut publisher = Publisher::new();
            let snap = publisher.snapshot(&h, 0.0);
            let mut guest =
                Host::from_snapshot(r, OpenGround, "Downs", vec![], None, &snap, who).unwrap();
            let factions = ["valenport_guard", "valenport_yeomanry"];
            for f in factions {
                assert_eq!(h.standing_of(who, f), save.standing[f]);
                assert_eq!(guest.standing_of(who, f), save.standing[f]);
            }
            for f in factions {
                let losses = r
                    .standing_changes(f, FactionEvent::Kill(Rank::Veteran))
                    .unwrap();
                for _ in 0..100 {
                    if r.tier_of(h.standing_of(who, f)).guards == Guards::Attack {
                        break;
                    }
                    h.change_standing(who, &losses);
                }
            }
            h.notice();
            for id in guards {
                assert_eq!(h.fight.unit(id).target(), Some(h.player(who).unwrap().unit));
            }
            // Standing must also arrive without any log events on the wire.
            guest
                .apply_tick(&publisher.tick(&h, &[], 0.0), who)
                .unwrap();
            for f in factions {
                assert_eq!(guest.standing_of(who, f), h.standing_of(who, f));
                assert_eq!(r.tier_of(guest.standing_of(who, f)).guards, Guards::Attack);
                assert_eq!(guest.standing_of(other, f), h.standing_of(other, f));
                assert_ne!(guest.standing_of(other, f), guest.standing_of(who, f));
            }
        }
    }

    #[test]
    fn a_town_guard_meets_players_by_their_standing() {
        let mut h = host();
        let guard = watched_town(&mut h);
        let me = h.join("Ava", [0.0, 0.0, 6.0], 0.0);
        run(&mut h, 20);
        assert!(
            !h.fight.unit(guard).engaged(),
            "a human the Guard likes walks past"
        );
        h.change_standing(
            me,
            &[(
                "valenport_guard".into(),
                -1500.0 - h.standing_of(me, "valenport_guard"),
            )],
        );
        assert_eq!(
            h.rules.tier_of(h.standing_of(me, "valenport_guard")).guards,
            Guards::Attack
        );
        run(&mut h, 2);
        assert!(
            h.fight.unit(guard).engaged(),
            "one the Guard hates is attacked on sight"
        );
    }
}
