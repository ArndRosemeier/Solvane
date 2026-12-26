//! One set of animated fish meshes for the entire world, including the
//! original Salvage Beach school. Keep flight state across tile crossings.
use super::*;
use crate::land::seabed::{arch, coral, feeding_spots, forest, lagoon, nearby, nursery, ship, valley};
use std::collections::{BTreeMap, VecDeque};

/// One moment of a stroke: the fish close by, and one with few faces.
type Pose = [PreparedMesh; 2];
/// How far off a fish is drawn, and how near with all its faces, m.
const SEEN_M: f32 = 44.;
const CLOSE_M: f32 = 8.;
type Schools = BTreeMap<Option<[i64; 2]>, Vec<shoal::Fish>>;

struct Survey {
    bottom: tide::Plan,
    centre: [i64; 2],
    schools: Schools,
    poses: VecDeque<Pose>,
    rays: Vec<coral::Deep>,
    turtles: Vec<lagoon::Pasture>,
    bounce: Vec<Vec3>,
    whales: Vec<valley::Round>,
    night: night::Plan,
}

impl Survey {
    fn prepare(
        c: &Continent,
        beach: Option<Site>,
        focus: Vec3,
        make: bool,
        load_bottom: bool,
    ) -> EngineResult<Self> {
        let centre = nearby(focus);
        let [a, b] = centre;
        let mut bottom = tide::Plan::default();
        let mut schools = Schools::new();
        let mut rays = vec![];
        let mut turtles = vec![];
        let mut bounce = vec![];
        if let Some(site) = beach.filter(|s| solvane_base::flat::dist(focus, s.bed) < 95.) {
            bottom.beach(c, site);
            schools.insert(None, shoal::stock(site));
        }
        // (No corner of the lattice has this name.)
        const STREET: Option<[i64; 2]> = Some([i64::MAX; 2]);
        if let Some([x, z]) = quarter::bell_at(c).filter(|at| solvane_base::flat::dist(focus, *at) < 95.) {
            schools.insert(STREET, shoal::street(Vec3::new(x, c.height(x, z), z)));
        }
        for i in a - 2..=a + 2 {
            for j in b - 2..=b + 2 {
                if let Some((seed, water)) = nursery(c, i, j) {
                    bottom.corner(c, [i, j], seed, water);
                    schools.insert(Some([i, j]), shoal::wild(seed, water));
                }
                for (seed, middle) in coral::streams_of_fish(c, i, j, shoal::ROUND) {
                    schools.entry(Some([i, j])).or_default().extend(shoal::stream(seed, middle));
                }
                if let Some((seed, middle)) = forest::streams_of_fish(c, i, j) {
                    schools.entry(Some([i, j])).or_default().extend(shoal::sardines(seed, middle));
                }
                if let Some((seed, middle)) = lagoon::fish_over_heads(c, i, j) {
                    schools.entry(Some([i, j])).or_default().extend(shoal::over_a_head(seed, middle));
                }
                if let Some((seed, middle, yaw)) = arch::stream_through(c, i, j) {
                    schools.entry(Some([i, j])).or_default().extend(shoal::through(seed, middle, yaw));
                    bounce = arch::lit_from(c, seed);
                }
                if let Some((seed, middle, yaw)) = ship::stream_through(c, i, j) {
                    schools.entry(Some([i, j])).or_default().extend(shoal::through_a_hull(seed, middle, yaw));
                }
                for (seed, middle) in valley::fish_over_isles(c, i, j) {
                    schools.entry(Some([i, j])).or_default().extend(shoal::over_a_head(seed, middle));
                }
                for (seed, middle) in valley::silver_shoals(c, i, j) {
                    schools.entry(Some([i, j])).or_default().extend(shoal::silver(seed, middle));
                }
                turtles.extend(lagoon::pasture(c, i, j));
                if let Some(deep) = coral::over_the_deep(c, i, j) {
                    if deep.seed % 3 != 0 {
                        schools.entry(Some([i, j])).or_default().extend(shoal::silver(deep.seed, deep.at));
                    }
                    if deep.seed % 2 == 0 {
                        rays.push(deep);
                    }
                }
                if let Some(spots) = feeding_spots(c, i, j) {
                    let school = schools.entry(Some([i, j])).or_default();
                    for (n, spot) in spots.into_iter().enumerate() {
                        school.extend(shoal::pair(spot, n));
                        bottom.mouth(
                            c,
                            spot,
                            spots[1 - n],
                            i as u64 ^ (j as u64).rotate_left(17) ^ n as u64,
                        );
                    }
                }
            }
        }
        let mut poses = VecDeque::new();
        if make && !schools.is_empty() {
            for species in 0..3 {
                for phase in 0..fish::PHASES {
                    let near = fish::mesh(species, phase)?;
                    let far = near.simplified(0.22);
                    poses.push_back([near.prepare(), far.prepare()]);
                }
            }
        }
        bottom.finish(load_bottom)?;
        Ok(Self {
            bottom,
            centre,
            schools,
            poses,
            rays,
            turtles,
            bounce,
            whales: valley::rounds(c, focus),
            night: night::Plan::prepare(c, focus),
        })
    }
}

#[derive(Default)]
pub(super) struct Waters {
    bottom: tide::Tide,
    loading: Option<Job<EngineResult<Survey>>>,
    centre: Option<[i64; 2]>,
    schools: Schools,
    ready: VecDeque<Pose>,
    /// The fish close by and the others, each by pose.
    poses: [Vec<(LodId, Vec<Place>)>; 2],
    visible: bool,
    time: f32,
    rays: rays::Rays,
    turtles: turtles::Turtles,
    bounce: bounce::Bounce,
    whales: whales::Whales,
    night: night::Night,
}

