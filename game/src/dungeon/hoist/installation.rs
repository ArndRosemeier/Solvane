use super::*;
use engine_waterfalls::{ActiveFall, PreparedFall};
use foundry::{brass, hot, metal, shine, Foundry};
use machinery::*;

type Solid = (Place, Vec3);
pub(super) struct Parts {
    hall: Vec<PreparedMesh>,
    solids: Vec<Solid>,
    lamps: Vec<(Vec3, Color, f32, f32)>,
    wheel: PreparedMesh,
    gear: PreparedMesh,
    chain: PreparedMesh,
    cage: PreparedMesh,
    ore: PreparedMesh,
    gate: PreparedMesh,
    plate: PreparedMesh,
    signal: PreparedMesh,
    fall: PreparedFall,
    bell: Sound,
    clank: Sound,
}
pub(in crate::dungeon) fn strike(hz: f32, decay: f32) -> EngineResult<Sound> {
    let samples = (0..(22050. * decay * 5.) as usize)
        .map(|i| {
            let t = i as f32 / 22050.;
            let a = t * 2. * PI * hz;
            (a.sin() + 0.48 * (2.74 * a).sin() + 0.24 * (5.18 * a).sin())
                * 0.28
                * (-t / decay).exp()
                * (t * 500.).min(1.)
        })
        .collect();
    Sound::from_mono(samples, 22050)
}
impl Parts {
    pub fn make(origin: Vec3) -> EngineResult<Self> {
        let mut hall = Foundry::build()?;
        let solids = std::mem::take(&mut hall.solids);
        let lamps = std::mem::take(&mut hall.lamps);
        let fall = Waterfall {
            ends: engine_waterfalls::Ends::POOLS,
            lip: origin + v(11., 15., -16.),
            direction: Vec2::Y,
            width: 3.6,
            drop_m: 27.1,
            speed: 1.04,
            seed: 147,
        }
        .prepare()?;
        Ok(Self {
            hall: hall.finish()?,
            solids,
            lamps,
            fall,
            wheel: metal(wheel(10.55, true)?)?,
            gear: metal(wheel(R, false)?)?,
            chain: metal(chain()?)?,
            cage: metal(basket(false)?)?,
            ore: metal(basket(true)?)?,
            gate: metal(gate()?)?,
            plate: metal(plate()?)?,
            signal: shine(signal()?),
            bell: strike(365., 0.46)?,
            clank: strike(82., 0.068)?,
        })
    }
    pub fn install(
        self,
        w: &mut World,
        o: Vec3,
        state: Phase,
        water: &WaterfallMaterial,
    ) -> EngineResult<Installation> {
        let mut site = Installation {
            ids: vec![],
            moving: vec![],
            solids: vec![],
            lights: vec![],
            fall: water.install(w, self.fall)?,
            bell: self.bell,
            clank: self.clank,
            water_angle: 0.,
        };
        for mesh in self.hall {
            site.ids.push(w.place_prepared(mesh, place(o))?);
        }
        for (mut p, h) in self.solids {
            p.position += o;
            site.solids.push(w.add_collider_box(p, h)?);
        }
        for (p, c, power, r) in self.lamps {
            site.lights
                .push(w.add_lamp(Lamp::point(o + p, c, power, r))?);
        }
        let anchor = Mesh::box_at(Vec3::ZERO, Vec3::splat(0.13), brass())?.prepare();
        for (part, cast, size) in layout() {
            let mesh = match cast {
                Cast::Anchor => &anchor,
                Cast::Wheel => &self.wheel,
                Cast::Gear => &self.gear,
                Cast::Chain => &self.chain,
                Cast::Cage => &self.cage,
                Cast::Ore => &self.ore,
                Cast::Gate => &self.gate,
                Cast::Plate => &self.plate,
                Cast::Signal => &self.signal,
            };
            let id = w.place_prepared(mesh.clone(), part.pose(o, state, 0.))?;
            if let Some(size) = size {
                w.add_body(id, Body::kinematic().shape(BodyShape::Box(size * 0.5)))?;
            }
            site.moving.push((part, id));
        }
        Ok(site)
    }
}
/// Drawn 5 mm under its collider, the landing and the deck it bridges,
/// which all share one walking level: one plane of two colours flickers.
fn plate() -> EngineResult<Mesh> {
    Mesh::box_at(-Y * 0.005, v(0.52, 0.12, 3.54), brass())
}
fn signal() -> EngineResult<Mesh> {
    Mesh::box_at(Vec3::ZERO, v(0.2, 0.19, 3.7), hot())
}
/// Which casting a moving part shows. An anchor only carries a collider.
#[derive(Clone, Copy, Debug)]
enum Cast {
    Anchor,
    Wheel,
    Gear,
    Chain,
    Cage,
    Ore,
    Gate,
    Plate,
    Signal,
}
/// Every moving part, its casting and its collider, in mounting order.
fn layout() -> Vec<(Part, Cast, Option<Vec3>)> {
    let mut out = vec![];
    for i in 0..CAGES {
        let deck = if i == FREIGHT { Cast::Ore } else { Cast::Cage };
        out.push((
            Part::Basket(i, -Y * 0.15),
            Cast::Anchor,
            Some(v(4.8, 0.3, 3.8)),
        ));
        out.push((Part::Basket(i, Vec3::ZERO), deck, None));
        let back = Part::Basket(i, v(2.31, 1.45, 0.));
        out.push((back, Cast::Anchor, Some(v(0.17, 2.9, 3.8))));
        for s in BOTH {
            let side = Part::Basket(i, v(0., 1.45, s * 1.82));
            out.push((side, Cast::Anchor, Some(v(4.72, 2.9, 0.15))));
        }
        out.push((Part::Door(i), Cast::Gate, Some(v(0.16, 1.6, 3.6))));
    }
    for y in LEVELS {
        for side in BOTH {
            let p = v(0., y, side * R);
            out.push((Part::Barrier(p), Cast::Gate, Some(v(0.16, 1.6, 3.6))));
            out.push((Part::Plate(p), Cast::Plate, Some(v(0.52, 0.12, 3.54))));
            out.push((Part::Signal(p), Cast::Signal, None));
        }
    }
    out.push((Part::Wheel, Cast::Wheel, None));
    for s in BOTH {
        out.push((Part::Sprocket(s), Cast::Gear, None));
        out.push((Part::Chain(s), Cast::Chain, None));
    }
    out
}
/// The whole machine and the drum at one phase, in the shaft's own frame,
/// as plain meshes for geometry checks.
#[cfg(test)]
pub(super) fn scene(state: Phase) -> EngineResult<Vec<(String, Mesh, Mat4)>> {
    let hall = Foundry::build()?;
    let mut out: Vec<_> = hall
        .meshes()
        .into_iter()
        .map(|(name, m)| (name.to_string(), m.clone(), Mat4::IDENTITY))
        .collect();
    for (part, cast, _) in layout() {
        let mesh = match cast {
            Cast::Anchor => continue,
            Cast::Wheel => wheel(10.55, true)?,
            Cast::Gear => wheel(R, false)?,
            Cast::Chain => chain()?,
            Cast::Cage => basket(false)?,
            Cast::Ore => basket(true)?,
            Cast::Gate => gate()?,
            Cast::Plate => plate()?,
            Cast::Signal => signal()?,
        };
        let pose = part.pose(Vec3::ZERO, state, 0.);
        out.push((format!("{part:?}"), mesh, pose.to_matrix()));
    }
    Ok(out)
}
#[derive(Clone, Copy, Debug)]
enum Part {
    Basket(usize, Vec3),
    Door(usize),
    Barrier(Vec3),
    Plate(Vec3),
    Signal(Vec3),
    Chain(f32),
    Sprocket(f32),
    Wheel,
}
impl Part {
    fn pose(&self, o: Vec3, s: Phase, angle: f32) -> Place {
        let gate = |p: Vec3, x: f32, lift: f32| place(o + p + v(x, 0.82 + 3.03 * lift, 0.));
        match *self {
            Self::Basket(i, offset) => place(o + s.at(i) + offset),
            Self::Door(i) => gate(
                s.at(i),
                -2.27,
                if i != FREIGHT && s.docked(s.at(i)) {
                    s.lift
                } else {
                    0.
                },
            ),
            Self::Barrier(p) => gate(p, -2.85, if s.admits(p) { s.lift } else { 0. }),
            Self::Plate(p) => place(
                o + p
                    + v(
                        -2.87 + if s.admits(p) { s.plate * 0.39 } else { 0. },
                        -0.06,
                        0.,
                    ),
            ),
            Self::Signal(p) => place(o + p + v(-3.1, 3.89, 0.))
                .with_scale(if s.warning && s.admits(p) { 1. } else { 0.001 }),
            Self::Chain(side) => place(
                o + v(
                    3.21,
                    LOWER_GEAR + (side * s.distance).rem_euclid(1.6),
                    R * side,
                ),
            ),
            Self::Sprocket(side) => {
                place(o + v(3.32, if side > 0. { 12. } else { LOWER_GEAR }, 0.))
                    .with_pitch_deg((-s.distance / R).to_degrees())
            }
            Self::Wheel => place(o + v(11., 2., -3.)).with_pitch_deg(angle),
        }
    }
}

