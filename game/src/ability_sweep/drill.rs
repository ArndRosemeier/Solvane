//! One ability used over and over on the bench: the training dojo of the
//! ability dialog (`ability_dialog.rs` in the game draws it).
//!
//! A private host holds a copy of the player (class, level, gear, augments,
//! look), the bench's two friends and three training dummies. The sweep's
//! plan (`expect.rs`) says what the ability needs: a foe or a friend to aim
//! at, wounds before a heal, a chant to interrupt, a fight for an area
//! spell. The drill shows only who takes part: a foe for a blow, the three
//! dummies for an area spell, a friend for a heal, nobody for a spell on
//! oneself (the others stand far off, out of reach and out of the picture).
//! Then round and round: the scene set, a breath, the ability used through
//! the host as a key uses it, watched, a short rest, and again.
//!
//! Engine-free: the game ticks it, takes its events and draws its host.

use super::expect::{self, Bench, Expect};
use super::{set_scene, DUMMIES, LEVEL, WARRIORS, WARRIOR_NAMES};
use crate::host::{Avatar, Event, Host, Kit, OpenGround, TravelNode};
use crate::intent::{Intent, PlayerId};
use solvane_rules::data::{Ability, TargetKind, TravelNetwork, Who};
use solvane_rules::fight::FightEvent;
use solvane_rules::{Rules, UnitId};
use std::sync::Arc;

/// Seconds of the host's own tick.
pub const TICK_S: f32 = 0.05;
/// Seconds the scene stands before the ability is used (the idle between).
const SETTLE_S: f32 = 1.1;
/// Seconds of rest after watching, before the scene is set again.
const REST_S: f32 = 0.6;
/// Seconds to wait for an ability that never goes off.
const NEVER_S: f32 = 4.0;
/// Where those who take no part stand: far behind, out of every area.
const AWAY: f32 = -400.0;

/// Who takes part in the drill, as the dojo draws them.
#[derive(Clone, Debug, PartialEq)]
pub struct Cast {
    /// The training dummies that stand in the picture (foes).
    pub foes: Vec<UnitId>,
    /// The friends that stand in the picture (drawn as dummies too).
    pub friends: Vec<UnitId>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Settle { fire_at: f32 },
    Cast { fired: f32 },
    Watch { until: f32 },
    Rest { until: f32 },
}

/// The drill of one ability.
pub struct Drill {
    host: Host,
    tester: PlayerId,
    bench: Bench,
    ability: Arc<Ability>,
    cast: Cast,
    phase: Phase,
    now: f32,
    ticked: f32,
    /// Events of this frame's ticks, for the game to draw.
    events: Vec<Event>,
    refused: Option<String>,
    rounds: u32,
    /// The copy's first place; the bench stands ahead of it, along +Z.
    origin: [f32; 3],
}