impl Waters {
    pub(super) fn update(
        &mut self,
        world: &mut World,
        c: &Arc<Continent>,
        beach: Option<Site>,
        focus: Vec3,
        dt: f32,
    ) -> EngineResult<()> {
        if let Some(result) = self.loading.as_ref().and_then(Job::poll) {
            self.loading = None;
            let mut plan = result.map_err(EngineError::InvalidValue)??;
            if !plan.poses.is_empty() {
                self.ready = plan.poses;
            }
            if nearby(focus) == plan.centre {
                self.bottom.install(world, plan.bottom)?;
                self.centre = Some(plan.centre);
                for (id, fish) in &mut plan.schools {
                    if let Some(old) = self.schools.remove(id) {
                        *fish = old;
                    }
                }
                self.schools = plan.schools;
                self.rays.settle(world, plan.rays)?;
                self.turtles.settle(world, plan.turtles)?;
                self.bounce.settle(world, plan.bounce)?;
                self.whales.settle(world, plan.whales)?;
                self.night.settle(world, plan.night)?;
            }
        }
        if self.loading.is_none() && self.centre != Some(nearby(focus)) {
            let land = c.clone();
            let load_bottom = self.bottom.needs_kit();
            let make = self.ready.is_empty() && self.poses[1].is_empty();
            self.loading = Some(
                Job::start("nearby shoals", move || {
                    Survey::prepare(&land, beach, focus, make, load_bottom)
                })
                .map_err(|e| EngineError::InvalidValue(e.to_string()))?,
            );
        }
        for pose in self.ready.drain(..self.ready.len().min(3)) {
            for (mesh, batches) in pose.into_iter().zip(&mut self.poses) {
                // Drawn farther than any fish is put: a fish that faded at
                // its last distance would have the card's tables sorted anew
                // in every frame.
                let id = instance(world, mesh, &[], 2. * SEEN_M)?;
                // They swim: nothing for the finder of hanging things.
                for level in world.lod_levels(id)? {
                    world.set_airborne(level, true)?;
                }
                batches.push((id, vec![]));
            }
        }
        // In every frame: moved 25 times a second they stood still in every
        // second frame, and the shoals stuttered.
        if dt <= 0. {
            return Ok(());
        }
        let step = dt.min(0.15);
        self.time += step;
        self.bottom.update(world, focus, self.time, step)?;
        self.rays.update(world, self.time)?;
        self.turtles.update(world, self.time)?;
        self.bounce.update(world)?;
        self.whales.update(world, self.time)?;
        self.night.update(world, focus, self.time)?;
        if self.poses[1].len() != 3 * fish::PHASES {
            return Ok(());
        }
        let mut visible = false;
        for school in self.schools.values_mut() {
            for f in school {
                let (index, place) = f.swim(self.time, step, focus);
                let away = focus.distance(place.position);
                if away < SEEN_M {
                    visible = true;
                    self.poses[usize::from(away > CLOSE_M)][index].1.push(place);
                }
            }
        }
        if !visible && !self.visible {
            return Ok(());
        }
        self.visible = visible;
        for (id, batch) in self.poses.iter_mut().flatten() {
            world.set_lod_places(*id, batch)?;
            batch.clear();
        }
        Ok(())
    }
}

#[cfg(test)]
pub(super) fn check_schools(c: &Arc<Continent>) -> EngineResult<()> {
    let mut world = World::new();
    let mut waters = Waters::default();
    let beach = Site::locate(c).unwrap();
    // Arrive directly underwater, return to the beach and teleport inland.
    // The same mesh library survives, but no stale instances may follow.
    for focus in [
        Vec3::new(-3300., -12., -6990.),
        beach.bed,
        Vec3::new(0., 512., 0.),
    ] {
        for _ in 0..1000 {
            waters.update(&mut world, c, Some(beach), focus, 0.05)?;
            if waters.centre == Some(nearby(focus)) && waters.ready.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(waters.centre, Some(nearby(focus)));
        assert_eq!(waters.poses[1].len(), 3 * fish::PHASES);
        assert_eq!(waters.visible, focus.y < 0.);
        assert_eq!(waters.schools.contains_key(&None), focus == beach.bed);
    }
    // A real reef off the Concord Span. Both mouths have resident pairs
    // even if there is no open-water school at this corner of the grid.
    let [near, far] = feeding_spots(c, -40, 123).unwrap();
    tide::check_coast(c, near);
    let reef = Survey::prepare(c, None, near, false, false)?;
    let feeding = reef.schools.get(&Some([-40, 123])).unwrap();
    assert!(feeding.len() >= 4);
    assert!((near.distance(far) - 16.3).abs() < 0.01);
    for focus in [
        near,
        Vec3::new(-884., 294., -2956.),
        Vec3::new(-3300., -12., -6990.),
    ] {
        let mut plan = Survey::prepare(c, None, focus, true, false)?;
        assert!(!plan.schools.is_empty(), "{focus:?}");
        assert_eq!(plan.poses.len(), 3 * fish::PHASES);
        for school in plan.schools.values_mut() {
            for f in school {
                let mut player = focus;
                for i in 0..90 {
                    let (index, place) = f.swim(i as f32 * 0.13, 0.13, player);
                    assert!(index < plan.poses.len());
                    let p = place.position;
                    let level = c.water_level(p.x, p.z).unwrap();
                    assert!(
                        p.y + 0.12 < level && p.y - 0.12 > c.height(p.x, p.z),
                        "{p:?}"
                    );
                    player = if i < 43 { p } else { Vec3::ZERO };
                }
            }
        }
    }
    Ok(())
}
