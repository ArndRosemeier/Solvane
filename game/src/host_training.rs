//! The training dummy (`mobs.json` `training_dummy`) and the test bench round
//! it that the ability sweep uses (`SOLVANE_DEMO=abilities`,
//! `ability_sweep.rs`). A dummy stands where it was put: it never notices
//! anyone, walks, fights back, gives up or heals by itself, and a kill pays
//! nothing. The `bench_*` calls set a scene up for the next try; none of them
//! is a game rule.

use super::{items::sheet_for, items::starting_inventory, Event, Host, Mob};
use crate::intent::PlayerId;
use solvane_rules::data::{Resource, StatusDef};
use solvane_rules::fight::Cause;
use solvane_rules::sheet::TRAINING_DUMMY;
use solvane_rules::UnitId;

impl Mob {
    /// A training dummy: the host leaves it alone (no notice, leash or reward).
    pub fn training(&self) -> bool {
        self.creature == TRAINING_DUMMY
    }
}

impl Host {
    /// A training dummy of `level` standing at `at`, facing `yaw_deg`.
    pub fn spawn_training_dummy(
        &mut self,
        at: [f32; 3],
        yaw_deg: f32,
        level: u32,
    ) -> Result<UnitId, String> {
        let unit = self.spawn_mob(TRAINING_DUMMY, level, at, yaw_deg, usize::MAX, 0)?;
        // The fight never moves it or picks anything for it to do.
        self.fight.set_controlled(unit, true);
        Ok(unit)
    }

    /// Whether `unit` is a training dummy.
    pub fn is_training_dummy(&self, unit: UnitId) -> bool {
        self.mobs.get(&unit).is_some_and(Mob::training)
    }

