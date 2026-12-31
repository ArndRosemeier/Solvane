//! Who swims under a pool (vent `lurker`, docs/dungeons/lurkers.md). The beast is a mob like any
//! other and has its home on some shore: as long as nobody comes near that home and it has no
//! fight, it is out in the water, and its lurker snatches at the edge. So nothing of it is saved
//! or sent.
use super::{Host, Mob, UnitId};
use solvane_base::flat;

/// Whoever comes this near its home finds it there (m).
const HOME_M: f32 = 24.;
/// How deep under the water its body lies meanwhile (m).
const DEEP_M: f32 = 4.;

impl Host {
    /// Whether `unit`, the keeper of a lurker, is out in the water.
    pub(super) fn out_swimming(&self, unit: UnitId) -> bool {
        let u = self.fight.unit(unit);
        let Some(m) = self.mobs.get(&unit) else { return false };
        let free = u.alive() && !u.engaged() && !u.charmed() && !u.controlled() && !m.returning;
        free && !self.players().any(|(_, p)| {
            let at = self.fight.unit(p.unit).pos();
            flat::dist(at, m.home) < HOME_M && (at[1] - m.home[1]).abs() < 8.
        })
    }

    /// Where the body of `m` lies while it is out in the water: under the spot nearest to its home.
    pub fn dives_at(&self, m: &Mob) -> Option<[f32; 3]> {
        let spot = self.lurker_kept_by(m.unit, &m.creature)?;
        let [x, y, z] = *spot.swims.iter().min_by(|a, b| flat::dist(**a, m.home).total_cmp(&flat::dist(**b, m.home)))?;
        self.out_swimming(m.unit).then_some([x, y - DEEP_M, z])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounters::Camp;
    use crate::host::{OpenGround, TICK_HZ};
    use solvane_areas::dungeon::{HazardPhase, HazardZone};

    /// A beast at (0, 60), its one round of two spots, and somebody who stands at the first.
    fn lake() -> (Host, UnitId, crate::intent::PlayerId) {
        let camp: Camp = serde_json::from_value(serde_json::json!({
            "id": "shore", "name": "Shore", "at": [0, 60], "mobs": [{"creature": "shaft_rat", "level": 10, "at": [0, 0], "yaw_deg": 0}]
        }))
        .unwrap();
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Lake", vec![]);
        h.spawn_camps(vec![camp], |_, _, _| Ok(0.)).unwrap();
        let who = h.join("Ava", [0., 0., 2.], 0.);
        let zone = HazardZone::lurker("lake/lurker", "lake", &[[0., -0.5, 0.], [0., -0.5, 30.]], 3., 10., "shaft_rat", [3., 6.]);
        h.install_hazard_site("lake", [0.; 3], 90., vec![zone]).unwrap();
        let beast = h.mobs().next().expect("the camp has one").unit;
        (h, beast, who)
    }

    #[test]
    fn it_snatches_once_and_drags_who_stays_at_the_edge() {
        let (mut h, beast, who) = lake();
        let me = h.player(who).unwrap().unit;
        assert_eq!(h.dives_at(h.mob(beast).unwrap()), Some([0., -4.5, 30.]));
        let (mut last, mut blows, mut dragged) = (h.fight.unit(me).hp(), 0, false);
        for _ in 0..(10. * TICK_HZ) as usize {
            h.tick();
            let hp = h.fight.unit(me).hp();
            blows += usize::from(hp < last - 1.);
            last = hp;
            dragged |= h.move_order(who).unwrap().velocity[2] < -1.;
        }
        assert_eq!((blows, dragged), (1, true));
    }

    #[test]
    fn the_water_lies_still_while_it_fights_or_somebody_is_at_its_home() {
        let (mut h, beast, who) = lake();
        while h.time_s() < 9.2 {
            h.tick();
        }
        assert!(matches!(h.hazard_phase("lake/lurker"), Some(HazardPhase::Active(_))));
        let me = h.player(who).unwrap().unit;
        h.fight.aggro(beast, me);
        assert_eq!(h.hazard_phase("lake/lurker"), Some(HazardPhase::Dormant));

        let (mut h, beast, _) = lake();
        h.join("Bo", [0., 0., 40.], 0.);
        while h.time_s() < 9.2 {
            h.tick();
        }
        assert_eq!(h.hazard_phase("lake/lurker"), Some(HazardPhase::Dormant));
        assert_eq!(h.dives_at(h.mob(beast).unwrap()), None);
    }
}
