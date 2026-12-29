//! Town floors and rectangular descents share one surveyed footprint.
//! The live lid is a host fixture. No permanent collider spans the shaft.
use super::*;
use solvane_areas::dungeon::TownEntry;

impl MapTowns {
    fn entries(&self, town: usize) -> impl Iterator<Item = &TownEntry> {
        self.cellars
            .iter()
            .filter(move |&&(k, _)| k == town)
            .flat_map(|&(_, i)| self.land.dungeons[i].town_entries())
    }

    /// A saved walker may have stood on paving that is now a grate.
    /// Move arrivals overlapping a lip to the ladder's clear step-off,
    /// including the usual 5 cm lift. Keep actual climbers on their rung.
    pub fn safe_arrival(&self, feet: [f32; 3]) -> [f32; 3] {
        use crate::dungeon::ladder;
        if let Some(arch) = self.inverted_arch().filter(|a| a.contains(feet.into())) {
            return arch.threshold().to_array();
        }
        let feet = landmarks::galley::safe_arrival(&self.land, self.galley, feet);
        let Some(entry) = self
            .cellars
            .iter()
            .flat_map(|&(_, i)| self.land.dungeons[i].town_entries())
            .find(|e| ladder::at_lip(e, feet))
        else {
            return feet;
        };
        let [x, y, z] = ladder::exit(entry);
        let floor = if entry.building.is_some() {
            y
        } else {
            self.land.height(x, z)
        };
        [x, floor + 0.05, z]
    }

    /// After the town's final building layout, before deriving any meshes,
    /// collision, furniture or cover. An authored cut must still fit its room.
    pub(super) fn cut_floors(&self, town: usize, plan: &mut TownPlan) -> Result<(), String> {
        for entry in self.entries(town) {
            let [x, y, z] = entry.at;
            let Some(id) = entry.building else {
                // Market paving is ground paint. The Warren cuts the ground itself.
                if (self.land.height(x, z) - y).abs() > 0.05 {
                    return Err(format!("{} no longer meets the street", entry.pin));
                }
                continue;
            };
            let b = plan
                .buildings
                .get_mut(id)
                .filter(|b| b.id == id && enterable(b))
                .ok_or_else(|| format!("{} requires open building {id}", entry.pin))?;
            let [u, v] = entry
                .local
                .expect("paired by town entry validation")
                .map(f64::from);
            let (du, dv) = (
                0.5 * f64::from(entry.width_m),
                0.5 * f64::from(entry.depth_m),
            );
            let bounds = [u - du, u + du, v - dv, v + dv];
            if b.floor_opening.replace(bounds).is_some() || b.ground_opening() != Some(bounds) {
                return Err(format!(
                    "{} cannot cut the floor of building {id}",
                    entry.pin
                ));
            }
            let inside = plan_interior(b, InteriorUse::Own);
            let centre = in_building(b, u, inside.storeys[0].y, v);
            let axis = Vec2::new(b.vx as f32, b.vz as f32);
            let [s, c] = flat::toward(entry.yaw_deg);
            if centre.distance(Vec3::from_array(entry.at)) > 0.02
                || axis.distance(Vec2::new(s, c)) > 0.002
            {
                return Err(format!(
                    "{} no longer lines up with building {id}",
                    entry.pin
                ));
            }
        }
        Ok(())
    }

    /// The town map is for walkers on the street. Only a deliberate climb
    /// should take them over a lip, even while the hatch happens to be shut.
    pub(super) fn guard_drops(&self, town: usize, cover: &mut PreparedCover) {
        for entry in self.entries(town) {
            let [x, _, z] = entry.at;
            let r = crate::land::BODY_RADIUS_M;
            let grid = Arc::get_mut(&mut cover.walk[0]).expect("unpublished town grid");
            grid.block_box(
                [x, z],
                [0.5 * entry.width_m + r, 0.5 * entry.depth_m + r],
                entry.yaw_deg,
            );
            for (post, half) in crate::dungeon::underways::deep::piers(entry) {
                grid.block_box(
                    [post.position.x, post.position.z],
                    [half.x + r, half.z + r],
                    entry.yaw_deg,
                );
            }
        }
    }

