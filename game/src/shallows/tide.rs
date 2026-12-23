//! Seabed neighbours are local scenery. Only close animals own an animator.
//! The shoal worker surveys their paths and loads the shared skins.
mod sand;
mod survey;

use super::*;
use std::collections::BTreeMap;
pub(super) use survey::Plan;

const STAR: usize = 0;
const SCALLOP: usize = 1;
const WHELK: usize = 2;
const JAR: usize = 3;
const SLATE: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Home {
    Beach(usize),
    Wreck,
    Wild([i64; 2]),
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Crab,
    Octopus,
}

struct Kit {
    props: Vec<PreparedMesh>,
    crab: Arc<AnimatedModel>,
    octopus: Arc<AnimatedModel>,
    startled: Arc<AnimatedModel>,
}

impl Kit {
    fn load() -> EngineResult<Self> {
        let dir = crate::game_root();
        let licensed = crate::bodies::assets(&dir);
        let creatures = dir.join("assets/creatures");
        let mut crab =
            crate::character::load_model(licensed.join("wildmesh3d/crab.glb"), &licensed)?;
        crate::bodies::darken(&mut crab, [147, 244, 251]);
        let octopus =
            crate::character::load_model(creatures.join("creature_reef_octopus.glb"), &creatures)?;
        let mut startled = octopus.clone();
        crate::bodies::darken(&mut startled, [134, 103, 185]);
        let props = [
            sand::star()?,
            sand::scallop()?,
            sand::whelk()?,
            sand::jar()?,
            sand::slate()?,
        ]
        .into_iter()
        .map(|mesh| mesh.prepare())
        .collect();
        Ok(Self {
            props,
            crab: Arc::new(crab),
            octopus: Arc::new(octopus),
            startled: Arc::new(startled),
        })
    }
}

struct Den {
    path: [Vec3; 9],
    yaw: f32,
    kind: Kind,
}

impl Den {
    fn at(&self, distance: f32) -> Vec3 {
        let t = (distance * 4. + 1.).clamp(0., 8.);
        let i = (t as usize).min(7);
        self.path[i].lerp(self.path[i + 1], t - i as f32)
    }
}

struct Visitor {
    body: EntityId,
    clip: &'static str,
    distance: f32,
    hiding: f32,
}

impl Visitor {
    fn new(world: &mut World, kit: &Kit, den: &Den) -> EngineResult<Self> {
        let model = match den.kind {
            Kind::Crab => &kit.crab,
            Kind::Octopus => &kit.octopus,
        };
        let body = world.spawn_animated_shared(model.clone(), Place::default())?;
        world.set_animation_blend(body, 0.12)?;
        Ok(Self {
            body,
            clip: "",
            distance: 0.87,
            hiding: 0.,
        })
    }

