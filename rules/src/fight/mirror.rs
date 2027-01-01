//! A co-op guest's copy of the host's fight.
//!
//! The host runs the fight; a guest shows it. Both build every unit's sheet
//! from the same data (a mob from the bestiary, a player from their class and
//! things, a pet from its template), so only what a fight changes travels:
//! [`UnitMirror`], taken on the host with [`Fight::mirror`] and put on the
//! guest's copy with [`Fight::apply_mirror`]. The guest's fight never steps;
//! [`Fight::set_time`] keeps its clock on the host's, so cooldowns, casts and
//! statuses count down the same.
//!
//! Numbers are rounded (centimetres, tenths of health, hundredths of a
//! second): a unit whose rounded state did not change need not be sent.

use super::{pet_orders::PetOrders, Cast, Fight, PetStance, Pos, Status, UnitId};
use crate::data::{Effects, Resource, StatusDef};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

/// One unit's fight state, as a guest needs it to show the unit and predict
/// its own character (speed and health come from its statuses).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct UnitMirror {
    #[serde(rename = "h")]
    pub hp: f32,
    #[serde(rename = "p", default, skip_serializing_if = "Vec::is_empty")]
    pub pools: Vec<(Resource, f32)>,
    #[serde(rename = "x")]
    pub pos: Pos,
    #[serde(rename = "d", default, skip_serializing_if = "is_false")]
    pub dead: bool,
    #[serde(rename = "e", default, skip_serializing_if = "is_false")]
    pub engaged: bool,
    #[serde(rename = "t", default, skip_serializing_if = "Option::is_none")]
    pub target: Option<UnitId>,
    #[serde(rename = "aa", default, skip_serializing_if = "is_false")]
    pub auto_attack: bool,
    #[serde(rename = "med", default, skip_serializing_if = "is_false")]
    pub meditating: bool,
    /// A bow class fights at close quarters with its blades ([`super::Fight::fights_close`]).
    #[serde(rename = "cq", default, skip_serializing_if = "is_false")]
    pub close: bool,
    #[serde(rename = "o", default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<UnitId>,
    /// The ordered active links. The pet's owner alone survives its death.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pets: Vec<UnitId>,
    /// The pet the owner picked to look after.
    #[serde(rename = "cp", default, skip_serializing_if = "Option::is_none")]
    pub chosen_pet: Option<UnitId>,
    /// A mob charmed by its owner: it fights on the owner's side.
    #[serde(rename = "ch", default, skip_serializing_if = "is_false")]
    pub charmed: bool,
    #[serde(rename = "ps", default, skip_serializing_if = "is_defensive")]
    pub pet_stance: PetStance,
    #[serde(rename = "stay", default, skip_serializing_if = "is_false")]
    pub pet_staying: bool,
    #[serde(rename = "c", default, skip_serializing_if = "Option::is_none")]
    pub cast: Option<CastMirror>,
    #[serde(rename = "s", default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<StatusMirror>,
    /// When each ability is ready again (fight time), for players.
    #[serde(rename = "cd", default, skip_serializing_if = "Vec::is_empty")]
    pub ready_at: Vec<(String, f32)>,
    /// Until when the unit can start nothing (an instant release or failed feign), for players.
    #[serde(rename = "g", default, skip_serializing_if = "is_zero")]
    pub locked_until: f32,
}

/// A cast in progress.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CastMirror {
    #[serde(rename = "a")]
    pub ability: String,
    #[serde(rename = "t")]
    pub target: UnitId,
    #[serde(rename = "s")]
    pub started: f32,
    #[serde(rename = "e")]
    pub ends: f32,
}

/// A status on a unit.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StatusMirror {
    pub id: String,
    /// Who put it there.
    #[serde(rename = "f")]
    pub source: UnitId,
    /// Toggles and permanent charms have no expiry. JSON null represents positive infinity.
    #[serde(rename = "e", with = "status_expiry")]
    pub ends: f32,
    #[serde(rename = "n", default = "one", skip_serializing_if = "is_one")]
    pub stacks: u32,
    #[serde(rename = "ab", default, skip_serializing_if = "is_zero")]
    pub absorb_left: f32,
}

