//! The apprentice paints its entire sweep before withdrawing. Project the
//! warning onto the dry floor as for target rings, including the round ends
//! of the sweep. The bright centre and white froth follow the cellar concept.
use crate::host::Trail;
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

const LAYER: &str = "apprentice_charge";

pub struct Warning {
    brushes: Brushes,
    marks: Vec<DecalId>,
    shown: Option<Trail>,
    pose: Option<(EntityId, &'static str)>,
}

impl Warning {
    /// Installed once when the pilot's cave dressing enters the world.
    pub fn new(world: &mut World) -> EngineResult<Self> {
        Ok(Self {
            brushes: Brushes::new(world)?,
            marks: Vec::with_capacity(10),
            shown: None,
            pose: None,
        })
    }

    /// This also runs on mirrors. The charge can arrive before the body is
    /// streamed, or first be seen halfway through the lunge.
    pub fn sync(
        &mut self,
        world: &mut World,
        trail: Option<Trail>,
        entity: Option<EntityId>,
    ) -> EngineResult<()> {
        self.animate(world, trail, entity)?;
        if self.shown == trail {
            return Ok(());
        }
        for id in self.marks.drain(..) {
            world.remove_decal(id);
        }
        if let Some(t) = trail {
            self.brushes.paint(t, |d| {
                self.marks.push(world.spawn_decal(d)?);
                Ok(())
            })?;
            if t.salted && !self.shown.is_some_and(|last| last.salted) && t.recovery < 0.2 {
                let at = Vec3::from_array(t.end) + Vec3::Y * 0.14;
                let froth = ParticleEmitter::dust(at, t.radius, rgb(255, 249, 225))
                    .with_spread(Vec3::new(t.radius, 0.12, t.radius))
                    .with_velocity(Vec3::Y * 1.5)
                    .with_velocity_jitter(Vec3::new(1.2, 0.85, 1.2))
                    .with_acceleration(-Vec3::Y * 4.2)
                    .with_lifetime(0.82)
                    .with_size(0.26);
                world.particles_mut().burst(froth)?;
            }
        }
        self.shown = trail;
        Ok(())
    }

    fn animate(
        &mut self,
        world: &mut World,
        trail: Option<Trail>,
        entity: Option<EntityId>,
    ) -> EngineResult<()> {
        let next = trail.zip(entity).and_then(|(t, id)| {
            if t.windup < 1. {
                Some((id, "Withdraw"))
            } else if t.travel < 1. {
                Some((id, "Lunge"))
            } else {
                None
            }
        });
        if self.pose == next {
            return Ok(());
        }
        if let Some((id, _)) = self.pose {
            if next.is_none_or(|(new, _)| new != id) && world.animated_entity(id).is_ok() {
                world.stop_layer(id, LAYER, if trail.is_some() { 0.22 } else { 0. })?;
            }
        }
        if let (Some((id, clip)), Some(t)) = (next, trail) {
            // Each clip holds its last pose. A late viewer catches up
            // before the next phase, without replaying the long wind-up.
            let fraction = if clip == "Withdraw" {
                t.windup
            } else {
                t.travel
            };
            let play = LayerPlay::once()
                .hold()
                .fade_in(0.06)
                .speed(1. / (1. - fraction).max(0.08));
            world.play_layer(id, LAYER, clip, play)?;
        }
        self.pose = next;
        Ok(())
    }
}

struct Brushes {
    strip: DecalKind,
    cap: DecalKind,
    ripple: DecalKind,
}

impl Brushes {
    fn new(world: &mut World) -> EngineResult<Self> {
        Ok(Self {
            strip: brush(world, |x, y| slick(x.abs(), y))?,
            cap: brush(world, |x, y| slick(x.hypot(y), y))?,
            ripple: brush(world, |x, y| {
                // A curved wave front crests towards the end of the lane.
                // Image up points along the charge, even on a diagonal.
                let d = (y - (0.85 - x * x * 0.68)).abs();
                let a = ((0.15 - d - x.abs() * 0.11) * 32.).clamp(0., 1.);
                [255, 255, 255, (255. * a) as u8]
            })?,
        })
    }