impl Drill {
    /// The drill of `ability` for a copy of `of`. The bench stands round
    /// `origin`, facing +Z: the copy at the origin, the dummies ahead.
    pub fn new(
        rules: &'static Rules,
        of: &Avatar,
        ability: &str,
        origin: [f32; 3],
    ) -> Result<Drill, String> {
        let mut host = Host::new(rules, OpenGround, "Dojo", vec![]);
        let at = |ahead: f32, right: f32| [origin[0] + right, origin[1], origin[2] + ahead];
        // A node of each network far off, for a portal spell to open onto.
        let node = |id: &str, network, x: f32| TravelNode {
            id: id.into(),
            name: id.into(),
            network,
            at: [origin[0] + x, origin[2] + 400.0],
            door: [origin[0] + x, origin[1], origin[2] + 396.0],
            door_yaw: 0.0,
            broken: false,
        };
        host.set_travel_nodes(vec![
            node("dojo_spire", TravelNetwork::WaySpires, 300.0),
            node("dojo_circle", TravelNetwork::StarCircles, -300.0),
        ])?;
        let tester = host.bench_copy(of, origin, 0.0)?;
        host.bench_teach(tester, ability)?;
        let mut warriors = [PlayerId(0); 2];
        for (i, (a, r)) in WARRIORS.iter().enumerate() {
            let kit = Kit::new("warrior", "human", LEVEL.max(of.kit.level));
            warriors[i] = host.join_as(WARRIOR_NAMES[i], kit, at(*a, *r), 0.0)?;
            host.set_home(warriors[i], at(AWAY, *r * 4.0));
        }
        let mut dummies = [0; 3];
        for (i, (a, r)) in DUMMIES.iter().enumerate() {
            dummies[i] = host.spawn_training_dummy(at(*a, *r), 180.0, of.kit.level)?;
        }
        let unit = host
            .player(tester)
            .ok_or("the copy is not in the dojo")?
            .unit;
        let ability = (host.fight().unit(unit).ability(ability))
            .cloned()
            .ok_or_else(|| format!("{} cannot use {ability}", of.name))?;
        let bench = Bench {
            tester,
            warriors,
            dummies,
        };
        let mut drill = Drill {
            host,
            tester,
            bench,
            ability,
            cast: Cast {
                foes: vec![],
                friends: vec![],
            },
            phase: Phase::Rest { until: 0.0 },
            now: 0.0,
            ticked: 0.0,
            events: vec![],
            refused: None,
            rounds: 0,
            origin,
        };
        drill.cast = drill.choose_cast(origin);
        Ok(drill)
    }

    /// The private host (who stands where, their health, their pets).
    pub fn host(&self) -> &Host {
        &self.host
    }

    /// The copy of the player.
    pub fn tester(&self) -> PlayerId {
        self.tester
    }

    /// Who stands in the picture.
    pub fn cast(&self) -> &Cast {
        &self.cast
    }

    /// Times the ability went off.
    pub fn rounds(&self) -> u32 {
        self.rounds
    }

    /// Why the last try was refused, if it was.
    pub fn refused(&self) -> Option<&str> {
        self.refused.as_deref()
    }

    /// `dt` seconds on: the host's ticks and the drill's steps. Returns
    /// the events of those ticks (the game stages and draws them).
    pub fn step(&mut self, dt: f32) -> Vec<Event> {
        self.now += dt.clamp(0.0, 0.25);
        while self.ticked + TICK_S <= self.now {
            self.ticked += TICK_S;
            self.host.tick();
            for e in self.host.take_events() {
                self.saw(&e.event);
                self.events.push(e.event);
            }
            self.advance();
        }
        std::mem::take(&mut self.events)
    }

