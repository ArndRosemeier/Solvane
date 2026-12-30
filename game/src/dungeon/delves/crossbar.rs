//! The bar across a door: a squared beam in two iron hooks on the reveal, close behind the leaf.
//! Lifted off, or broken out of its hooks, it leans on the wall beside the doorway.
use super::{Motion, IRON};
use crate::dungeon::landmarks::forms::{beam, dimmed, hoop};
use crate::dungeon::landmarks::wooden;
use crate::dungeon::weather;
use engine::prelude::*;
use solvane_areas::dungeon::{DoorBar, DoorSide};

const HIGH_M: f32 = 1.12;
const THICK_M: f32 = 0.17;
/// Between the middle of the leaf and the middle of the beam.
const OFF_LEAF_M: f32 = 0.24;
/// How far each end reaches into the jamb.
const SOCKET_M: f32 = 0.14;
/// Where its foot stands on the wall's face when it is off: beside the opening, and out from the
/// leaf (the jambs are 1.2 m deep).
const ASIDE_M: f32 = 0.5;
const FOOT_M: f32 = 1.02;
const LEANS_DEG: f32 = 7.;

/// In the door's own frame, as a door's pieces are.
#[derive(engine_shelf::Keep)]
pub(super) struct Crossbar {
    pub beam: PreparedMesh,
    pub hooks: PreparedMesh,
    /// From across the door to beside it.
    pub off: Motion,
}

impl Crossbar {
    pub const SECONDS: f32 = 0.7;

    pub fn make(bar: &DoorBar, open_w: f32) -> EngineResult<Self> {
        let side = out(bar.side);
        let half = half_m(open_w);
        let (iron, oak) = (rgb(IRON[0], IRON[1], IRON[2]), rgb(128, 92, 58));

        let mut wood = Mesh::new();
        beam(&mut wood, Vec3::X * -half, Vec3::X * half, THICK_M, oak)?;
        wooden(&mut wood)?;
        let mut bands = Mesh::new();
        for x in [-0.62, 0.62] {
            bands.add_box([x * half, 0., 0.], [0.07, THICK_M + 0.03, THICK_M + 0.03], dimmed(iron, 0.9))?;
        }
        hoop(&mut bands, Vec3::new(0., 0., side * (THICK_M * 0.5 + 0.02)), Vec3::X, Vec3::Y, 0.07, 0.022, dimmed(iron, 1.1))?;
        weather::metal().apply_scaled(&mut bands, 1.6)?;
        wood.append_translated(&bands, Vec3::ZERO)?;

        let mut hooks = Mesh::new();
        for end in [-1., 1.] {
            let x = end * (open_w * 0.5 - 0.04);
            let under = HIGH_M - THICK_M * 0.5 - 0.03;
            hooks.add_box([x, under, side * OFF_LEAF_M], [0.09, 0.06, THICK_M + 0.12], iron)?;
            hooks.add_box([x, under + 0.1, side * (OFF_LEAF_M + THICK_M * 0.5 + 0.045)], [0.09, 0.2, 0.05], iron)?;
        }
        weather::metal().apply_scaled(&mut hooks, 1.6)?;
        Ok(Self { beam: wood.prepare(), hooks: hooks.prepare(), off: lifted(bar.side, open_w) })
    }
}

fn out(side: DoorSide) -> f32 {
    if side == DoorSide::Front { 1. } else { -1. }
}

fn half_m(open_w: f32) -> f32 {
    open_w * 0.5 + SOCKET_M
}

/// The way of the beam from across the door to the wall beside it.
fn lifted(side: DoorSide, open_w: f32) -> Motion {
    let (side, half) = (out(side), half_m(open_w));
    let across = Place::new(0., HIGH_M, side * OFF_LEAF_M);
    // On its end, its foot out from the wall and its head on it.
    let lean = LEANS_DEG.to_radians();
    let beside = Place::new(open_w * 0.5 + ASIDE_M, half * lean.cos(), side * (FOOT_M - half * lean.sin()))
        .with_roll_deg(90.)
        .with_pitch_deg(-side * LEANS_DEG);
    Motion::Slide([across, beside])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each end of the beam, off the door, in the door's frame.
    #[test]
    fn a_lifted_bar_leans_on_the_wall_of_its_own_side() {
        for (side, sign) in [(DoorSide::Front, 1.), (DoorSide::Behind, -1.)] {
            let (off, half) = (lifted(side, 2.7), half_m(2.7));
            let ends = [-half, half].map(|x| off.at(1.).to_matrix().transform_point3(Vec3::X * x));
            let (foot, head) = if ends[0].y < ends[1].y { (ends[0], ends[1]) } else { (ends[1], ends[0]) };
            assert!(foot.y.abs() < 0.02 && head.y > 2.8, "{foot} {head}");
            assert!((foot.z * sign - FOOT_M).abs() < 0.05, "its foot stands out: {foot}");
            assert!((0.6..0.8).contains(&(head.z * sign)), "its head rests on the wall: {head}");
            assert!(foot.x > 1.35 + 0.2 && head.x > 1.35 + 0.2, "nobody walks into it: {foot} {head}");
        }
    }
}
