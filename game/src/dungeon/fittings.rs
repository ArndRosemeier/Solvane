//! One conversion from placed Engine colliders to sight and walk bounds.
//! Moving joinery reads the same authoritative latches on spawn and update.
use crate::host::Host;
use engine::prelude::*;
use engine::settlement::solids::SolidBox;

pub(crate) fn boxes(parts: &[(Place, Vec3)]) -> Vec<SolidBox> {
    parts
        .iter()
        .map(|(p, h)| SolidBox {
            center: p.position.to_array().map(f64::from),
            half: h.to_array().map(f64::from),
            yaw_deg: p.yaw_degrees.into(),
            pitch_deg: -f64::from(p.pitch_degrees),
        })
        .collect::<Vec<_>>()
}

// A late join or save load starts at the authoritative endpoint.
// Mutate only via Travel::step.
pub(super) struct Travel(f32);
impl Travel {
    pub(super) fn new(open: bool) -> Self {
        Self(if open { 1. } else { 0. })
    }
    pub(super) fn is_open(&self) -> bool {
        self.0 == 1.
    }
    pub(super) fn step(&mut self, open: bool, dt: f32, seconds: f32) -> Option<f32> {
        let target = if open { 1. } else { 0. };
        if self.0 == target || dt <= 0. {
            return None;
        }
        let delta = dt.min(0.1) / seconds;
        self.0 = if open {
            (self.0 + delta).min(1.)
        } else {
            (self.0 - delta).max(0.)
        };
        Some(crate::doors::ease(self.0))
    }
}
fn between([a, b]: [Place; 2], t: f32) -> Place {
    if t == 0. {
        return a;
    }
    if t == 1. {
        return b;
    }
    let mix = |x: f32, y: f32| x + (y - x) * t;
    Place {
        position: a.position.lerp(b.position, t),
        yaw_degrees: mix(a.yaw_degrees, b.yaw_degrees),
        pitch_degrees: mix(a.pitch_degrees, b.pitch_degrees),
        roll_degrees: mix(a.roll_degrees, b.roll_degrees),
        scale: mix(a.scale, b.scale),
        stretch: a.stretch.lerp(b.stretch, t),
        tint: a.tint.lerp(b.tint, t),
    }
}

#[derive(Clone, Copy, engine_shelf::Keep)]
pub(super) enum Motion {
    Slide([Place; 2]),
    Swing { closed: Place, arm: f32, angle: f32 },
}
impl Motion {
    pub(super) fn at(self, t: f32) -> Place {
        match self {
            Self::Slide(poses) => between(poses, t),
            Self::Swing { closed, arm, angle } => {
                crate::doors::hinged(closed.position, closed.yaw_degrees, arm, angle * t)
                    .with_stretch(closed.stretch)
            }
        }
    }
}

#[derive(engine_shelf::Keep)]
pub(super) struct Part {
    pub(super) id: &'static str,
    pub(super) mesh: PreparedMesh,
    pub(super) motion: Motion,
    pub(super) half: Option<Vec3>,
}
#[derive(engine_shelf::Keep)]
pub(super) struct Joinery(pub(super) Vec<Part>);
impl Joinery {
    pub(super) fn spawn(self, world: &mut World, host: &Host) -> EngineResult<Vec<Mounted>> {
        let mut live = vec![];
        for part in self.0 {
            let travel = Travel::new(host.mechanism_open(part.id));
            let entity = world.place_prepared(part.mesh, part.motion.at(travel.0))?;
            if let Some(half) = part.half {
                world.add_body(entity, Body::kinematic().shape(BodyShape::Box(half)))?;
            }
            live.push(Mounted {
                entity,
                id: part.id,
                motion: part.motion,
                travel,
                seconds: match (part.motion, part.half) {
                    (Motion::Swing { .. }, _) => 0.76,
                    (_, Some(_)) => 1.15,
                    _ => 0.49,
                },
            });
        }
        Ok(live)
    }
}
/// Mutate only via Mounted::sync. The visible mesh carries its own collider.
pub(super) struct Mounted {
    entity: EntityId,
    id: &'static str,
    motion: Motion,
    travel: Travel,
    seconds: f32,
}
impl Mounted {
    pub(super) fn clicked(parts: &[Self], entity: EntityId) -> Option<&'static str> {
        parts.iter().find(|p| p.entity == entity).map(|p| p.id)
    }
    pub(super) fn sync(&mut self, world: &mut World, host: &Host, dt: f32) -> EngineResult<()> {
        if let Some(t) = self
            .travel
            .step(host.mechanism_open(self.id), dt, self.seconds)
        {
            world.set_place(self.entity, self.motion.at(t))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_travels_but_rejoining_never_replays_it() {
        let mut travel = Travel::new(false);
        let slide = Motion::Slide([Place::default(), Place::new(0., 3.4, 0.)]);
        for _ in 0..5 {
            travel.step(true, 0.1, 1.);
        }
        let mid = slide.at(crate::doors::ease(travel.0));
        assert!((mid.position.y - 1.7).abs() < 0.001);
        assert!(travel.step(false, 0.1, 1.).unwrap() < 0.5);
        for _ in 0..8 {
            travel.step(true, 0.1, 1.);
        }
        assert!(travel.step(true, 0.1, 1.).is_none());
        assert!(Travel::new(true).step(true, 0.1, 1.).is_none());
        let closed = Place::new(31., 1.5, -19.).with_yaw_deg(45.);
        for arm in [-0.75, 0.75] {
            let motion = Motion::Swing {
                closed,
                arm,
                angle: -90. * arm.signum(),
            };
            let pin = |p: Place| {
                p.position - Quat::from_rotation_y(p.yaw_degrees.to_radians()) * Vec3::X * arm
            };
            for step in 0..=10 {
                assert!(pin(closed).distance(pin(motion.at(step as f32 / 10.))) < 0.0001);
            }
        }
        for code in [include_str!("veyn.rs"), include_str!("keep.rs")] {
            assert!(code.contains("part.sync(world, host, dt)?"));
            assert!(!code.contains("poses[open as usize]"));
        }
    }
}
