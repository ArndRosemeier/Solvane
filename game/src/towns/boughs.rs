//! Small-scale counterparts to the crystal pavilions and living bowers.
//! Keep the street plan and usable rooms. Each room's shallow weather deck
//! carries a separate crown, including in towns with no monumental trees.
use super::landmarks::Art;
use engine::prelude::*;
use engine::settlement::{
    building::house_shape,
    town::{RoofKind, TownBuilding, TownPlan, WallKind},
};
use solvane_areas::{
    continent::canopy::Style,
    world::{Place as MapPlace, TownRecipe},
};

mod crown;

/// Indexed exactly like Engine's Style::people, including its exceptions
/// for civic buildings. Never classify a plot a second time by bearing.
pub(super) struct Styles(Vec<Option<Style>>);

impl Styles {
    pub(super) fn new(recipe: &TownRecipe<'_>, place: &MapPlace) -> Self {
        let home = place
            .canopy
            .as_ref()
            .map(|s| s.style)
            .or_else(|| recipe.style.bough());
        Self(
            std::iter::once(home)
                .chain(recipe.quarters.iter().map(|(_, a)| a.bough()))
                .collect(),
        )
    }

    pub(super) fn shape(&self, buildings: &mut [TownBuilding]) {
        for b in buildings {
            let Some(style) = self.0[b.style.people] else {
                continue;
            };
            // The original roof still closes the room, carries the chimney
            // and drains under the arches. Keep its axis and original covering.
            b.roof = RoofKind::Hip;
            b.pitch = 0.045;
            b.style.no_jetty = true;
            b.style.spires = false;
            b.style.shutters = Some(0.);
            b.style.balcony = false;
            let v = (b.seed % 16) as u8;
            match style {
                Style::Crystal => {
                    b.wall = WallKind::Stone;
                    b.style.stone = Some([240 - v, 240 - v, 236 - v]);
                    b.style.timber = Some([177, 191, 190]);
                    b.style.paint = Some([58, 110 + v, 137]);
                    b.style.ashlar = true;
                    b.style.pointed = true;
                }
                Style::Arbor => {
                    b.wall = WallKind::Plaster;
                    b.style.wash = Some([157 + v, 116 + v, 69 + v]);
                    b.style.stone = Some([132, 112, 80]);
                    b.style.timber = Some([105, 68 + v, 38]);
                    b.style.paint = Some([61, 93 + v, 53]);
                    b.style.pointed = false;
                }
            }
        }
    }

    pub(super) fn prepare(&self, plan: &TownPlan, art: &mut Option<Art>) -> EngineResult<()> {
        if self.0.iter().all(Option::is_none) {
            return Ok(());
        }
        let [x, z] = plan.centre;
        let mut batch = Batch::default();
        for b in &plan.buildings {
            let Some(style) = self.0[b.style.people] else {
                continue;
            };
            let shell = house_shape(b);
            let base = Vec3::new((b.cx - x) as f32, b.floor_y as f32, (b.cz - z) as f32);
            let u = Vec3::new(b.angle.cos() as f32, 0., b.angle.sin() as f32);
            let v = Vec3::new(b.vx as f32, 0., b.vz as f32);
            let width = b.hu as f32;
            let depth = b.hv as f32;
            let top = base + Vec3::Y * shell.top as f32;
            let roof = Roof {
                centre: top,
                across: u * (width + if b.attached { -0.15 } else { 0.26 }),
                into: v * (depth + 0.33),
                seed: b.seed,
            };
            batch.surrounds(style, &shell, base, u, v)?;
            // Inset at party walls. Flare only at lintel height so a
            // support never cuts across a door, window or the street.
            for s in [-1., 1.] {
                for t in [-1., 1.] {
                    let foot = base + u * s * (width - 0.13) + v * t * depth;
                    let cap = top + roof.across * s + roof.into * t;
                    batch.pier(style, foot, cap)?;
                }
            }
            // Leave temple drums, lanterns and their sightlines intact.
            batch.raise(style, roof, b.sanctuary.is_some())?;
        }
        batch.publish(
            art.get_or_insert_with(Art::default),
            Place::new(x as f32, 0., z as f32),
        )
    }
}

struct Roof {
    centre: Vec3,
    across: Vec3,
    into: Vec3,
    seed: u32,
}

#[derive(Default)]
pub(crate) struct Batch {
    frame: Mesh,
    wood: Mesh,
    glass: Mesh,
    glow: Mesh,
    leaves: Vec<(Vec3, f32)>,
}

impl Batch {
    /// Pineward's existing corner branches already carry the loft. Fit
    /// the crown to their four tips in the same frame as the door.
    pub(crate) fn perch(&mut self, style: Style, at: Place, seed: u32) -> EngineResult<()> {
        let frame = at.to_matrix();
        self.raise(
            style,
            Roof {
                centre: frame.transform_point3(Vec3::Y * 2.92),
                across: frame.transform_vector3(Vec3::X * 2.95),
                into: frame.transform_vector3(Vec3::Z * 1.89),
                seed,
            },
            false,
        )
    }

    pub(crate) fn publish(mut self, art: &mut Art, at: Place) -> EngineResult<()> {
        if self.frame.face_count() > 0 {
            self.frame.set_surface_material(SurfaceMaterial {
                metallic: 0.36,
                roughness: 0.32,
                ..Default::default()
            });
            art.add(self.frame, at);
            art.glass(self.glass, at);
        }
        if self.wood.face_count() > 0 {
            engine::texgen::layer(engine::texgen::MedievalLayer::Oak)
                .apply_triplanar(&mut self.wood)?;
            art.add(self.wood, at);
        }
        if self.glow.face_count() > 0 {
            self.glow.set_surface_material(SurfaceMaterial {
                emission: 4.5,
                ..Default::default()
            });
            art.add(self.glow, at);
        }
        if !self.leaves.is_empty() {
            let tree = engine::vegetation::tree_model(TreeSpecies::Linden, 75)?;
            let frame = at.to_matrix();
            let places = self
                .leaves
                .into_iter()
                .enumerate()
                .map(|(i, (p, h))| {
                    let p = frame.transform_point3(p);
                    Place::new(p.x, p.y, p.z)
                        .with_scale(h / tree.height)
                        .with_yaw_deg(i as f32 * 137.5)
                })
                .collect();
            art.crowns(
                vec![(tree.mid.prepare(), 98.), (tree.far.prepare(), 700.)],
                places,
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
