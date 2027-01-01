//! Named people who have a post inside a dungeon: a trader in a side gallery
//! whom everybody leaves alone. Who they are, what they say and sell is in
//! the world's `quests.json` (`"post": "dungeon:<id>"`); where they stand is
//! in the dungeon's own file.
use super::{Warren, WarrenError};
use serde::Deserialize;
use solvane_base::flat;

/// How far in front of the post one stands to talk (m): there is floor too.
const TALK_M: f32 = 1.5;

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct DungeonPost {
    /// The id of the person in `quests.json`.
    pub person: String,
    /// Their feet, in world metres.
    pub at: [f32; 3],
    /// Where they look (0 south, 90 east).
    pub yaw_deg: f32,
    /// The levels their wares are for, as a region's are for a town's market.
    pub levels: [u32; 2],
}

impl Warren {
    /// Who has a post in here.
    pub fn people(&self) -> &[DungeonPost] {
        &self.file.people
    }

    /// Everybody stands on dry floor, with floor in front of them.
    pub(super) fn check_people(&self) -> Result<(), WarrenError> {
        for (i, p) in self.file.people.iter().enumerate() {
            let wrong = |why: &str| Err(WarrenError(format!("{}: {} {why}", self.id(), p.person)));
            if self.file.people[..i].iter().any(|o| o.person == p.person) {
                return wrong("has two posts");
            }
            if !(1..=p.levels[1]).contains(&p.levels[0]) {
                return wrong("needs levels from low to high");
            }
            let [x, y, z] = p.at;
            let [dx, dz] = flat::toward(p.yaw_deg);
            for [x, z] in [[x, z], [x + dx * TALK_M, z + dz * TALK_M]] {
                let floor = self.dry_floor_below([x, y + 1., z], 2.);
                if floor.is_none_or(|f| (f - y).abs() > 0.35) || self.piece_air([x, y + 1.8, z], &[]) <= 0. {
                    return wrong(&format!("needs dry floor and head room at {y} m, at ({x}, {z})"));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::WarrenFile;
    use super::*;

    #[test]
    fn a_post_in_the_rock_or_in_the_water_is_refused() {
        let with = |post: DungeonPost| {
            let mut file: WarrenFile = serde_json::from_str(include_str!("../../../data/dungeons/underways.json")).unwrap();
            file.people = vec![post];
            Warren::new(file).map(|w| w.people().len()).map_err(|e| e.0)
        };
        // The keeper's place at the sluice of the Underways.
        let post = DungeonPost { person: "ann".into(), at: [-1607., -74., 3524.], yaw_deg: 135., levels: [10, 14] };
        assert_eq!(with(post.clone()), Ok(1));
        assert!(with(DungeonPost { at: [-1607., -60., 3524.], ..post.clone() }).unwrap_err().contains("ann needs dry floor"));
        assert!(with(DungeonPost { levels: [14, 10], ..post }).is_err());
    }
}
