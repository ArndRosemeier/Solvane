//! Small life round the player: butterflies over the grass by day, songbird
//! flocks that lift off when someone comes near, midges, fireflies after
//! dusk and moths round lit lamps. Engine's `critters` module draws and
//! moves them; this file tells it what the land is like (wood, meadow,
//! water, town) and what time of day it is, and startles it when blows land.

use crate::host::birds::Carrion;
use crate::land::tree_cover;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::life::SkyBird;
use solvane_areas::Area;
use std::collections::HashMap;
use std::sync::Arc;

/// The land as small life sees it.
pub struct CritterLand {
    pub area: Arc<Area>,
    pub continent: Arc<Continent>,
}

/// Grass height the songbirds stand in and the butterflies rest on (the
/// game's sward, `land::GRASS`).
const SWARD_M: f32 = 0.24;

impl CritterLand {
    fn town(&self, x: f32, z: f32) -> bool {
        self.continent.map.places.iter().any(|p| {
            p.kind == "settlement"
                && (solvane_base::flat::dist(p.at, [x, z]) < p.footprint_m.unwrap_or(0.0)
                    || (p.id == "cinderwick" && self.continent.map.palace()
                        .is_some_and(|house| house.on_quay(p.at, x, z))))
        })
    }
}

impl CritterGround for CritterLand {
    fn height(&self, x: f32, z: f32) -> f32 {
        self.continent.height(x, z)
    }

    fn habitat(&self, x: f32, z: f32) -> Habitat {
        let c = &self.continent;
        let h = c.height(x, z);
        if c.water_level(x, z).is_some_and(|l| l > h - 0.1) {
            return Habitat::Water;
        }
        if self.town(x, z) {
            return Habitat::Town;
        }
        if c.slope(x, z) > 0.7
            || c.road_at(x, z)
                .is_some_and(|r| r.distance < r.width_m * 0.5)
        {
            return Habitat::Bare;
        }
        let here = tree_cover(&self.area, c, x, z);
        if here > 0.6 {
            return Habitat::Wood;
        }
        // Next to a wood: the edge, where most small life is.
        let near = [(18.0, 0.0), (-18.0, 0.0), (0.0, 18.0), (0.0, -18.0)]
            .iter()
            .map(|(dx, dz)| tree_cover(&self.area, c, x + dx, z + dz))
            .fold(here, f32::max);
        if near > 0.4 {
            Habitat::WoodEdge
        } else {
            Habitat::Meadow
        }
    }

    fn cover(&self, x: f32, z: f32) -> f32 {
        match self.habitat(x, z) {
            Habitat::Meadow | Habitat::WoodEdge => SWARD_M,
            _ => 0.0,
        }
    }

    fn water(&self, x: f32, z: f32) -> Option<f32> {
        let c = &self.continent;
        c.water_level(x, z).or_else(|| c.pockets.as_ref()?.water_level(x, z))
    }
}

/// How much daylight there is at `hour` (0..24): 1 by day, 0 at night,
/// passing through dusk and dawn.
pub fn daylight(hour: f32) -> f32 {
    let sun = ((hour - 6.0) / 12.0 * std::f32::consts::PI).sin();
    ((sun + 0.12) / 0.35).clamp(0.0, 1.0)
}

/// [`CritterLand`] with what grows remembered on a 2 m grid and the ground
/// on a 1 m grid: butterflies and birds ask it several times each a frame,
/// and working it out reads tree cover at five spots, roads, slopes and
/// towns (about 10 ms a frame in Valenport's market on the laptop,
/// 2026-12-11).
pub struct MemoLand {
    land: CritterLand,
    habitats: std::sync::Mutex<HashMap<(i32, i32), Habitat>>,
    /// How high water stands, on the grid of the habitats.
    waters: std::sync::Mutex<HashMap<(i32, i32), Option<f32>>>,
    /// The land at the corners of the grid.
    corners: std::sync::Mutex<HashMap<(i32, i32), f32>>,
    /// Where a bird stood, by the bits of its x and z.
    perches: std::sync::Mutex<HashMap<(u32, u32), f32>>,
}

/// The grid what grows is remembered on (metres).
const HABITAT_CELL_M: f32 = 2.0;
/// Squares remembered before the memo starts again (a few km² of walking).
const HABITAT_KEPT: usize = 200_000;
/// Birds' own spots remembered: far more than ever stand about at once.
const PERCHES_KEPT: usize = 4_000;

