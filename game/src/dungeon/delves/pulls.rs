//! What works a dungeon's machines, by [`Pull`]: the part that moves, the iron that
//! holds it, and how it goes. All in the frame of the pivot, +Z towards the hand.
use super::{Motion, BRASS, IRON};
use crate::dungeon::landmarks::forms::{beam, boss, dimmed, hoop};
use crate::dungeon::landmarks::{rope, wooden};
use crate::dungeon::weather;
use engine::prelude::*;
use solvane_areas::dungeon::{LeverMount, Pull, LEVER_PIVOT_M};

/// How far out the wheel stands from its post.
const WHEEL_OUT_M: f32 = 0.12;
/// Where the rope runs over its arm, above the pivot, and how much longer it is pulled.
const ROPE_UP_M: f32 = 1.25;
const ROPE_PULLED: f32 = 1.3;

fn iron() -> Color {
    rgb(IRON[0], IRON[1], IRON[2])
}

/// The moving part of each kind.
#[derive(engine_shelf::Keep)]
pub(super) struct Pulls {
    lever: PreparedMesh,
    wheel: PreparedMesh,
    rope: PreparedMesh,
}

impl Pulls {
    pub fn make() -> EngineResult<Self> {
        Ok(Self { lever: lever()?.prepare(), wheel: wheel()?.prepare(), rope: bell_rope()?.prepare() })
    }

    pub fn mesh(&self, pull: Pull) -> &PreparedMesh {
        match pull {
            Pull::Lever => &self.lever,
            Pull::Wheel => &self.wheel,
            Pull::Rope => &self.rope,
        }
    }
}

/// How the part moves that stands over the floor at `at`, and how long it takes (s).
pub(super) fn motion(pull: Pull, at: Vec3, yaw_deg: f32) -> (Motion, f32) {
    let pivot = Place::new(at.x, at.y + LEVER_PIVOT_M, at.z).with_yaw_deg(yaw_deg);
    match pull {
        Pull::Lever => (Motion::Slide([45., 135.].map(|pitch| pivot.with_pitch_deg(pitch))), 0.6),
        Pull::Wheel => (Motion::Slide([pivot, pivot.with_roll_deg(-430.)]), 1.9),
        Pull::Rope => {
            let mut hung = pivot;
            hung.position.y += ROPE_UP_M;
            (Motion::Slide([hung, hung.with_stretch(Vec3::new(1., ROPE_PULLED, 1.))]), 0.5)
        }
    }
}

/// What holds it: a bracket from the pivot back into the rock face, or a post on a foot
/// plate sunk a little into the floor, clear of the moving part.
pub(super) fn bracket(at: Vec3, m: &LeverMount) -> EngineResult<(PreparedMesh, Place)> {
    let iron = iron();
    let mut mesh = Mesh::new();
    if m.stand {
        // A rope hangs well clear of its post, which is timber: iron would swallow it.
        let hangs = m.pull == Pull::Rope;
        let post = if hangs { -0.5 } else { -0.22 };
        let iron = if hangs { rgb(150, 116, 78) } else { iron };
        let head = if m.pull == Pull::Rope { ROPE_UP_M + 0.12 } else { 0. };
        let foot = -LEVER_PIVOT_M;
        mesh.add_box([0., (foot + head) * 0.5 + 0.06, post], [0.16, head - foot + 0.12, 0.16], iron)?;
        mesh.add_box([0., foot + 0.02, post], [0.5, 0.08, 0.5], iron)?;
        match m.pull {
            Pull::Lever | Pull::Wheel => mesh.add_box([0., 0., post * 0.5], [0.12, 0.12, -post + 0.1], iron)?,
            Pull::Rope => {
                // An arm with a brace under it, and the rope's wheel at its end.
                mesh.add_box([0., ROPE_UP_M + 0.06, post * 0.5 - 0.02], [0.09, 0.09, -post + 0.16], iron)?;
                beam(&mut mesh, Vec3::new(0., ROPE_UP_M - 0.32, post + 0.05), Vec3::new(0., ROPE_UP_M + 0.03, -0.14), 0.045, dimmed(iron, 0.9))?;
                hoop(&mut mesh, Vec3::Y * (ROPE_UP_M + 0.01), Vec3::Y, Vec3::Z, 0.05, 0.05, dimmed(iron, 1.3))?;
            }
        }
        if hangs {
            wooden(&mut mesh)?;
        } else {
            weather::metal().apply_scaled(&mut mesh, 1.6)?;
        }
    } else {
        // The rock face is `gap_m` behind the pivot.
        let back = m.gap_m + 0.25;
        mesh.add_box([0., 0., -back * 0.5], [0.16, 0.16, back], iron)?;
        mesh.add_box([0., 0., -m.gap_m], [0.42, 0.62, 0.08], iron)?;
    }
    let pose = Place::new(at.x, at.y + LEVER_PIVOT_M, at.z).with_yaw_deg(m.yaw_deg);
    Ok((mesh.prepare(), pose))
}

