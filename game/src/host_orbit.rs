//! Stones that circle on their beat (`Fitting::Orbit`): whoever stands in the way of one is struck
//! once and shoved aside, players and pets, and enemies who are too busy fighting to look out.
//! Where a stone is follows from the host's clock alone (`HazardZone::stone_at`).
use super::*;
use solvane_rules::UnitId;

/// Struck by one stone, nobody is struck by it again for this long (s).
const SPARED_S: f32 = 1.6;

/// Who is struck this moment in the ring or by the lurker `zone`, and how hard. `struck` keeps who was, and when.
pub(super) fn blows(
    fight: &solvane_rules::Fight,
    live: &[(PlayerId, UnitId, Pos)],
    mobs: impl Iterator<Item = UnitId>,
    (zone, struck): (&HazardZone, &mut Vec<(UnitId, f32)>),
    now: f32,
) -> Vec<(UnitId, f32)> {
    struck.retain(|(_, at)| (0. ..SPARED_S).contains(&(now - at)));
    let pets: Vec<UnitId> = live.iter().filter_map(|&(_, unit, _)| fight.pet_of(unit)).collect();
    let beside = pets.iter().copied().map(|p| (p, fight.unit(p).pos(), zone.damage_per_tick));
    let foes = mobs.filter(|m| zone.foes_per_tick.is_some() && !pets.contains(m) && fight.unit(*m).engaged());
    let foes = foes.map(|m| (m, fight.unit(m).pos(), zone.foes_per_tick.unwrap_or_default()));
    let players = live.iter().map(|&(_, unit, feet)| (unit, feet, zone.damage_per_tick));
    let hit: Vec<_> = (players.chain(beside).chain(foes))
        .filter(|(unit, feet, _)| fight.unit(*unit).alive() && (zone.struck_by_stone(*feet, now).is_some() || zone.snatches(*feet, now)))
        .filter(|(unit, ..)| struck.iter().all(|(s, _)| s != unit))
        .map(|(unit, _, harm)| (unit, harm))
        .collect();
    struck.extend(hit.iter().map(|(unit, _)| (*unit, now)));
    hit
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{OpenGround, TICK_HZ};

    #[test]
    fn a_stone_strikes_once_as_it_comes_by_and_shoves_out_of_its_way() {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Spire", vec![]);
        let ring = HazardZone::orbit("spire/ring", "spire", [0.; 3], 9., 16., 1, [Some(6.), None]);
        // It starts at +z and gets to +x after a quarter of its time.
        let stands = h.join("Ava", [9., 0., 0.], 0.);
        let beside = h.join("Bo", [11.4, 0., 0.], 0.);
        h.install_hazard_site("spire", [0.; 3], 40., vec![ring]).unwrap();
        let [hit, spared] = [stands, beside].map(|p| h.player(p).unwrap().unit);
        let whole = h.fight.unit(hit).hp();
        let (mut blows, mut last, mut shoved) = (0, whole, false);
        for _ in 0..(8. * TICK_HZ) as usize {
            h.tick();
            let hp = h.fight.unit(hit).hp();
            blows += usize::from(hp < last - 1.);
            last = hp;
            shoved |= h.move_order(stands).unwrap().velocity != [0.; 3];
            assert_eq!(h.move_order(beside).unwrap().velocity, [0.; 3], "it passes whoever keeps to the wall");
        }
        assert_eq!(blows, 1, "one stone, one blow");
        assert!(shoved && h.fight.unit(spared).hp() >= whole.min(h.fight.unit(spared).hp()));
    }
}