/// What `memo` knows of `key`, or what `work` finds; past `most` entries it
/// starts again.
fn remembered<K: std::hash::Hash + Eq, V: Copy>(
    memo: &mut HashMap<K, V>,
    most: usize,
    key: K,
    work: impl FnOnce() -> V,
) -> V {
    if let Some(v) = memo.get(&key) {
        return *v;
    }
    if memo.len() >= most {
        memo.clear();
    }
    let v = work();
    memo.insert(key, v);
    v
}

impl MemoLand {
    pub fn new(land: CritterLand) -> Self {
        Self {
            land,
            habitats: Default::default(),
            waters: Default::default(),
            corners: Default::default(),
            perches: Default::default(),
        }
    }
}

impl CritterGround for MemoLand {
    /// Between the grid's corners, for what flies over it: a few centimetres
    /// off on a rounded top. What stands on the land asks [`Self::perch`].
    fn height(&self, x: f32, z: f32) -> f32 {
        let (fx, fz) = (x.floor(), z.floor());
        let (ix, iz) = (fx as i32, fz as i32);
        let mut memo = self.corners.lock().unwrap_or_else(|e| e.into_inner());
        let mut at = |dx: i32, dz: i32| {
            let (cx, cz) = (ix + dx, iz + dz);
            remembered(&mut memo, HABITAT_KEPT, (cx, cz), || {
                self.land.height(cx as f32, cz as f32)
            })
        };
        let near = at(0, 0) + (at(1, 0) - at(0, 0)) * (x - fx);
        let far = at(0, 1) + (at(1, 1) - at(0, 1)) * (x - fx);
        near + (far - near) * (z - fz)
    }

    fn perch(&self, x: f32, z: f32) -> f32 {
        let mut memo = self.perches.lock().unwrap_or_else(|e| e.into_inner());
        let key = (x.to_bits(), z.to_bits());
        remembered(&mut memo, PERCHES_KEPT, key, || Exactly(self).perch(x, z))
    }

    fn habitat(&self, x: f32, z: f32) -> Habitat {
        let key = (
            (x / HABITAT_CELL_M).floor() as i32,
            (z / HABITAT_CELL_M).floor() as i32,
        );
        let mut memo = self.habitats.lock().unwrap_or_else(|e| e.into_inner());
        remembered(&mut memo, HABITAT_KEPT, key, || {
            self.land.habitat(
                (key.0 as f32 + 0.5) * HABITAT_CELL_M,
                (key.1 as f32 + 0.5) * HABITAT_CELL_M,
            )
        })
    }

    fn cover(&self, x: f32, z: f32) -> f32 {
        match self.habitat(x, z) {
            Habitat::Meadow | Habitat::WoodEdge => SWARD_M,
            _ => 0.0,
        }
    }

    fn water(&self, x: f32, z: f32) -> Option<f32> {
        let key = [x, z].map(|v| (v / HABITAT_CELL_M).floor() as i32);
        let mut memo = self.waters.lock().unwrap_or_else(|e| e.into_inner());
        remembered(&mut memo, HABITAT_KEPT, key.into(), || {
            let [x, z] = key.map(|k| (k as f32 + 0.5) * HABITAT_CELL_M);
            self.land.water(x, z)
        })
    }
}

/// A [`MemoLand`] with the ground as it is drawn, not between the grid's
/// corners: what sits on [`Continent::height`] hangs over the rim of a bank.
struct Exactly<'a>(&'a MemoLand);

impl CritterGround for Exactly<'_> {
    fn height(&self, x: f32, z: f32) -> f32 {
        self.0.land.continent.drawn_height(x, z)
    }

    fn habitat(&self, x: f32, z: f32) -> Habitat {
        self.0.habitat(x, z)
    }

    fn cover(&self, x: f32, z: f32) -> f32 {
        self.0.cover(x, z)
    }
}

/// The small life round the player.
pub struct Ambient {
    land: MemoLand,
    critters: Critters,
    shallows: crate::shallows::Shallows,
    carcasses: crate::carrion::Carcasses,
}

/// By night no bird circles but the bats of cave land.
const BIRDS_FLY: f32 = 0.3;