pub(super) struct Installation {
    ids: Vec<EntityId>,
    moving: Vec<(Part, EntityId)>,
    solids: Vec<ColliderBox>,
    lights: Vec<LampId>,
    fall: ActiveFall,
    bell: Sound,
    clank: Sound,
    water_angle: f32,
}
impl Installation {
    pub fn move_to(
        &mut self,
        w: &mut World,
        o: Vec3,
        prev: Phase,
        s: Phase,
        dt: f32,
    ) -> EngineResult<()> {
        self.water_angle = (self.water_angle - 6. * dt).rem_euclid(360.);
        for (part, id) in &self.moving {
            w.set_place(*id, part.pose(o, s, self.water_angle))?;
        }
        if !prev.warning && s.warning {
            for y in LEVELS {
                w.play_sound_at(&self.bell, o + v(-3., y + 2., 0.));
            }
        }
        if (prev.distance / 1.6).floor() != (s.distance / 1.6).floor()
            || (s.lift == 0. && prev.lift > 0.)
        {
            for y in LEVELS {
                w.play_sound_at(&self.clank, o + v(3.2, y, 0.));
            }
        }
        Ok(())
    }
    pub fn remove(self, w: &mut World) {
        for id in self.ids {
            w.despawn(id);
        }
        for (_, id) in self.moving {
            w.despawn(id);
        }
        for id in self.lights {
            w.remove_lamp(id);
        }
        for id in self.solids {
            w.remove_collider_box(id);
        }
        self.fall.remove(w);
    }
}
