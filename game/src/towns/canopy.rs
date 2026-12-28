//! The town owns graphics for one visit. A much smaller triangle index stays
//! valid for saves, NPCs and the host, even when the renderer has moved on.
use super::Here;
use crate::nav::streets::Streets;
use engine::{architecture::FloorIndex, prelude::*, tree::TreeLod, vegetation::great_tree};
use engine_canopy::{city, crossing, Design};
use engine_waterfalls::PreparedFall;
use solvane_areas::continent::{
    canopy::{Grove, Plan, Style},
    Continent,
};
use solvane_areas::world::seg_dist;
use solvane_base::flat;
use std::sync::OnceLock;
mod abutments;
mod carving;
mod palace;
mod river;
mod roots;
mod shutter;
pub(crate) use shutter::{Shutter, LEAF};
mod summit;
mod wells;

/// The light that rises in a canopy's wells.
pub(crate) fn ascension() -> CustomMaterial {
    CustomMaterial::new("Ascension", include_str!("canopy/well.wgsl")).see_through()
}

/// The bank beneath the rib vault or living arches needs room for their feet.
pub(crate) fn court_bank(site: &Grove, x: f32, z: f32) -> bool {
    let c = city::HEART + Vec3::from_array(site.origin);
    match site.style {
        Style::Crystal => (x - c.x).abs() < 65. && (z - c.z).abs() < 35.,
        Style::Arbor => flat::dist([x, z], c) < 33.,
    }
}

/// Is a wood's giant at a point too near to what the city builds: its own
/// trees, the streets between them and the climb from the market? Its crown
/// is as high as the streets. A city without a plan of its own keeps its
/// whole ground.
pub(crate) fn crowded(site: &Grove, plan: Option<&Plan>, at: [f32; 2]) -> bool {
    /// From trunk to trunk, and from a trunk to a street (m).
    const TREE_M: f32 = 78.;
    const STREET_M: f32 = 45.;
    let Some(plan) = plan else {
        return site.contains(at[0], at[1]);
    };
    let [ox, _, oz] = site.origin;
    let post = |i: usize| match plan.trees.get(i) {
        Some(tree) => [ox + tree.0, oz + tree.2],
        None => [ox + city::HEART.x, oz + city::HEART.z],
    };
    let street = |a, b| seg_dist(at, a, b).0 < STREET_M;
    (0..plan.trees.len()).any(|i| flat::dist(post(i), at) < TREE_M)
        || plan.streets.iter().any(|&(a, b)| street(post(a), post(b)))
        || street([site.entry[0], site.entry[2]], post(0))
}

struct Walk {
    crossing: crossing::Crossing,
    floor: FloorIndex,
    network: Streets,
}

pub(super) struct District {
    pub site: Grove,
    pub(super) city: crate::sylvaris::City,
    extra: OnceLock<FloorIndex>,
    plan: Option<Plan>,
    walk: OnceLock<Walk>,
}

impl District {
    pub fn new(site: Grove, land: &Continent) -> Self {
        Self {
            extra: OnceLock::new(),
            city: if land.map.places[site.town].id == "sylvaris" {
                crate::sylvaris::City::survey(land)
            } else {
                Default::default()
            },
            plan: land.map.places[site.town]
                .canopy
                .as_ref()
                .and_then(|c| c.plan.clone()),
            site,
            walk: OnceLock::new(),
        }
    }
    fn sites(&self) -> EngineResult<Vec<city::Site>> {
        match &self.plan {
            Some(plan) => city::plant(&plan.trees),
            None => city::sites(),
        }
    }

    fn streets(&self) -> &[(usize, usize)] {
        self.plan.as_ref().map_or(city::STREETS, |p| &p.streets)
    }

