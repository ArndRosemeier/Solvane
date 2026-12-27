//! The rock of the land's walls, for what stands in them: the texture set of
//! a ground layer together with the level beds that layer shows on a cliff.
//! Blocks that wore the set alone stood on the banded walls of the Red Crags
//! as plain dark rectangles.
use engine::prelude::*;
use std::sync::Arc;

pub struct WallRock {
    pub set: Arc<TextureLayer>,
    beds: Option<RockBeds>,
}

impl WallRock {
    /// One for each layer of the ground.
    pub fn of(ground: &GroundLayers) -> Vec<Self> {
        let one = |(i, set): (usize, &Arc<TextureLayer>)| Self {
            set: set.clone(),
            beds: ground.rock_beds(i),
        };
        ground.layers().iter().enumerate().map(one).collect()
    }

    /// Lays the rock on a mesh from its sides, as the wall wears it.
    pub fn apply_triplanar(&self, mesh: &mut Mesh) -> EngineResult<()> {
        self.set.apply_triplanar(mesh)?;
        mesh.set_rock_beds(self.beds);
        Ok(())
    }

    /// Lays it by the mesh's own texture coordinates.
    pub fn apply_uv(&self, mesh: &mut Mesh) -> EngineResult<()> {
        self.set.apply_uv(mesh)?;
        mesh.set_rock_beds(self.beds);
        Ok(())
    }
}