    /// Who takes part: the plan's target and those it should reach. The
    /// others are moved far off once and for all.
    fn choose_cast(&mut self, origin: [f32; 3]) -> Cast {
        let ex = Expect::plan(&self.host, &self.bench, &self.ability);
        let ab = self.ability.clone();
        let units: Vec<(PlayerId, UnitId)> =
            (self.host.players()).map(|(w, p)| (w, p.unit)).collect();
        let unit = |w: PlayerId| units.iter().find(|(x, _)| *x == w).map(|(_, u)| *u);
        let tester = unit(self.tester);
        let mut foes: Vec<UnitId> = vec![];
        let mut friends: Vec<UnitId> = vec![];
        // An ability on yourself alone (Feign Death, a form) is shown with no
        // dummy at all (Arnd 2026-12-20); a summon keeps one for its pet.
        let alone = ab.target == TargetKind::Caster && ab.aoe.is_none() && ab.effects.summon.is_none();
        if ab.aoe.is_some() && !ex.foes.is_empty() {
            foes = self.bench.dummies.to_vec();
        } else if !alone {
            foes.extend(ex.foes.iter().copied());
        }
        let mut add_friend = |u: Option<UnitId>| {
            if let Some(u) = u.filter(|u| Some(*u) != tester && !friends.contains(u)) {
                friends.push(u);
            }
        };
        if let Some(t) = ex.target.filter(|_| !alone) {
            if self.bench.dummies.contains(&t) {
                if !foes.contains(&t) {
                    foes.push(t);
                }
            } else {
                add_friend(Some(t));
            }
        }
        let group = |w: Who| matches!(w, Who::Party | Who::Allies);
        let fx = &ab.effects;
        let reaches_group = fx.heal.as_ref().is_some_and(|h| group(h.on))
            || fx.statuses.iter().any(|s| group(s.on))
            || fx.cleanse.as_ref().is_some_and(|c| group(c.on));
        if reaches_group {
            for w in self.bench.warriors {
                add_friend(unit(w));
            }
        }
        for w in ex.wound.iter().chain(ex.fell.iter()) {
            add_friend(unit(*w));
        }
        // Nobody else in the picture, nor in reach.
        for (i, w) in self.bench.warriors.into_iter().enumerate() {
            if !unit(w).is_some_and(|u| friends.contains(&u)) {
                let away = [origin[0] + WARRIORS[i].1 * 4.0, origin[1], origin[2] + AWAY];
                self.host.put_player(w, away, 0.0);
            }
        }
        for (i, d) in self.bench.dummies.into_iter().enumerate() {
            if !foes.contains(&d) {
                let away = [origin[0] + DUMMIES[i].1 * 4.0, origin[1], origin[2] + AWAY];
                self.host.bench_move_dummy(d, away);
            }
        }
        if ab.target == TargetKind::Caster && foes.is_empty() {
            friends.retain(|u| Some(*u) != tester);
        }
        Cast { foes, friends }
    }

    fn saw(&mut self, e: &Event) {
        if let Event::Refused { who, why } = e {
            if *who == self.tester {
                self.refused = Some(format!("{why:?}"));
            }
        }
        let Event::Fight(fe) = e else {
            return;
        };
        let me = self.host.player(self.tester).map(|p| p.unit);
        match fe {
            FightEvent::Used { unit, ability, .. }
                if Some(*unit) == me && *ability == self.ability.id =>
            {
                if let Phase::Cast { .. } = self.phase {
                    self.rounds += 1;
                    self.refused = None;
                    let ex = Expect::plan(&self.host, &self.bench, &self.ability);
                    self.phase = Phase::Watch {
                        until: self.ticked + ex.watch_s,
                    };
                }
            }
            FightEvent::CastStopped { unit, ability, .. }
            | FightEvent::Interrupted { unit, ability, .. }
                if Some(*unit) == me && *ability == self.ability.id =>
            {
                self.phase = Phase::Rest {
                    until: self.ticked + REST_S,
                };
            }
            _ => {}
        }
    }

    /// The drill's own step, once a tick.
    fn advance(&mut self) {
        let t = self.ticked;
        match self.phase {
            Phase::Rest { until } if t >= until => self.stage(),
            Phase::Settle { fire_at } if t >= fire_at => self.fire(),
            Phase::Cast { fired } if t - fired > self.ability.cast + NEVER_S => {
                self.phase = Phase::Rest { until: t + REST_S };
            }
            Phase::Cast { .. } if self.refused.is_some() => {
                self.phase = Phase::Rest {
                    until: t + REST_S * 3.0,
                };
            }
            Phase::Watch { until } if t >= until => {
                self.phase = Phase::Rest { until: t + REST_S };
            }
            _ => {}
        }
    }