fn lever() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    m.add_box([0., 0.26, 0.], [0.09, 0.6, 0.09], iron())?;
    m.append_translated(&Mesh::ball(Vec3::ZERO, 0.135, rgb(BRASS[0], BRASS[1], BRASS[2]))?, Vec3::Y * 0.6)?;
    Ok(m)
}

/// A hand wheel of five spokes with grips on its rim.
fn wheel() -> EngineResult<Mesh> {
    const SPOKES: usize = 5;
    const RIM_M: f32 = 0.38;
    let mut m = Mesh::new();
    let out = Vec3::Z * WHEEL_OUT_M;
    hoop(&mut m, out, Vec3::X, Vec3::Y, RIM_M, 0.05, iron())?;
    beam(&mut m, Vec3::Z * 0.04, Vec3::Z * (WHEEL_OUT_M + 0.07), 0.09, dimmed(iron(), 1.2))?;
    for i in 0..SPOKES {
        let turn = std::f32::consts::TAU * i as f32 / SPOKES as f32;
        let dir = Vec3::new(turn.sin(), turn.cos(), 0.);
        beam(&mut m, out + dir * 0.03, out + dir * RIM_M, 0.036, dimmed(iron(), 0.92))?;
        let grip = out + dir * (RIM_M + 0.02);
        beam(&mut m, grip, grip + dir * 0.11, 0.042, rgb(BRASS[0], BRASS[1], BRASS[2]))?;
    }
    weather::metal().apply_scaled(&mut m, 1.6)?;
    Ok(m)
}

/// A rope that ends in a wooden grip at the height of the hand.
fn bell_rope() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let end = Vec3::Y * -(ROPE_UP_M - 0.08);
    rope(&mut m, Vec3::Y * 0.03, end, 0., 0.03)?;
    // Knots to hold on to.
    for up in [0.07, 0.36, 0.65] {
        boss(&mut m, end + Vec3::Y * up, 0.058, rgb(196, 168, 118))?;
    }
    let mut grip = Mesh::new();
    beam(&mut grip, end - Vec3::X * 0.2, end + Vec3::X * 0.2, 0.06, rgb(150, 108, 66))?;
    wooden(&mut grip)?;
    // A frayed end under the grip.
    rope(&mut m, end, end - Vec3::Y * 0.22, 0., 0.024)?;
    m.append_translated(&grip, Vec3::ZERO)?;
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::super::leaves::tests::ends;
    use super::*;

    #[test]
    #[ignore = "slow: builds every pull with its textures"]
    fn everything_one_pulls_stands_clear_of_the_floor_and_is_within_reach() {
        let pulls = Pulls::make().unwrap();
        for pull in [Pull::Lever, Pull::Wheel, Pull::Rope] {
            let (path, _) = motion(pull, Vec3::ZERO, 30.);
            let (lo, hi) = ends(pulls.mesh(pull));
            for t in [0., 0.5, 1.] {
                let at = path.at(t).to_matrix();
                let ends = [lo, hi].map(|p| at.transform_point3(Vec3::new(0., p.y, 0.)).y);
                let low = ends[0].min(ends[1]);
                assert!((0.2..1.4).contains(&low), "{pull:?} hangs at {low} m");
            }
        }
    }

    #[test]
    #[ignore = "slow: builds every pull with its textures"]
    fn what_holds_a_pull_looks_out() {
        for pull in [Pull::Lever, Pull::Wheel, Pull::Rope] {
            let mount = LeverMount { yaw_deg: 0., gap_m: 0., stand: true, pull };
            let (mesh, _) = bracket(Vec3::ZERO, &mount).unwrap();
            assert!(engine::inside_out::find(mesh.built()).is_empty(), "{pull:?}");
        }
    }
}