// Both snapshots and deltas use this codec. A single permanent passive
// must not prevent a guest from decoding the entire fight.
mod status_expiry {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(end: &f32, out: S) -> Result<S::Ok, S::Error> {
        if *end == f32::INFINITY {
            out.serialize_none()
        } else if end.is_finite() {
            out.serialize_some(end)
        } else {
            Err(serde::ser::Error::custom("invalid status expiry"))
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<f32, D::Error> {
        Ok(Option::<f32>::deserialize(input)?.unwrap_or(f32::INFINITY))
    }
}

fn is_defensive(stance: &PetStance) -> bool {
    *stance == PetStance::default()
}
fn is_false(b: &bool) -> bool {
    !*b
}
fn is_zero(v: &f32) -> bool {
    *v == 0.0
}
fn is_one(v: &u32) -> bool {
    *v == 1
}
fn one() -> u32 {
    1
}

/// Rounded to `step` (so an unchanged state compares equal).
fn q(v: f32, step: f32) -> f32 {
    if v.is_finite() {
        (v / step).round() * step
    } else {
        v
    }
}

/// Times far in the future (toggles, "never") stay as they are.
fn qt(v: f32) -> f32 {
    if v.abs() > 1.0e6 {
        v
    } else {
        q(v, 0.01)
    }
}

/// Every status definition an effects record can put on someone, by id.
fn collect_effects(fx: &Effects, out: &mut BTreeMap<String, Arc<StatusDef>>) {
    for s in &fx.statuses {
        collect_status(s, out);
    }
}

fn collect_status(s: &StatusDef, out: &mut BTreeMap<String, Arc<StatusDef>>) {
    if out.contains_key(&s.id) {
        return;
    }
    out.insert(s.id.clone(), Arc::new(s.clone()));
    for p in &s.procs {
        for fx in &p.effects {
            collect_effects(fx, out);
        }
    }
    if let Some(crate::data::Periodic::Pulse { effects, .. }) = &s.periodic {
        collect_effects(effects, out);
    }
}

impl Fight<'_> {
    /// Unit `id`'s state for a guest (rounded).
    pub fn mirror(&self, id: UnitId) -> UnitMirror {
        let u = &self.units[id];
        let now = self.t;
        let controlled = u.controlled;
        UnitMirror {
            hp: q(u.hp, 0.1),
            pools: u.pools.iter().map(|(r, v)| (*r, q(*v, 0.1))).collect(),
            pos: [q(u.pos[0], 0.01), q(u.pos[1], 0.01), q(u.pos[2], 0.01)],
            dead: !u.alive,
            engaged: u.engaged,
            target: u.target,
            auto_attack: u.auto_attacking(),
            meditating: u.meditating,
            close: u.close,
            owner: u.owner,
            pets: self.pets_of(id).collect(),
            chosen_pet: u.chosen_pet(),
            charmed: u.charmed.is_some(),
            pet_stance: u.orders.stance(),
            pet_staying: u.orders.staying(),
            cast: u.cast.as_ref().map(|c| CastMirror {
                ability: c.ability.id.clone(),
                target: c.target,
                started: qt(c.started),
                ends: qt(c.ends),
            }),
            statuses: u
                .statuses
                .iter()
                .map(|s| StatusMirror {
                    id: s.def.id.clone(),
                    source: s.source,
                    ends: qt(s.ends),
                    stacks: s.stacks,
                    absorb_left: q(s.absorb_left, 0.1),
                })
                .collect(),
            // Only a player's own bar shows cooldowns; mobs' stay at home.
            ready_at: if controlled {
                u.ready_at
                    .iter()
                    .filter(|(_, t)| **t > now)
                    .map(|(a, t)| (a.clone(), qt(*t)))
                    .collect()
            } else {
                vec![]
            },
            locked_until: if controlled && u.locked_until > now {
                qt(u.locked_until)
            } else {
                0.0
            },
        }
    }

    /// The fight's clock, as the host's (a guest's copy never steps).
    pub fn set_time(&mut self, t: f32) {
        if t.is_finite() {
            self.t = t;
        }
    }

    /// Build the same unit on both sides. The active link on the owner
    /// comes separately from the summon or the owner's mirror (old pets
    /// can still occupy dead slots in the snapshot).
    pub fn add_pet_mirror(&mut self, owner: UnitId, kind: &str) -> Result<UnitId, String> {
        let sheet = self.summon_sheet(owner, kind)?;
        let side = self.units[owner].side;
        let pos = self.units[owner].pos;
        let id = self.add_unit_at(sheet, side, pos);
        self.units[id].team = self.units[owner].team;
        self.units[id].pet_kind = Some(kind.to_string());
        self.units[id].owner = Some(owner);
        Ok(id)
    }

