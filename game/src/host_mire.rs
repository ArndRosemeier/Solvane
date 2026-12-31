//! Deep mud (`Fitting::Mire`): whoever wades in it is slow. It hurts nobody
//! by itself. Those who live there know how to walk on it. Reeds stand on firm ground.
use super::*;
use solvane_rules::UnitId;

/// Refreshed when less than this is left of it (s), so that it never lapses under one's feet.
const REFRESH_S: f32 = 0.7;

/// Players, companions and their pets who stand in the mud `zone`.
pub(super) fn wading(fight: &solvane_rules::Fight, live: &[(PlayerId, UnitId, Pos)], zone: &HazardZone) -> Vec<UnitId> {
    let pets = live.iter().filter_map(|&(_, unit, _)| fight.pet_of(unit)).filter(|&pet| zone.contains(fight.unit(pet).pos()));
    live.iter().filter(|(_, _, feet)| zone.contains(*feet)).map(|&(_, unit, _)| unit).chain(pets).collect()
}

impl Host {
    pub(super) fn hold_in_mud(&mut self, wading: &[UnitId]) {
        let mut mud = None;
        for &unit in wading {
            let mud = mud.get_or_insert_with(|| self.rules.ai.vents.mud.clone());
            if self.fight.status_remaining(unit, &mud.id).is_none_or(|left| left < REFRESH_S) {
                self.fight.give_status(unit, mud);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::OpenGround;

    #[test]
    fn deep_mud_holds_whoever_wades_and_lets_go_on_firm_ground() {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Fen", vec![]);
        let wades = h.join("Ava", [0., 0., 0.], 0.);
        let stands = h.join("Bo", [7., 0., 0.], 0.);
        h.install_hazard_site("fen", [0.; 3], 40., vec![HazardZone::mire("fen/mud", "fen", [0.; 3], 4.)]).unwrap();
        let [wades, stands] = [wades, stands].map(|p| h.player(p).unwrap().unit);
        let whole = h.fight.unit(wades).hp();
        for _ in 0..90 {
            h.tick();
        }
        assert!(h.fight.status_remaining(wades, "deep_mud").is_some_and(|s| s > 0.5));
        assert!(h.fight.status_remaining(stands, "deep_mud").is_none(), "firm ground");
        assert_eq!(h.fight.unit(wades).hp(), whole, "it hurts nobody");
        h.mechanisms.hazard_sites.clear();
        for _ in 0..60 {
            h.tick();
        }
        assert!(h.fight.status_remaining(wades, "deep_mud").is_none(), "it lets go");
    }
}