fn wheeler(bird: SkyBird) -> Wheeler {
    match bird {
        SkyBird::Crow => Wheeler::Crow,
        SkyBird::Vulture => Wheeler::Vulture,
        SkyBird::Gull => Wheeler::Gull,
        SkyBird::Bat => Wheeler::Bat,
    }
}

impl Ambient {
    pub fn new(area: Arc<Area>, continent: Arc<Continent>, seed: u64) -> EngineResult<Self> {
        Ok(Self {
            shallows: crate::shallows::Shallows::new(&continent),
            land: MemoLand::new(CritterLand { area, continent }),
            critters: Critters::new(CritterSettings::default(), seed)?,
            carcasses: Default::default(),
        })
    }

    /// What the land is at a spot (meadow, wood, water, town...).
    pub fn habitat(&self, x: f32, z: f32) -> Habitat {
        self.land.habitat(x, z)
    }

    /// Something loud happened at `at` (a blow, a spell): birds and
    /// butterflies near it take off.
    pub fn startle(&mut self, at: Vec3, radius_m: f32) {
        self.critters.startle(at, radius_m);
    }

    /// What there is to circle over, or to find lying there (`Host::carrion`). Before [`Self::update`].
    pub fn carrion(&mut self, world: &mut World, focus: Vec3, hour: f32, carrion: &[Carrion]) -> EngineResult<()> {
        let day = daylight(hour) > BIRDS_FLY;
        let circles: Vec<BirdCircle> = (carrion.iter())
            .filter(|c| day || c.bird == SkyBird::Bat)
            .map(|c| BirdCircle {
                at: Vec3::from_array(c.at),
                kind: wheeler(c.bird),
                count: c.count.into(),
                since_s: if c.fresh { 0.0 } else { 90.0 },
            })
            .collect();
        self.critters.set_circles(&circles)?;
        self.carcasses.update(world, &self.land, carrion, focus)
    }

    /// Birds burst out of the trees or the grass at `at`, away from `threat` (`Event::BirdsRise`).
    pub fn birds_rise(&mut self, at: Vec3, threat: Vec3, bird: SkyBird, count: u8) -> EngineResult<()> {
        self.critters.flush(&self.land, at, threat, wheeler(bird), count.into())
    }

    /// Every frame: `focus` is the player's feet, `movers` everyone walking
    /// about who scares birds (players, mobs, wild animals running).
    pub fn update(
        &mut self,
        world: &mut World,
        focus: Vec3,
        hour: f32,
        movers: &[Vec3],
        dt: f32,
    ) -> EngineResult<CritterStats> {
        let scene = CritterScene {
            focus,
            daylight: daylight(hour),
            movers,
        };
        self.shallows.update(world, &self.land.land.continent, focus, dt)?;
        self.critters.update(world, &self.land, &scene, dt)?;
        Ok(self.critters.stats())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_and_night() {
        assert_eq!(daylight(12.0), 1.0);
        assert_eq!(daylight(0.0), 0.0);
        let dusk = daylight(18.3);
        assert!(dusk > 0.0 && dusk < 1.0, "{dusk}");
    }

    #[test]
    fn a_memo_asks_once_for_each_place_and_starts_again_when_full() {
        let (mut memo, mut asked) = (HashMap::new(), 0);
        let mut ask = |k: i32| {
            remembered(&mut memo, 3, k, || {
                asked += 1;
                k * 10
            })
        };
        assert_eq!([1, 2, 1, 3, 2, 3].map(&mut ask), [10, 20, 10, 30, 20, 30]);
        // The fourth place empties it, so the first is asked for again.
        assert_eq!([4, 1, 4].map(&mut ask), [40, 10, 40]);
        assert_eq!(asked, 5);
    }

    /// Engine's critters fly butterflies and birds above 0.45 daylight and
    /// bring out fireflies and moths below 0.3.
    #[test]
    fn butterflies_by_day_only_moths_by_night_only() {
        for h in [19.0, 20.0, 22.0, 0.0, 2.0, 4.0, 5.0] {
            assert!(daylight(h) < 0.3, "{h} h is night: {}", daylight(h));
        }
        for h in [7.0, 9.0, 12.0, 15.0, 17.0] {
            assert!(daylight(h) > 0.45, "{h} h is day: {}", daylight(h));
        }
    }
}
