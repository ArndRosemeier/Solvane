//! Bedrock common to the buried holds. The outer slopes and the opening
//! belong to each city, the rock strata above their halls are continuous.
use super::*;
use crate::land::fracture::split;
use solvane_areas::noise::{hash3, Rng};

impl Works<'_> {
    pub(super) fn seal_vault(&mut self, mut rock: Mesh) -> EngineResult<()> {
        // The core seals the room against daylight between the split strata.
        self.rock
            .add_box([0., 47., HEART], [142., 10., 151.], rgb(57, 67, 82))?;
        // Pendant ribs break the long straight roof line seen from below.
        for i in 0..15 {
            let mut rng = Rng::new(hash3(0xad15, i, 0));
            for col in -4..=4 {
                let x = col as f32 * 15. + rng.range([-3., 3.]);
                let y = rng.range([36., 41.]) - x.abs() * 0.075;
                let p = v(x, y, 109. + i as f32 * 9.5);
                split(&mut rng, p, v(12., 55. - y, 9.5), v(-2., 0., 2.)).draw(&mut rock)?;
            }
        }
        let granite =
            crate::material_assets::layer(crate::land::textures_dir().join("granite"), 18.)?;
        granite.apply_uv(&mut rock)?;
        rock.set_surface_material(SurfaceMaterial::STONE.with_seed(159.));
        rock.set_growth(Growth {
            moss: 0.19,
            lichen: 0.42,
            stains: 0.76,
        })?;
        self.art.add(rock, self.at);
        Ok(())
    }
}