    fn step(
        &mut self,
        world: &mut World,
        kit: &Kit,
        den: &Den,
        focus: Vec3,
        time: f32,
        dt: f32,
    ) -> EngineResult<()> {
        let octopus = den.kind == Kind::Octopus;
        let here = den.at(self.distance);
        let close = focus.distance(here) < if octopus { 1.85 } else { 1.45 };
        if self.hiding <= 0. && close {
            self.hiding = 3.5;
            if octopus {
                world.set_animated_model(self.body, kit.startled.clone())?;
                world.particles_mut().burst(
                    ParticleEmitter::smoke(here, 0.32)
                        .with_burst_count(16)
                        .with_lifetime(1.45)
                        .with_velocity(Vec3::Y * 0.13)
                        .with_acceleration(Vec3::ZERO)
                        .with_color(rgba(21, 12, 43, 196))
                        .with_secondary_color(rgba(48, 22, 75, 92))
                        .with_turbulence(0.13)
                        .with_size(0.29),
                )?;
            }
        }
        let hidden = self.hiding > 0.;
        if hidden {
            self.hiding = (self.hiding - dt).max(0.);
            // Wait until the swimmer has backed away before leaving cover.
            if focus.distance(den.at(0.87)) < 2.6 || close {
                self.hiding = self.hiding.max(0.85);
            }
            if self.hiding == 0. && octopus {
                world.set_animated_model(self.body, kit.octopus.clone())?;
            }
        }
        let speed = if octopus { 0.24 } else { 0.56 };
        let cycle = (time * speed * 1.41 + den.path[1].x + den.yaw).sin();
        let target = if self.hiding > 1.55 {
            -0.21
        } else if hidden {
            0.015
        } else {
            0.99 + 0.58 * cycle
        };
        let limit = dt * if target < 0. && hidden { 2.35 } else { speed };
        let delta = (target - self.distance).clamp(-limit, limit);
        self.distance += delta;
        let jet = octopus && hidden && delta < 0. && self.distance > 0.09;
        let clip = if jet {
            "Jet"
        } else if delta.abs() < 0.03 * dt || hidden && octopus {
            "Idle"
        } else if octopus {
            "Walk"
        } else {
            "Strafe"
        };
        if clip != self.clip {
            world.play_animation(self.body, clip)?;
            self.clip = clip;
        }
        let mut p = den.at(self.distance);
        let (scale, yaw) = if octopus {
            // Compress to pass the lip, then rise just far enough to peek out.
            let room = solvane_base::ease::smoothstep(0., 0.43, self.distance);
            p.y += 0.055 * (1. - room);
            if jet {
                p.y += 0.19 * room;
            }
            (0.54 + 0.34 * room, den.yaw)
        } else {
            (0.24, den.yaw + 90.)
        };
        world.set_place(
            self.body,
            Place::new(p.x, p.y, p.z)
                .with_scale(scale)
                .with_yaw_deg(yaw),
        )
    }
}

#[derive(Default)]
pub(super) struct Tide {
    kit: Option<Kit>,
    models: Vec<LodId>,
    dens: BTreeMap<Home, Den>,
    active: BTreeMap<Home, Visitor>,
    stars: Vec<Place>,
    crawl: f32,
}

impl Tide {
    pub(super) fn needs_kit(&self) -> bool {
        self.kit.is_none()
    }

    pub(super) fn install(&mut self, world: &mut World, mut plan: Plan) -> EngineResult<()> {
        if let Some(mut kit) = plan.kit.take() {
            for mesh in kit.props.drain(..) {
                self.models.push(instance(world, mesh, &[], 28.)?);
            }
            self.kit = Some(kit);
        }
        for (&model, batch) in self.models.iter().zip(&plan.props) {
            world.set_lod_places(model, batch)?;
        }
        self.stars = std::mem::take(&mut plan.props[STAR]);
        self.dens = plan.dens;
        self.retire(world, None);
        Ok(())
    }

    fn retire(&mut self, world: &mut World, focus: Option<Vec3>) {
        self.active.retain(|key, animal| {
            let keep = self
                .dens
                .get(key)
                .is_some_and(|d| focus.is_none_or(|p| p.distance(d.path[1]) < 24.));
            if !keep {
                world.despawn(animal.body);
            }
            keep
        });
    }

