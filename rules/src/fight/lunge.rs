//! A committed lunge replaces ordinary steering and attacks. The host chooses
//! a clear lane in the room. Combat still owns targets, control and damage.
use super::{Cause, Fight, Pos, UnitId};
use crate::load::LoadError;

#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lunge {
    pub windup_s: f32,
    pub travel_s: f32,
    pub recovery_s: f32,
    pub salt_recovery_s: f32,
    pub cooldown_s: f32,
    pub distance_m: f32,
    pub radius_m: f32,
    pub impact: f32,
    pub front_multiplier: f32,
    pub flank_multiplier: f32,
}

impl Lunge {
    pub(crate) fn validate(&self) -> Result<(), LoadError> {
        if [
            self.windup_s,
            self.travel_s,
            self.recovery_s,
            self.salt_recovery_s,
            self.cooldown_s,
            self.distance_m,
            self.radius_m,
            self.impact,
            self.front_multiplier,
            self.flank_multiplier,
        ]
        .into_iter()
        .all(|n| n.is_finite() && n > 0.)
            && self.salt_recovery_s > self.recovery_s
            && self.front_multiplier < 1.
            && self.flank_multiplier > 1.
            && self.radius_m < self.distance_m
        {
            Ok(())
        } else {
            Err(LoadError("ai.lunge needs positive values, a longer salt recovery, a narrow lane and a weaker flank".into()))
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Posture {
    /// Fixed horizontal heading of the plate, in world coordinates.
    Plated([f32; 2]),
    Exposed,
}

impl Fight<'_> {
    pub fn hold_posture(&mut self, unit: UnitId, posture: Option<Posture>) {
        self.units[unit].posture = posture;
    }

    /// The current target may start a warning. A stun, root or charm can
    /// still prevent the charge. The trajectory never tracks a new target.
    pub fn lunge_target(&self, unit: UnitId) -> Option<Pos> {
        let u = self.unit(unit);
        if !u.engaged() || !self.can_follow(unit) || u.charmed() || u.casting() {
            return None;
        }
        let target = self.selected_foe(unit)?;
        self.sees(unit, target).then(|| self.unit(target).pos())
    }

    pub(super) fn posture_multiplier(&self, user: UnitId, target: UnitId, periodic: bool) -> f32 {
        if periodic || user == target {
            return 1.;
        }
        let p = self.unit(target);
        let spec = &self.rules.ai.lunge;
        match p.posture {
            None => 1.,
            Some(Posture::Exposed) => spec.flank_multiplier,
            Some(Posture::Plated([x, z])) => {
                let from = self.unit(user).pos();
                let dx = from[0] - p.pos[0];
                let dz = from[2] - p.pos[2];
                if dx * x + dz * z >= 0.5 * dx.hypot(dz) {
                    spec.front_multiplier
                } else {
                    spec.flank_multiplier
                }
            }
        }
    }

    /// As with persistent boss hazards, check every recipient at impact.
    /// Include player summons and exclude those behind cover or upstairs.
    pub fn sweep_lane(&mut self, source: UnitId, from: Pos, to: Pos, struck: &mut Vec<UnitId>) {
        if !self.unit(source).alive() {
            return;
        }
        let spec = &self.rules.ai.lunge;
        let dx = to[0] - from[0];
        let dz = to[2] - from[2];
        let len_sq = (dx * dx + dz * dz).max(f32::EPSILON);
        for i in 0..self.player_units.len() {
            let id = self.player_units[i];
            let p = self.unit(id).pos();
            let x = p[0] - from[0];
            let z = p[2] - from[2];
            let t = ((x * dx + z * dz) / len_sq).clamp(0., 1.);
            if (x - t * dx).hypot(z - t * dz) <= spec.radius_m
                && super::same_floor(p, from)
                && !struck.contains(&id)
                && self.can_target_foe(source, id)
                && self.sees(source, id)
            {
                struck.push(id);
                self.harm_from(
                    Some(source),
                    id,
                    spec.impact,
                    Cause::Ability("slime_rush".into()),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fight::Space;
    use crate::{Rules, Side};
    use solvane_base::flat;
    use std::path::Path;

    #[test]
    fn only_direct_front_hits_meet_the_plate_and_reset_releases_it() {
        let r = Rules::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap();
        let sheet = r.boss_sheet("lady_isolde", "normal").unwrap();
        let mut f = Fight::new(&r, 1, r.combat.tick);
        let source = f.add_unit(sheet.clone(), Side::Mobs, 0.);
        let front = f.add_unit(sheet.clone(), Side::Players, 1.);
        let side = f.add_unit_at(sheet, Side::Players, [0., 0., 1.]);
        f.aggro(source, front);
        f.hold_posture(source, Some(Posture::Plated([1., 0.])));
        let spec = &r.ai.lunge;
        assert_eq!(
            f.posture_multiplier(front, source, false),
            spec.front_multiplier
        );
        assert_eq!(
            f.posture_multiplier(side, source, false),
            spec.flank_multiplier
        );
        assert_eq!(f.posture_multiplier(front, source, true), 1.);
        f.hold_posture(source, Some(Posture::Exposed));
        assert_eq!(
            f.posture_multiplier(front, source, false),
            spec.flank_multiplier
        );
        f.reset(source);
        assert_eq!(f.posture_multiplier(front, source, false), 1.);
    }

    #[test]
    fn a_sweep_hits_once_and_respects_cover_height_and_aggro_off() {
        struct Wall;
        impl Space for Wall {
            fn distance(&self, a: Pos, b: Pos) -> f32 {
                flat::dist(a, b)
            }
            fn sees(&self, _: Pos, b: Pos) -> bool {
                b[2] >= 0.
            }
        }
        let r = Rules::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap();
        let sheet = r.boss_sheet("lady_isolde", "normal").unwrap();
        let mut f = Fight::new(&r, 1, r.combat.tick);
        f.set_space(Wall);
        let source = f.add_unit(sheet.clone(), Side::Mobs, 0.);
        let mut add = |y, z| f.add_unit_at(sheet.clone(), Side::Players, [3., y, z]);
        let edge = add(0., r.ai.lunge.radius_m);
        let quiet = add(0., 0.);
        let hidden = add(0., -0.1);
        let above = add(3., 0.);
        let outside = add(0., r.ai.lunge.radius_m + 0.01);
        f.set_aggro_off(quiet, true);
        let hp = f.unit(edge).hp();
        let mut struck = vec![];
        for _ in 0..2 {
            f.sweep_lane(source, [0.; 3], [6., 0., 0.], &mut struck);
        }
        assert_eq!(struck, [edge]);
        assert_eq!(f.unit(edge).hp(), hp - r.ai.lunge.impact);
        for id in [quiet, hidden, above, outside] {
            assert_eq!(f.unit(id).hp(), hp);
        }
    }
}
