//! The old empire under Valenport. Today's merchant town lives inside the
//! bones of a far older and far grander city: an aqueduct over the roofs, a
//! colonnade down the Sea Road, a triumphal arch off the market, a domed
//! hall broken open in the widest clearing, the Sea Gate over the port
//! street and lengths of the old wall outside today's. All of it is
//! breaking down, and all of it is fitted to the town as planned, so the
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
mod rampart;
mod rotunda;
mod seagate;
mod shell;
mod stone;

pub(super) fn build(plan: &TownPlan, land: &Continent, art: &mut Art) -> EngineResult<()> {
    let mut ground = fit::Ground::new(plan, land, plan.radius as f32 + aqueduct::BEYOND + 20.);
    // The Rotunda takes the widest clearing first; the rest keep off it.
    rotunda::build(plan, &mut ground, art)?;
    // The Sea Gate stands where the port street leaves the wall; the Sea
    // Road's columns keep off its piers.
    seagate::build(plan, &mut ground, art)?;
    aqueduct::build(plan, &ground, art)?;
    colonnade::build(plan, &ground, art)?;
    // The ships lie where they always lay: the colossi keep off them.
    let (ships, _) = super::ships::moorings("valenport", plan, land);
    colossi::build(plan, &ground, &ships, art)?;
    rampart::build(plan, &ground, art)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "slow: builds Veridia and plans the real Valenport"]
    fn valenport_keeps_its_giants_and_its_streets() {
        use crate::towns::MapTowns;
        use std::sync::Arc;
        let data = solvane_base::repo::data();
        let area = crate::land::game_area().unwrap();
        let land = Arc::new(crate::land::game_continent(&data, area, 8.).unwrap());
        let towns = MapTowns::new(land.clone());
        let town = towns.plan_of("valenport").unwrap();
        let ground = fit::Ground::new(
            &town.plan,
            &land,
            town.plan.radius as f32 + aqueduct::BEYOND + 20.,
        );
        for b in town.plan.buildings.iter().filter(|b| {
            b.kind == engine::settlement::town::BuildingKind::Temple || b.trade == "ruler"
        }) {
            println!(
                "{:?} {}: at ({:.0},{:.0}) hu {:.1} hv {:.1} floors {} x {:.1} floor_y {:.1} angle {:.2} door {:?} sanctuary {:?} clear {:.1}",
                b.kind, b.trade, b.cx, b.cz, b.hu, b.hv, b.floors, b.floor_h, b.floor_y, b.angle, b.door, b.sanctuary,
                ground.clear(Vec2::new(b.cx as f32, b.cz as f32))
            );
        }
        let site = rotunda::survey(&town.plan, &ground).unwrap();
        println!(
            "rotunda: at ({:.0},{:.0}), {:.1} m to a side, broken towards {:?}, {:.0} m from the market",
            site.centre.x,
            site.centre.y,
            site.apothem,
            site.toward,
            site.centre.distance(Vec2::new(town.plan.centre[0] as f32, town.plan.centre[1] as f32))
        );
        assert!(site.apothem > 14. && ground.clear(site.centre) >= site.reach());
        let gate = seagate::survey(&town.plan, &ground)
            .expect("the Sea Gate finds room outside the harbour gate");
        println!(
            "sea gate: at ({:.0},{:.0}), opening {:.1} m, out {:?}",
            gate.at.x, gate.at.y, gate.opening, gate.out
        );
        let lengths = rampart::survey(&town.plan, &ground);
        let old: Vec<String> = lengths
            .iter()
            .map(|l| {
                format!(
                    "({:.0},{:.0}) {:?}",
                    l.at.x,
                    l.at.y,
                    l.bays.iter().map(|h| h.round()).collect::<Vec<_>>()
                )
            })
            .collect();
        println!("old wall: {} lengths: {}", lengths.len(), old.join(" "));
        assert!(
            lengths.len() >= 3,
            "lengths of the old wall stand outside today's"
        );
        if let Some(w) = &town.plan.wall {
            println!("wall: {:?} height {} thick {} tower_h {} half {}, {} towers, {} gates, {} ring points", w.kind, w.height, w.thick, w.tower_h, w.tower_half, w.towers.len(), w.gates.len(), w.ring.len() / 2);
            for g in &w.gates {
                println!("  gate {g:?}");
            }
        }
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
        println!(
            "market {:.1}, ground {}",
            ground.height(centre),
            heights.join(" ")
        );
        assert!(
            standing >= 12 && arcades >= 6,
            "the aqueduct is the skyline"
        );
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
            println!(
                "door steps: {} flights along the walls, straight {kinds:?}",
                along.len()
            );
            assert!(
                along.len() >= 30,
                "only {} flights along the walls",
                along.len()
            );
            assert!(straight.iter().all(|b| b.kind == BuildingKind::Smithy));
        }
        let (columns, gate) = colonnade::census(&town.plan, &ground).unwrap();
        println!("sea road: {columns:?} columns (whole, snapped, stumps), arch at {gate:?}");
        assert!(columns.iter().sum::<usize>() >= 10 && columns[0] >= 3);
        assert!(gate.is_some(), "the arch finds its place off the market");
        let (ships, _) = super::super::ships::moorings("valenport", &town.plan, &land);
        let at: Vec<_> = ships
            .iter()
            .map(|s| (s.position.x.round(), s.position.z.round(), s.scale))
            .collect();
        println!("ships: {at:?}");
        let sites = colossi::survey(&town.plan, &ground, &ships)
            .expect("the colossi find the harbour mouth");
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
        let harbour = colossi::Harbour {
            plan: town.plan.harbour.as_ref().unwrap(),
            ships: &ships,
        };
        assert!(
            colossi::open(&harbour, &ground, sites.whole)
                && colossi::open(&harbour, &ground, sites.broken)
        );
        assert!(
            (sites.whole - sites.broken).length() > 40.,
            "ships pass between them"
        );
        assert!(ground.height(sites.head) < 0., "the head lies in the water");
        let mut art = Art::default();
        build(&town.plan, &land, &mut art).unwrap();
        println!(
            "{} pieces, {} solids, {} faces near",
            art.parts(),
            art.solids.len(),
            art.faces()
        );
    }
}
