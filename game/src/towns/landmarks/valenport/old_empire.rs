//! The old empire under Valenport. Today's merchant town lives inside the
//! bones of a far older and far grander city: an aqueduct over the roofs, a
//! colonnade down the Sea Road, a triumphal arch off the market. All of it
//! is breaking down, and all of it is fitted to the town as planned, so the
//! giants stand only where the town has left them room.
//! References: calibration/valenport_imperial (concept views, paint-overs).

use super::super::Art;
use engine::prelude::*;
use engine::settlement::town::TownPlan;
use solvane_areas::continent::Continent;

mod aqueduct;
mod colonnade;
mod colossi;
mod fit;
mod stone;

pub(super) fn build(plan: &TownPlan, land: &Continent, art: &mut Art) -> EngineResult<()> {
    let ground = fit::Ground::new(plan, land, plan.radius as f32 + aqueduct::BEYOND + 20.);
    aqueduct::build(plan, &ground, art)?;
    colonnade::build(plan, &ground, art)?;
    // The ships lie where they always lay: the colossi keep off them.
    let (ships, _) = super::ships::moorings("valenport", plan, land);
    colossi::build(plan, &ground, &ships, art)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "slow: builds Veridia and plans the real Valenport"]
    fn valenport_keeps_its_giants_and_its_streets() {
        use crate::towns::MapTowns;
        use std::sync::Arc;
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let area = crate::land::game_area().unwrap();
        let land = Arc::new(crate::land::game_continent(&data, area, 8.).unwrap());
        let towns = MapTowns::new(land.clone());
        let town = towns.plan_of("valenport").unwrap();
        let ground = fit::Ground::new(&town.plan, &land, town.plan.radius as f32 + aqueduct::BEYOND + 20.);
        let course = aqueduct::survey(&town.plan, &ground).unwrap();
        let (piers, bays) = aqueduct::erode(&course, town.plan.seed as u64);
        let standing = piers.iter().filter(|p| **p > 0.).count();
        let arcades = bays.iter().filter(|b| **b == aqueduct::Bay::Arcade).count();
        let arches = bays.iter().filter(|b| **b == aqueduct::Bay::Arch).count();
        println!(
            "aqueduct: from {:?} along {:?}, wall at {:?}, {} slots, {standing} piers, {arcades} arcades, {arches} arches",
            course.origin, course.dir, course.wall, piers.len()
        );
        let row: String = (0..piers.len())
            .map(|i| match (piers[i], bays.get(i)) {
                (p, _) if p <= 0. => "  ",
                (p, Some(aqueduct::Bay::Arcade)) if p >= 1. => "I=",
                (p, Some(aqueduct::Bay::Arch)) if p >= 1. => "I-",
                (p, _) if p >= 1. => "I ",
                _ => "i ",
            })
            .collect();
        println!("{row}");
        let heights: Vec<String> = course
            .slots
            .iter()
            .map(|s| format!("{:.0}:{:.1}", s.t, ground.height(course.at(s.t))))
            .collect();
        let centre = Vec2::new(town.plan.centre[0] as f32, town.plan.centre[1] as f32);
        println!("market {:.1}, ground {}", ground.height(centre), heights.join(" "));
        assert!(standing >= 12 && arcades >= 6, "the aqueduct is the skyline");
        // Every pier keeps clear of the town it stands in.
        for (slot, share) in course.slots.iter().zip(&piers) {
            assert!(*share <= 0. || aqueduct::fits(&ground, course.at(slot.t), course.dir));
        }
        // Tall door steps keep to the house walls, out of the lanes (Arnd, 2026-12-17).
        {
            use engine::settlement::building::door_risers;
            use engine::settlement::town::{BuildingForm, BuildingKind};
            let tall = (town.plan.buildings.iter())
                .filter(|b| b.form == BuildingForm::Framed && door_risers(b) >= 5);
            let (along, straight): (Vec<_>, Vec<_>) = tall.partition(|b| b.style.side_steps != 0);
            let kinds: Vec<_> = straight.iter().map(|b| (b.kind, door_risers(b))).collect();
            println!("door steps: {} flights along the walls, straight {kinds:?}", along.len());
            assert!(along.len() >= 30, "only {} flights along the walls", along.len());
            assert!(straight.iter().all(|b| b.kind == BuildingKind::Smithy));
        }
        let (columns, gate) = colonnade::census(&town.plan, &ground).unwrap();
        println!("sea road: {columns:?} columns (whole, snapped, stumps), arch at {gate:?}");
        assert!(columns.iter().sum::<usize>() >= 10 && columns[0] >= 3);
        assert!(gate.is_some(), "the arch finds its place off the market");
        let (ships, _) = super::super::ships::moorings("valenport", &town.plan, &land);
        let at: Vec<_> = ships.iter().map(|s| (s.position.x.round(), s.position.z.round(), s.scale)).collect();
        println!("ships: {at:?}");
        let sites = colossi::survey(&town.plan, &ground, &ships).expect("the colossi find the harbour mouth");
        println!(
            "colossi: whole {:?} ({:.1}), broken {:?} ({:.1}), head {:?} ({:.1}), facing {:?}",
            sites.whole,
            ground.height(sites.whole),
            sites.broken,
            ground.height(sites.broken),
            sites.head,
            ground.height(sites.head),
            sites.facing
        );
        let harbour = colossi::Harbour { plan: town.plan.harbour.as_ref().unwrap(), ships: &ships };
        assert!(colossi::open(&harbour, &ground, sites.whole) && colossi::open(&harbour, &ground, sites.broken));
        assert!((sites.whole - sites.broken).length() > 40., "ships pass between them");
        assert!(ground.height(sites.head) < 0., "the head lies in the water");
        let mut art = Art::default();
        build(&town.plan, &land, &mut art).unwrap();
        println!("{} pieces, {} solids, {} faces near", art.meshes.len(), art.solids.len(), art.faces());
    }
}
