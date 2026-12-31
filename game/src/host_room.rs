//! Elbow room: where a mob's body stands in a fight, so no two bodies are in
//! one place.
//!
//! The rules bring a mob to a distance of its target and know nothing of how
//! big it is or who else stands there: a pack from one side ends on one spot.
//! The body keeps clear of its target by the size of both, and a place taken
//! by another body sends it on round the target to the next free one. Of two
//! that meet the smaller gives way (among equals the later unit), so nobody
//! pushes back and forth.
use super::*;

/// How far a person's body reaches from its middle (m).
pub const PERSON_M: f32 = 0.45;
/// How far a summoned pet's reaches (m).
const PET_M: f32 = 0.7;
/// Two who fight keep an arm's length between their bodies (m).
const ARM_M: f32 = 0.35;
/// How fast a pet steps aside (m/s).
const PET_MPS: f32 = 3.0;
/// Nobody fights closer than this, however small.
const CLOSEST_M: f32 = 1.3;
/// However big, nobody fights from farther off. (The reach of a blow grows with
/// both bodies, `Fight::gap`, so it lands from there.)
const FARTHEST_M: f32 = 5.0;
/// Steps along the ring in the search for a free place, and how far round (m).
const STEP_M: f32 = 0.3;
const ROUND_M: f32 = 9.0;
/// One who stands moves on only once this share of the room is gone.
const PUT_UP_WITH: f32 = 0.85;
/// How long a body takes to drift aside, about (s).
const DRIFT_S: f32 = 0.25;
/// Bodies this far apart in height are on different floors.
const FLOOR_M: f32 = 2.5;

/// A body others keep clear of, as it stood at the last tick.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stand {
    unit: UnitId,
    feet: [f32; 3],
    girth_m: f32,
    fights: bool,
}

impl Stand {
    /// Whether `other` stays and this one steps aside.
    fn yields_to(&self, other: &Stand) -> bool {
        let rank = |s: &Stand| (!s.fights, s.girth_m);
        let (a, b) = (rank(self), rank(other));
        match a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)) {
            std::cmp::Ordering::Equal => self.unit > other.unit,
            order => order.is_lt(),
        }
    }

    /// On the floor `feet` is on.
    fn near(&self, feet: [f32; 3]) -> bool {
        (self.feet[1] - feet[1]).abs() < FLOOR_M
    }

    /// Whether this body has `share` of the room it needs at `p`.
    fn fits(&self, p: [f32; 3], others: &[&Stand], share: f32) -> bool {
        others.iter().all(|s| flat::dist(s.feet, p) >= (s.girth_m + self.girth_m) * share)
    }
}

/// How far a body stands beside the place the fight gives it, and how fast
/// that changes: it drifts there and never springs aside, whatever the chase
/// does meanwhile.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aside {
    by: [f32; 2],
    mps: [f32; 2],
}

impl Aside {
    /// On its way to `place` beside `want`, `dt` seconds on (critically damped).
    pub(super) fn toward(self, place: [f32; 3], want: [f32; 3], dt: f32) -> Self {
        let mut on = self;
        let k = 1.0 / DRIFT_S;
        for (i, to) in [place[0] - want[0], place[2] - want[2]].into_iter().enumerate() {
            let off = self.by[i] - to;
            let push = (self.mps[i] + k * off) * dt;
            let fade = (-k * dt).exp();
            on.by[i] = to + (off + push) * fade;
            on.mps[i] = (self.mps[i] - k * push) * fade;
        }
        on
    }

    pub(super) fn from(self, want: [f32; 3]) -> [f32; 3] {
        [want[0] + self.by[0], want[1], want[2] + self.by[1]]
    }
}

impl Host {
    /// Whoever draws a mob says how far its body reaches from its middle. A
    /// guest is told by the host, so both count the same reach.
    pub fn set_girth(&mut self, unit: UnitId, girth_m: f32) {
        if !self.is_mirror() {
            self.take_girth(unit, girth_m);
        }
    }

