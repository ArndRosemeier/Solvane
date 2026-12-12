//! How the fight is shown: the moment each event is presented, and the
//! spell effects.
//!
//! The rules settle a blow the instant a swing or an ability goes off. The
//! eye wants the blow when the weapon lands and the bolt when it arrives,
//! so the [`Stage`] holds impact events back: a swing's hit until the
//! swing clip's blow, a spell's hit until its bolt has flown `Used.distance`
//! ([`SpellFx::travel_s`], else [`BOLT_MPS`]). Everything that shows an
//! impact (the log, sounds, flinches, numbers, effects) reads the staged
//! stream; the HUD's bars read the rules.
//!
//! [`SpellFx`] is what spells look and sound like: `data/fx.json` says
//! which effect file (`game/assets/fx/`, Engine's `Fx` JSON) each ability
//! and each status shows; [`SpellFx::on_event`] plays them, once per event,
//! in the order the stage presents them.

use crate::host::{Event, Stamped};
use engine::prelude::*;
use serde::Deserialize;
use solvane_rules::data::{Ability, StatusDef, TargetKind};
use solvane_rules::fight::{Cause, Fight, FightEvent};
use solvane_rules::UnitId;
use std::collections::BTreeMap;
use std::path::Path;

/// How fast spells fly when nothing else says (m/s).
pub const BOLT_MPS: f32 = 25.0;

/// One unit's body, for effects: its entity, whether it is alive, and how
/// tall it stands (metres; the chest is about 0.7 of it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub entity: EntityId,
    pub alive: bool,
    pub height_m: f32,
}

/// Every unit's body this frame.
#[derive(Default)]
pub struct Bodies {
    pub units: BTreeMap<UnitId, Body>,
}

impl Bodies {
    pub fn get(&self, unit: UnitId) -> Option<Body> {
        self.units.get(&unit).copied()
    }
}

/// `data/fx.json`: which effect each ability and status shows.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FxTable {
    #[serde(default)]
    pub note: String,
    /// Ability unlock levels mapped onto effect power (first to second).
    pub levels: [u32; 2],
    pub power: [f32; 2],
    /// Effect per ability id; an empty name shows nothing.
    #[serde(default)]
    pub abilities: BTreeMap<String, String>,
    /// A damaging spell's effect by its damage type.
    pub damage: BTreeMap<String, String>,
    /// A healing spell.
    pub heal: String,
    /// A spell at a foe that does no direct damage (curses, crowd control).
    pub hex: String,
    /// Aura per status id (before the tags).
    #[serde(default)]
    pub statuses: BTreeMap<String, String>,
    /// Aura by status tag: the first tag in this list that the status has.
    pub tags: Vec<(String, String)>,
    /// Aura of a status that absorbs damage (a ward).
    pub shield: String,
    /// A pulse on the body for each tick of damage over time, by damage
    /// type, and `heal` for healing over time.
    #[serde(default)]
    pub ticks: BTreeMap<String, String>,
    /// Moments that are not spells, on the player's own body: `level_up`.
    #[serde(default)]
    pub moments: BTreeMap<String, String>,
}

impl FxTable {
    pub fn load(path: &Path) -> Result<Self, String> {
        crate::data_file::read_json(path)
    }

