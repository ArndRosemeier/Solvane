//! What stands about in the spire since the light came back: the blocks that the porters have carried
//! home from the fallen half, stacked as they always stacked them, and the stone watchers of the
//! observatory that did not survive the fall, among those that did.
use super::super::hewn::{block, petrified, stone_of, Dress};
use super::*;

/// The porters' stack at `at` (the room's own metres): courses of blocks along a wall, the last one unfinished.
pub(super) fn stack(m: &mut Casting, room: &Room, at: Vec3, yaw_deg: f32) -> EngineResult<()> {
    const HALF: Vec3 = Vec3::new(0.62, 0.3, 0.42);
    let floor = room.floor(at).ok_or_else(|| bad(format!("no floor for the porters' stack at {at:?}")))?;
    let turn = Quat::from_rotation_y(yaw_deg.to_radians());
    let mut rng = Rng::new(0x5C4C);
    for (course, blocks) in [4, 4, 3, 1].into_iter().enumerate() {
        for b in 0..blocks {
            // Every other course starts half a block farther on.
            let shift = if course % 2 == 1 { 0.5 } else { 0. };
            let x = (b as f32 - 1.75 + shift) * HALF.x * 2.03;
            let slack = Quat::from_rotation_y(rng.range([-0.05, 0.05]));
            let mid = floor + turn * Vec3::new(x, HALF.y * (course as f32 * 2.02 + 0.93), rng.range([-0.05, 0.05]));
            let axes = [X, Y, Z].map(|a| turn * (slack * a));
            let c = marble().lerp(worn(), rng.f32());
            block(&mut m.stone, mid, axes, HALF, c, Dress { chip_m: 0.09, worn: 0.8 }, &mut rng)?;
        }
    }
    for b in 0..4 {
        let x = (b as f32 - 1.5) * HALF.x * 2.03;
        m.stops.push((floor + turn * Vec3::new(x, HALF.y * 3., 0.), Vec3::new(0.7, HALF.y * 3., 0.6)));
    }
    Ok(())
}

/// The dead ones: where each sits, which way it looks, and how far it has tipped over (degrees).
const DEAD: [([f32; 2], f32, f32); 4] =
    [([10., -4.6], -70., 0.), ([10.4, 4.7], -115., 0.), ([4.4, -8.2], 20., 0.), ([4.2, 8.6], 150., 82.)];

pub(super) fn dead_watchers(room: &Room, batches: &mut Batch, solids: &mut Stops) -> EngineResult<()> {
    const SCALE: f32 = 1.2;
    let mut mesh = petrified("creature_slate_gargoyle_v2", "Perch", 0.6, SCALE, rgb(198, 190, 182))?;
    stone_of("marble_face", 1.8, &mut mesh)?;
    let (lo, hi) = mesh.bounds().ok_or_else(|| bad("a stone watcher without a body"))?;
    let (half, home) = ((hi - lo) * 0.5, room.place());
    let mut places = vec![];
    for ([x, z], yaw, tipped) in DEAD {
        let at = Vec3::new(x, 0., z);
        let floor = room.floor(at).ok_or_else(|| bad(format!("no floor for a stone watcher at {at:?}")))?;
        let world = home.to_matrix().transform_point3(floor);
        // One that lies has its side on the floor, a hand deep.
        let up = if tipped > 45. { half.x * 0.55 } else { -0.04 };
        places.push(Place::new(world.x, world.y + up, world.z).with_yaw_deg(home.yaw_degrees + yaw).with_roll_deg(tipped));
        let tall = if tipped > 45. { half.x * 0.7 } else { half.y };
        solids.push((Place::new(world.x, world.y + tall, world.z), Vec3::new(half.x * 0.5, tall, half.x * 0.5)));
    }
    batches.push((mesh.prepare(), places));
    Ok(())
}