    pub(super) fn take_girth(&mut self, unit: UnitId, girth_m: f32) {
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.girth_m = girth_m;
            self.fight.set_bulk(unit, (girth_m - PERSON_M).max(0.0));
        }
    }

    fn stand(&self, m: &Mob) -> Stand {
        let fights = self.fight.unit(m.unit).engaged() && !m.returning;
        Stand { unit: m.unit, feet: m.feet, girth_m: m.girth_m, fights }
    }

    /// Notes where every living body is, once a tick, and moves the summoned
    /// pets that fight out of anybody's way.
    pub(super) fn room_tick(&mut self) {
        let mut stands = std::mem::take(&mut self.stands);
        stands.clear();
        let awake = self.mobs.awake().iter().filter_map(|u| self.mobs.get(u));
        stands.extend(awake.filter(|m| !m.aloft && !m.hangs_up() && self.fight.unit(m.unit).alive()).map(|m| self.stand(m)));
        // A player goes where they please: everybody else steps aside.
        stands.extend(self.players.values().map(|p| Stand { unit: p.unit, feet: p.feet, girth_m: PERSON_M, fights: false }));
        for p in self.players.values() {
            // (A charmed mob has a body of its own, noted above: `elbow_room` finds its place. As a pet
            // it would step aside from itself, round and round its foe.)
            let Some(id) = self.fight.pet_of(p.unit).filter(|id| self.mobs.get(id).is_none()) else { continue };
            let pet = self.fight.unit(id);
            let mut me = Stand { unit: id, feet: pet.pos(), girth_m: PET_M, fights: pet.engaged() };
            if let Some(foe) = pet.target().filter(|t| pet.engaged() && self.fight.unit(*t).alive()) {
                let to = self.fight.unit(foe).pos();
                let others: Vec<&Stand> = stands.iter().filter(|s| s.unit != foe && s.near(me.feet)).collect();
                if !me.fits(me.feet, &others, PUT_UP_WITH) {
                    let ring = flat::dist(me.feet, to).max(self.arms_length(PET_M, foe));
                    let place = round(to, ring, bearing(to, &me), me.feet[1], &me, &others).unwrap_or(me.feet);
                    let step = (PET_MPS / TICK_HZ / flat::dist(me.feet, place).max(1e-3)).min(1.0);
                    me.feet[0] += (place[0] - me.feet[0]) * step;
                    me.feet[2] += (place[2] - me.feet[2]) * step;
                    self.fight.set_pos(id, me.feet);
                }
            }
            stands.push(me);
        }
        self.stands = stands;
    }

    /// How far a body of `girth_m` stays from the middle of `foe`.
    fn arms_length(&self, girth_m: f32, foe: UnitId) -> f32 {
        let foes = self.mobs.get(&foe).map_or(PERSON_M, |f| f.girth_m);
        (girth_m + foes + ARM_M).clamp(CLOSEST_M, FARTHEST_M)
    }

    /// Where the body of `m` goes when the fight wants it at `want`: clear of
    /// its target, and from there on beside the other bodies.
    pub(super) fn elbow_room(&self, m: &Mob, want: [f32; 3]) -> ([f32; 3], [f32; 3]) {
        let u = self.fight.unit(m.unit);
        let Some(foe) = u.target().filter(|_| u.engaged() && !m.returning) else {
            return (want, want);
        };
        let to = self.fight.unit(foe).pos();
        let me = self.stand(m);
        let here = bearing(to, &me);
        let (off, least) = (flat::dist(want, to), self.arms_length(m.girth_m, foe));
        let ring = off.max(least);
        // (One that cannot see its foe comes closer: it stands behind something.)
        let want = if least > off && self.fight.sees(m.unit, foe) { on_ring(to, here, ring, want[1]) } else { want };
        let others: Vec<&Stand> = (self.stands.iter())
            .filter(|s| s.unit != m.unit && s.unit != foe && me.yields_to(s) && s.near(m.feet) && flat::dist(s.feet, want) < ROUND_M)
            .collect();
        if me.fits(want, &others, 1.0) {
            return (want, want);
        }
        // It has a place already, at about the right distance: it stays.
        let mine = flat::dist(m.feet, to);
        if m.speed_mps < 0.2 && (ring - 0.3..ring + 2.5 * m.girth_m).contains(&mine) && me.fits(m.feet, &others, PUT_UP_WITH) {
            return (want, m.feet);
        }
        (want, round(to, ring, here, want[1], &me, &others).unwrap_or(want))
    }
}

