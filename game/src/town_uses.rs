//! What a player can use in each town (the inn, the smithy, the temple, the
//! market...), for the minimap and the world map: found in the same town
//! plans the game draws ([`MapTowns`]), on a thread of its own, nearest town
//! first, so the main thread never plans a town for it.

use crate::towns::{open_buildings, MapTowns};
use engine::settlement::town::{BuildingKind, TownPlan};
use solvane_base::flat;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

/// One usable place in a town.
#[derive(Clone, Debug, PartialEq)]
pub struct TownUse {
    /// Its icon: `game/ui/img/map/use/<kind>.webp` (inn, smithy, bakery,
    /// temple, hall, market, stable, workshop).
    pub kind: &'static str,
    /// What the map calls it ("Inn", "Cooper's workshop").
    pub name: String,
    /// The town's map place id.
    pub town: String,
    /// Where it is (x, z).
    pub at: [f32; 2],
}

impl TownUse {
    /// The minimap shows the main ones only when it shows a wide area.
    pub fn major(&self) -> bool {
        matches!(self.kind, "inn" | "temple" | "market" | "hall" | "smithy")
    }
}

/// The kinds of building a player goes to, and what the map calls them.
fn kind_of(kind: BuildingKind) -> Option<(&'static str, &'static str)> {
    Some(match kind {
        BuildingKind::Inn => ("inn", "Inn"),
        BuildingKind::Smithy => ("smithy", "Smithy"),
        BuildingKind::Bakery => ("bakery", "Bakery"),
        BuildingKind::Temple => ("temple", "Temple"),
        BuildingKind::Hall => ("hall", "Town hall"),
        BuildingKind::Stable => ("stable", "Stable"),
        _ => return None,
    })
}

/// The usable places of one town plan.
pub fn uses_of(town: &str, plan: &TownPlan) -> Vec<TownUse> {
    // Keep smithies on the approach roads. Named posts can use these
    // forges beyond the town radius. Omit isolated farm stables and barns.
    let [mx, mz] = plan.centre;
    let in_town = |x: f64, z: f64| (x - mx).hypot(z - mz) <= plan.radius;
    let mut out: Vec<TownUse> = plan
        .buildings
        .iter()
        .filter(|b| b.kind == BuildingKind::Smithy || in_town(b.cx, b.cz))
        .filter_map(|b| {
            let (kind, name) = kind_of(b.kind)?;
            Some(TownUse {
                kind,
                name: name.into(),
                town: town.into(),
                at: [b.cx as f32, b.cz as f32],
            })
        })
        .collect();
    // Workshops only where one can walk in: a trade one can visit.
    for b in open_buildings(plan)
        .filter(|b| b.kind == BuildingKind::Workshop && !b.trade.is_empty() && in_town(b.cx, b.cz))
    {
        let mut trade = b.trade.clone();
        if let Some(f) = trade.get_mut(0..1) {
            f.make_ascii_uppercase();
        }
        // A smith's trade names a person; a warehouse names the house.
        let name = if trade.ends_with("house") {
            trade
        } else {
            format!("{trade}'s workshop")
        };
        out.push(TownUse {
            kind: "workshop",
            name,
            town: town.into(),
            at: [b.cx as f32, b.cz as f32],
        });
    }
    let market: Vec<[f64; 2]> = plan.market.chunks_exact(2).map(|p| [p[0], p[1]]).collect();
    if !market.is_empty() {
        let n = market.len() as f64;
        let x = market.iter().map(|p| p[0]).sum::<f64>() / n;
        let z = market.iter().map(|p| p[1]).sum::<f64>() / n;
        out.push(TownUse {
            kind: "market",
            name: "Market".into(),
            town: town.into(),
            at: [x as f32, z as f32],
        });
    }
    out
}

fn venues_of(place: &solvane_areas::world::Place) -> impl Iterator<Item = TownUse> + '_ {
    place.venues.iter().map(|v| {
        let [x, _, z] = place.venue_position(v);
        TownUse {
            kind: if crate::sylvaris::occupied(&place.id, &v.id) {
                "dungeon"
            } else {
                v.kind.icon()
            },
            name: v.name.clone(),
            town: place.id.clone(),
            at: [x, z],
        }
    })
}

/// Every town's usable places, arriving from a background thread.
pub struct TownUses {
    rx: Receiver<Vec<TownUse>>,
    list: Vec<TownUse>,
    towns: usize,
    arrived: usize,
}

