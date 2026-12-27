//! The estate's planting, gone wild: the cypress avenue up the drive (a
//! few fallen out of the line, one dead), the drive's hedges grown out of
//! their clipping, and the box beds of the forecourt rising shaggy round the
//! fountain. Built once while loading, in the estate's frame.
use super::Site;
use engine::prelude::*;
use solvane_areas::continent::thornwall::TOP_V;

/// Mutate only via Garden::prepare. The solids join the stone's (sight, the
/// walk raster and physics share them).
#[derive(engine_shelf::Keep)]
pub(super) struct Garden {
    kinds: Vec<(Vec<(PreparedMesh, f32)>, Vec<Place>)>,
}

/// Cypress spacing along the drive (m) and the drive's two lines (u).
const AVENUE_STEP: f32 = 8.;
const AVENUE_U: f32 = 6.;
/// Gaps in the avenue: the trees that fell or were cut for firewood.
const AVENUE_GAPS: [(f32, f32); 2] = [(6., 32.), (-6., 48.)];
/// The dead cypress still standing in the line.
const AVENUE_DEAD: (f32, f32) = (-6., 24.);

fn prepared(levels: Vec<LodLevel>) -> Vec<(PreparedMesh, f32)> {
    levels
        .into_iter()
        .map(|l| (l.mesh.prepare(), l.max_distance))
        .collect()
}

impl Garden {
    pub(super) fn prepare(site: Site, solids: &mut Vec<(Place, Vec3)>) -> EngineResult<Self> {
        let cypress = build_all(&[0u32, 1, 2], |&k| tree_model(TreeSpecies::Cypress, k + 31))?;
        let dead = tree_model_decayed(TreeSpecies::Cypress, 40, &Decay::dead())?;
        let grown = hedge_model(&Hedge::wild().height(1.7), 3)?;
        let shaggy = hedge_model(&Hedge::trimmed().height(1.15), 5)?;

        let ground = |x: f32, z: f32| {
            let [u, v] = site.0.local(x, z);
            site.point(u, site.level(u, v), v).y
        };
        let mut trees: Vec<Vec<Place>> = vec![vec![]; cypress.len()];
        let mut dead_places = vec![];
        let mut k = 0usize;
        let mut plant = |u: f32, v: f32, trees: &mut Vec<Vec<Place>>, dead: &mut Vec<Place>| {
            let at = site.point(u, site.level(u, v), v);
            let place = Place::new(at.x, at.y, at.z).with_yaw_deg((k * 137 % 360) as f32);
            solids.push((
                Place::new(at.x, at.y + 1.5, at.z),
                Vec3::new(0.35, 1.5, 0.35),
            ));
            if (u, v) == AVENUE_DEAD {
                dead.push(place);
            } else {
                trees[k % 3].push(place);
                k += 1;
            }
        };
        // The avenue, both sides of the drive up to the terrace wall.
        // From past the lodge to the terrace wall.
        let mut v = AVENUE_STEP * 2.;
        while v < 58. {
            for u in [AVENUE_U, -AVENUE_U] {
                if !AVENUE_GAPS.contains(&(u, v)) {
                    plant(u, v, &mut trees, &mut dead_places);
                }
            }
            v += AVENUE_STEP;
        }
        // Four at the forecourt's corners, framing the house.
        for (u, v) in [
            (14.5, TOP_V + 6.),
            (-14.5, TOP_V + 6.),
            (14.5, 93.),
            (-14.5, 93.),
        ] {
            plant(u, v, &mut trees, &mut dead_places);
        }

        let line = |pts: &[[f32; 2]]| -> Vec<Vec3> {
            pts.iter().map(|&[u, v]| site.point(u, 0., v)).collect()
        };
        let mut hedge = |model: &HedgeModel, lines: &[Vec<Vec3>]| -> Vec<Place> {
            let mut out = vec![];
            for l in lines {
                for p in model.places_along(l, ground) {
                    if let engine::solids::Solid::Box {
                        center,
                        half,
                        yaw_deg,
                    } = model.solid(&p)
                    {
                        solids.push((
                            Place::new(center.x, center.y, center.z).with_yaw_deg(yaw_deg),
                            half,
                        ));
                    }
                    out.push(p);
                }
            }
            out
        };
        // The drive's hedges behind the cypresses, broken where the yard
        // and the kitchen garden open off it.
        let grown_places = hedge(
            &grown,
            &[
                line(&[[9., 52.], [9., 60.]]),
                line(&[[-9., 4.], [-9., 14.]]),
                line(&[[-9., 50.], [-9., 60.]]),
            ],
        );
        // The forecourt's box beds either side of the fountain, gaps on the
        // walks across.
        let mut beds = vec![];
        for side in [1f32, -1.] {
            let (a, b) = (13. * side, 22. * side);
            beds.push(line(&[[a, TOP_V + 3.], [b, TOP_V + 3.], [b, 80.]]));
            beds.push(line(&[[b, 85.], [b, 94.], [a, 94.], [a, 85.]]));
            beds.push(line(&[[a, 80.], [a, TOP_V + 3.]]));
        }
        let shaggy_places = hedge(&shaggy, &beds);

        let mut kinds = vec![];
        for (model, places) in cypress.iter().zip(trees) {
            kinds.push((prepared(model.lod_levels()), places));
        }
        kinds.push((prepared(dead.lod_levels()), dead_places));
        kinds.push((prepared(grown.lod_levels()), grown_places));
        kinds.push((prepared(shaggy.lod_levels()), shaggy_places));
        Ok(Self { kinds })
    }

    pub(super) fn spawn(self, world: &mut World) -> EngineResult<()> {
        for (levels, places) in self.kinds {
            if places.is_empty() {
                continue;
            }
            let lod = world.spawn_lod_prepared(levels)?;
            world.set_lod_places(lod, &places)?;
        }
        Ok(())
    }
}