    /// A dummy back as it was put down: no longer anyone's pet, up again if
    /// it fell, every status gone, out of combat, at its place. `full`: its
    /// health whole again too (between rounds; a dummy never heals itself).
    pub fn bench_reset_dummy(&mut self, unit: UnitId, full: bool) {
        let Some(m) = self.mobs.get(&unit) else {
            return;
        };
        let home = m.home;
        if let Some(owner) = self.fight.unit(unit).owner() {
            self.fight.release_pet(owner);
        }
        let fell = !self.fight.unit(unit).alive();
        if fell {
            self.fight.revive(unit, 1.0);
        }
        self.fight.clear_statuses(unit);
        self.fight.disengage(unit);
        if full || fell {
            self.fight.refill(unit);
        }
        self.fight.set_pos(unit, home);
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.dead_since = None;
            m.gone = false;
            m.returning = false;
            m.feet = home;
            m.yaw_deg = m.home_yaw;
        }
        self.respawned.push(unit);
        if fell {
            self.emit(Event::MobSpawned { unit });
        }
        self.drain_fight();
    }

    /// `who` ready for the next try of `ability`: no statuses, no cooldowns,
    /// health and every pool whole (see [`Host::bench_pools`]).
    pub fn bench_ready(&mut self, who: PlayerId, ability: &str) {
        let Some(unit) = self.players.get(&who).map(|p| p.unit) else {
            return;
        };
        if self.players[&who].dead_since.is_some() {
            self.bench_raise(who);
        }
        // A gravestone the last ability left (Summon Remains) goes back.
        self.recover_stone(who, solvane_rules::death::Recover::WalkBack, 0.0);
        self.fight.clear_statuses(unit);
        self.fight.clear_cooldowns(unit);
        self.fight.refill(unit);
        self.bench_pools(who, ability);
    }

    /// Every doorway open for a time (portal spells, home stones) closes now.
    pub fn bench_close_doors(&mut self) {
        self.shut_timed_doors();
    }

    /// `who`'s pet, if any, is told to stay and stands at `at`.
    pub fn bench_park_pet(&mut self, who: PlayerId, at: [f32; 3]) {
        let Some(unit) = self.players.get(&who).map(|p| p.unit) else {
            return;
        };
        let Some(pet) = self.fight.pet_of(unit) else {
            return;
        };
        self.fight
            .command_pet(unit, solvane_rules::fight::PetCommand::Stay);
        self.fight.set_pos(pet, at);
        self.drain_fight();
    }

    /// The pools that fill in a fight (focus, zeal, charges) hold what
    /// `ability` costs and half of their room again: enough to pay, room to
    /// show a gain.
    pub fn bench_pools(&mut self, who: PlayerId, ability: &str) {
        let Some(unit) = self.players.get(&who).map(|p| p.unit) else {
            return;
        };
        let level = self.players[&who].kit.level;
        let costs: Vec<(Resource, f32)> = (self.fight.unit(unit).ability(ability))
            .map(|ab| {
                (ab.costs.iter())
                    .map(|c| {
                        let c = self.rules.combat.cost_at(ab, c, level);
                        let max = self.fight.pool_limit(unit, c.resource);
                        (c.resource, c.from_pool(max))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let counted: Vec<Resource> = (self.fight.unit(unit).sheet().pools.iter())
            .filter(|p| !p.starts_full)
            .map(|p| p.resource)
            .collect();
        for r in counted {
            let need = (costs.iter())
                .filter(|(c, _)| *c == r)
                .map(|(_, v)| *v)
                .sum::<f32>();
            let max = self.fight.pool_limit(unit, r);
            self.fight
                .set_pool(unit, r, (need + max * 0.5).min(max).max(need));
        }
        self.drain_fight();
    }

    /// `unit`'s pool `r` at `share` of its room (a gain to show).
    pub fn bench_pool(&mut self, unit: UnitId, r: Resource, share: f32) {
        let max = self.fight.pool_limit(unit, r);
        self.fight.set_pool(unit, r, max * share);
    }

    /// `who` back to life at home, leaving a gravestone where they fell.
    pub fn bench_release(&mut self, who: PlayerId) {
        self.apply_intent(who, crate::intent::Intent::Release);
    }

    /// `who` at `share` of their health (a warrior to heal).
    pub fn bench_wound(&mut self, who: PlayerId, share: f32) {
        let Some(unit) = self.players.get(&who).map(|p| p.unit) else {
            return;
        };
        if self.fight.unit(unit).alive() {
            let max = self.fight.max_hp(unit);
            let hp = self.fight.unit(unit).hp();
            let to = (max * share).max(1.0);
            if hp > to {
                let unhurt = self.fight.unhurt(unit);
                self.fight.set_unhurt(unit, false);
                self.fight
                    .harm(unit, hp - to, Cause::Status("training".into()));
                self.fight.set_unhurt(unit, unhurt);
            }
        }
        self.drain_fight();
    }

    /// A unit (a dummy) worn down to `to` health.
    pub fn bench_wound_unit(&mut self, unit: UnitId, to: f32) {
        let hp = self.fight.unit(unit).hp();
        if self.fight.unit(unit).alive() && hp > to {
            self.fight
                .harm(unit, hp - to.max(1.0), Cause::Status("training".into()));
        }
        self.drain_fight();
    }

    /// `who` has every travel node attuned (to open a portal from the bench).
    pub fn bench_attune_all(&mut self, who: PlayerId) {
        let ids: Vec<String> = self.travel_nodes().iter().map(|n| n.id.clone()).collect();
        if let Some(p) = self.players.get_mut(&who) {
            p.kit.attuned.extend(ids);
        }
    }

    /// `who` falls where they stand (to try a resurrection on).
    pub fn bench_fell(&mut self, who: PlayerId) {
        let Some(unit) = self.players.get(&who).map(|p| p.unit) else {
            return;
        };
        if self.fight.unit(unit).alive() {
            let hp = self.fight.unit(unit).hp();
            self.fight.set_unhurt(unit, false);
            self.fight
                .harm(unit, hp + 1.0, Cause::Status("training".into()));
        }
        self.drain_fight();
    }

    /// `who` gets up where they lie, whole, their stone taken back (no release).
    pub fn bench_raise(&mut self, who: PlayerId) {
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if p.dead_since.take().is_none() {
            return;
        }
        p.raising = None;
        p.kit.gravestone = None;
        let unit = p.unit;
        self.fight.revive(unit, 1.0);
        self.drain_fight();
    }

    /// A harmless status from `from` on `unit` carrying `tags`: something a
    /// cleanse can take off, or an innate kind (undead, animal) an ability
    /// asks of its target. Lasts `seconds`.
    pub fn bench_mark(&mut self, unit: UnitId, id: &str, tags: &[String], seconds: f32) {
        let def = StatusDef {
            id: id.to_string(),
            on: Default::default(),
            duration: seconds,
            toggle: false,
            tags: tags.to_vec(),
            mods: vec![],
            cc: None,
            periodic: None,
            absorb: None,
            upkeep: None,
            procs: vec![],
            group: None,
            max_stacks: 1,
            break_chance_on_hit: 0.0,
            resist: None,
            unresistable: true,
            form: None,
        };
        self.fight.give_status(unit, &def);
        self.drain_fight();
    }

    /// The dummy starts its chant at itself (something to interrupt).
    pub fn bench_chant(&mut self, dummy: UnitId) -> bool {
        let chant = self.rules.mobs.training_dummy.chant.id.clone();
        self.fight.clear_cooldowns(dummy);
        let ok = self.fight.use_ability(dummy, &chant, Some(dummy)).is_ok();
        self.drain_fight();
        ok
    }

    /// The dummy is in a fight with `who` (an area spell reaches only foes
    /// already fighting).
    pub fn bench_provoke(&mut self, dummy: UnitId, who: PlayerId) {
        if let Some(unit) = self.players.get(&who).map(|p| p.unit) {
            self.fight.aggro(dummy, unit);
        }
        self.drain_fight();
    }

    /// One controlled opponent on the private practice floor. The post
    /// stays put. Only the shield exercise equips it for a light swing.
    pub(crate) fn bench_face(&mut self, dummy: UnitId, who: PlayerId, swing: bool) {
        let Some(unit) = self.players.get(&who).map(|p| p.unit) else { return };
        if !self.is_training_dummy(dummy) {
            return;
        }
        if swing {
            let mut sheet = self.fight.unit(dummy).sheet().clone();
            sheet.weapon_dps = self.fight.max_hp(unit) * 0.035 / sheet.delay;
            self.fight.set_sheet(dummy, sheet);
        }
        self.fight.aggro(dummy, unit);
        self.fight.set_target(dummy, unit);
        self.fight.set_auto_attack(dummy, swing);
        self.drain_fight();
    }

    pub(crate) fn bench_retry(&mut self, previous: &Self) {
        self.fight.continue_rolls(&previous.fight);
    }

    /// The dummy holds `v` threat on `who` (a drop to show).
    pub fn bench_threat(&mut self, dummy: UnitId, who: PlayerId, v: f32) {
        if let Some(unit) = self.players.get(&who).map(|p| p.unit) {
            self.fight.aggro(dummy, unit);
            self.fight.set_threat(dummy, unit, v);
        }
        self.drain_fight();
    }

    /// Everyone out of combat (an out-of-combat skill or utility).
    pub fn bench_calm(&mut self) {
        let units: Vec<UnitId> = (self.mobs.values())
            .filter(|m| m.training())
            .map(|m| m.unit)
            .chain(self.players.values().map(|p| p.unit))
            .collect();
        for u in units {
            self.fight.disengage(u);
        }
        self.drain_fight();
    }

    /// `who`'s pet leaves (a charm wants none).
    pub fn bench_release_pet(&mut self, who: PlayerId) {
        if let Some(unit) = self.players.get(&who).map(|p| p.unit) {
            self.fight.release_pet(unit);
        }
        self.drain_fight();
    }

    /// A copy of a player for the training dojo (`ability_sweep::drill`):
    /// their class, level, gear, augments and look, standing at `feet`. Nothing
    /// that ties them to the world comes along (a gravestone, an illusion).
    pub fn bench_copy(
        &mut self,
        of: &super::Avatar,
        feet: [f32; 3],
        yaw_deg: f32,
    ) -> Result<PlayerId, String> {
        let who = PlayerId(
            (0..=u8::MAX)
                .find(|i| !self.players.contains_key(&PlayerId(*i)))
                .unwrap_or(u8::MAX),
        );
        let mut kit = of.kit.clone();
        kit.gravestone = None;
        kit.gm = false;
        let who = self.join_with(
            who,
            of.name.clone(),
            kit,
            of.inventory.clone(),
            feet,
            yaw_deg,
        )?;
        if let Some(p) = self.players.get_mut(&who) {
            p.look = of.look.clone();
        }
        Ok(who)
    }

    /// `who` may use `ability` though no hall master taught it yet (an
    /// ability shown before it is learned).
    pub fn bench_teach(&mut self, who: PlayerId, ability: &str) -> Result<(), String> {
        let p = self.players.get_mut(&who).ok_or("no such player")?;
        if !p.kit.untrained.remove(ability) {
            return Ok(());
        }
        let sheet = sheet_for(self.rules, &p.inventory, &p.kit, &p.name, false)?;
        self.install_sheet(who, sheet);
        Ok(())
    }

    /// A training dummy's place (where a reset puts it back) is now `at`.
    pub fn bench_move_dummy(&mut self, unit: UnitId, at: [f32; 3]) {
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.home = at;
            m.feet = at;
        }
        self.fight.set_pos(unit, at);
    }

    /// `who` takes up `class` at their level: that class's starting kit
    /// worn, its abilities on the sheet (and the bars), whole again.
    pub fn bench_class(&mut self, who: PlayerId, class: &str) -> Result<(), String> {
        self.rules.class(class).map_err(|e| e.to_string())?;
        let unit = self.players.get(&who).ok_or("no such player")?.unit;
        self.fight.release_pet(unit);
        self.fight.clear_statuses(unit);
        let seed = self.seed ^ who.0 as u64;
        let p = self.players.get_mut(&who).expect("looked up above");
        let level = p.kit.level;
        p.kit.class = class.to_string();
        p.kit.untrained.clear();
        p.kit.augments = Default::default();
        p.kit.bars = Default::default();
        p.inventory = starting_inventory(self.rules, class, level, who, seed)?;
        let sheet = sheet_for(self.rules, &p.inventory, &p.kit, &p.name, false)?;
        self.install_sheet(who, sheet);
        self.fight.clear_cooldowns(unit);
        self.fight.refill(unit);
        self.drain_fight();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::host::{Host, Kit, OpenGround};
    use crate::intent::Intent;
    use solvane_rules::fight::Cause;
    use solvane_rules::Rules;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
    }

    #[test]
    fn a_training_dummy_takes_a_tenth_less_never_heals_never_fights_and_pays_nothing() {
        let r = rules();
        let sheet = r.training_dummy_sheet(60);
        assert_eq!(sheet.max_hp, 10_000.0);
        assert!(r
            .combat
            .damage_types
            .keys()
            .all(|t| sheet.weakness.get(t) == Some(&0.9)));
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let me = h
            .join_as("Ava", Kit::new("warrior", "human", 60), [0.0; 3], 0.0)
            .unwrap();
        let dummy = h.spawn_training_dummy([2.0, 0.0, 0.0], 0.0, 60).unwrap();
        assert!(h.is_training_dummy(dummy));
        h.fight.harm(dummy, 500.0, Cause::Status("test".into()));
        h.apply_intent(me, Intent::Target(Some(dummy as u32)));
        h.apply_intent(me, Intent::AutoAttack(false));
        for _ in 0..100 {
            h.tick();
        }
        let d = h.fight().unit(dummy);
        assert_eq!(d.hp(), 9_500.0, "no regeneration");
        assert_eq!(d.pos(), [2.0, 0.0, 0.0], "it never walks");
        let xp = h.player(me).unwrap().kit.xp;
        h.bench_wound_unit(dummy, 0.0);
        h.fight.harm(dummy, 10.0, Cause::Status("test".into()));
        h.tick();
        assert!(!h.fight().unit(dummy).alive());
        assert_eq!(h.player(me).unwrap().kit.xp, xp, "a kill pays nothing");
    }
}
