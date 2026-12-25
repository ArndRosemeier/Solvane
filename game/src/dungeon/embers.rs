//! What rises from lava that runs through a dungeon: embers over the melt, a
//! splash of sparks where it pours in, and a warm haze that its light shows.
//! In the world only while someone is near enough to see it.
use engine::prelude::*;
use solvane_areas::dungeon::melt::{Lava, LAVA_UNDER_M};
use solvane_areas::dungeon::Warren;
use solvane_base::flat;

const NEAR_M: f32 = 46.;
const FAR_M: f32 = 54.;
/// Embers rise from one place in so many metres of a run.
const EVERY_M: f32 = 5.5;
const HAZE_EVERY_M: f32 = 11.;

pub struct Embers {
    /// Along the run, where nearness is asked.
    path: Vec<Vec3>,
    embers: Vec<ParticleEmitter>,
    haze: Vec<LocalFog>,
    shown: Option<(Vec<EmitterId>, Vec<LocalFogId>)>,
}

pub(super) fn of(warren: &Warren) -> Vec<Embers> {
    warren
        .lava()
        .iter()
        .map(|l| Embers::over(warren, l))
        .collect()
}

/// The middle of every stretch about `every` metres long that lies in a hall.
fn along(warren: &Warren, lava: &Lava, every: f32) -> Vec<(Vec3, f32)> {
    let n = (lava.length_m() / every).ceil() as usize;
    let long = lava.length_m() / n as f32;
    (0..n)
        .map(|i| lava.at((i as f32 + 0.5) * long))
        .map(|(at, way)| (Vec3::from_array(at), flat::yaw_of(way)))
        .filter(|(at, _)| warren.open((*at + Vec3::Y * 2.6).to_array()) > 0.)
        .collect()
}

impl Embers {
    fn over(warren: &Warren, lava: &Lava) -> Self {
        let half = lava.run.width_m * 0.5;
        let down = Vec3::NEG_Y * LAVA_UNDER_M;
        let rising = |at: Vec3| {
            ParticleEmitter::embers(at + down, 1.)
                .with_rate(5.)
                .with_spread(Vec3::new(half, 0.05, half))
                .with_velocity(Vec3::Y * 0.9)
                .with_lifetime(3.4)
        };
        let path = along(warren, lava, EVERY_M);
        let mut embers: Vec<_> = path.iter().map(|(at, _)| rising(*at)).collect();
        if lava.run.lip.is_some() {
            let at = Vec3::from_array(lava.at(0.35).0) + down;
            embers.push(
                ParticleEmitter::embers(at, 1.)
                    .with_rate(46.)
                    .with_spread(Vec3::new(half * 0.4, 0.05, half * 0.4))
                    .with_velocity(Vec3::Y * 2.6)
                    .with_velocity_jitter(Vec3::new(1.5, 1.2, 1.5))
                    .with_acceleration(Vec3::NEG_Y * 5.)
                    .with_lifetime(1.1)
                    .with_size(0.03),
            );
        }
        let haze = along(warren, lava, HAZE_EVERY_M)
            .into_iter()
            .map(|(at, yaw)| {
                LocalFog::haze(
                    at + Vec3::Y * 1.9,
                    Vec3::new(half * 2. + 3.5, 4.4, HAZE_EVERY_M + 2.),
                )
                .yaw(yaw)
                .edge(1.6)
                .density(0.018)
                .patchiness(0.6)
                .rising(1.8)
            })
            .collect();
        Self {
            path: path.into_iter().map(|(at, _)| at).collect(),
            embers,
            haze,
            shown: None,
        }
    }

    /// Once a frame.
    pub fn sync(&mut self, world: &mut World) -> EngineResult<()> {
        let eye = world.camera().eye();
        let within = |m: f32| self.path.iter().any(|p| p.distance_squared(eye) < m * m);
        match self.shown.take() {
            Some(shown) if within(FAR_M) => self.shown = Some(shown),
            Some((embers, haze)) => {
                world.particles_mut().stop_all(&embers);
                for id in haze {
                    world.local_fog_mut().remove(id);
                }
            }
            None if within(NEAR_M) => {
                let start = |e: &ParticleEmitter| world.particles_mut().start(e.clone());
                let embers = self.embers.iter().map(start).collect::<EngineResult<_>>()?;
                let haze = (self.haze.iter())
                    .map(|f| world.local_fog_mut().spawn(f.clone()))
                    .collect::<EngineResult<_>>()?;
                self.shown = Some((embers, haze));
            }
            None => {}
        }
        Ok(())
    }
}
