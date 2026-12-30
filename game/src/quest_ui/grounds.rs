//! Where every creature of the world lives, so that a hunt has a place to
//! point to. It names ground, never one creature for the player to fight.
use crate::encounters::{Camp, CreatureLooks, EncountersFile};
use crate::host::Host;
use solvane_areas::dungeon::{ways::Ways, Warren};
use solvane_base::flat;
use solvane_rules::quests::Prey;
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Common creatures live all over the world. A hunt means those about the
/// player or about whoever asked for it, no farther off than this (m).
const ABOUT_M: f32 = 1500.;
/// All of a kind this close together are one place, however far off (m).
const ONE_PLACE_M: f32 = 300.;
/// Two homes this close are the same one (m).
const SAME_M: f32 = 4.;
/// The hunted `near` a place are no farther from it than this (m).
const NEAR_M: f32 = 400.;
/// Higher over the land than any hill the camp could stand on (m).
const ALOFT_M: f32 = 30.;
/// Another dungeon, or the way in or out, is this much farther than it looks (m).
const DOOR_M: f32 = 200.;
/// A new ground must be this much nearer before the arrow swings to it.
const SWING: f32 = 0.7;

/// A home of some creature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ground {
    pub at: [f32; 3],
    /// The dungeon it lies in, by its number. None: on the land.
    pub dungeon: Option<usize>,
    /// On a floor high over the land (the palace, the galleries of Sylvaris):
    /// an arrow helps only whoever is up on that floor.
    pub aloft: bool,
}

/// The homes of every creature that has a fixed one, by its id.
#[derive(Default)]
pub struct Grounds(BTreeMap<String, Vec<Ground>>);

/// The dungeon somebody at `at` is in.
pub(super) fn dungeon_at(dungeons: &[Arc<Warren>], at: [f32; 3]) -> Option<usize> {
    dungeons.iter().position(|w| Ways::holds(w, at))
}

impl Grounds {
    /// `land`: how high the land is.
    pub fn of(camps: &[Camp], dungeons: &[Arc<Warren>], land: impl Fn(f32, f32) -> f32) -> Grounds {
        let mut all = Grounds::default();
        for camp in camps {
            all.add(camp, dungeons, &land);
        }
        all
    }

    /// The caves and vaults whose people are rolled for them, not written down.
    pub fn rolled(
        encounters: &EncountersFile,
        dungeons: &[Arc<Warren>],
        rules: &Rules,
        looks: &CreatureLooks,
        land: impl Fn(f32, f32) -> f32,
    ) -> Result<Grounds, String> {
        let mut all = Grounds::default();
        for w in dungeons.iter().filter(|w| w.hollow().is_some() || w.delve().is_some()) {
            for camp in encounters.dungeon_camps(w, rules, looks).map_err(|e| e.to_string())? {
                all.add(&camp, dungeons, &land);
            }
        }
        Ok(all)
    }

    pub(super) fn join(&mut self, more: Grounds) {
        for (creature, homes) in more.0 {
            self.0.entry(creature).or_default().extend(homes);
        }
    }

    fn add(&mut self, camp: &Camp, dungeons: &[Arc<Warren>], land: &impl Fn(f32, f32) -> f32) {
        for (i, mob) in camp.mobs.iter().enumerate() {
            let ([x, z], y) = camp.home(i);
            // The height in the file is rough: the floor may be a step higher.
            let dungeon = y.and_then(|y| {
                [0., 1.5, -1.].into_iter().find_map(|up| dungeon_at(dungeons, [x, y + up, z]))
            });
            let aloft = dungeon.is_none() && y.is_some_and(|y| y > land(x, z) + ALOFT_M);
            let ground = Ground { at: [x, y.unwrap_or(0.), z], dungeon, aloft };
            let homes = self.0.entry(mob.creature.clone()).or_default();
            if homes.iter().all(|g| g.dungeon != dungeon || dist(g.at, ground.at) > SAME_M) {
                homes.push(ground);
            }
        }
    }
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    flat::dist(a, b).hypot(a[1] - b[1])
}

