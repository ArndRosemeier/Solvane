//! A companion's choices on its own guest mirror. Threat tables never travel
//! over the wire. The mob's actual victim is the evidence for joining a fight.
use crate::host::Host;
use crate::intent::{Intent, PlayerId};
use crate::party_chat::Travel;
use solvane_rules::data::{Ability, Cc, Periodic, Resource, TargetKind, Who};
use solvane_rules::fight::PetCommand;
use solvane_rules::{Fight, Pos, Side, UnitId};

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) enum Plan {
    #[default]
    Follow,
    Attack(UnitId),
    // Cautious actions never start a swing. The index is used only on the
    // decision tick, after the host has echoed the selection.
    Cast(UnitId, usize),
}

fn victim(f: &Fight, foe: UnitId) -> Option<UnitId> {
    let mob = f.units().get(foe)?;
    let at = mob.target()?;
    (mob.alive()
        && mob.engaged()
        && mob.side() == Side::Mobs
        && f.unit(at).alive()
        && f.unit(at).side() == Side::Players)
        .then_some(at)
}

fn control(a: &Ability) -> Option<Cc> {
    a.effects
        .statuses
        .iter()
        .filter(|s| s.on == Who::Target)
        .filter_map(|s| s.cc)
        .find(|cc| matches!(cc, Cc::Root | Cc::Mez))
}

fn held(h: &Host, foe: UnitId) -> bool {
    let f = h.fight();
    let mob = f.unit(foe);
    // A rooted foe in striking distance still endangers its victim.
    let safe_root = mob
        .target()
        .is_some_and(|t| f.distance(foe, t) > mob.sheet().reach + 0.5);
    let spare = |cc| cc == Some(Cc::Mez) || (safe_root && cc == Some(Cc::Root));
    mob.statuses(f.time()).any(|(s, _, _, _)| spare(s.cc))
        || h.players().any(|(_, p)| {
            f.unit(p.unit)
                .cast_bar(f.time())
                .is_some_and(|(a, t, _, _)| t == foe && spare(control(a)))
        })
}

fn already_hit(h: &Host, t: UnitId) -> bool {
    let f = h.fight();
    let striking = |u| {
        let ally = f.unit(u);
        (ally.auto_attacking() && ally.target() == Some(t))
            || ally
                .cast_bar(f.time())
                .is_some_and(|(a, at, _, _)| at == t && a.target == TargetKind::Enemy)
    };
    f.unit(t)
        .statuses(f.time())
        .any(|(s, _, _, _)| matches!(s.periodic, Some(Periodic::Damage { .. })))
        || h.players()
            .any(|(_, p)| striking(p.unit) || f.pet_of(p.unit).is_some_and(striking))
}

fn healing_song(a: &Ability) -> bool {
    a.effects.switch && a.effects.statuses.iter().any(|s| matches!(&s.periodic,
        Some(Periodic::Pulse { effects, .. }) if effects.heal.as_ref().is_some_and(|heal| heal.on == Who::Party)))
}

fn support(h: &Host, me: UnitId, assisting: bool) -> Option<Plan> {
    let f = h.fight();
    let own = f.unit(me);
    if !own
        .sheet()
        .abilities
        .iter()
        .any(|a| a.target == TargetKind::Ally || healing_song(a))
    {
        return None;
    }
    let mut hurt = false;
    let mut best = None;
    let mut worst = 1.0;
    for (_, member) in h.players() {
        let t = member.unit;
        if !(assisting || t == me) || !f.unit(t).alive() {
            continue;
        }
        let hp = f.unit(t).hp() / f.max_hp(t);
        if hp >= 0.92 || hp >= worst {
            continue;
        }
        hurt = true;
        let incoming = h.players().any(|(_, p)| {
            f.unit(p.unit)
                .cast_bar(f.time())
                .is_some_and(|(a, at, _, _)| at == t && a.effects.heal.is_some())
        });
        if incoming && hp > 0.3 {
            continue;
        }
        for (i, (a, state)) in f.ability_states_on(me, Some(t)).enumerate() {
            if !state.usable {
                continue;
            }
            if healing_song(a) && !state.active && f.distance(me, t) <= h.rules().combat.songs.range
            {
                return Some(Plan::Cast(me, i));
            }
            if a.target != TargetKind::Ally {
                continue;
            }
            let ward = a
                .effects
                .statuses
                .iter()
                .any(|s| s.absorb.is_some() && s.on == Who::Target);
            let heal = a.effects.heal.is_some()
                || a.effects
                    .statuses
                    .iter()
                    .any(|s| matches!(s.periodic, Some(Periodic::Heal { .. })));
            if (heal && hp < 0.74 || ward && f.unit(t).engaged())
                && !a
                    .effects
                    .statuses
                    .iter()
                    .any(|s| f.status_remaining(t, &s.id).is_some_and(|left| left > 1.0))
            {
                worst = hp;
                best = Some(Plan::Cast(t, i));
                break;
            }
        }
    }
    if !hurt && !own.engaged() {
        if let Some(i) = f
            .ability_states(me)
            .position(|(a, s)| s.active && s.usable && healing_song(a))
        {
            return Some(Plan::Cast(me, i));
        }
    }
    best
}