    /// Every effect name the table uses.
    pub fn names(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self
            .abilities
            .values()
            .chain(self.damage.values())
            .chain(self.statuses.values())
            .chain(self.tags.iter().map(|(_, n)| n))
            .chain(self.ticks.values())
            .chain(self.moments.values())
            .chain([&self.heal, &self.hex, &self.shield])
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// The effect an ability shows when it goes off, if any.
    pub fn spell(&self, fight: &Fight, user: UnitId, a: &Ability) -> Option<&str> {
        let name = match self.abilities.get(&a.id) {
            Some(n) => n.as_str(),
            None if !a.spell => return None,
            None if a.effects.heal.is_some() && a.effects.damage.is_none() => &self.heal,
            None => match &a.effects.damage {
                Some(d) => self
                    .damage
                    .get(&damage_key(fight.damage_type(user, d)))?
                    .as_str(),
                None if a.target == TargetKind::Enemy => &self.hex,
                None => return None,
            },
        };
        (!name.is_empty()).then_some(name)
    }

    /// The aura a status shows while it lasts, if any.
    pub fn aura(&self, s: &StatusDef) -> Option<&str> {
        let name = match self.statuses.get(&s.id) {
            Some(n) => n.as_str(),
            None => match self.tags.iter().find(|(t, _)| s.tags.contains(t)) {
                Some((_, n)) => n.as_str(),
                None if s.absorb.is_some() => &self.shield,
                None => return None,
            },
        };
        (!name.is_empty()).then_some(name)
    }

    /// The pulse for one tick of damage over time of `dtype`.
    pub fn tick(&self, dtype: solvane_rules::data::DamageType) -> Option<&str> {
        self.ticks
            .get(&damage_key(dtype))
            .map(String::as_str)
            .filter(|n| !n.is_empty())
    }

    /// The pulse for one tick of healing over time.
    pub fn heal_tick(&self) -> Option<&str> {
        self.ticks
            .get("heal")
            .map(String::as_str)
            .filter(|n| !n.is_empty())
    }

    /// Effect power for an ability that unlocks at `level`.
    pub fn power(&self, level: u32) -> f32 {
        let [l0, l1] = self.levels;
        let t = (level.saturating_sub(l0)) as f32 / (l1.saturating_sub(l0).max(1)) as f32;
        self.power[0] + (self.power[1] - self.power[0]) * t.clamp(0.0, 1.0)
    }
}

pub(crate) fn damage_key(t: solvane_rules::data::DamageType) -> String {
    serde_json::to_value(t)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// The spell effects: the table, the loaded effects and what is playing.
pub struct SpellFx {
    pub table: FxTable,
    effects: BTreeMap<String, Fx>,
    /// Casts under way, by (caster, ability): stopped if the cast is.
    casting: BTreeMap<(UnitId, String), FxHandle>,
    /// Auras on bodies, by (unit, status).
    auras: BTreeMap<(UnitId, String), FxHandle>,
    /// Effects started (for verify reports).
    pub played: u32,
}

impl SpellFx {
    /// Loads `table` and every effect it names from `dir`.
    pub fn load(table: &Path, dir: &Path) -> Result<Self, String> {
        let table = FxTable::load(table)?;
        let mut effects = BTreeMap::new();
        for name in table.names() {
            let fx = Fx::load(dir.join(format!("{name}.json"))).map_err(|e| e.to_string())?;
            effects.insert(name.to_string(), fx);
        }
        Ok(Self {
            table,
            effects,
            casting: BTreeMap::new(),
            auras: BTreeMap::new(),
            played: 0,
        })
    }

    /// Seconds from `ability` going off at `distance_m` to its impact, when
    /// its effect flies.
    pub fn travel_s(
        &self,
        fight: &Fight,
        user: UnitId,
        ability: &Ability,
        distance_m: f32,
    ) -> Option<f32> {
        let fx = self.effects.get(self.table.spell(fight, user, ability)?)?;
        Some(fx.travel_time(distance_m))
    }

    fn play(&mut self, world: &mut World, name: &str, play: FxPlay) -> Option<FxHandle> {
        let fx = self.effects.get(name)?;
        let h = world.play_fx(fx, play).ok()?;
        self.played += 1;
        Some(h)
    }

    /// A moment (`data/fx.json` moments: `level_up`) on `body`; false when
    /// the table names none.
    pub fn moment(&mut self, world: &mut World, key: &str, body: Body) -> bool {
        let Some(name) = self.table.moments.get(key).cloned() else {
            return false;
        };
        let play = FxPlay::on(body.entity).height(body.height_m.max(0.3));
        self.play(world, &name, play).is_some()
    }

    /// Effects for one staged event.
    pub fn on_event(
        &mut self,
        world: &mut World,
        event: &FightEvent,
        bodies: &Bodies,
        fight: &Fight,
    ) {
        let ability = |unit: UnitId, id: &str| -> Option<Ability> {
            let u = fight.units().get(unit)?;
            u.sheet()
                .abilities
                .iter()
                .find(|a| a.id == id)
                .map(|a| (**a).clone())
        };
        let between = |from: Body, to: Body| {
            FxPlay::between(from.entity, to.entity).height(from.height_m.max(0.3))
        };
        match event {
            FightEvent::CastStarted {
                unit,
                ability: id,
                target,
                seconds,
            } => {
                let (Some(a), Some(from)) = (ability(*unit, id), bodies.get(*unit)) else {
                    return;
                };
                let to = if a.target == TargetKind::Caster {
                    Some(from)
                } else {
                    bodies.get(*target)
                };
                let (Some(to), Some(name)) =
                    (to, self.table.spell(fight, *unit, &a).map(str::to_string))
                else {
                    return;
                };
                let play = between(from, to)
                    .cast_time(*seconds)
                    .power(self.table.power(a.level));
                if let Some(h) = self.play(world, &name, play) {
                    if let Some(old) = self.casting.insert((*unit, id.clone()), h) {
                        world.stop_fx(old);
                    }
                }
            }
            FightEvent::Used {
                unit,
                ability: id,
                target,
                ..
            } => {
                // A cast already playing launches by itself.
                if self.casting.remove(&(*unit, id.clone())).is_some() {
                    return;
                }
                let (Some(a), Some(from)) = (ability(*unit, id), bodies.get(*unit)) else {
                    return;
                };
                let to = if a.target == TargetKind::Caster {
                    Some(from)
                } else {
                    bodies.get(*target)
                };
                let (Some(to), Some(name)) =
                    (to, self.table.spell(fight, *unit, &a).map(str::to_string))
                else {
                    return;
                };
                let play = between(from, to).power(self.table.power(a.level));
                self.play(world, &name, play);
            }
            FightEvent::CastStopped { unit, ability: id }
            | FightEvent::Interrupted {
                unit, ability: id, ..
            } => {
                if let Some(h) = self.casting.remove(&(*unit, id.clone())) {
                    world.stop_fx(h);
                }
            }
            FightEvent::StatusOn { unit, status, from } => {
                if self.auras.contains_key(&(*unit, status.clone())) {
                    return; // refreshed or stacked: the aura is on already
                }
                let Some(def) = status_def(fight, *from, status) else {
                    return;
                };
                let (Some(name), Some(body)) =
                    (self.table.aura(&def).map(str::to_string), bodies.get(*unit))
                else {
                    return;
                };
                let play = FxPlay::on(body.entity).height(body.height_m.max(0.3));
                if let Some(h) = self.play(world, &name, play) {
                    self.auras.insert((*unit, status.clone()), h);
                }
            }
            // Damage and healing over time: a pulse on the body each tick.
            FightEvent::Hit {
                target,
                cause: Cause::Status(_),
                dtype,
                ..
            } => {
                let name = self.table.tick(*dtype).map(str::to_string);
                if let (Some(name), Some(body)) = (name, bodies.get(*target)) {
                    self.play(
                        world,
                        &name,
                        FxPlay::on(body.entity).height(body.height_m.max(0.3)),
                    );
                }
            }
            FightEvent::Healed {
                target,
                cause: Cause::Status(_),
                ..
            } => {
                let name = self.table.heal_tick().map(str::to_string);
                if let (Some(name), Some(body)) = (name, bodies.get(*target)) {
                    self.play(
                        world,
                        &name,
                        FxPlay::on(body.entity).height(body.height_m.max(0.3)),
                    );
                }
            }
            FightEvent::StatusOff { unit, status } => {
                if let Some(h) = self.auras.remove(&(*unit, status.clone())) {
                    world.stop_fx(h);
                }
            }
            FightEvent::Died { unit, .. } => {
                let gone: Vec<_> = self
                    .auras
                    .keys()
                    .filter(|(u, _)| u == unit)
                    .cloned()
                    .collect();
                for k in gone {
                    if let Some(h) = self.auras.remove(&k) {
                        world.stop_fx(h);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The definition of a status `from` put on (its own abilities first, then
/// anyone's).
fn status_def(fight: &Fight, from: UnitId, id: &str) -> Option<StatusDef> {
    let find = |u: &solvane_rules::fight::Unit| {
        u.sheet()
            .abilities
            .iter()
            .flat_map(|a| a.effects.statuses.iter())
            .find(|s| s.id == id)
            .cloned()
    };
    fight
        .units()
        .get(from)
        .and_then(find)
        .or_else(|| fight.units().iter().find_map(find))
}

/// Holds impact events until they should be seen.
#[derive(Default)]
pub struct Stage {
    queue: Vec<(f32, u64, Event)>,
    serial: u64,
}

/// What the stage needs to know about a unit to time its blows.
pub trait Timing {
    /// Seconds from the start of `unit`'s swing to the blow.
    fn swing_hit_s(&self, unit: UnitId) -> f32;
    /// Seconds from `unit` using `ability` at `distance_m` to the impact.
    fn ability_hit_s(&self, unit: UnitId, ability: &str, distance_m: f32) -> f32;
}

impl Stage {
    /// Takes this tick's events at `now` (seconds).
    pub fn push(&mut self, events: Vec<Stamped>, now: f32, timing: &impl Timing) {
        // The delay for each (user, cause) set by the swing or use before it.
        let mut delays: BTreeMap<(UnitId, String), f32> = BTreeMap::new();
        // XP for a kill shows with the death, a level-up with the XP that brought it.
        let mut deaths: BTreeMap<UnitId, f32> = BTreeMap::new();
        let mut last_xp = 0.0f32;
        for s in events {
            let delay = match &s.event {
                Event::Fight(fe) => match fe {
                    FightEvent::Swing { unit, .. } => {
                        delays.insert((*unit, String::new()), timing.swing_hit_s(*unit));
                        0.0
                    }
                    FightEvent::Used {
                        unit,
                        ability,
                        distance,
                        ..
                    } => {
                        delays.insert(
                            (*unit, ability.clone()),
                            timing.ability_hit_s(*unit, ability, *distance),
                        );
                        0.0
                    }
                    FightEvent::Hit { user, cause, .. }
                    | FightEvent::Missed { user, cause, .. }
                    | FightEvent::Healed { user, cause, .. } => delay_of(&delays, *user, cause),
                    FightEvent::StatusOn { from, .. } => {
                        // A status an ability puts on lands with its blow.
                        delays
                            .iter()
                            .filter(|((u, k), _)| *u == *from && !k.is_empty())
                            .map(|(_, d)| *d)
                            .fold(0.0, f32::max)
                    }
                    // A death waits for the blow that killed.
                    FightEvent::Died { unit, killer } => {
                        let d = delays
                            .iter()
                            .filter(|((u, _), _)| u == killer)
                            .map(|(_, d)| *d)
                            .fold(0.0, f32::max);
                        deaths.insert(*unit, d);
                        d
                    }
                    _ => 0.0,
                },
                Event::Xp { from, .. } => {
                    last_xp = match from {
                        crate::host::XpFrom::Kill { unit } => {
                            deaths.get(unit).copied().unwrap_or(0.0)
                        }
                        _ => 0.0,
                    };
                    last_xp
                }
                Event::LevelUp { .. } => last_xp,
                _ => 0.0,
            };
            self.serial += 1;
            self.queue.push((now + delay, self.serial, s.event));
        }
    }

    /// The events due by `now`, in the order they are seen.
    pub fn due(&mut self, now: f32) -> Vec<Event> {
        self.queue
            .sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let n = self.queue.iter().take_while(|(t, ..)| *t <= now).count();
        self.queue.drain(..n).map(|(.., e)| e).collect()
    }

    pub fn pending(&self) -> usize {
        self.queue.len()
    }
}

fn delay_of(delays: &BTreeMap<(UnitId, String), f32>, user: UnitId, cause: &Cause) -> f32 {
    let key = match cause {
        Cause::Swing => String::new(),
        Cause::Ability(a) => a.clone(),
        Cause::Status(_) => return 0.0,
    };
    delays.get(&(user, key)).copied().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_rules::data::Periodic;
    use solvane_rules::fight::MissKind;
    use solvane_rules::Rules;
    use std::path::PathBuf;

    fn game() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn table() -> FxTable {
        FxTable::load(&game().join("../data/fx.json")).unwrap()
    }

    #[test]
    fn every_spell_and_status_shows_an_effect_that_exists() {
        let t = table();
        for name in t.names() {
            let path = game().join(format!("assets/fx/{name}.json"));
            assert!(
                path.exists(),
                "data/fx.json names {name}, but {} is missing",
                path.display()
            );
        }
        let rules = Rules::load(game().join("../data")).unwrap();
        let mut fight = Fight::new(&rules, 1, 0.05);
        let caster = fight.add_unit(
            rules.pet_sheet("earth_elemental", 1).unwrap(),
            solvane_rules::Side::Players,
            0.0,
        );
        let mut statuses = 0;
        for (class, c) in &rules.classes {
            for a in &c.abilities {
                if a.spell && (a.target == TargetKind::Enemy || a.effects.summon.is_some()) {
                    assert!(
                        t.spell(&fight, caster, a).is_some(),
                        "{class} {} has no effect",
                        a.id
                    );
                }
                if let Some(d) = &a.effects.damage {
                    if a.spell {
                        assert!(
                            t.damage.contains_key(&damage_key(d.dtype)),
                            "no effect for {:?}",
                            d.dtype
                        );
                    }
                }
                for s in &a.effects.statuses {
                    // Damage over time pulses on the body each tick.
                    if let Some(Periodic::Damage { dtype, .. }) = &s.periodic {
                        assert!(t.tick(*dtype).is_some(), "no tick pulse for {dtype:?}");
                    }
                    if matches!(s.periodic, Some(Periodic::Heal { .. })) {
                        assert!(t.heal_tick().is_some(), "no tick pulse for healing");
                    }
                    if ["mez", "stun", "root", "fear", "dot"]
                        .iter()
                        .any(|g| s.tags.iter().any(|t| t == g))
                    {
                        assert!(t.aura(s).is_some(), "{class} status {} has no aura", s.id);
                        statuses += 1;
                    }
                }
            }
        }
        assert!(statuses > 10);
        // Later spells are stronger.
        assert_eq!(t.power(1), t.power[0]);
        assert!(t.power(60) > t.power(20) && t.power(20) > t.power(1));
    }

    /// Every effect file parses and its sounds decode (slow: decodes the mp3s).
    #[test]
    #[ignore = "slow"]
    fn every_effect_file_loads() {
        let fx = SpellFx::load(&game().join("../data/fx.json"), &game().join("assets/fx")).unwrap();
        assert_eq!(fx.effects.len(), fx.table.names().len());
    }

    struct T;
    impl Timing for T {
        fn swing_hit_s(&self, _: UnitId) -> f32 {
            0.4
        }
        fn ability_hit_s(&self, _: UnitId, _: &str, d: f32) -> f32 {
            d / BOLT_MPS
        }
    }

    fn st(e: FightEvent) -> Stamped {
        Stamped {
            tick: 0,
            event: Event::Fight(e),
        }
    }

    #[test]
    fn blows_wait_for_the_swing_and_bolts_for_their_flight() {
        let (a, b): (UnitId, UnitId) = (0, 1);
        let mut stage = Stage::default();
        stage.push(
            vec![
                st(FightEvent::Swing { unit: a, target: b }),
                st(FightEvent::Hit {
                    user: a,
                    target: b,
                    amount: 5.0,
                    crit: false,
                    blocked: false,
                    cause: Cause::Swing,
                    dtype: solvane_rules::data::DamageType::Slash,
                }),
                st(FightEvent::Used {
                    unit: b,
                    ability: "bolt".into(),
                    target: a,
                    distance: 20.0,
                }),
                st(FightEvent::Missed {
                    user: b,
                    target: a,
                    kind: MissKind::Resist,
                    cause: Cause::Ability("bolt".into()),
                }),
            ],
            10.0,
            &T,
        );
        let now: Vec<_> = stage.due(10.0);
        assert_eq!(now.len(), 2, "the swing and the use show at once");
        assert!(stage.due(10.39).is_empty());
        assert!(matches!(
            stage.due(10.4)[..],
            [Event::Fight(FightEvent::Hit { .. })]
        ));
        assert!(stage.due(10.7).is_empty());
        assert!(matches!(
            stage.due(10.8)[..],
            [Event::Fight(FightEvent::Missed { .. })]
        ));
        assert_eq!(stage.pending(), 0);
    }
}
