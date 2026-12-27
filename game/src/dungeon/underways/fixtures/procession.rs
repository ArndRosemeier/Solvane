//! Half-size copies of the drowned warders. The originals' plinth marks
//! give the procession order. Here the plinths hold three sprung catches.
use super::{place, Host, Y, Z};
use crate::dungeon::{glow, underways::deep::warder, weather};
use engine::prelude::*;

pub const ONE: &str = "underways/one_finger";
pub const TWO: &str = "underways/two_fingers";
pub const THREE: &str = "underways/three_fingers";

#[derive(Clone, Copy)]
pub struct Warder {
    pub id: &'static str,
    pub fingers: usize,
    pub hint: &'static str,
    foot: Vec3,
    facing: f32,
}

impl Warder {
    pub fn button(self) -> Vec3 {
        self.foot + Z * (self.facing * 0.53) + Y * 0.55
    }
}

// Order by finger count, not the order of the drowned procession.
pub const STATUES: [Warder; 3] = [
    Warder {
        id: ONE,
        fingers: 1,
        hint: "Press one finger · Read the Buried City plinths",
        foot: Vec3::new(-1588., -74., 3518.),
        facing: 1.,
    },
    Warder {
        id: TWO,
        fingers: 2,
        hint: "Press two fingers · Read the Buried City plinths",
        foot: Vec3::new(-1584., -74., 3522.),
        facing: -1.,
    },
    Warder {
        id: THREE,
        fingers: 3,
        hint: "Press three fingers · Read the Buried City plinths",
        foot: Vec3::new(-1581., -74., 3518.),
        facing: 1.,
    },
];

#[derive(engine_shelf::Keep)]
pub(super) struct Parts {
    statues: Vec<(PreparedMesh, Place)>,
    catch: PreparedMesh,
}

pub(super) struct Scene {
    catches: Vec<(EntityId, bool)>,
}

impl Parts {
    pub(super) fn prepare(solids: &mut Vec<(Place, Vec3)>) -> EngineResult<Self> {
        let mut statues = Vec::new();
        for w in STATUES {
            let (mut stone, mut metal, mut light) = (Mesh::new(), Mesh::new(), Mesh::new());
            warder(
                Vec3::ZERO,
                w.facing,
                w.fingers,
                0,
                &mut stone,
                &mut metal,
                &mut light,
            )?;
            let ring = Mesh::cylinder(
                Z * w.facing + Y * 1.1,
                Z,
                0.38,
                0.1,
                16,
                super::sluice::brass(),
            )?;
            metal.append_translated(&ring, Vec3::ZERO)?;
            weather::ruin().apply_scaled(&mut stone, 2.75)?;
            weather::metal().apply_scaled(&mut metal, 1.94)?;
            light.set_surface_material(glow(1.26));
            for mesh in [stone, metal, light] {
                statues.push((mesh.prepare(), place(w.foot).with_scale(0.5)));
            }
            solids.push((place(w.foot + Y * 0.46), Vec3::new(0.56, 0.46, 0.56)));
            solids.push((place(w.foot + Y * 1.65), Vec3::new(0.35, 0.77, 0.35)));
        }
        let mut catch = Mesh::cylinder(Vec3::ZERO, Z, 0.138, 0.057, 12, rgb(55, 247, 185))?;
        catch.set_surface_material(glow(1.33));
        Ok(Self {
            statues,
            catch: catch.prepare(),
        })
    }

    pub(super) fn spawn(self, world: &mut World, ids: &mut Vec<EntityId>) -> EngineResult<Scene> {
        for (mesh, at) in self.statues {
            ids.push(world.place_prepared(mesh, at)?);
        }
        let mut catches = Vec::new();
        for w in STATUES {
            let id = world.place_prepared(self.catch.clone(), place(w.button()))?;
            world.set_unseen(id, true)?;
            world.set_casts_shadow(id, false)?;
            ids.push(id);
            catches.push((id, false));
        }
        Ok(Scene { catches })
    }
}

impl Scene {
    pub(super) fn sync(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        for (w, (id, lit)) in STATUES.iter().zip(&mut self.catches) {
            if !*lit && host.mechanism_open(w.id) {
                world.set_unseen(*id, false)?;
                *lit = true;
            }
        }
        Ok(())
    }
}