    /// The caps are half discs, unscaled along the charge. Stretch only
    /// the rectangle between them so a short lunge stays just as wide.
    fn paint(&self, t: Trail, mut draw: impl FnMut(Decal) -> EngineResult<()>) -> EngineResult<()> {
        let a = Vec3::from_array(t.start);
        let b = Vec3::from_array(t.end);
        let delta = (b - a).with_y(0.);
        let len = delta.length();
        let yaw = delta.x.atan2(delta.z);
        let dir = Vec3::new(yaw.sin(), 0., yaw.cos());
        let r = t.radius;
        let clearing = t.travel >= 1.;
        let (tint, alpha, glow) = if clearing {
            (rgb(95, 205, 190), 0.42 * (1. - t.recovery), 0.12)
        } else {
            (Color::WHITE, 0.86 + t.windup * 0.14, 0.78 + 0.74 * t.windup)
        };
        let mark = |kind, at: Vec3, height, angle| {
            // The surveyed floor varies by up to 40 cm. Project a little
            // farther down than up so the edge stays off a player's back.
            Decal::new(kind, at - Vec3::Y * 0.08, Vec3::Y, r * 2.)
                .size(r * 2., height)
                .angle(angle)
                .depth(0.58)
                .tint(tint)
                .opacity(alpha)
                .emission(glow)
        };
        draw(mark(self.cap, a - dir * (0.5 * r), r, yaw + PI))?;
        draw(mark(self.cap, b + dir * (0.5 * r), r, yaw))?;
        if len >= 0.01 {
            draw(mark(self.strip, (a + b) * 0.5, len, yaw))?;
        }
        if t.salted {
            let diameter = r * (2.1 + (t.recovery * 4.).min(1.));
            draw(
                Decal::new(DecalKind::Splat, b, Vec3::Y, diameter)
                    .depth(0.48)
                    .tint(rgb(255, 249, 225))
                    .opacity(1. - t.recovery)
                    .emission(0.52),
            )?;
        }
        if !clearing && len > 0.1 {
            let n = (len / (1.45 * r)).round().clamp(1., 7.) as usize;
            let height = (len / n as f32).min(r);
            for j in 0..n {
                let u = (j as f32 + 0.5) / n as f32;
                let pulse = (TAU * (t.windup * 2. + t.travel - u)).cos().max(0.);
                draw(
                    mark(self.ripple, a.lerp(b, u), height, yaw)
                        .size(1.48 * r, height)
                        .tint(rgb(255, 240, 151))
                        .opacity(0.62 + 0.38 * pulse)
                        .emission(1.2 + pulse * 1.3),
                )?;
            }
        }
        Ok(())
    }
}

// A slick centre, translucent wash and two continuous bright margins.
// The moving waterline stays inside the fixed outer edge.
fn slick(distance: f32, along: f32) -> [u8; 4] {
    if distance > 1. {
        [0; 4]
    } else if distance > 0.934 {
        [226, 255, 124, 245]
    } else if distance < 0.14 + 0.035 * (along * TAU * 8.).sin() {
        [210, 239, 51, 222]
    } else {
        [164, 210, 44, 99]
    }
}

// Generated once per World. On a host phase change only the lightweight
// projected decal instances change, as in TargetMarks::update.
fn brush(world: &mut World, pixel: impl Fn(f32, f32) -> [u8; 4]) -> EngineResult<DecalKind> {
    const N: usize = 96;
    let mut image = Vec::with_capacity(N * N * 4);
    for j in 0..N {
        let y = 1. - (j as f32 + 0.5) / N as f32;
        for i in 0..N {
            let x = 2. * (i as f32 + 0.5) / N as f32 - 1.;
            image.extend(pixel(x, y));
        }
    }
    world.add_decal_image(&image, N, N, 0.18)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn lane() -> Trail {
        Trail {
            unit: 4,
            start: [-1557., -22., 3564.],
            end: [-1554., -22., 3568.],
            radius: 1.25,
            windup: 0.,
            travel: 0.,
            recovery: 0.,
            salted: false,
        }
    }

    #[test]
    fn both_rounded_ends_and_the_full_width_are_visible_before_movement() -> EngineResult<()> {
        let t = lane();
        let art = Brushes {
            strip: DecalKind::Custom(0),
            cap: DecalKind::Custom(1),
            ripple: DecalKind::Custom(2),
        };
        let draw = |t| -> EngineResult<Vec<Decal>> {
            let mut marks = vec![];
            art.paint(t, |d| {
                d.validate()?;
                marks.push(d);
                Ok(())
            })?;
            Ok(marks)
        };
        let marks = draw(t)?;
        let heading = |d: &Decal| Vec3::new(d.angle.sin(), 0., d.angle.cos());
        let forward = Vec3::new(0.6, 0., 0.8);
        for (i, end, dir) in [(0, t.start, -forward), (1, t.end, forward)] {
            let cap = marks[i];
            assert_eq!(cap.size, [2. * t.radius, t.radius]);
            let tip = cap.at + heading(&cap) * cap.size[1] * 0.5;
            let wanted = Vec3::from_array(end) + dir * t.radius;
            assert!((tip - wanted).with_y(0.).length() < 0.001);
        }
        assert_eq!(marks[2].size, [2. * t.radius, 5.]);
        assert!(marks.len() > 3 && marks[3..].iter().all(|d| heading(d).dot(forward) > 0.999));
        assert!(slick(1., 0.)[3] > 200 && slick(1.01, 0.)[3] == 0);
        let clearing = draw(Trail {
            windup: 1.,
            travel: 1.,
            recovery: 0.8,
            ..t
        })?;
        assert_eq!(clearing.len(), 3);
        assert!(clearing.iter().all(|d| d.opacity < 0.1));
        Ok(())
    }

    #[test]
    #[ignore = "loads the apprentice rig and Engine's decal textures"]
    fn apprentice_withdraws_lunges_and_clears_the_shared_warning() -> EngineResult<()> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures");
        let model =
            crate::character::load_model(dir.join("creature_escaped_apprentice.glb"), &dir)?;
        let mut world = World::new();
        let mut art = Warning::new(&mut world)?;
        let mut t = lane();
        art.sync(&mut world, Some(t), None)?;
        let marks = art.marks.clone();
        let e = world.spawn_animated(model, Place::default())?;
        art.sync(&mut world, Some(t), Some(e))?;
        assert_eq!(art.marks, marks);
        assert_eq!(art.pose, Some((e, "Withdraw")));
        world.tick_animations(1.);
        assert!(world.layer_weight(e, LAYER)? > 0.95);
        t.windup = 1.;
        t.travel = 0.4;
        art.sync(&mut world, Some(t), Some(e))?;
        assert_eq!(art.pose, Some((e, "Lunge")));
        world.tick_animations(0.3);
        assert!(world.layer_weight(e, LAYER)? > 0.95);
        t.travel = 1.;
        t.salted = true;
        art.sync(&mut world, Some(t), Some(e))?;
        assert_eq!(world.decal_count(), 4);
        world.tick_animations(0.3);
        assert_eq!(world.layer_weight(e, LAYER)?, 0.);
        art.sync(&mut world, None, None)?;
        assert_eq!(world.decal_count(), 0);
        Ok(())
    }
}