    /// Prefer the floor of the occupied room to the quay, sea or terrain
    /// overhead. Preserve a save partway up a ladder, including near its lip.
    pub(super) fn entry_floor(
        &self,
        [x, y, z]: [f32; 3],
        loading: bool,
        body: Option<f32>,
    ) -> Option<f32> {
        for &(town, index) in &self.cellars {
            let w = &self.land.dungeons[index];
            if !w.covers(x, z) {
                continue;
            }
            for e in w.town_entries() {
                if e.contains(x, z) && y > e.landing()[1] + 0.5 && y <= e.at[1] + 0.5 {
                    return Some(y);
                }
            }
            let above = [x, y + 0.75, z];
            if w.open(above) > 0. {
                let ground = w.floor_below(above, 4.).unwrap_or(y);
                // A pool on a higher storey must not lift a walker through
                // the ceiling. Preserve a saved swimmer's actual buoyancy.
                if (loading || body.is_some()) && w.file().pools.iter().any(|p| p.level > ground) {
                    if let Some(level) = w.water_level(x, z).filter(|&level| {
                        level > ground && w.clear_line([x, ground + 0.25, z], [x, level, z])
                    }) {
                        return Some(match body {
                            Some(height) => crate::land::afloat_y(Some(level), ground, height),
                            None => y.clamp(ground, level),
                        });
                    }
                }
                return Some(ground);
            }
            for e in w.town_entries().iter().filter(|e| e.building.is_some()) {
                if (y - e.at[1]).abs() > 1.5 || e.contains(x, z) {
                    continue;
                }
                let cached = &self.towns[town].planned;
                if loading && cached.get().is_none() {
                    self.planned(town)?;
                }
                let b = cached.get()?.as_ref()?.plan.buildings.get(e.building?)?;
                let [a, b0] = e.local?;
                let [dx, dz] = e.local_xz(x, z);
                if (a + dx).abs() <= b.hu as f32 && (b0 + dz).abs() <= b.hv as f32 {
                    return Some(e.at[1]);
                }
            }
        }
        None
    }
}

