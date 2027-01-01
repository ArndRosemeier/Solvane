//! The pet demo (`SOLVANE_DEMO` summon): its orders and checks. The
//! summoned bodies themselves are `solvane_game::pet_bodies`.
use super::*;

pub(super) use solvane_game::pet_bodies::Pets;

/// Exercise the same six commands as the HUD. Record what the host did,
/// not just which buttons the script would have pressed.
#[derive(Default)]
struct Orders {
    step: u8,
    anchor: Option<[f32; 3]>,
    stayed: bool,
    followed: bool,
    passive: bool,
    attacked: bool,
    aggressive: bool,
    defensive: bool,
}

impl Orders {
    fn step(&mut self, t: f32, host: &mut Host, who: PlayerId, session: &mut Session) {
        use solvane_rules::fight::{PetCommand::*, PetStance::*};
        let Some(p) = host.player(who) else { return };
        let owner = p.unit;
        let f = host.fight();
        let Some(pet) = f.pet_of(owner) else { return };
        let pos = f.unit(pet).pos();
        let action = match self.step {
            0 if t >= 2.75 => {
                self.anchor = Some(pos);
                Stay
            }
            1 if t >= 3.9 => {
                self.stayed =
                    f.pet_staying(owner) && Some(pos) == self.anchor && f.distance(owner, pet) > 2.;
                Follow
            }
            2 if t >= 5.9 => {
                self.followed = !f.pet_staying(owner)
                    && Some(pos) != self.anchor
                    && f.distance(owner, pet) < 4.;
                Stance(Passive)
            }
            3 if t >= 7. => {
                self.passive = f.pet_stance(owner) == Passive
                    && f.unit(pet).target().is_none()
                    && f.unit(owner).target().is_some();
                Attack
            }
            4 if t >= 8.1 => Stance(Aggressive),
            5 if t >= 9. => {
                self.aggressive = f.pet_stance(owner) == Aggressive;
                Stance(Defensive)
            }
            6 => {
                self.defensive = f.pet_stance(owner) == Defensive;
                return;
            }
            _ => {
                if self.step == 4
                    && f.unit(pet).target().is_some()
                    && f.unit(pet).target() == f.unit(owner).target()
                {
                    self.attacked = true;
                }
                return;
            }
        };
        session.act(host, who, Intent::Pet(action));
        self.step += 1;
    }

    fn check(&self, world: &mut World) {
        for (key, ok) in [
            ("pet_stay", self.stayed),
            ("pet_follow", self.followed),
            ("pet_passive", self.passive),
            ("pet_attack", self.attacked),
            ("pet_aggressive", self.aggressive),
            ("pet_defensive", self.defensive),
        ] {
            world.report(key, ok);
            world.check(key, ok);
        }
    }
}

/// A spell selected from real class data. The demo uses normal host intents
/// and checks the graph the player actually sees.
pub(super) struct SummonDemo {
    pub kit: solvane_game::host::Kit,
    spell: String,
    second: Option<(String, f32)>,
    kind: String,
    cast_s: f32,
    start: Option<f32>,
    phase: u8,
    exercise: bool,
    orders: Option<Orders>,
    states: BTreeSet<String>,
    swing_started: Option<f32>,
    struck: bool,
}

impl SummonDemo {
    pub fn from_settings(rules: &Rules, exercise: bool) -> EngineResult<Self> {
        let kind = setting("SOLVANE_PET").unwrap_or_else(|| "earth_elemental".into());
        let (class, ab) = rules
            .classes
            .iter()
            .find_map(|(id, c)| {
                c.abilities
                    .iter()
                    .find(|a| a.effects.summon.as_deref() == Some(&kind))
                    .map(|a| (id, a))
            })
            .ok_or_else(|| bad(format!("No summon ability for {kind}")))?;
        let people = std::iter::once("elf")
            .chain(rules.races.keys().map(String::as_str))
            .find(|r| rules.classes_of(r).is_ok_and(|list| list.contains(class)))
            .ok_or_else(|| bad(format!("No playable people for {class}")))?;
        let second = if !exercise && setting("SOLVANE_PET_PAIR").as_deref() == Some("1") {
            let other = rules.classes[class].abilities.iter().find(|other| {
                other.level <= ab.level && other.effects.summon.is_some() && other.id != ab.id
            }).ok_or_else(|| bad(format!("No second summon for {class}")))?;
            Some((other.id.clone(), other.cast))
        } else {
            None
        };
        Ok(Self {
            second,
            kit: solvane_game::host::Kit::new(class.clone(), people, ab.level),
            spell: ab.id.clone(),
            cast_s: ab.cast,
            kind,
            start: None,
            phase: 0,
            exercise,
            orders: (exercise && setting("SOLVANE_PET_CONTROLS").as_deref() == Some("1"))
                .then(Orders::default),
            states: BTreeSet::new(),
            swing_started: None,
            struck: false,
        })
    }