    fn origin(&self) -> Vec3 {
        Vec3::from_array(self.site.origin)
    }
    fn design(&self) -> Design {
        Design {
            style: match self.site.style {
                Style::Crystal => engine_canopy::Style::Crystal,
                Style::Arbor => engine_canopy::Style::Arbor,
            },
            approach: Some(Vec3::from_array(self.site.entry) - self.origin()),
            figures: false,
        }
    }
    // Only on a planning thread or while restoring a save.
    fn warm(&self) -> EngineResult<&Walk> {
        if let Some(walk) = self.walk.get() {
            return Ok(walk);
        }
        let plan = crossing::street_plan(&self.sites()?, self.design(), self.streets())?;
        Ok(self.walk.get_or_init(|| Walk {
            crossing: plan.crossing,
            floor: plan.floor,
            network: Streets::new(self.origin(), plan.lanes),
        }))
    }
    /// What walkers ask for, where the town itself came from the disk
    /// without [`Self::prepare`].
    pub(super) fn make_walkable(&self) -> EngineResult<()> {
        self.warm()?;
        if self.extra.get().is_none() {
            if let Some(wells) = wells::build(&self.city)? {
                self.index_deck(&wells.solid);
            }
        }
        Ok(())
    }
    pub fn arrival(&self) -> EngineResult<Vec3> {
        let crossing = &self.warm()?.crossing;
        Ok(self.origin() + crossing.middle - Vec3::Y * 1.72)
    }
    fn index_deck(&self, deck: &PreparedMesh) {
        self.extra
            .get_or_init(|| FloorIndex::new(deck).expect("well collars have upward faces"));
    }
    pub fn floor(&self, feet: [f32; 3], loading: bool) -> Option<f32> {
        let [x, y, z] = feet;
        if !self.city.wells.is_empty()
            && (self.site.contains(x, z) || self.city.fields.covers(feet))
        {
            let p = Vec3::from_array(feet) - self.origin();
            if loading && self.extra.get().is_none() {
                if let Ok(Some(wells)) = wells::build(&self.city) {
                    self.index_deck(&wells.solid);
                }
            }
            if let Some(h) = self
                .extra
                .get()
                .and_then(|f| f.height_at(p.x, p.z, p.y - 2., p.y + 0.46))
            {
                return Some(h + self.origin().y);
            }
        }
        if !self.site.contains(x, z) && !self.site.path(x, z) {
            return None;
        }
        let walk = if loading {
            self.warm().ok()?
        } else {
            self.walk.get()?
        };
        let p = Vec3::new(x, y, z) - self.origin();
        walk.floor
            .height_at(p.x, p.z, p.y - 2., p.y + 0.46)
            .map(|h| h + self.origin().y)
    }

    pub(super) fn chart(&self) -> EngineResult<impl Iterator<Item = Vec<[f32; 2]>> + '_> {
        Ok(self
            .warm()?
            .network
            .walks()
            .map(|line| line.iter().map(|p| [p.x, p.z]).collect()))
    }

    pub(super) fn network(&self, feet: [f32; 3]) -> Option<&Streets> {
        self.floor(feet, false)?;
        Some(&self.walk.get()?.network)
    }

    pub fn prepare(&self, land: &Continent) -> EngineResult<Build> {
        let sites = self.sites()?;
        let scene = crossing::build_streets(&sites, self.design(), self.streets())?;
        let crossing = scene.crossing;
        let lanes = scene.walking_lanes();
        let mut b = scene.into_batches();
        let wells = wells::build(&self.city)?;
        if let Some(wells) = &wells {
            self.index_deck(&wells.solid);
        }
        self.walk.get_or_init(|| Walk {
            crossing,
            floor: b.floor,
            network: Streets::new(self.origin(), lanes),
        });
        let offset = self.origin();
        let mut trees = Vec::new();
        for (i, s) in sites.iter().enumerate() {
            let p = s.base.position + offset;
            let detail = if i < 2 { TreeLod::Hero } else { TreeLod::Mid };
            trees.push((
                vec![
                    (great_tree::mesh(&s.tree, detail)?.prepare(), 320.),
                    (great_tree::mesh(&s.tree, TreeLod::Far)?.prepare(), 3000.),
                ],
                Place::new(p.x, p.y, p.z),
            ));
            b.solids.push(Solid::post(
                s.base.position,
                6.,
                s.terrace.center.y - s.base.position.y,
            ));
        }
        // The ivy is the last piece the city hands over.
        let ivy = b.opaque.pop();
        b.opaque.push(match self.site.style {
            Style::Arbor => roots::grow(land, offset, &mut b.solids)?,
            Style::Crystal => abutments::vault(land, offset, &mut b.solids)?,
        });
        for solid in &mut b.solids {
            match solid {
                Solid::Box { center, .. } => *center += offset,
                Solid::Post { foot, .. } => *foot += offset,
            }
        }
        for place in &mut b.plants {
            place.position += offset;
        }
        let (pools, falls) = river::prepare(land, self.site)?;
        let at = Place::new(offset.x, offset.y, offset.z);
        let solid = |mesh: &PreparedMesh| SolidMesh::new(mesh, &at).map(BodyShape::Solid);
        let mut stained = Vec::new();
        let wells = match wells {
            Some(w) => {
                b.opaque.extend(w.carved.opaque);
                b.panes.extend(w.carved.panes);
                stained = w.carved.stained;
                Some(((solid(&w.solid)?, w.deck), w.glow, w.skin))
            }
            None => None,
        };
        Ok(Build {
            at,
            deck: Some((solid(&b.deck)?, b.deck)),
            wells,
            solids: b.solids,
            bodies: vec![],
            lanes: Lanes::new(self.walk.get().into_iter().flat_map(|w| w.network.walks())),
            trees,
            opaque: b.opaque,
            ivy,
            panes: b.panes,
            stained,
            orchard: b.orchard,
            plants: b.plants,
            lamps: b.lamps.into_iter().map(|p| p + offset).collect(),
            pools,
            falls,
        })
    }
}

