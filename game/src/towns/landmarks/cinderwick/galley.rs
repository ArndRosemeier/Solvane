//! The Good Aunt is hauled up the beach for the sale. Everybody walks on
//! the same sand. The shutter, supper and tally follow the local character.
use super::super::Motion;
use super::*;
use crate::{host::interaction_distance, pockets::Inspectable};
use serde::Deserialize;
use solvane_rules::quests::QuestLog;

mod counter;
mod hull;
mod sign;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub(in crate::towns) enum Detail {
    Auction,
    Serving,
    Wages,
    Spoon,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    pages: [String; 2],
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    after: Option<String>,
    detail: Detail,
    subtitle: String,
    body: String,
}

#[derive(engine_shelf::Keep)]
struct Page {
    after: Option<String>,
    detail: Detail,
    note: Inspectable,
}

// Mutate only via register during streamed arrival and sync from the host snapshot.
#[derive(engine_shelf::Keep)]
pub(in crate::towns) struct Logbook {
    local: Mat4,
    floor: [f32; 3],
    pages: Vec<Page>,
    #[keep(anew)]
    pieces: Vec<(EntityId, Detail)>,
    applied: Option<usize>,
}

impl Logbook {
    fn new(at: Place, entries: Vec<Entry>) -> EngineResult<Self> {
        if !matches!(
            entries.first(),
            Some(Entry {
                after: None,
                detail: Detail::Auction,
                ..
            })
        ) || entries.iter().skip(1).any(|e| e.after.is_none())
        {
            return Err(EngineError::InvalidValue(
                "Good Aunt needs one opening auction entry".into(),
            ));
        }
        let floor = at.to_matrix().transform_point3(counter::BOOK.with_y(0.));
        let pages = entries
            .into_iter()
            .map(|e| Page {
                after: e.after,
                detail: e.detail,
                note: Inspectable {
                    id: "good_aunt".into(),
                    at: [floor.x, floor.z],
                    prompt_label: "the cook’s log".into(),
                    title: "The Good Aunt".into(),
                    subtitle: e.subtitle,
                    body: e.body,
                },
            })
            .collect();
        Ok(Self {
            local: at.to_matrix().inverse(),
            floor: floor.to_array(),
            pages,
            pieces: Vec::new(),
            applied: None,
        })
    }

    fn index(&self, quests: Option<&QuestLog>) -> usize {
        self.pages
            .iter()
            .rposition(|p| {
                p.after
                    .as_ref()
                    .is_none_or(|id| quests.is_some_and(|q| q.done.contains(id)))
            })
            .unwrap_or(0)
    }

    pub(in crate::towns) fn near(&self, feet: [f32; 3], quests: &QuestLog) -> Option<&Inspectable> {
        if interaction_distance(feet, self.floor) > 2.3 {
            return None;
        }
        let p = self.local.transform_point3(feet.into());
        (p.z >= 1. && p.x.abs() <= 1.8).then(|| &self.pages[self.index(Some(quests))].note)
    }

    pub(in crate::towns) fn register(
        &mut self,
        world: &mut World,
        id: EntityId,
        detail: Detail,
    ) -> EngineResult<()> {
        world.set_unseen(id, true)?;
        self.pieces.push((id, detail));
        self.applied = None;
        Ok(())
    }

    pub(in crate::towns) fn sync(
        &mut self,
        world: &mut World,
        quests: Option<&QuestLog>,
    ) -> EngineResult<()> {
        let index = self.index(quests);
        if self.applied != Some(index) {
            let current = self.pages[index].detail;
            for &(id, detail) in &self.pieces {
                let show =
                    current == detail || (detail == Detail::Serving && current != Detail::Auction);
                world.set_unseen(id, !show)?;
            }
            self.applied = Some(index);
        }
        Ok(())
    }
}

const HALF: Vec3 = Vec3::new(1.95, 1.4, 1.0);

pub(in crate::towns) fn anchor(land: &Continent) -> Option<Place> {
    let [x, z] = land.map.places.iter().find(|p| p.id == "salvage_beach")?.at;
    // The approach is level. The keel runs down into the sloping bank behind.
    Some(Place {
        yaw_degrees: 230.,
        ..Place::new(x + 4., land.height(x, z), z + 3.)
    })
}

/// Walkers saved on the sand before the hull arrived step off at the hatch.
pub(in crate::towns) fn safe_arrival(
    land: &Continent,
    at: Option<Place>,
    feet: [f32; 3],
) -> [f32; 3] {
    use crate::land::BODY_RADIUS_M;
    let Some(at) = at else { return feet };
    let p = at.to_matrix().inverse().transform_point3(feet.into());
    if p.x.abs() > HALF.x + BODY_RADIUS_M || p.z.abs() > HALF.z + BODY_RADIUS_M || p.y.abs() > 1. {
        return feet;
    }
    let step = at.to_matrix().transform_point3(Vec3::Z * 2.3);
    [step.x, land.height(step.x, step.z) + 0.05, step.z]
}

pub(super) fn build(land: &Continent, art: &mut Art) -> EngineResult<()> {
    let Some(at) = anchor(land) else {
        return Ok(());
    };
    let path = crate::game_root().join("../data/world/veridia/good_aunt.json");
    let manifest: Manifest =
        solvane_base::files::read_json(&path).map_err(EngineError::InvalidValue)?;
    art.galley = Some(Box::new(Logbook::new(at, manifest.entries)?));
    art.outpost(|art| {
        // The boarded cabin and serving board keep a single collision and sight
        // footprint across every outcome, even in a mixed-progress party.
        art.solid(
            Place {
                position: at.position + Vec3::Y * 0.9,
                ..at
            },
            HALF,
        );
        hull::build(art, at)?;
        sign::build(art, at)?;
        counter::build(art, at, &manifest.pages)
    })
}

#[cfg(test)]
mod tests;