/// At most four decisions per second, with no mob scan in a peaceful party.
pub(super) fn choose(h: &Host, me: UnitId, leader: UnitId, travel: &Travel) -> Plan {
    let f = h.fight();
    let assist = travel.assisting();
    if let Some(aid) = support(h, me, assist) {
        return aid;
    }
    if !h.players().any(|(_, p)| {
        f.unit(p.unit).engaged() || f.pet_of(p.unit).is_some_and(|pet| f.unit(pet).engaged())
    }) {
        return Plan::Follow;
    }
    let lead = f.unit(leader);
    let focus = lead
        .target()
        .filter(|_| assist && lead.alive() && lead.engaged());
    let mut primary = None;
    let mut extra = None;
    let mut best = f32::INFINITY;
    // Rank the leader's real fight first, then a close attacker. No aggro
    // guesses from faction, selection or an unrelated NPC-vs-NPC battle.
    for m in h.mobs() {
        let t = m.unit;
        let Some(v) = victim(f, t) else { continue };
        let d = f.distance(me, t);
        if (!assist && v != me && f.unit(v).owner() != Some(me))
            || d > if assist { 35.0 } else { 10.0 }
            || held(h, t)
            || !f.sees(me, t)
        {
            continue;
        }
        let score = if Some(t) == focus { -1.0 } else { d };
        if score < best {
            extra = primary;
            primary = Some((t, v));
            best = score;
        } else if extra.is_none_or(|(e, _)| d < f.distance(me, e)) {
            extra = Some((t, v));
        }
    }
    let Some(main) = primary else {
        return Plan::Follow;
    };
    if let Some((t, v)) = extra.filter(|(t, _)| assist && !already_hit(h, *t)) {
        // Leave an add alone once controlled. A live pet follows selection,
        // so don't send one to wake the very mob we're trying to park.
        if f.pet_of(me).is_none() {
            if let Some(i) = f.ability_states_on(me, Some(t)).position(|(a, s)| {
                s.usable
                    && control(a).is_some_and(|cc| {
                        !f.unit(t).sheet().immune.contains(&cc)
                            && (cc == Cc::Mez || f.distance(t, v) > f.unit(t).sheet().reach + 0.5)
                    })
            }) {
                return Plan::Cast(t, i);
            }
        }
    }
    for (t, v) in extra.into_iter().chain([main]) {
        let rescue = assist
            && v != me
            && f.unit(v).owner().is_none()
            && !f
                .unit(v)
                .sheet()
                .abilities
                .iter()
                .any(|a| a.effects.threat.as_ref().is_some_and(|th| th.taunt));
        let interrupt = f.unit(t).casting();
        if !rescue && !interrupt {
            continue;
        }
        if let Some(i) = f.ability_states_on(me, Some(t)).position(|(a, s)| {
            s.usable
                && a.target == TargetKind::Enemy
                && a.aoe.is_none()
                && ((rescue
                    && a.effects
                        .threat
                        .as_ref()
                        .is_some_and(|th| th.taunt || th.flat > 0.0 && a.effects.interrupt))
                    || (interrupt && a.effects.interrupt))
        }) {
            return Plan::Cast(t, i);
        }
    }
    Plan::Attack(main.0)
}