/// The summit and the palace without the city, for a look at them alone.
pub(super) fn carvings() -> EngineResult<carving::Finished> {
    let mut w = carving::Carving::new();
    summit::build(&mut w)?;
    palace::build(&mut w, Vec3::new(-54., 36., 76.))?;
    // The heads of the two wells that climb to the crown.
    for (head, light) in [(Vec3::new(202., 118.84, 374.), rgb(238, 177, 255)), (Vec3::new(222., 134.84, 374.), rgb(255, 221, 158))] {
        wells::collar(&mut w, head, -Vec3::X, true, light)?;
    }
    w.finish()
}

/// Points along the middle of every way of the city, by square metre. A box
/// read off a slanted rib reaches farther than the rib: the middle of a way
/// stays clear of those.
#[derive(Default)]
struct Lanes(std::collections::HashMap<[i32; 2], Vec<Vec3>>);

impl Lanes {
    /// How wide of the middle nothing may stand (m).
    const CLEAR_M: f32 = 0.55;

    fn new<'a>(walks: impl Iterator<Item = &'a [Vec3]>) -> Self {
        let mut points: std::collections::HashMap<_, Vec<_>> = Default::default();
        for leg in walks.flat_map(|walk| walk.windows(2)) {
            let steps = (leg[0].distance(leg[1]) / 0.25).ceil().max(1.) as i32;
            for p in (0..=steps).map(|k| leg[0].lerp(leg[1], k as f32 / steps as f32)) {
                points.entry([p.x, p.z].map(|v| v.floor() as i32)).or_default().push(p);
            }
        }
        Self(points)
    }

    /// What of a body stands beside the ways: a long box loses only the piece
    /// that reaches into one.
    fn beside(&self, solid: Solid) -> Vec<Solid> {
        /// No piece gets shorter than this (m).
        const PIECE_M: f32 = 0.5;
        if !self.bars(&solid) {
            return vec![solid];
        }
        solid.halves(PIECE_M).into_iter().flatten().flat_map(|piece| self.beside(piece)).collect()
    }

    /// Whether an upright box stands in a way where a body would meet it.
    fn bars(&self, solid: &Solid) -> bool {
        let Solid::Box { center, half, .. } = *solid else { return false };
        let [lo, hi] = [-1., 1.].map(|s| (center + s * (half + Self::CLEAR_M)).floor().as_ivec3());
        let squares = (lo.x..=hi.x).flat_map(|x| (lo.z..=hi.z).map(move |z| [x, z]));
        squares.filter_map(|at| self.0.get(&at)).flatten().any(|p| {
            let off = ((*p - center).abs() - half).max(Vec3::ZERO).with_y(0.).length();
            off < Self::CLEAR_M && center.y + half.y > p.y + 0.3 && center.y - half.y < p.y + 1.8
        })
    }
}

/// What the ivy of a canopy city is called in the world.
pub(crate) const IVY: &str = "ivy";

#[derive(engine_shelf::Keep)]
pub(super) struct Build {
    at: Place,
    deck: Option<(BodyShape, PreparedMesh)>,
    wells: Option<((BodyShape, PreparedMesh), PreparedMesh, PreparedMesh)>,
    solids: Vec<Solid>,
    /// What stops a walker where those leave it open.
    bodies: Vec<Solid>,
    /// (Only for [`Self::close_gaps`].)
    #[keep(anew)]
    lanes: Lanes,
    trees: Vec<(Vec<(PreparedMesh, f32)>, Place)>,
    opaque: Vec<PreparedMesh>,
    ivy: Option<PreparedMesh>,
    panes: Vec<PreparedMesh>,
    stained: Vec<PreparedMesh>,
    orchard: Vec<(PreparedMesh, f32)>,
    plants: Vec<Place>,
    lamps: Vec<Vec3>,
    falls: Vec<PreparedFall>,
    pools: Vec<StillWater>,
}