/// The heading from `to` to where `me` stands. Two in one spot part ways,
/// each to a side of its own.
fn bearing(to: [f32; 3], me: &Stand) -> f32 {
    match flat::dist(me.feet, to) > 0.05 {
        true => flat::yaw_to(to, me.feet),
        false => me.unit as f32 * 137.5,
    }
}

fn on_ring(to: [f32; 3], yaw: f32, r: f32, y: f32) -> [f32; 3] {
    let [x, _, z] = flat::ahead(to, yaw, r);
    [x, y, z]
}

/// The nearest place round `to` free of `others`, from the heading `here` on;
/// in a second row when the first is full.
fn round(to: [f32; 3], ring: f32, here: f32, y: f32, me: &Stand, others: &[&Stand]) -> Option<[f32; 3]> {
    for row in 0..3 {
        let r = ring + row as f32 * 1.8 * me.girth_m;
        let half_round = (ROUND_M.min(r * std::f32::consts::PI) / STEP_M) as i32;
        let step_deg = (STEP_M / r).to_degrees();
        for k in 0..=half_round {
            for side in [1.0, -1.0] {
                let p = on_ring(to, here + side * k as f32 * step_deg, r, y);
                if me.fits(p, others, 1.0) {
                    return Some(p);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_rules::test_rules as rules;

    /// Mobs of these sizes run at one player from one side; how close any two
    /// bodies are in the end, over the room they need, and how far they still move.
    fn pack(girths: &[f32]) -> (f32, f32) {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.0; 3], 0.0);
        let mine = h.player(me).unwrap().unit;
        h.apply_intent(me, Intent::Cheat(crate::intent::Cheat::God(true)));
        let mut units = vec![];
        for (i, g) in girths.iter().enumerate() {
            let u = h.spawn_mob("redjaw_guard", 9, [i as f32 * 0.4, 0.0, 14.0], 180.0, 0, i).unwrap();
            h.set_girth(u, *g);
            h.fight.aggro(u, mine);
            units.push(u);
        }
        let dt = 1.0 / 60.0;
        let mut moved = 0.0f32;
        for f in 0..720 {
            h.report_motion(me, Motion { grounded: true, ..Default::default() });
            if f % 3 == 0 {
                h.tick();
            }
            for u in &units {
                let Some(o) = h.mob_order(*u, dt) else { continue };
                let p = o.teleport.unwrap_or(h.mob(*u).unwrap().feet);
                h.report_mob(*u, [p[0] + o.velocity[0] * dt, 0.0, p[2] + o.velocity[2] * dt], false);
                if f > 600 {
                    moved = moved.max(o.velocity[0].hypot(o.velocity[2]));
                }
            }
        }
        let bodies: Vec<(f32, [f32; 3])> = units.iter().map(|u| h.mob(*u).unwrap()).map(|m| (m.girth_m, m.feet)).collect();
        let mut least = f32::MAX;
        for (i, (g, p)) in bodies.iter().enumerate() {
            least = least.min(flat::dist(*p, [0.0; 3]) / (g + PERSON_M + ARM_M));
            for (o, q) in &bodies[i + 1..] {
                least = least.min(flat::dist(*p, *q) / (g + o));
            }
        }
        (least, moved)
    }

    #[test]
    fn a_dragon_and_its_foe_strike_each_other_across_its_claws() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join_as("Ava", Kit::new("warrior", "human", 20), [0.0; 3], 0.0).unwrap();
        let mine = h.player(me).unwrap().unit;
        let foe = h.spawn_mob("redjaw_guard", 20, [0.0, 0.0, 3.8], 180.0, 0, 0).unwrap();
        assert!(h.fight.gap(mine, foe) > 3.05, "a person's blow does not reach so far");
        h.set_girth(foe, 3.0);
        assert!(h.fight.gap(mine, foe) < 3.0 && h.arms_length(3.0, mine) > 3.7);
        // Whoever comes into the slot next is no dragon.
        let sheet = h.fight.unit(foe).sheet().clone();
        h.fight.recycle_unit(foe, sheet, Side::Mobs, [0.0, 0.0, 3.8]);
        assert!(h.fight.gap(mine, foe) > 3.05);
    }

    #[test]
    fn a_fighting_pet_never_stands_in_its_owner() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join_as("Ava", Kit::new("magician", "elf", 20), [0.0; 3], 0.0).unwrap();
        let mine = h.player(me).unwrap().unit;
        h.apply_intent(me, Intent::Cheat(crate::intent::Cheat::God(true)));
        let pet = h.fight.restore_pet(mine, "earth_elemental").unwrap();
        let foe = h.spawn_mob("redjaw_guard", 20, [0.0, 0.0, 2.2], 180.0, 0, 0).unwrap();
        h.fight.set_pos(pet, [0.0, 0.0, -2.0]);
        h.fight.aggro(foe, mine);
        h.fight.aggro(foe, pet);
        for _ in 0..80 {
            h.report_motion(me, Motion { grounded: true, ..Default::default() });
            h.tick();
        }
        let p = h.fight.unit(pet).pos();
        assert!(h.fight.unit(pet).engaged());
        assert!(flat::dist(p, [0.0; 3]) > (PET_M + PERSON_M) * PUT_UP_WITH - 0.02, "the pet at {p:?}");
    }

    /// Arnd, 2026-12-28: "when i send a charmed mob to attack it often circles its target."
    #[test]
    fn a_charmed_mob_stands_still_before_whom_it_fights() {
        use solvane_rules::fight::PetCommand;
        for girths in [[0.45, 0.45], [1.2, 0.45], [0.45, 1.2], [1.2, 3.0]] {
            let mut h = crate::host::tests::charm_host();
            let me = h.join_as("Ava", Kit::new("enchanter", "human", 30), [0.0; 3], 0.0).unwrap();
            h.apply_intent(me, Intent::Cheat(crate::intent::Cheat::God(true)));
            let thrall = h.spawn_mob("redjaw_scout", 20, [0.0, 0.0, 12.0], 180.0, 0, 0).unwrap();
            let foe = h.spawn_mob("redjaw_guard", 25, [14.0, 0.0, 20.0], 180.0, 1, 0).unwrap();
            h.set_girth(thrall, girths[0]);
            h.set_girth(foe, girths[1]);
            let dt = 1.0 / 60.0;
            let run = |h: &mut Host, seconds: f32| {
                let (mut walked, mut fought) = (0.0f32, 0);
                for f in 0..(seconds / dt) as usize {
                    h.report_motion(me, Motion { grounded: true, ..Default::default() });
                    if f % 3 == 0 {
                        h.tick();
                    }
                    for u in [thrall, foe] {
                        let Some(o) = h.mob_order(u, dt) else { continue };
                        let p = o.teleport.unwrap_or(h.mob(u).unwrap().feet);
                        h.report_mob(u, [p[0] + o.velocity[0] * dt, 0.0, p[2] + o.velocity[2] * dt], false);
                        if u == thrall {
                            walked += o.velocity[0].hypot(o.velocity[2]) * dt;
                        }
                    }
                    let t = h.fight.unit(thrall);
                    fought += (t.charmed() && t.target() == Some(foe) && h.fight.in_range(thrall, foe)) as i32;
                }
                (walked, fought as f32 * dt)
            };
            h.apply_intent(me, Intent::Target(Some(thrall as u32)));
            h.apply_intent(me, Intent::UseAbility("dire_charm".into()));
            run(&mut h, 3.0);
            assert!(h.fight.unit(thrall).charmed(), "the charm takes hold");
            h.apply_intent(me, Intent::Target(Some(foe as u32)));
            h.apply_intent(me, Intent::Pet(PetCommand::Attack));
            run(&mut h, 6.0);
            let (walked, fought) = run(&mut h, 3.0);
            assert!(fought > 2.9, "{girths:?}: it fights for {fought:.1} of 3 s");
            assert!(walked < 0.3, "{girths:?}: it walks {walked:.1} m round its foe");
        }
    }

    #[test]
    fn no_two_bodies_of_a_pack_stand_in_one_place() {
        for girths in [&[0.45; 5][..], &[1.2, 1.2], &[1.2, 0.45, 0.45, 0.45], &[3.0], &[3.0, 0.45, 0.45]] {
            let (least, moved) = pack(girths);
            assert!(least > PUT_UP_WITH - 0.02, "{girths:?}: {least:.2} of the room they need");
            assert!(moved < 0.05, "{girths:?}: still shuffling at {moved:.2} m/s");
        }
    }
}
