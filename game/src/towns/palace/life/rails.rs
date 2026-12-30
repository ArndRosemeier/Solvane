//! Small warm lights on the gold rails. A few wander along every railing of
//! the house, by the world's clock, so a party sees the same ones. Who follows
//! an errand to somewhere in the house has more of them for a guide.
use super::*;
use engine::{fx_lines::FxLineId, lamps::LampId};
use guide::{Guide, Light, LIGHTS};
use net::{Net, Track};
use solvane_base::ease::smoothstep;
use std::f32::consts::TAU;

mod guide;
mod net;

/// How many places a light's tail is drawn through, its head the first.
const TAIL: usize = 7;
/// A little group on every so many metres of rail.
const GROUP_EVERY_M: f32 = 24.;
const GROUP: usize = 3;
/// Wandering lights that can be seen at once.
const WANDER: usize = 60;
const WANDER_MPS: f64 = 1.25;
/// They come up within this of the eye.
const NEAR_M: f32 = 75.;
/// How far the soft light round one of them reaches, in sizes of its bead.
const HALO: f32 = 5.5;
/// Only the nearest light what is round them, one lamp to a group and with a
/// small reach, so that a pixel seldom has more than one of them to reckon.
const LAMPS: usize = 12;
const LAMPS_M: f32 = 26.;
const LAMP_REACH_M: f32 = 2.2;

fn warm() -> Color {
    rgb(255, 190, 92)
}

fn halo_look() -> CustomMaterial {
    CustomMaterial::new("Palace rail light", include_str!("rails/halo.wgsl")).see_through()
}

pub(super) struct Rails {
    origin: Vec3,
    net: Net,
    loops: Vec<Track>,
    guide: Guide,
    bead: Option<Mesh>,
    /// The beads, and the halo round each.
    beads: Option<[EntityId; 2]>,
    tails: Vec<FxLineId>,
    lamps: Vec<LampId>,
    /// What wants a lamp: how far off, where, how bright.
    lit: Vec<(f32, Vec3, f32)>,
    wander: Vec<Light>,
    /// Groups in sight: how far off, on which rail, where on it, its salt.
    groups: Vec<(f32, usize, f32, f32)>,
    places: [Vec<Place>; 2],
    dark: bool,
}