impl Plan {
    pub(super) fn selection(self) -> Option<UnitId> {
        match self {
            Self::Follow => None,
            Self::Attack(t) | Self::Cast(t, _) => Some(t),
        }
    }

    pub(super) fn foe(self) -> Option<UnitId> {
        if let Self::Attack(t) = self {
            Some(t)
        } else {
            None
        }
    }

    /// Check active swings every frame, including an ally's pending mez.
    pub(super) fn unsafe_attack(self, h: &Host) -> bool {
        self.foe()
            .is_some_and(|t| victim(h.fight(), t).is_none() || held(h, t))
    }

    /// Return true when starting a spell that needs the caster to stand still.
    pub(super) fn intents(
        self,
        old: Plan,
        h: &Host,
        me: UnitId,
        decide: bool,
        moving: bool,
        out: &mut Vec<Intent>,
    ) -> bool {
        let f = h.fight();
        let own = f.unit(me);
        if self.foe() != old.foe() && old.foe().is_some() {
            out.push(Intent::AutoAttack(false));
        }
        if self.selection() != old.selection() {
            out.push(Intent::Target(self.selection().map(|t| t as u32)));
        }
        if self.foe() != old.foe() && self.foe().is_some() {
            out.push(Intent::AutoAttack(true));
        }
        if !decide || self.selection() != own.target() {
            return false;
        }
        // A pet holds back while its foe is after someone else (Defensive);
        // a player sends it in with Attack, so a companion does the same.
        if let Some(order) = self.pet_order(h, me) {
            out.push(order);
        }
        if own.casting() {
            return false;
        }
        let ability = match self {
            Self::Follow => f.suggested_upkeep_release(me),
            Self::Cast(_, i) if !own.auto_attacking() => Some(own.sheet().abilities[i].id.as_str()),
            Self::Cast(..) => None,
            Self::Attack(_) => {
                let sheet = own.sheet();
                let save_mana = sheet
                    .abilities
                    .iter()
                    .any(|a| a.target == TargetKind::Ally && a.effects.heal.is_some())
                    && sheet
                        .pool_max
                        .get(&Resource::Mana)
                        .is_some_and(|max| own.pool(Resource::Mana) < *max * 0.5);
                f.suggested_ability_if(me, |a| {
                    control(a).is_none()
                        && !healing_song(a)
                        && (!save_mana || a.target != TargetKind::Enemy || !a.spell)
                        && a.aoe.as_ref().is_none_or(|area| !area.hits_mezzed)
                })
            }
        };
        let Some(id) = ability else { return false };
        // The movement report follows these intents on the same connection.
        // Sending a stationary cast while closing would immediately cancel it.
        let stationary = own
            .sheet()
            .abilities
            .iter()
            .any(|a| a.id == id && a.cast > 0.0 && !a.cast_while_moving);
        if moving && stationary {
            return false;
        }
        out.push(Intent::UseAbility(id.to_owned()));
        stationary
    }
    /// Send a companion's pet at the foe it fights, once the host has echoed
    /// the selection. Only plain attacks: a pet must not wake a parked add.
    fn pet_order(self, h: &Host, me: UnitId) -> Option<Intent> {
        let foe = self.foe()?;
        let f = h.fight();
        let pet = f.pet_of(me)?;
        let (seat, _) = h.players().find(|(_, p)| p.unit == me)?;
        (f.unit(pet).alive()
            && f.unit(pet).target() != Some(foe)
            && !f.pet_staying(me)
            && h.pet_attack_check(seat).is_ok())
        .then_some(Intent::Pet(PetCommand::Attack))
    }

    /// Follow the mirror's installed cover and gate state, and the maps of
    /// the land's solids made where the seat was held (none below the land).
    /// A nearby corner is a steering point, never a reason to stop at
    /// formation distance.
    pub(super) fn waypoint(
        self,
        h: &mut Host,
        seat: PlayerId,
        travel: &Travel,
        underground: bool,
    ) -> (Pos, f32) {
        let (goal, near) = self.goal(h, seat, travel);
        let p = h.player(seat).unwrap();
        let from = p.feet;
        let unit = p.unit;
        if from == goal {
            return (goal, near);
        }
        let corner = h.route_steer_below(unit, from, goal, underground);
        if corner == goal {
            (goal, near)
        } else {
            (corner, 0.0)
        }
    }

