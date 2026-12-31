//! Nobody of a dungeon comes back while a visitor is in it, nor for a while after the last
//! one left (`ai.json` respawn `dungeon_absent`). Whoever is due meanwhile waits: every
//! second with a visitor inside puts off the return of all its dead, whether their camp is
//! up, asleep or not even loaded. So the times that are saved say so too.

use super::{Host, TICK_HZ};
use crate::encounters::EncountersFile;
use solvane_areas::dungeon::{ways::Ways, Warren};
use solvane_base::flat;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// The dungeons that are built, not carved: one is in them near their camps.
const BUILT: [&str; 3] = [
    crate::dungeon::keep::SITE,
    solvane_areas::continent::veyn::SITE,
    solvane_areas::continent::thornwall::SITE,
];
/// A visitor this near (m) to a camp that stands under the sky counts as inside.
const NEAR_POST_M: f32 = 60.0;

struct Place {
    carved: Option<Arc<Warren>>,
    /// Its camps under the open sky, or all of a built place.
    posts: Vec<[f32; 2]>,
}

impl Place {
    fn holds(&self, feet: [f32; 3]) -> bool {
        self.carved.as_ref().is_some_and(|w| Ways::holds(w, feet))
            || self.posts.iter().any(|at| flat::dist(*at, feet) < NEAR_POST_M)
    }
}

/// Every dungeon of the world, and which camp belongs to which.
#[derive(Default)]
pub(super) struct Dungeons {
    places: Vec<Place>,
    of: BTreeMap<String, usize>,
    /// The camps of crews: whoever these lose stays away for longer.
    crews: BTreeSet<String>,
}

impl Dungeons {
    pub(super) fn of(carved: &[Arc<Warren>], book: &EncountersFile) -> Self {
        let all_camps = book.maps.values().flat_map(|m| &m.camps);
        let crews = all_camps.filter(|c| c.crew.is_some()).map(|c| c.id.clone()).collect();
        let mut all = Self { crews, ..Self::default() };
        for w in carved {
            let camps = book.maps.get(w.id()).map_or(&[][..], |m| &m.camps);
            let posts = camps.iter().filter(|c| c.y.is_none()).map(|c| c.at).collect();
            let rooms = EncountersFile::room_pins(w).into_iter().map(|(id, _)| id);
            let ids = camps.iter().map(|c| c.id.clone()).chain(rooms).collect::<Vec<_>>();
            all.add(Place { carved: Some(w.clone()), posts }, ids);
        }
        for site in BUILT {
            let Some(m) = book.maps.get(site) else { continue };
            let posts = m.camps.iter().map(|c| c.at).collect();
            all.add(Place { carved: None, posts }, m.camps.iter().map(|c| c.id.clone()));
        }
        all
    }

    fn add(&mut self, place: Place, camps: impl IntoIterator<Item = String>) {
        self.of.extend(camps.into_iter().map(|id| (id, self.places.len())));
        self.places.push(place);
    }

    /// Whether `feet` are in the dungeon that `camp` belongs to. `None`: the
    /// camp belongs to none.
    pub(super) fn holds(&self, camp: &str, feet: [f32; 3]) -> Option<bool> {
        Some(self.places[*self.of.get(camp)?].holds(feet))
    }

    /// The places whose light turns from time to time, by their number.
    pub(super) fn dark(&self) -> Vec<(usize, Arc<Warren>)> {
        let carved = self.places.iter().enumerate().filter_map(|(i, p)| Some((i, p.carved.as_ref()?)));
        carved.filter(|(_, w)| w.dark_hour().is_some()).map(|(i, w)| (i, w.clone())).collect()
    }

    /// The places whose canals rise from time to time, by their number.
    pub(super) fn canals(&self) -> Vec<(usize, Arc<Warren>)> {
        let carved = self.places.iter().enumerate().filter_map(|(i, p)| Some((i, p.carved.as_ref()?)));
        carved.filter(|(_, w)| w.high_water().is_some()).map(|(i, w)| (i, w.clone())).collect()
    }

    /// Whether high water stands over `feet` in the place `camp` belongs to.
    pub(super) fn flooded(&self, camp: &str, feet: [f32; 3]) -> bool {
        self.of.get(camp).and_then(|i| self.places[*i].carved.as_ref()).is_some_and(|w| w.flooded_at(feet))
    }

    /// Whether `camp` belongs to the place with this number.
    pub(super) fn is_of(&self, camp: &str, place: usize) -> bool {
        self.of.get(camp) == Some(&place)
    }