#[test]
#[ignore = "slow: draw Cinderwick on the carved continent and probe every exit"]
fn underways_openings_clear_the_town_floors_and_restore_the_right_storey() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let land = Arc::new(crate::land::game_continent(
        &data,
        crate::land::game_area()?,
        8.,
    )?);
    let dungeon = land
        .dungeons
        .iter()
        .find(|w| w.id() == "underways")
        .unwrap();
    let issues = dungeon.problems(|x, z| land.height(x, z));
    assert!(issues.is_empty(), "{}", issues.join("\n"));
    let inlet = dungeon
        .file()
        .pools
        .iter()
        .find(|p| p.id == "tide_pool")
        .unwrap();
    let entries = dungeon.town_entries();
    assert_eq!(entries.len(), 6);
    let towns = Arc::new(MapTowns::new(land.clone()));
    let [a, b] = inlet.at;
    let swimming = [a, inlet.level - 1.2, b];
    assert_eq!(towns.restore_floor(swimming), swimming[1]);
    assert!((towns.body_y(swimming, 1.6) - swimming[1]).abs() < 0.01);
    assert!(towns.ground_under(swimming) < swimming[1] - 0.5);
    let mut world = World::new();
    let mut stream = NearTowns::new(towns.clone());
    let market = entries.iter().find(|e| e.building.is_none()).unwrap();
    let inn = entries.iter().find(|e| e.building.is_some()).unwrap();
    let lip = |e: &TownEntry| e.world_xz(0., e.depth_m * 0.5 + crate::dungeon::ladder::STEP_OUT);
    let [x, z] = lip(inn);
    // Cold restore must find the inn floor before the town has been drawn.
    assert!((towns.restore_floor([x, inn.at[1], z]) - inn.at[1]).abs() < 0.02);
    assert_eq!(
        stream
            .draw_now(&mut world, Vec3::from_array(market.at))?
            .as_deref(),
        Some("cinderwick")
    );
    for e in entries {
        let [x, top, z] = e.at;
        if let Some(walk) = towns.walk_at([x, top, z]) {
            assert!(walk.blocked(x, z), "street routing crosses {}", e.pin);
        } else {
            assert!(e.clearing_m.is_some(), "{} missing street map", e.pin);
        }
        if e.clearing_m.is_some() {
            assert!(!towns.farmed(x, z));
            crate::dungeon::ladder::tests::round_trip(dungeon, e, 2.35, 1. / 60., |a, b| {
                land.height(a, b)
            })?;
            for u in [-2.5, 0., 2.5] {
                for v in [-2.5, 0., 2.5] {
                    let [a, b] = e.world_xz(u, v);
                    let h = land.height(a, b);
                    assert!(h > 0.5 && (h - top).abs() < 0.2, "{} rim at {h}", e.pin);
                    assert!(!world.solid_blocks(Vec3::new(a, h, b), crate::land::BODY_RADIUS_M));
                }
            }
        }
        let y = dungeon
            .floor_below([x, e.landing()[1] + 1., z], 2.)
            .unwrap();
        for height in [y, 0.5 * (y + top), top - 0.8] {
            let at = [x, height, z];
            assert_eq!(towns.safe_arrival(at), at);
            for floor in [
                towns.restore_floor(at),
                towns.body_y(at, 1.7),
                towns.ground_under(at),
            ] {
                assert!(
                    (floor - height).abs() < 0.02,
                    "{}: {height} -> {floor}",
                    e.pin
                );
            }
        }
        // Verify the visible town's own colliders, including the inn's
        // foundation and any quay slabs, all the way through the cut.
        for u in [-0.4, 0., 0.4] {
            for v in [-0.4, 0., 0.4] {
                let [a, b] = e.world_xz(u, v);
                let from = Vec3::new(a, y + 0.2, b);
                assert!(
                    !towns.blocks_sight(from, Vec3::new(a, top + 2.4, b)),
                    "{} obstructed shaft at {a},{b}",
                    e.pin
                );
            }
        }
        let [a, b] = lip(e);
        let floor = if e.building.is_some() {
            top
        } else {
            land.height(a, b)
        };
        let exit = Vec3::new(a, floor, b);
        let safe = [a, floor + 0.05, b];
        assert_eq!(towns.safe_arrival(safe), safe);
        for (pier, _) in crate::dungeon::underways::deep::piers(e) {
            let (x, z) = (pier.position.x, pier.position.z);
            let old = [x, land.height(x, z) + 0.05, z];
            let after_load = [x, towns.restore_floor(old) + 0.05, z];
            assert_eq!(towns.safe_arrival(after_load), safe);
            if let Some(walk) = towns.walk_at([x, top, z]) {
                assert!(walk.blocked(x, z), "street routing crosses a {} pier", e.pin);
            }
        }
        assert_eq!(towns.safe_arrival([x, top + 0.05, z]), safe);
        let [near_x, near_z] = e.world_xz(e.width_m * 0.5 + 0.15, 0.);
        assert_eq!(towns.safe_arrival([near_x, top, near_z]), safe);
        assert!(
            !world.solid_blocks(exit, crate::land::BODY_RADIUS_M),
            "{} obstructed exit at {exit:?}",
            e.pin
        );
        assert!(
            !towns.blocks_sight(exit + Vec3::Y * 0.05, exit + Vec3::Y * 2.4),
            "{} low headroom",
            e.pin
        );
        assert!((towns.restore_floor(exit.to_array()) - floor).abs() < 0.02);
        if e.building.is_some() {
            assert!(
                towns.blocks_sight(exit - Vec3::Y * 1.5, exit + Vec3::Y * 0.2),
                "missing floor beside inn hatch"
            );
        }
    }
    Ok(())
}