impl Rails {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let net = Net::lay(house.source);
        let mut bead = Mesh::ball(Vec3::ZERO, 1., warm())?;
        bead.set_surface_material(SurfaceMaterial { emission: 2.2, ..Default::default() });
        Ok(Self {
            origin: house.origin,
            loops: net.loops(),
            net,
            guide: Guide::default(),
            bead: Some(bead),
            beads: None,
            tails: vec![],
            lamps: vec![],
            lit: vec![],
            wander: vec![],
            groups: vec![],
            places: Default::default(),
            dark: true,
        })
    }

    /// The groups on their way round, brighter the nearer they are.
    fn stroll(&mut self, eye: Vec3, seconds: f64, guiding: f32) {
        self.wander.clear();
        self.groups.clear();
        for (k, line) in self.loops.iter().enumerate() {
            let long = line.len();
            let groups = (long / GROUP_EVERY_M).ceil();
            for g in 0..groups as usize {
                let salt = (k * 31 + g * 17) as f32;
                // They dawdle and make up for it, each group at its own time.
                let dawdle = 2.4 * ((seconds * 0.21) as f32 % TAU + salt).sin();
                let at = (seconds * WANDER_MPS).rem_euclid(f64::from(long)) as f32 + long * g as f32 / groups + dawdle;
                let far = line.at(at.rem_euclid(long)).distance(eye);
                if far < NEAR_M {
                    self.groups.push((far, k, at, salt));
                }
            }
        }
        // The nearest: there are more of them than lights.
        self.groups.sort_by(|a, b| a.0.total_cmp(&b.0));
        // They fade towards the first that is left out, so none ever pops up.
        let limit = self.groups.get(WANDER / GROUP).map_or(NEAR_M, |g| g.0);
        for &(far, k, at, salt) in self.groups.iter().take(WANDER / GROUP) {
            let line = &self.loops[k];
            // Beside a guide they would only confuse.
            let glow = (1. - smoothstep(limit * 0.7, limit, far)) * (1. - guiding * (1. - smoothstep(25., 45., far)));
            for n in 0..GROUP {
                let at = at - n as f32 * (0.55 + 0.2 * (salt + n as f32).sin());
                let tail = std::array::from_fn(|j| {
                    let s = (at - j as f32 * 0.11).rem_euclid(line.len());
                    line.at(s) + Y * (0.05 * (s * 1.7 + salt).sin() - 0.04)
                });
                self.wander.push(Light { tail, glow: glow * (1. - 0.2 * n as f32) });
            }
        }
    }

    fn draw(&mut self, world: &mut World, eye: Vec3) -> EngineResult<()> {
        let nobody = Light::default();
        let all = self.guide.lights.iter().chain(&self.wander).chain(std::iter::repeat(&nobody));
        self.places.iter_mut().for_each(Vec::clear);
        for (n, (light, tail)) in all.zip(&self.tails).enumerate() {
            let guiding = n < LIGHTS;
            // From afar a little larger than they are, or they were lost.
            let far = (light.tail[0].distance(eye) / 9.).clamp(1., 4.);
            // Never quite nothing: the number of beads stays the same.
            let r = if guiding { 0.05 } else { 0.034 } * far * light.glow.max(0.001);
            let p = self.origin + light.tail[0];
            let at = Place::new(p.x, p.y, p.z);
            self.places[0].push(at.with_scale(r));
            self.places[1].push(at.with_scale(r * HALO / far.sqrt()));
            let line = world.fx_lines_mut().get_mut(*tail).ok_or(EngineError::UnknownEntity)?;
            line.opacity = light.glow;
            line.width = r * 1.3;
            line.glow = 0.9;
            for (p, at) in line.points.iter_mut().zip(light.tail) {
                *p = self.origin + at;
            }
        }
        let [beads, halos] = self.beads.expect("entered");
        world.set_instances(beads, &self.places[0])?;
        world.set_instances(halos, &self.places[1])?;
        self.shine(world, eye)
    }

    /// The rail, the glass and the floor beside the nearest of them.
    fn shine(&mut self, world: &mut World, eye: Vec3) -> EngineResult<()> {
        let groups = (self.guide.groups().map(|l| (l, 0.9))).chain(self.wander.chunks(GROUP).map(|g| (&g[GROUP / 2], 0.55)));
        self.lit.clear();
        self.lit.extend(groups.filter(|(l, _)| l.glow > 0.02).map(|(l, bright)| (l.tail[0].distance(eye), l.tail[0], bright * l.glow)));
        self.lit.sort_by(|a, b| a.0.total_cmp(&b.0));
        // They fade towards the first that gets none, as the lights do.
        let limit = self.lit.get(LAMPS).map_or(LAMPS_M, |l| l.0.min(LAMPS_M));
        self.lit.truncate(LAMPS);
        self.lit.retain(|l| l.0 < limit);
        for (k, &(far, p, bright)) in self.lit.iter().enumerate() {
            let bright = bright * (1. - smoothstep(limit * 0.6, limit, far));
            let lamp = Lamp::point(self.origin + p + Y * 0.12, warm(), bright, LAMP_REACH_M);
            match self.lamps.get(k) {
                Some(id) => world.set_lamp(*id, lamp)?,
                None => self.lamps.push(world.add_lamp(lamp)?),
            }
        }
        for id in self.lamps.drain(self.lit.len()..) {
            world.remove_lamp(id);
        }
        Ok(())
    }

    /// Nobody is near: nothing is drawn, nothing is reckoned.
    fn sleep(&mut self, world: &mut World) -> EngineResult<()> {
        if !self.dark {
            self.dark = true;
            self.wander.clear();
            self.guide = Guide::default();
            self.draw(world, Vec3::ZERO)?;
            for id in self.beads.expect("entered") {
                world.set_instances(id, &[])?;
            }
        }
        Ok(())
    }
}

impl Part for Rails {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        if let Some(bead) = self.bead.take() {
            let mut halo = bead.clone();
            halo.set_surface_material(SurfaceMaterial::default());
            let ids = [bead, halo].map(|m| world.spawn_instanced(m));
            for id in ids {
                world.set_casts_shadow(id, false)?;
                world.set_exterior(id, true)?;
                world.set_passable(id, true)?;
            }
            let look = world.add_material(halo_look())?;
            world.set_custom_material(ids[1], look)?;
            self.beads = Some(ids);
        }
        for _ in 0..24 {
            if self.tails.len() == LIGHTS + WANDER {
                return Ok(true);
            }
            let lines = world.fx_lines_mut();
            self.tails.push(lines.spawn(FxLine::open(vec![self.origin; TAIL], warm()).opacity(0.))?);
        }
        Ok(false)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let eye = see.eye - self.origin;
        if !(eye.x.abs() < 230. && eye.z.abs() < 230. && (-60. ..200.).contains(&eye.y)) {
            return self.sleep(world);
        }
        self.dark = false;
        let here = |p: Vec3| p - self.origin;
        self.guide.step(&self.net, see.who.feet.map(here), see.who.lead.map(here), see.dt);
        self.stroll(eye, see.now.seconds, self.guide.glow);
        self.draw(world, eye)
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        None // It leaves by itself.
    }

    fn leave(&mut self, world: &mut World) {
        for id in self.beads.take().into_iter().flatten() {
            world.despawn(id);
        }
        for id in self.tails.drain(..) {
            world.fx_lines_mut().remove(id);
        }
        for id in self.lamps.drain(..) {
            world.remove_lamp(id);
        }
    }
}

#[cfg(test)]
mod tests;