/// Who asks where to hunt.
pub(super) struct Hunter<'a> {
    pub host: &'a Host,
    pub dungeons: &'a [Arc<Warren>],
    pub feet: [f32; 3],
    /// The dungeon they are in.
    pub inside: Option<usize>,
    /// Where whoever gave the quest lives.
    pub home: Option<[f32; 2]>,
    /// The place about which the quest sends them.
    pub near: Option<[f32; 2]>,
    /// Where the arrow points now.
    pub kept: Option<[f32; 3]>,
}

impl Hunter<'_> {
    /// The ids of the creatures that count.
    pub fn kinds(rules: &Rules, prey: Prey<'_>) -> Vec<String> {
        let family = (rules.bestiary.creatures.iter()).filter(|c| prey.trophy == Some(c.family.as_str()));
        family.map(|c| &c.id).chain(prey.targets).cloned().collect()
    }

    /// The ground to go to for `kinds`, and which of them lives there.
    pub fn ground<'k>(&self, all: &Grounds, kinds: &'k [String]) -> Option<(&'k str, Ground)> {
        let (mut open, mut empty): (Vec<(&str, Ground)>, Vec<(&str, Ground)>) = (vec![], vec![]);
        // (A guest is not told where a wild animal has its home.)
        let mut met: Vec<(&str, [f32; 3], bool)> = (self.host.mobs())
            .filter_map(|m| {
                let kind = kinds.iter().find(|k| **k == m.creature)?;
                Some((kind.as_str(), if m.wild.is_some() { m.feet } else { m.home }, m.dead_since.is_some()))
            })
            .collect();
        for kind in kinds {
            for g in all.0.get(kind).into_iter().flatten() {
                // On the land a file says no height.
                let mut dead = false;
                met.retain(|(k, at, fell)| {
                    let same = k == kind && flat::dist(*at, g.at) < SAME_M && (g.at[1] == 0. || (at[1] - g.at[1]).abs() < 6.);
                    dead |= same && *fell;
                    !same
                });
                if dead { &mut empty } else { &mut open }.push((kind, *g));
            }
        }
        for (kind, at, fell) in met {
            let ground = Ground { at, dungeon: dungeon_at(self.dungeons, at), aloft: false };
            if fell { &mut empty } else { &mut open }.push((kind, ground));
        }
        if let Some(near) = self.near {
            for list in [&mut open, &mut empty] {
                list.retain(|(_, g)| flat::dist(g.at, near) < NEAR_M);
            }
        }
        // Where all are dead, wait there.
        let all = if open.is_empty() { empty } else { open };
        let about = |g: &Ground| {
            flat::dist(g.at, self.feet) < ABOUT_M || self.home.is_some_and(|h| flat::dist(g.at, h) < ABOUT_M)
        };
        let first = all.first()?.1;
        let one_place = all.iter().all(|(_, g)| {
            flat::dist(g.at, first.at) < ONE_PLACE_M || (g.dungeon.is_some() && g.dungeon == first.dungeon)
        });
        (all.into_iter())
            .filter(|(_, g)| one_place || about(g))
            .min_by(|a, b| self.far(&a.1).total_cmp(&self.far(&b.1)))
    }

    /// How far off a ground is, as far as one can tell without the way there.
    fn far(&self, g: &Ground) -> f32 {
        let d = match (self.inside, g.dungeon) {
            (Some(a), Some(b)) if a == b => flat::dist(g.at, self.feet) + 3. * (g.at[1] - self.feet[1]).abs(),
            (None, None) => flat::dist(g.at, self.feet),
            _ => flat::dist(g.at, self.feet) + DOOR_M,
        };
        let kept = self.kept.is_some_and(|k| dist(k, g.at) < SAME_M);
        d * if kept { SWING } else { 1. }
    }
}