impl Build {
    /// Upper railings and posts share the town's sparse sight index. Inscribe
    /// the box in each round trunk so its corners cannot block a clear shot.
    pub(super) fn cover(&self) -> impl Iterator<Item = engine::settlement::solids::SolidBox> + '_ {
        self.solids.iter().map(|s| {
            let (center, half, yaw) = match *s {
                Solid::Box {
                    center,
                    half,
                    yaw_deg,
                } => (center, half, yaw_deg),
                Solid::Post {
                    foot,
                    radius,
                    height,
                } => {
                    let r = radius * std::f32::consts::FRAC_1_SQRT_2;
                    (
                        foot + Vec3::Y * (height * 0.5),
                        Vec3::new(r, height * 0.5, r),
                        0.,
                    )
                }
            };
            engine::settlement::solids::SolidBox {
                center: center.to_array().map(f64::from),
                half: half.to_array().map(f64::from),
                yaw_deg: yaw.into(),
                pitch_deg: 0.,
            }
        })
    }

    /// Reads bodies off the carved stone and timber where neither the city's
    /// own posts and rails nor the `gaps`' boxes stop a walker. Slow: on the
    /// town's worker. (Weed, ivy and glass give way.)
    pub(super) fn close_gaps(&mut self, gaps: &engine::solids::gaps::Gaps) -> EngineResult<()> {
        let bodies = build_all(&self.opaque, |mesh| {
            Ok(gaps.close(&engine::solids::fit::fit(mesh.built(), super::landmarks::CELL_M), &self.at))
        })?;
        // The great trees' roots and boughs, coarser: a trunk is metres thick.
        let trees = build_all(&self.trees, |(levels, at)| {
            let near = levels.first().map(|(mesh, _)| engine::solids::fit::fit(mesh.built(), 1.));
            Ok(gaps.close(&near.unwrap_or_default(), at))
        })?;
        let bodies = bodies.into_iter().chain(trees).flatten();
        self.bodies = bodies.flat_map(|b| self.lanes.beside(b)).collect();
        Ok(())
    }

    // Each step belongs to NearTowns' ordinary frame and eviction budgets.
    pub(super) fn spawn_some(
        &mut self,
        world: &mut World,
        here: &mut Here,
        materials: &mut super::landmarks::TownMaterials,
    ) -> EngineResult<bool> {
        if let Some((solid, mesh)) = self.deck.take() {
            let id = world.place_prepared(mesh, self.at)?;
            here.spawned.panes.push(id);
            world.add_body(id, Body::fixed().shape(solid))?;
            self.solids.append(&mut self.bodies);
            here.canopy_solids = Some(world.add_solids(std::mem::take(&mut self.solids))?);
        } else if let Some(((solid, deck), glow, skin)) = self.wells.take() {
            let id = world.place_prepared(deck, self.at)?;
            here.spawned.panes.push(id);
            world.add_body(id, Body::fixed().shape(solid))?;
            here.spawned
                .panes
                .push(world.place_prepared(glow, self.at)?);
            let material = match materials.ascension {
                Some(id) => id,
                None => *materials.ascension.insert(
                    world.add_material(ascension())?,
                ),
            };
            let id = world.place_prepared(skin, self.at)?;
            here.spawned.panes.push(id);
            // (A sheet of light round the shaft: one steps through it.)
            world.set_name(id, "ascending light");
            world.set_passable(id, true)?;
            world.set_custom_material(id, material)?;
            world.set_casts_shadow(id, false)?;
        } else if let Some((mesh, p)) = self.trees.pop() {
            let id = world.spawn_lod_prepared(mesh)?;
            here.spawned.sets.push(id);
            world.set_lod_places(id, &[p])?;
            world.set_lod_detail_unload(id, true)?;
        } else if let Some(pool) = self.pools.pop() {
            here.still.push(world.add_still_water(pool)?);
        } else if let Some(fall) = self.falls.pop() {
            materials.install_fall(world, here, fall)?;
        } else if let Some(m) = self.ivy.take() {
            let id = world.place_prepared(m, self.at)?;
            here.spawned.panes.push(id);
            // Its leaves hang free, which the look sweep knows by this name.
            world.set_name(id, IVY);
            world.set_passable(id, true)?;
        } else if !self.opaque.is_empty() {
            for _ in 0..4 {
                let Some(m) = self.opaque.pop() else { break };
                here.spawned.panes.push(world.place_prepared(m, self.at)?);
            }
        } else if !self.panes.is_empty() {
            let glass = materials.glass(world)?;
            for _ in 0..8 {
                let Some(m) = self.panes.pop() else { break };
                let id = world.place_prepared(m, self.at)?;
                here.spawned.panes.push(id);
                world.set_custom_material(id, glass)?;
                world.set_casts_shadow(id, false)?;
            }
        } else if let Some(m) = self.stained.pop() {
            let id = world.place_prepared(m, self.at)?;
            here.spawned.panes.push(id);
            let glass = materials.stained(world)?;
            world.set_custom_material(id, glass)?;
            world.set_casts_shadow(id, false)?;
        } else if !self.orchard.is_empty() {
            let id = world.spawn_lod_prepared(std::mem::take(&mut self.orchard))?;
            here.spawned.sets.push(id);
            world.set_lod_places(id, &self.plants)?;
        } else if !self.lamps.is_empty() {
            for _ in 0..8 {
                let Some(p) = self.lamps.pop() else { break };
                here.effects
                    .light(world, Lamp::point(p, rgb(255, 169, 79), 5.2, 10.))?;
            }
        } else {
            return Ok(true);
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests;
