//! One conversion from placed Engine colliders to sight and walk bounds.
//! Moving joinery reads the same authoritative latches on spawn and update.
use crate::host::Host;
use engine::prelude::*;
use engine::settlement::solids::SolidBox;

pub(super) fn boxes(parts: &[(Place, Vec3)]) -> Vec<SolidBox> {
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

// Each movable piece has just two absolute poses. Re-entry and a replicated
// change use the same poses. Mutate only via Mounted::sync.
pub(super) struct Part {
    pub(super) id: &'static str,
    pub(super) mesh: PreparedMesh,
    pub(super) poses: [Place; 2],
    pub(super) half: Option<Vec3>,
}
pub(super) struct Joinery(pub(super) Vec<Part>);
impl Joinery {
    pub(super) fn spawn(self, world: &mut World, host: &Host) -> EngineResult<Vec<Mounted>> {
        let mut live = vec![];
        for part in self.0 {
            let open = host.mechanism_open(part.id);
            let entity = world.place_prepared(part.mesh, part.poses[open as usize])?;
            if let Some(half) = part.half {
                world.add_body(entity, Body::kinematic().shape(BodyShape::Box(half)))?;
            }
            live.push(Mounted {
                entity,
                id: part.id,
                poses: part.poses,
                open,
            });
        }
        Ok(live)
    }
}
pub(super) struct Mounted {
    entity: EntityId,
    id: &'static str,
    poses: [Place; 2],
    open: bool,
}
impl Mounted {
    pub(super) fn sync(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        let open = host.mechanism_open(self.id);
        if self.open != open {
            world.set_place(self.entity, self.poses[open as usize])?;
            self.open = open;
        }
        Ok(())
    }
}
