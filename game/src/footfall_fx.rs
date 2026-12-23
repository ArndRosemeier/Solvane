//! Automatic, cosmetic responses to the same grounded contacts that sound
//! the player's run. A remote player's equipped gear comes from the host.
use engine::prelude::*;
use serde::Deserialize;
use solvane_base::flat;
use solvane_game::{fx::Bodies, host::Host};
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Footfalls {
    visible_m: f32,
    fire: Fire,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fire {
    sole: [u8; 3],
    heel: [u8; 3],
    flame: [u8; 3],
    glow: f32,
    trace_s: f32,
    flame_s: f32,
    tongues: u32,
}

fn looks() -> &'static Footfalls {
    static LOOKS: OnceLock<Footfalls> = OnceLock::new();
    LOOKS.get_or_init(|| {
        serde_json::from_str(include_str!("../../data/looks/footfalls.json"))
            .expect("data/looks/footfalls.json")
    })
}

pub(super) fn contact(
    world: &mut World,
    host: &Host,
    bodies: &Bodies,
    entity: EntityId,
    viewer: Vec3,
) -> EngineResult<()> {
    let Some((p, body)) = host.players().find_map(|(_, p)| {
        let body = bodies.get(p.unit)?;
        (body.entity == entity && body.alive).then_some((p, body))
    }) else {
        return Ok(());
    };
    if !p.footwear_motion(host.rules()).fire_steps {
        return Ok(());
    }
    let look = looks();
    let feet = Vec3::from_array(p.feet);
    if feet.distance_squared(viewer) > look.visible_m * look.visible_m {
        return Ok(());
    }

    // Use the animated ankle that is actually down. Clip phases differ for
    // combat, backwards running and travel. Never place prints across a gap.
    let Some(ankle) = ["foot_l", "foot_r"]
        .into_iter()
        .filter_map(|bone| world.bone_transform(entity, bone).ok())
        .map(|m| m.w_axis.truncate())
        .min_by(|a, b| a.y.total_cmp(&b.y))
    else {
        return Ok(());
    };
    let scale = (body.height_m / 1.75).clamp(0.55, 1.65);
    let [sin, cos] = flat::toward(p.yaw_deg);
    let forward = Vec3::new(sin, 0., cos);
    let origin = Vec3::new(ankle.x, feet.y + 0.32, ankle.z) + forward * (0.055 * scale);
    if let Some(hit) = world.cast_ray_ignoring(origin, Vec3::NEG_Y, 0.64, entity) {
        if hit.normal.y > 0.55 {
            look.fire
                .imprint(world, hit.point, hit.normal, forward, scale)?;
        }
    }
    Ok(())
}

impl Fire {
    /// Split the glowing tread around the arch. Reuse the stock ragged
    /// decal and let the engine fade it and curl the flames independently.
    fn imprint(
        &self,
        world: &mut World,
        at: Vec3,
        n: Vec3,
        forward: Vec3,
        scale: f32,
    ) -> EngineResult<()> {
        // Leave room for target rings instead of evicting persistent decals.
        if world.decal_count() + 4 > world.decal_budget() {
            return Ok(());
        }
        let tangent = (forward - n * n.dot(forward)).normalize();
        let up = if n.y > 0.9 { Vec3::Z } else { Vec3::Y };
        let angle = n.dot(up.cross(tangent)).atan2(up.dot(tangent));
        let color = |[r, g, b]: [u8; 3]| rgb(r, g, b);
        for (along, width, length, tint) in [
            (-0.086, 0.16, 0.16, self.heel),
            (0.065, 0.205, 0.28, self.sole),
        ] {
            world.spawn_decal(
                Decal::new(
                    DecalKind::Splat,
                    at + tangent * along * scale,
                    n,
                    width * scale,
                )
                .size(width * scale, length * scale)
                .angle(angle)
                .depth(0.055 * scale)
                .tint(color(tint))
                .opacity(0.83)
                .emission(self.glow)
                .lifetime(self.trace_s)
                .fade(0., self.trace_s * 0.9),
            )?;
        }
        world.particles_mut().burst(
            ParticleEmitter::new(at + n * (0.03 * scale))
                .with_shape(ParticleShape::Plane)
                .with_orientation_xz(Vec2::new(forward.x, forward.z))
                .with_spread(Vec3::new(0.04, 0.01, 0.11) * scale)
                .with_burst_count(self.tongues)
                .with_silhouette(ParticleSilhouette::Fire)
                .with_blend(ParticleBlend::Additive)
                .with_color(color(self.flame).with_alpha(0.68))
                .with_secondary_color(color(self.heel).with_alpha(0.))
                .with_velocity(Vec3::Y * 0.28 * scale)
                .with_velocity_jitter(Vec3::new(0.1, 0.15, 0.1) * scale)
                .with_size(0.075 * scale)
                .with_size_variation(0.38)
                .with_size_over_life(SizeOverLife::Shrink)
                .with_turbulence(0.38)
                .with_lifetime(self.flame_s)
                .with_seed(at.x.to_bits().rotate_left(11) ^ at.z.to_bits()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_contact_leaves_a_split_tread_and_respects_the_decal_budget() {
        let mut world = World::new();
        world.set_decal_budget(4).unwrap();
        let floor = Vec3::new(0., 0.8, 0.6);
        for _ in 0..2 {
            looks()
                .fire
                .imprint(&mut world, Vec3::ZERO, floor, Vec3::Z, 1.)
                .unwrap();
            assert_eq!(world.decal_count(), 2);
        }
    }
}
