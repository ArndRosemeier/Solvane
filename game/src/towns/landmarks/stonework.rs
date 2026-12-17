//! Dressed stone in local metres. The façade faces -Z. A recipe chooses
//! spans, loads, colours and placement. These pieces know no map or town.
use super::{beam, Art};
use crate::land::quad;
use engine::prelude::*;
use engine::texgen::{layer, MedievalLayer};
use std::f32::consts::TAU;

mod heraldry;
mod profile;
mod vault;
pub(super) use profile::{block, section, taper};

const SIDES: [f32; 2] = [-1., 1.];
use Vec3 as V;
fn v(x: f32, y: f32, z: f32) -> V {
    V::new(x, y, z)
}

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub ash: Color,
    pub stone: Color,
    pub shadow: Color,
    pub bronze: Color,
    pub cloth: Color,
    pub light: Color,
}

/// Keep carving and trim in material batches. Fine ornament gets the
/// town's short draw distance and never participates in shadow casting.
pub(super) struct Workshop {
    pub dye: Palette,
    pub cut: Mesh,
    pub metal: Mesh,
    pub light: Mesh,
    cloth: Mesh,
    pub fine: Mesh,
}

impl Workshop {
    pub fn new(dye: Palette) -> Self {
        Self {
            dye,
            cut: Mesh::new(),
            metal: Mesh::new(),
            cloth: Mesh::new(),
            light: Mesh::new(),
            fine: Mesh::new(),
        }
    }

    /// Static Actors carvings share the masonry finish, bounds and draw path.
    /// The bake puts the soles at y=0 and the face towards the local -Z axis.
    pub fn statue(&mut self, file: &str, feet: Vec3) -> EngineResult<()> {
        let root = crate::game_root().join("assets/props/statues");
        let sculpture = crate::material_assets::mesh(root.join(file), &root)?;
        self.cut.append_translated(&sculpture, feet)
    }

    pub fn install(mut self, art: &mut Art, at: Place) -> EngineResult<()> {
        if self.cut.point_count() > 0 {
            let marble = crate::material_assets::layer(
                crate::land::textures_dir().join("marble_face"),
                10.6,
            )?;
            marble.apply_triplanar(&mut self.cut)?;
            self.cut
                .set_surface_material(SurfaceMaterial::STONE.with_seed(628.));
            self.cut.set_growth(Growth {
                moss: 0.045,
                lichen: 0.13,
                stains: 0.36,
            })?;
            art.add(self.cut, at);
        }
        if self.cloth.point_count() > 0 {
            layer(MedievalLayer::Hide).apply_triplanar(&mut self.cloth)?;
            art.add(self.cloth, at);
        }
        self.light.set_surface_material(SurfaceMaterial {
            emission: 0.79,
            ..SurfaceMaterial::DEFAULT
        });
        if self.light.point_count() > 0 {
            art.add(self.light, at);
        }
        for (mut mesh, detail) in [(self.metal, false), (self.fine, true)] {
            if mesh.point_count() > 0 {
                mesh.set_surface_material(SurfaceMaterial {
                    metallic: 0.57,
                    roughness: 0.51,
                    ..SurfaceMaterial::DEFAULT.with_variation(48., 3.)
                });
                art.fixed(mesh, at, detail);
            }
        }
        Ok(())
    }
}