    pub(super) fn update(
        &mut self,
        world: &mut World,
        focus: Vec3,
        time: f32,
        dt: f32,
    ) -> EngineResult<()> {
        self.retire(world, Some(focus));
        let Some(kit) = &self.kit else { return Ok(()) };
        self.crawl += dt;
        if !self.stars.is_empty() && self.crawl > 0.5 {
            self.crawl = 0.;
            // A few centimetres per minute. Always move about the root.
            let places: Vec<_> = self
                .stars
                .iter()
                .map(|p| {
                    let mut at = *p;
                    at.position.x += 0.032 * (time * 0.083 + p.position.z).sin();
                    at
                })
                .collect();
            world.set_lod_places(self.models[STAR], &places)?;
        }
        for (key, den) in &self.dens {
            if den.path[1].distance(focus) < 20. {
                if let std::collections::btree_map::Entry::Vacant(slot) = self.active.entry(*key) {
                    slot.insert(Visitor::new(world, kit, den)?);
                }
            }
            if let Some(visitor) = self.active.get_mut(key) {
                visitor.step(world, kit, den, focus, time, dt)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sand_models_keep_a_buried_foot_and_a_small_silhouette() -> EngineResult<()> {
        for (mesh, size) in [
            (sand::star()?, 0.25),
            (sand::scallop()?, 0.2),
            (sand::whelk()?, 0.21),
            (sand::slate()?, 0.65),
            (sand::jar()?, 0.80),
        ] {
            let (lo, hi) = mesh.bounds().unwrap();
            assert!(lo.y < 0. && hi.y > 0.04);
            assert!(lo.abs().max(hi.abs()).max_element() < size, "{lo:?} {hi:?}");
            assert!(mesh.build().triangle_count() < 1000);
        }
        Ok(())
    }
}

#[cfg(test)]
pub(super) fn check_beach(world: &mut World, c: &Continent, beach: Site) -> EngineResult<()> {
    let mut plan = Plan::default();
    plan.beach(c, beach);
    assert_eq!(plan.dens.len(), 6);
    assert_eq!(plan.props[SLATE].len(), 3);
    assert_eq!(plan.props[JAR].len(), 3);
    for batch in &plan.props {
        assert!(!batch.is_empty());
        for p in batch {
            assert!(p.position.y < beach.sea - 1.);
            assert!(solvane_base::flat::dist(p.position, beach.bed) > 2.);
        }
    }
    let mut tide = Tide::default();
    plan.finish(true)?;
    tide.install(world, plan)?;
    let near = tide.dens[&Home::Beach(0)].at(0.87);
    tide.update(world, near, 0., 0.05)?;
    let body = tide.active[&Home::Beach(0)].body;
    assert_eq!(tide.active[&Home::Beach(0)].clip, "Jet");
    let mut same = Plan::default();
    same.beach(c, beach);
    tide.install(world, same)?;
    assert_eq!(tide.active[&Home::Beach(0)].body, body);
    let far = near + Vec3::Y * 5.;
    for i in 1..=240 {
        let focus = if i < 100 { near } else { far };
        tide.update(world, focus, i as f32 * 0.05, 0.05)?;
        let visitor = &tide.active[&Home::Beach(0)];
        if i == 22 {
            assert!(visitor.distance < 0.);
        }
        if i == 90 {
            assert!(visitor.distance.abs() < 0.03 && visitor.hiding > 0.);
        }
    }
    assert!(tide.active[&Home::Beach(0)].distance > 0.35);
    let crab = tide.dens[&Home::Beach(1)].at(1.);
    for i in 0..20 {
        tide.update(world, crab, 12. + i as f32 * 0.05, 0.05)?;
    }
    assert!(tide.active[&Home::Beach(1)].distance < 0.);
    tide.update(world, near + Vec3::Y * 100., 14., 0.05)?;
    assert!(tide.active.is_empty());
    assert!(world.animated_entity(body).is_err());
    Ok(())
}

#[cfg(test)]
pub(super) fn check_coast(c: &Continent, near: Vec3) {
    use crate::land::seabed::{nearby, nursery};
    let [a, b] = nearby(near);
    let mut plan = Plan::default();
    for i in a - 6..=a + 6 {
        for j in b - 6..=b + 6 {
            if let Some((seed, w)) = nursery(c, i, j) {
                plan.corner(c, [i, j], seed, w);
            }
        }
    }
    let counts = plan.props.each_ref().map(Vec::len);
    println!("Offshore starfish, scallops, whelks, jars, slabs: {counts:?}");
    assert!(counts.iter().all(|n| *n > 0));
    for d in plan.dens.values() {
        for p in d.path {
            assert_eq!(p.y, c.height(p.x, p.z));
            assert!(p.y + 1.1 <= c.water_level(p.x, p.z).unwrap());
        }
    }
    for p in &plan.props[STAR] {
        assert!(p.position.y < c.map.frame.sea_level_m - 0.6);
    }
}