    /// Everyone as they were, the copy where it uses the ability, the
    /// scene the ability needs.
    fn stage(&mut self) {
        let homes = [0, 1].map(|i| self.at(WARRIORS[i].0, WARRIORS[i].1));
        let far = self.at(-18.0, 0.0);
        let host = &mut self.host;
        let ab = self.ability.clone();
        host.bench_release_pet(self.tester);
        for &d in &self.bench.dummies {
            host.bench_reset_dummy(d, true);
        }
        for w in self.bench.warriors {
            host.bench_ready(w, "");
        }
        for &w in &self.bench.warriors {
            let unit = host.player(w).map(|p| p.unit);
            if unit.is_some_and(|u| self.cast.friends.contains(&u)) {
                let i = usize::from(w == self.bench.warriors[1]);
                host.put_player(w, homes[i], 180.0);
            }
        }
        host.bench_ready(self.tester, &ab.id);
        host.apply_intent(self.tester, Intent::AutoAttack(false));
        let stand = expect::stand_off(host, &self.bench, &ab);
        let o = self.origin;
        let at = [o[0], o[1], o[2] + DUMMIES[0].0 - stand];
        host.put_player(self.tester, at, 0.0);
        let mut ex = Expect::plan(host, &self.bench, &ab);
        set_scene(host, &self.bench, &mut ex, far);
        self.refused = None;
        self.phase = Phase::Settle {
            fire_at: self.ticked + SETTLE_S + ex.fire_delay,
        };
    }

    /// The ability used, as its key does.
    fn fire(&mut self) {
        let host = &mut self.host;
        let ab = self.ability.clone();
        host.bench_pools(self.tester, &ab.id);
        let ex = Expect::plan(host, &self.bench, &ab);
        let intent = match ex.fire {
            expect::Fire::Use => Intent::UseAbility(ab.id.clone()),
            expect::Fire::Illusion(people) => Intent::Illusion {
                ability: ab.id.clone(),
                people,
            },
            expect::Fire::Portal => {
                let to = (host.portal_choices(self.tester, &ab.id).first())
                    .map(|n| n.id.clone())
                    .unwrap_or_default();
                Intent::Portal {
                    ability: ab.id.clone(),
                    to,
                }
            }
        };
        host.apply_intent(self.tester, intent);
        self.phase = Phase::Cast { fired: self.ticked };
    }

    /// The point `ahead` metres before the bench's origin and `right` to
    /// its right (the copy's first place, facing +Z).
    fn at(&self, ahead: f32, right: f32) -> [f32; 3] {
        let o = self.origin;
        [o[0] + right, o[1], o[2] + ahead]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
    }

    fn drill(class: &str, level: u32, ability: &str) -> Drill {
        let r = rules();
        let mut world = Host::new(r, OpenGround, "Downs", vec![]);
        let me = world
            .join_as("Ava", Kit::new(class, "human", level), [0.0; 3], 0.0)
            .unwrap();
        let of = world.player(me).unwrap().clone();
        Drill::new(r, &of, ability, [500.0, 0.0, 500.0]).unwrap()
    }

    #[test]
    fn the_drill_uses_its_ability_again_and_again_on_who_it_needs() {
        let mut d = drill("wizard", 10, "spark_lance");
        assert_eq!(d.cast().foes.len(), 1, "a bolt needs one foe");
        assert!(d.cast().friends.is_empty());
        for _ in 0..400 {
            d.step(TICK_S);
        }
        assert!(
            d.rounds() >= 2,
            "it went off {} times, refused: {:?}",
            d.rounds(),
            d.refused()
        );
        let mut heal = drill("cleric", 10, "sacred_mend");
        assert!(heal.cast().foes.is_empty(), "{:?}", heal.cast());
        assert_eq!(heal.cast().friends.len(), 1, "a heal needs a friend");
        let mut healed = false;
        for _ in 0..200 {
            healed |= heal
                .step(TICK_S)
                .iter()
                .any(|e| matches!(e, Event::Fight(FightEvent::Healed { .. })));
        }
        assert!(healed, "the heal landed on a wounded friend");
        let mut feign = drill("necromancer", 30, "feign_death");
        assert!(feign.cast().foes.is_empty() && feign.cast().friends.is_empty(), "{:?}", feign.cast());
        for _ in 0..200 {
            feign.step(TICK_S);
        }
        assert!(feign.rounds() >= 1, "alone it still goes off, refused: {:?}", feign.refused());
    }
}