    /// Approach from this seat's side instead of piling onto the leader.
    /// A caster already in danger falls back toward the party, never into
    /// unexplored ground beyond the fight.
    pub(super) fn goal(self, h: &Host, seat: PlayerId, travel: &Travel) -> (Pos, f32) {
        let p = h.player(seat).unwrap();
        let leader = h.player(PlayerId(0)).unwrap();
        let f = h.fight();
        let side = match seat.0 {
            1 => -1.0,
            2 => 1.0,
            _ => 0.0,
        };
        let yaw = leader.yaw_deg.to_radians();
        let back = if seat.0 >= 3 { 4.2 } else { 2.5 };
        let formation = [
            leader.feet[0] - yaw.sin() * back + yaw.cos() * side * 2.0,
            leader.feet[1],
            leader.feet[2] - yaw.cos() * back - yaw.sin() * side * 2.0,
        ];
        match self {
            Self::Follow if travel.following() => {
                if h.clear_offset(leader.feet, formation) {
                    (formation, 1.0)
                } else {
                    (leader.feet, 1.2)
                }
            }
            Self::Attack(t) => {
                let sheet = f.unit(p.unit).sheet();
                let enemy = f.unit(t).pos();
                let range = sheet.behaviour.preferred_range;
                let healer = sheet.abilities.iter().any(|a| {
                    a.target == TargetKind::Ally
                        && a.effects.heal.is_some()
                        && a.spell
                        && a.cooldown == 0.0
                });
                if sheet.ranged_weapon || range > 4.0 || healer {
                    if travel.following()
                        && f.distance(p.unit, t) < 4.0
                        && f.distance(leader.unit, t) > 5.0
                    {
                        (leader.feet, 1.2)
                    } else {
                        (
                            enemy,
                            if healer || sheet.ranged_weapon {
                                12.0
                            } else {
                                range.min(14.0)
                            },
                        )
                    }
                } else {
                    let offset = side * sheet.reach.min(1.0) * 0.5;
                    let at = [
                        enemy[0] + yaw.cos() * offset,
                        enemy[1],
                        enemy[2] - yaw.sin() * offset,
                    ];
                    (at, sheet.reach * 0.68)
                }
            }
            _ => (p.feet, 0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Kit, OpenGround, Publisher, WorldSnap};
    use solvane_rules::fight::mirror::{CastMirror, StatusMirror};
    use solvane_rules::Rules;
    use std::{path::Path, sync::OnceLock};

    const SEAT: PlayerId = PlayerId(1);

    fn party(class: &str) -> (Host, UnitId, UnitId, UnitId) {
        static RULES: OnceLock<Rules> = OnceLock::new();
        let r = RULES.get_or_init(|| {
            Rules::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        });
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let mut join = |name, class, race, z| {
            let seat = h
                .join_as(name, Kit::new(class, race, 1), [0., 0., z], 0.)
                .unwrap();
            h.player(seat).unwrap().unit
        };
        let lead = join("Lena", "wizard", "human", 0.);
        let me = join(
            "Ava",
            class,
            if matches!(class, "enchanter" | "magician") {
                "elf"
            } else {
                "human"
            },
            2.,
        );
        let friend = join("Mika", "enchanter", "elf", 4.);
        (h, me, lead, friend)
    }

    fn mirror(h: &Host, snap: &WorldSnap) -> Host {
        Host::from_snapshot(h.rules(), OpenGround, "Downs", vec![], None, snap, SEAT).unwrap()
    }

    fn scout(h: &mut Host, z: f32, camp: usize) -> UnitId {
        h.spawn_mob("redjaw_scout", 7, [0., 0., z], 0., camp, 0)
            .unwrap()
    }

    #[test]
    fn a_guest_routes_around_a_wall_but_respects_wait() {
        use crate::host::BuiltCover;
        use engine::settlement::solids::SolidBox;
        let (mut h, _, _, _) = party("wizard");
        h.put_player(PlayerId(0), [2., 0., 5.], 0.);
        h.put_player(SEAT, [0., 0., -3.], 0.);
        let mut guest = mirror(&h, &Publisher::new().snapshot(&h, 0.));
        guest.install_built_cover(BuiltCover::new(
            vec![SolidBox {
                center: [0., 1.5, 0.],
                half: [2., 1.5, 0.4],
                yaw_deg: 0.,
                pitch_deg: 0.,
            }],
            0.,
        ));
        let mut travel = Travel::default();
        let mut goal = [0.; 3];
        for _ in 0..10 {
            goal = Plan::Follow.waypoint(&mut guest, SEAT, &travel, false).0;
            if goal[0].abs() > 2. {
                break;
            }
        }
        assert!(goal[0].abs() > 2., "straight into the wall: {goal:?}");
        travel.hear("Ava", "Ava, wait here").unwrap();
        assert_eq!(
            Plan::Follow.waypoint(&mut guest, SEAT, &travel, false).0,
            guest.player(SEAT).unwrap().feet
        );
    }

    /// A companion stuck behind an easy pillar (Arnd, 2026-12-20). Held by
    /// it out on the land, its copy of the world gets a map of the land's
    /// solids, as a mob would, and it walks round to its place beside the
    /// leader. A pillar standing on that place sends it to the leader.
    #[test]
    fn a_companion_held_by_a_pillar_walks_round_it_to_the_leader() {
        use crate::nav::{WalkMap, LAND_MAP_HALF_M};
        use engine::solids::Solid;
        let (mut h, _, _, _) = party("wizard");
        h.put_player(PlayerId(0), [0., 0., 6.], 0.);
        h.put_player(SEAT, [-2., 0., -3.], 0.);
        let mut guest = mirror(&h, &Publisher::new().snapshot(&h, 0.));
        let travel = Travel::default();
        let place = [-2., 0., 3.5];
        let pillar = [Solid::post([-2., 0., 0.5], 0.7, 4.)];
        // Blind: straight on into the pillar.
        let at = guest.player(SEAT).unwrap().feet;
        assert_eq!(Plan::Follow.waypoint(&mut guest, SEAT, &travel, false).0, place);
        assert!(guest.wants_land_map_at(at));
        let map = WalkMap::land(&pillar, [at[0], at[2]], LAND_MAP_HALF_M, |_, _| 0.);
        guest.add_land_map(std::sync::Arc::new(map));
        assert!(!guest.wants_land_map_at(at), "one map for the stretch");
        // Below the land (in a cave under it) the land's map does not hold.
        assert_eq!(Plan::Follow.waypoint(&mut guest, SEAT, &travel, true).0, place);
        let r = crate::land::BODY_RADIUS_M;
        let mut at = at;
        for _ in 0..200 {
            let to = Plan::Follow.waypoint(&mut guest, SEAT, &travel, false).0;
            let (dx, dz) = (to[0] - at[0], to[2] - at[2]);
            let d = dx.hypot(dz);
            if (at[0] - place[0]).hypot(at[2] - place[2]) < 0.3 {
                break;
            }
            at = if d > 0.1 { [at[0] + dx / d * 0.1, 0., at[2] + dz / d * 0.1] } else { to };
            let c = engine::glam::Vec2::new(at[0], at[2]);
            assert!(pillar[0].push_out(c, r).is_none(), "walked into the pillar at {at:?}");
            guest.put_player(SEAT, at, 0.);
        }
        assert!((at[0] - place[0]).hypot(at[2] - place[2]) < 0.3, "stuck at {at:?}");
        // Not into a pillar on its own place: beside the leader instead.
        let on_place = [Solid::post(place, 0.7, 4.)];
        let map = WalkMap::land(&on_place, [0., 0.], LAND_MAP_HALF_M, |_, _| 0.);
        guest.add_land_map(std::sync::Arc::new(map));
        guest.put_player(SEAT, [-2., 0., -3.], 0.);
        assert_eq!(Plan::Follow.goal(&guest, SEAT, &travel).0, [0., 0., 6.]);
    }

    #[test]
    fn following_ends_a_combat_song_without_starting_another_one() {
        let (mut h, me, _, _) = party("bard");
        let song = Intent::UseAbility("chant_of_flame".into());
        h.apply_intent(SEAT, song.clone());
        for _ in 0..10 {
            h.tick();
        }
        assert!(h.fight().has_tag(me, "chant_of_flame"));
        let mut intents = vec![];
        let guest = mirror(&h, &Publisher::new().snapshot(&h, 0.));
        Plan::Follow.intents(Plan::Follow, &guest, me, true, true, &mut intents);
        assert_eq!(intents, [song]);
        h.apply_intent(SEAT, intents.pop().unwrap());
        assert!(!h.fight().has_tag(me, "chant_of_flame"));
        Plan::Follow.intents(Plan::Follow, &h, me, true, true, &mut intents);
        assert!(intents.is_empty());
    }

    #[test]
    fn approach_then_cast_without_cancelling_the_summon_with_motion() {
        let (mut h, me, lead, _) = party("magician");
        let mob = scout(&mut h, 25., 0);
        let mut snap = Publisher::new().snapshot(&h, 0.);
        snap.units[lead].engaged = true;
        snap.units[lead].target = Some(mob);
        snap.units[mob].engaged = true;
        snap.units[mob].target = Some(lead);
        snap.units[me].target = Some(mob);
        snap.units[me].auto_attack = true;
        let travel = Travel::default();
        let copy = mirror(&h, &snap);
        let plan = choose(&copy, me, lead, &travel);
        assert_eq!(plan, Plan::Attack(mob));
        let mut intents = vec![];
        assert!(!plan.intents(plan, &copy, me, true, true, &mut intents));
        assert!(intents.is_empty());
        assert!(plan.intents(plan, &copy, me, true, false, &mut intents));
        assert_eq!(intents, [Intent::UseAbility("summon_elemental".into())]);
        h.apply_intent(SEAT, intents.pop().unwrap());
        assert!(h.fight().unit(me).casting());
    }

    #[test]
    fn a_companion_sends_its_pet_at_the_foe_it_fights() {
        let (mut h, me, lead, _) = party("magician");
        let pet = h
            .fight_mut_for_test()
            .restore_pet(me, "earth_elemental")
            .unwrap();
        let mob = scout(&mut h, 12., 0);
        h.apply_intent(SEAT, Intent::Target(Some(mob as u32)));
        let mut snap = Publisher::new().snapshot(&h, 0.);
        snap.units[lead].engaged = true;
        snap.units[lead].target = Some(mob);
        snap.units[mob].engaged = true;
        snap.units[mob].target = Some(lead);
        let travel = Travel::default();
        let copy = mirror(&h, &snap);
        let plan = choose(&copy, me, lead, &travel);
        assert_eq!(plan, Plan::Attack(mob));
        let mut intents = vec![];
        plan.intents(plan, &copy, me, false, false, &mut intents);
        assert!(intents.is_empty(), "only on a decision tick");
        plan.intents(plan, &copy, me, true, true, &mut intents);
        assert_eq!(intents, [Intent::Pet(PetCommand::Attack)]);
        h.apply_intent(SEAT, intents.pop().unwrap());
        h.tick();
        assert_eq!(h.fight().unit(pet).target(), Some(mob));
        // Once the pet is on it, no more orders.
        let copy = mirror(&h, &Publisher::new().snapshot(&h, 0.));
        plan.intents(plan, &copy, me, true, true, &mut intents);
        assert!(!intents.contains(&Intent::Pet(PetCommand::Attack)));
        // A control spell on an add never sends the pet.
        Plan::Cast(mob, 0).intents(Plan::Cast(mob, 0), &copy, me, true, true, &mut intents);
        assert!(!intents.contains(&Intent::Pet(PetCommand::Attack)));
    }

    #[test]
    fn first_level_healer_switches_off_swings_and_waits_for_the_ally_echo() {
        let (mut h, me, lead, friend) = party("cleric");
        let mob = scout(&mut h, 12., 0);
        let mut snap = Publisher::new().snapshot(&h, 0.);
        snap.units[friend].hp *= 0.22;
        snap.units[lead].hp *= 0.55;
        snap.units[me].target = Some(mob);
        snap.units[me].auto_attack = true;
        let copy = mirror(&h, &snap);
        let plan = choose(&copy, me, lead, &Travel::default());
        let mut intents = vec![];
        plan.intents(Plan::Attack(mob), &copy, me, true, false, &mut intents);
        assert_eq!(
            intents,
            [
                Intent::AutoAttack(false),
                Intent::Target(Some(friend as u32))
            ]
        );
        for i in intents.drain(..) {
            h.apply_intent(SEAT, i);
        }
        snap.units[me] = h.fight().mirror(me);
        let copy = mirror(&h, &snap);
        let after = choose(&copy, me, lead, &Travel::default());
        after.intents(plan, &copy, me, true, false, &mut intents);
        assert_eq!(intents, [Intent::UseAbility("sacred_mend".into())]);
        h.apply_intent(SEAT, intents.pop().unwrap());
        assert_eq!(
            h.fight().unit(me).cast_bar(h.fight().time()).unwrap().1,
            friend
        );
    }

    #[test]
    fn a_warrior_protects_the_party_but_leaves_the_watch_alone() {
        let (mut h, me, lead, friend) = party("warrior");
        let guard = h
            .spawn_mob("valenport_town_guard", 40, [1., 0., 1.], 0., 0, 0)
            .unwrap();
        let mob = scout(&mut h, 9., 1);
        let mut snap = Publisher::new().snapshot(&h, 0.);
        snap.units[guard].engaged = true;
        snap.units[guard].target = Some(mob);
        snap.units[lead].engaged = true;
        snap.units[lead].target = Some(guard);
        snap.units[mob].engaged = true;
        snap.units[mob].target = Some(guard);
        let mut travel = Travel::default();
        assert_eq!(choose(&mirror(&h, &snap), me, lead, &travel), Plan::Follow);
        snap.units[mob].target = Some(friend);
        let copy = mirror(&h, &snap);
        let Plan::Cast(at, i) = choose(&copy, me, lead, &travel) else {
            panic!("no rescue")
        };
        assert_eq!(at, mob);
        assert_eq!(copy.fight().unit(me).sheet().abilities[i].id, "provoke");
        let (goal, near) = Plan::Attack(mob).goal(&copy, SEAT, &travel);
        assert!(goal[0] < 0.0, "approach from this seat's side");
        assert!(near < copy.fight().unit(me).sheet().reach);
        travel.hear("Ava", "Ava, wait here").unwrap();
        assert_eq!(choose(&copy, me, lead, &travel), Plan::Follow);
        snap.units[mob].target = Some(me);
        assert_eq!(
            choose(&mirror(&h, &snap), me, lead, &travel),
            Plan::Attack(mob)
        );
    }

    #[test]
    fn control_an_untouched_add_and_preserve_pending_and_active_mez() {
        let (mut h, me, lead, friend) = party("enchanter");
        let first = scout(&mut h, 12., 0);
        let add = scout(&mut h, 8., 1);
        let mut snap = Publisher::new().snapshot(&h, 0.);
        snap.units[lead].engaged = true;
        snap.units[lead].target = Some(first);
        for m in [first, add] {
            snap.units[m].engaged = true;
            snap.units[m].target = Some(lead);
        }
        let travel = Travel::default();
        let copy = mirror(&h, &snap);
        let Plan::Cast(at, i) = choose(&copy, me, lead, &travel) else {
            panic!("no control")
        };
        assert_eq!(at, add);
        assert_eq!(copy.fight().unit(me).sheet().abilities[i].id, "mesmerize");
        let (_, near) = Plan::Attack(first).goal(&copy, SEAT, &travel);
        assert!(near > 5.0, "a ranged caster hangs back");
        snap.units[friend].target = Some(add);
        snap.units[friend].auto_attack = true;
        assert_eq!(
            choose(&mirror(&h, &snap), me, lead, &travel),
            Plan::Attack(first)
        );
        snap.units[friend].auto_attack = false;
        snap.units[friend].cast = Some(CastMirror {
            ability: "mesmerize".into(),
            target: add,
            started: 0.,
            ends: 1.4,
        });
        snap.units[lead].target = Some(add);
        let pending = mirror(&h, &snap);
        assert!(Plan::Attack(add).unsafe_attack(&pending));
        assert_eq!(choose(&pending, me, lead, &travel), Plan::Attack(first));
        snap.units[friend].cast = None;
        snap.units[add].statuses.push(StatusMirror {
            id: "mesmerized".into(),
            source: friend,
            ends: 30.,
            stacks: 1,
            absorb_left: 0.,
        });
        snap.units[first].dead = true;
        let controlled = mirror(&h, &snap);
        assert_eq!(choose(&controlled, me, lead, &travel), Plan::Follow);
        assert!(Plan::Attack(add).unsafe_attack(&controlled));
    }
}