    pub fn step(
        &mut self,
        host: &mut Host,
        who: PlayerId,
        session: &mut Session,
    ) -> EngineResult<()> {
        let t = host.time_s() - *self.start.get_or_insert(host.time_s()) - self.cast_s;
        if let Some(orders) = &mut self.orders {
            orders.step(t, host, who, session);
        }
        match self.phase {
            0 => session.act(host, who, Intent::UseAbility(self.spell.clone())),
            1 if self.second.is_some() && t >= 1.0 => {
                let (spell, _) = self.second.as_ref().unwrap();
                session.act(host, who, Intent::UseAbility(spell.clone()));
                self.phase = 10;
            }
            1 if self.exercise && t >= 2.0 => {
                session.act(host, who, Intent::Walk(true));
                session.act(
                    host,
                    who,
                    Intent::Move {
                        forward: 1.0,
                        right: 0.0,
                    },
                );
            }
            2 if t >= 4.0 => session.act(host, who, Intent::Walk(false)),
            3 if t >= 5.5 => session.act(
                host,
                who,
                Intent::Move {
                    forward: 0.0,
                    right: 0.0,
                },
            ),
            4 if t >= 6.5 => {
                let p = host.player(who).expect("demo caster");
                let [s, c] = flat::toward(p.yaw_deg);
                let [x, y, z] = p.feet;
                let foe = host
                    .spawn_mob(
                        "redjaw_scout",
                        p.kit.level,
                        [x + 2.0 * s, y, z + 2.0 * c],
                        p.yaw_deg + 180.0,
                        usize::MAX,
                        0,
                    )
                    .map_err(bad)?;
                session.act(host, who, Intent::Target(Some(foe as u32)));
                session.act(host, who, Intent::AutoAttack(true));
            }
            _ => return Ok(()),
        }
        self.phase += 1;
        Ok(())
    }

    pub fn orbit(&self) -> f32 {
        // Front for the approach, then side-on to see the arm reach its target.
        if self.phase < 4 {
            175.0
        } else {
            -106.0
        }
    }

    pub fn check(&mut self, world: &mut World, host: &Host, owner: UnitId, pets: &Pets) {
        let Some(start) = self.start else { return };
        let t = host.time_s() - start - self.cast_s;
        if t < 0.65 {
            return;
        }
        let fight = host.fight();
        if let Some((_, cast)) = &self.second {
            if t > cast + 1.75 {
                let pair = fight.major_pets(owner).collect::<Vec<_>>();
                let ready = pair.len() == 2 && pair.iter().all(|&id| pets.model(id).is_some());
                world.check("both elementals are visible and cost power", ready &&
                    fight.pet_bill(owner).is_some_and(|b| b.major == 2 && b.per_second > 0.));
                if let Some(pool) = fight.recovery_rates(owner).pool {
                    world.report("pair_net_per_second", pool.per_second);
                }
            }
            return;
        }
        let pet = fight.pet_of(owner);
        let hit_s = pet.and_then(|id| pets.hit_s(id));
        let model = pet.and_then(|id| pets.model(id));
        if let Some(state) = pet.and_then(|id| pets.state(world, id)) {
            let state = state.as_str();
            if state == "attack" {
                let elapsed = t - *self.swing_started.get_or_insert(t);
                if hit_s.is_some_and(|h| elapsed >= h) {
                    self.struck = true;
                }
            } else {
                self.swing_started = None;
            }
            self.states.insert(state.to_string());
        }
        if t < 2.0 || !self.exercise {
            world.check(
                "the caster summoned the selected pet beside them",
                hit_s.is_some()
                    && pet.is_some_and(|id| {
                        let dist = fight.distance(id, owner);
                        fight.unit(id).pet_kind() == Some(self.kind.as_str())
                            && (1.0..2.5).contains(&dist)
                    }),
            );
        }
        world.report(&self.kind, pet.is_some());
        if let Some(m) = model {
            world.report("pet_model", m.to_string());
        }
        world.report(
            "pet_states",
            self.states.iter().cloned().collect::<Vec<_>>().join(" "),
        );
        world.report("pet_strike", self.struck);
        if self.exercise && t >= 12.0 && !engine::env::verify_run() {
            eprintln!("pet demo {}: {:?}", self.kind, self.states);
            world.request_exit();
        }
        if self.exercise && t >= 10.0 {
            if let Some(orders) = &self.orders {
                orders.check(world);
            }
            world.check(
                "the pet rested, followed and played a strike through contact",
                self.struck
                    && ["idle", "walk", "run", "attack"]
                        .iter()
                        .all(|s| self.states.contains(*s)),
            );
        }
    }
}
