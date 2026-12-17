//! Joint the solid rock between the large shelves in the terrain.
//! Leave the waterline and waterfall paths at their surveyed elevations.
use engine::landform::CliffFace;
use solvane_areas::{
    continent::canopy::{Grove, MOUTH, SOURCE},
    noise::smoothstep,
};

pub(super) fn bank(g: &Grove, x: f32, z: f32) -> bool {
    (MOUTH..SOURCE).contains(&(z - g.origin[2])) && (x - g.center(z)).abs() <= 46.
}

pub(super) fn face(g: &Grove, z: f32, ground: f32) -> Option<CliffFace> {
    let amount = smoothstep(1., 6., ground - g.level(z));
    (amount > 0.).then(|| {
        CliffFace::new(amount)
            .beds(5.3)
            .joints(8.)
            .depth(3.4)
            .wander(2.4)
            .rough(0.7)
            .seed(0xc18f)
    })
}
