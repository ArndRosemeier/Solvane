//! Place player cameras against the same carved surfaces that walkers see.
//! The player and eye can be on opposite sides of a tunnel mouth for several
//! metres. A height field gives the top of the hill even inside its tunnel.

use engine::prelude::*;

/// Ease the camera arm and colour grade separately. A high cavern is
/// sheltered for colour, but still has room for a long camera arm.
pub fn ease_cover(previous: f32, covered: bool, dt: f32) -> f32 {
    let target = if covered { 1. } else { 0. };
    previous + (target - previous) * (1. - (-dt * 4.).exp())
}

/// Sweep from the player, then check only the half metre *below the eye*.
/// A roof overhead cannot lift the view. Neither camera needs the player's
/// ground height or a guess about which side of an entrance they are on.
/// *Below* is against `up`: the player may walk on a wall.
pub fn eye(world: &World, me: EntityId, pivot: Vec3, offset: Vec3, up: Vec3) -> Vec3 {
    const CLEARANCE: f32 = 0.5;
    let want = offset.length();
    let dir = offset.normalize_or_zero();
    let room = world
        .cast_sphere_ignoring(pivot, dir, 0.25, want, me)
        .map_or(want, |hit| (hit.distance - 0.1).max(0.6).min(want));
    let mut at = pivot + dir * room;
    // Ignore passing characters. Ground and static collider boxes have no entity.
    if let Some(hit) = world
        .cast_ray_ignoring(at, -up, CLEARANCE, me)
        .filter(|h| h.entity.is_none())
    {
        at += up * (CLEARANCE - hit.distance);
    }
    at
}

/// Leaves on the way from the eye to the player's chest dissolve, so nobody
/// loses sight of their character under a willow or beside a hedge. The
/// sweep of [`eye`] stops at wood and stone, never at leaves.
pub fn part_the_leaves(world: &mut World, chest: Vec3) -> EngineResult<()> {
    /// How far round the eye they give way: ferns at the feet stay.
    const ROUND_THE_EYE_M: f32 = 2.0;
    world.set_leaf_clearance(Some((chest, ROUND_THE_EYE_M)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cave_exit_keeps_the_eye_below_the_overhang() {
        let mut world = World::new();
        let me = world.spawn_pivot(Place::new(0., 0., 0.));
        world.add_character(me, Character::default()).unwrap();
        // Cave for z < 0, with its roof 4 m overhead and ridge 16 m up.
        world
            .add_collider_box(Place::new(0., 10., -6.), Vec3::new(4., 6., 6.))
            .unwrap();
        world
            .add_collider_box(Place::new(0., 2., -9.), Vec3::new(4., 2., 0.1))
            .unwrap();
        world.tick_physics(1. / 60.);
        let arm = Vec3::new(0., 1., -6.);
        assert!(world.roof_over(Vec3::new(0., 2.5, -5.), 3.));
        assert!(!world.roof_over(Vec3::new(0., 1.5, 1.), 3.));
        // At z=1 the player is already out but the eye is still under rock.
        for z in [-1., 0., 1., 5., 6., 7.] {
            let pivot = Vec3::new(0., 1.5, z);
            let at = eye(&world, me, pivot, arm, Vec3::Y);
            assert!(at.distance(pivot + arm) < 0.001, "z={z}, eye={at}");
        }
        // Clearance still works against real obstacles and the floor.
        let blocked = eye(&world, me, Vec3::new(0., 1.5, -6.), arm, Vec3::Y);
        assert!(blocked.z > -9. && blocked.z < -8., "{blocked}");
        let low = eye(&world, me, Vec3::new(0., 0.4, 6.), -Vec3::Z, Vec3::Y);
        assert!((low.y - 0.5).abs() < 0.001, "{low}");
    }

    #[test]
    fn both_player_cameras_use_the_swept_eye() {
        for (src, start) in [
            (concat!(include_str!("main.rs"), include_str!("play_loop.rs")), "impl Cam {"),
            (include_str!("items_check.rs"), "pub fn doll_cam("),
        ] {
            let method = src
                .split_once(start)
                .unwrap()
                .1
                .split_once("\n}")
                .unwrap()
                .0;
            assert!(method.contains("camera::eye("));
            assert!(!method.contains(".height(") && !method.contains(".cast_sphere_ignoring("));
        }
    }
}