    fn visited(&self, visitors: &[[f32; 3]]) -> BTreeSet<usize> {
        (self.places.iter().enumerate())
            .filter(|(_, p)| visitors.iter().any(|v| p.holds(*v)))
            .map(|(i, _)| i)
            .collect()
    }
}

impl Host {
    /// Once a second: the dead of every dungeon with somebody in it stay away for longer.
    pub(super) fn put_off_returns(&mut self, now: f32) {
        if self.tick % TICK_HZ as u64 != 0 || self.dungeons.of.is_empty() {
            return;
        }
        let visitors: Vec<_> = self.population_players().map(|(_, p)| p.feet).collect();
        let visited = self.dungeons.visited(&visitors);
        if visited.is_empty() {
            return;
        }
        let (rest, crew) = (now + self.rules.ai.respawn.dungeon_absent, now + self.rules.ai.crew.absent_s);
        let dungeons = &self.dungeons;
        // Until when nobody of this camp comes back, if a visitor is in its dungeon.
        let held = |camp: &str| {
            let here = dungeons.of.get(camp).is_some_and(|i| visited.contains(i));
            here.then(|| if dungeons.crews.contains(camp) { crew } else { rest })
        };
        for ((camp, _), due) in self.dead_timers.iter_mut().chain(&mut self.cold_dead) {
            if let Some(until) = held(camp) {
                *due = due.max(until);
            }
        }
        let camps = &self.camps;
        for m in self.mobs.values_mut().filter(|m| m.gone()) {
            if let Some(until) = camps.get(m.camp).and_then(|c| held(&c.id)) {
                m.respawn_at = m.respawn_at.max(until);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounters::Camp;
    use crate::host::OpenGround;

    #[test]
    fn every_place_with_camps_is_carved_or_built_or_open_land() {
        let data = solvane_base::repo::data();
        let mut stray: Vec<_> = std::fs::read_dir(data.join("encounters")).unwrap()
            .map(|f| f.unwrap().path().file_stem().unwrap().to_str().unwrap().to_owned())
            .filter(|id| !data.join(format!("dungeons/{id}.json")).exists() && !BUILT.contains(&id.as_str()))
            .collect();
        stray.sort();
        assert_eq!(stray, ["suncoast_patch"], "a new built dungeon belongs in BUILT");
    }

    #[test]
    fn nobody_comes_back_while_a_visitor_is_near_nor_right_after() {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Den", vec![]);
        let camp = |id: &str, x: f32| Camp { sleeps: false, ..Camp::post(id.into(), id.into(), [x, 0.], "redjaw_scout".into(), 5) };
        h.spawn_camps(vec![camp("inside", 0.), camp("elsewhere", 900.)], |_, _, _| Ok(0.)).unwrap();
        h.dungeons.add(Place { carved: None, posts: vec![[0., 0.]] }, ["inside".to_owned(), "cold".to_owned()]);
        let who = h.join("Ava", [30., 0., 0.], 0.);
        h.cold_dead.insert(("cold".into(), 0), 1.);
        h.cold_dead.insert(("wild".into(), 0), 1.);
        let units: Vec<_> = h.mobs.keys().copied().collect();
        for u in &units {
            h.fight.lay_dead(*u);
            let m = h.mobs.get_mut(u).unwrap();
            (m.dead_since, m.respawn_at) = (Some(0.), 2.);
            h.mobs.set_gone(*u, true);
        }
        let up = |h: &Host| units.iter().map(|u| !h.mobs[u].gone()).collect::<Vec<_>>();
        let run = |h: &mut Host, s: f32| (0..(s * TICK_HZ) as usize).for_each(|_| h.tick());
        run(&mut h, 4.);
        assert_eq!(up(&h), [false, true], "the one in the dungeon waits");
        let absent = h.rules.ai.respawn.dungeon_absent;
        assert!(h.cold_dead[&("cold".into(), 0)] > absent && h.cold_dead[&("wild".into(), 0)] == 1.);
        let save = h.world_save(solvane_rules::save::WorldSave::new("w", "w", 0), 0., 0, "t");
        assert!(save.dead.iter().any(|d| d.camp == "inside" && d.respawn_in_s > absent - 2.), "and so says the save");
        h.put_player(who, [400., 0., 0.], 0.);
        h.tick += ((absent - 5.) * TICK_HZ) as u64;
        run(&mut h, 1.);
        assert_eq!(up(&h), [false, true], "gone for too short");
        run(&mut h, 6.);
        assert_eq!(up(&h), [true, true]);
    }
}