    /// Where status `id` on unit `holder` (put there by `source`) comes from:
    /// what is on it already, the source's and the holder's sheets, then
    /// every sheet in the fight, then the data (a mob out of the guest's sight
    /// put it on a friend far away, or its giver no longer has the ability).
    fn find_status(&self, holder: UnitId, source: UnitId, id: &str) -> Option<Arc<StatusDef>> {
        if let Some(s) = self.units[holder].statuses.iter().find(|s| s.def.id == id) {
            return Some(s.def.clone());
        }
        let mut order = vec![source, holder];
        order.extend(0..self.units.len());
        for u in order {
            let Some(unit) = self.units.get(u) else {
                continue;
            };
            let mut defs = BTreeMap::new();
            let sheet = &unit.sheet;
            for a in &sheet.abilities {
                collect_effects(&a.effects, &mut defs);
            }
            for p in &sheet.passives {
                collect_status(p, &mut defs);
            }
            for fx in sheet.augments.values().flatten() {
                collect_effects(fx, &mut defs);
            }
            for b in sheet.pet_boons.values() {
                for p in b.pet.iter().chain(&b.owner) {
                    collect_status(p, &mut defs);
                }
            }
            if let Some(d) = defs.remove(id) {
                return Some(d);
            }
        }
        self.rules.status(id).cloned()
    }

    /// Puts the host's state of unit `id` on this copy. Fails (and changes
    /// nothing) when the state names a status or ability this copy's sheets
    /// do not have: then host and guest do not run the same data.
    pub fn apply_mirror(&mut self, id: UnitId, m: &UnitMirror) -> Result<(), String> {
        if id >= self.units.len() {
            return Err(format!("unit {id} is not in this fight"));
        }
        let mut statuses = Vec::with_capacity(m.statuses.len());
        for s in &m.statuses {
            let source = s.source.min(self.units.len() - 1);
            let def = self.find_status(id, source, &s.id).ok_or_else(|| {
                format!(
                    "status {} on {} is in no sheet here",
                    s.id, self.units[id].sheet.name
                )
            })?;
            // Keep a running status's own numbers (ticks, procs) when it is the same one.
            let old = self.units[id]
                .statuses
                .iter()
                .find(|o| o.def.id == s.id && o.source == s.source);
            statuses.push(Status {
                def,
                source: s.source,
                ends: s.ends,
                stacks: s.stacks,
                next_tick: old.map_or(s.ends, |o| o.next_tick),
                tick: old.map_or(0.0, |o| o.tick),
                per_tick: old.map_or(0.0, |o| o.per_tick),
                absorb_left: s.absorb_left,
                proc_ready: old.map_or_else(Vec::new, |o| o.proc_ready.clone()),
                applied_at: old.map_or(self.t, |o| o.applied_at),
                control: None, // Only the host rolls breaks.
            });
        }
        let cast = match &m.cast {
            None => None,
            Some(c) => {
                let ability = self.units[id]
                    .sheet
                    .abilities
                    .iter()
                    .find(|a| a.id == c.ability)
                    .cloned()
                    .ok_or_else(|| {
                        format!(
                            "{} casts {}, which is not on its sheet here",
                            self.units[id].sheet.name, c.ability
                        )
                    })?;
                Some(Cast {
                    ability,
                    target: c.target,
                    ends: c.ends,
                    started: c.started,
                })
            }
        };
        let u = &mut self.units[id];
        u.hp = m.hp;
        u.pools = m.pools.iter().copied().collect();
        if m.pos.iter().all(|v| v.is_finite()) {
            u.pos = m.pos;
        }
        u.alive = !m.dead;
        u.engaged = m.engaged;
        u.target = m.target;
        let track = u.side == super::Side::Mobs && m.target.is_some();
        u.swings = if m.auto_attack {
            super::Swings::On
        } else {
            super::Swings::Off
        };
        u.sat_at = None;
        u.meditating = m.meditating;
        u.close = m.close;
        u.owner = m.owner;
        u.mirror_roster(&m.pets, m.chosen_pet);
        let owner_side = m
            .owner
            .and_then(|o| self.units.get(o))
            .map(|o| (o.side, o.team));
        let u = &mut self.units[id];
        match (m.charmed, u.charmed, owner_side) {
            (true, None, Some((side, team))) => {
                u.charmed = Some(super::Charmed {
                    side: u.side,
                    team: u.team,
                });
                u.side = side;
                u.team = team;
            }
            (false, Some(c), _) => {
                u.charmed = None;
                u.side = c.side;
                u.team = c.team;
            }
            _ => {}
        }
        u.orders = PetOrders::mirrored(m.pet_stance, m.pet_staying);
        u.cast = cast;
        u.statuses = statuses;
        if u.controlled {
            u.ready_at = m.ready_at.iter().cloned().collect();
            u.locked_until = m.locked_until;
        }
        if track {
            self.combat_refs.insert(id);
        }
        if m.dead {
            self.alive_units.remove(&id);
        } else {
            self.alive_units.insert(id);
        }
        Ok(())
    }
}