impl TownUses {
    /// Starts working out the towns `ids` (map place ids with where they
    /// are), the one nearest `near` first.
    pub fn start(
        towns: Arc<MapTowns>,
        mut ids: Vec<(String, [f32; 2])>,
        near: [f32; 2],
    ) -> TownUses {
        ids.sort_by(|a, b| {
            let d = |p: &[f32; 2]| flat::dist(p, near);
            d(&a.1).total_cmp(&d(&b.1))
        });
        let (tx, rx) = channel();
        let count = ids.len();
        engine::parallel::spawn_background("town uses", move || {
            for (id, _) in ids {
                let mut uses = towns
                    .plan_of(&id)
                    .map(|p| uses_of(&id, &p.plan))
                    .unwrap_or_default();
                if let Some(place) = towns.world_map().places.iter().find(|p| p.id == id) {
                    uses.extend(venues_of(place));
                }
                if tx.send(uses).is_err() {
                    return;
                }
            }
        })
        .expect("a thread for the towns' uses");
        TownUses {
            rx,
            list: Vec::new(),
            towns: count,
            arrived: 0,
        }
    }

    /// Takes what the thread found since last time. In verify runs it waits
    /// for all of it, so the same frames show the same icons.
    pub fn poll(&mut self) {
        let wait = engine::env::verify_run();
        while self.arrived < self.towns {
            let got = if wait {
                self.rx.recv().ok()
            } else {
                self.rx.try_recv().ok()
            };
            let Some(uses) = got else { break };
            self.list.extend(uses);
            self.arrived += 1;
        }
    }

    pub fn all(&self) -> &[TownUse] {
        &self.list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_areas::continent::Continent;
    use solvane_areas::world::WorldMap;

    #[test]
    fn a_venue_is_a_destination_with_a_keeper_unless_it_is_hostile() {
        let data = solvane_base::repo::data();
        let map = WorldMap::load(&data, "veridia").unwrap();
        let rules = solvane_rules::test_rules();
        let book =
            solvane_rules::quests::QuestBook::load(data.join("world/veridia/quests.json"), &rules)
                .unwrap();
        let mut stops = solvane_areas::destinations::Destinations::load(&data, "veridia").unwrap();
        stops.destinations.extend(crate::gate::venue_stops(&map));
        assert_eq!(stops.problems(&map), Vec::<String>::new());
        let mut used = std::collections::BTreeSet::new();
        for p in book.all_people() {
            let Some(id) = p.venue() else { continue };
            let town = map.places.iter().find(|t| t.id == p.town).unwrap();
            assert!(
                town.venue(id).is_some() && used.insert((&town.id, id)),
                "{id}"
            );
        }
        for place in &map.places {
            for (v, pin) in place.venues.iter().zip(venues_of(place)) {
                assert_eq!(
                    used.contains(&(&place.id, v.id.as_str())),
                    pin.kind != "dungeon",
                    "{}",
                    pin.name
                );
                let spot = format!("venue:{}", v.id);
                assert!(
                    stops
                        .destinations
                        .iter()
                        .any(|d| d.spot.place.as_ref() == Some(&place.id)
                            && d.spot.spot.as_ref() == Some(&spot)),
                    "{}",
                    pin.name
                );
            }
        }
    }

    /// Every town the game builds has somewhere to stay or trade, and its
    /// places lie inside the town or at its real roadside forge.
    #[test]
    #[ignore = "slow"]
    fn every_town_has_an_inn_or_a_market() {
        let data = solvane_base::repo::data();
        let map = WorldMap::load(&data, "veridia").expect("the Veridia map loads");
        let continent = Arc::new(Continent::new(map, None, 16.0));
        let towns = MapTowns::new(continent.clone());
        let mut built = 0;
        for place in &continent.map.places {
            let Some(planned) = towns.plan_of(&place.id) else {
                continue;
            };
            built += 1;
            let uses = uses_of(&place.id, &planned.plan);
            println!(
                "{}: {:?}",
                place.id,
                uses.iter().map(|u| u.name.as_str()).collect::<Vec<_>>()
            );
            assert!(
                uses.iter().any(|u| u.kind == "inn" || u.kind == "market"),
                "{} has neither",
                place.id
            );
            if place.id == "cinderwick" {
                assert!(uses.iter().any(|u| u.kind == "smithy" && u.major()));
            }
            let r = planned.plan.radius as f32 + 1.0;
            let [px, pz] = planned.plan.centre;
            for u in &uses {
                let d = (u.at[0] - px as f32).hypot(u.at[1] - pz as f32);
                if u.kind == "smithy" {
                    assert!(planned
                        .plan
                        .buildings
                        .iter()
                        .any(|b| b.kind == BuildingKind::Smithy
                            && [b.cx as f32, b.cz as f32] == u.at));
                } else {
                    assert!(d < r, "{} of {} lies {d:.0} m out", u.name, place.id);
                }
            }
        }
        assert!(built >= 5, "{built} towns built");
    }
}
