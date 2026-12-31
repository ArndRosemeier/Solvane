//! What rises from lava that runs through a dungeon: embers over the melt, a
//! splash of sparks where it pours in, and a warm haze that its light shows.
//! In the world only while someone is near enough to see it.
use engine::prelude::*;
use solvane_areas::dungeon::melt::{Lava, LAVA_UNDER_M};
use solvane_areas::dungeon::Warren;
use solvane_base::flat;

const NEAR_M: f32 = 46.;
/// What flies at a great fall is seen from further off.
const FALL_NEAR_M: f32 = 150.;
/// So much further off they go out again.
const LINGER_M: f32 = 8.;
/// Embers rise from one place in so many metres of a run.
const EVERY_M: f32 = 5.5;
const HAZE_EVERY_M: f32 = 11.;

#[derive(engine_shelf::Keep)]
pub struct Embers {
    /// Along the run, where nearness is asked.
    path: Vec<Vec3>,
    near_m: f32,
    embers: Vec<ParticleEmitter>,
    haze: Vec<LocalFog>,
    #[keep(anew)]
    shown: Option<(Vec<EmitterId>, Vec<LocalFogId>)>,
}

/// Drops of gold that fly up from a box round `at`.
fn drops(at: Vec3, spread: Vec3, up: f32) -> ParticleEmitter {
    ParticleEmitter::embers(at, 1.)
        .with_silhouette(ParticleSilhouette::Animated(engine::particles::ParticleMask::Droplet))
        .with_spread(spread)
        .with_velocity(Vec3::Y * up)
        .with_velocity_jitter(Vec3::new(1.6, up * 0.35, 1.6))
        .with_acceleration(Vec3::Y * 0.6)
        .with_drag(0.)
        .with_size(0.3)
        .with_size_variation(0.75)
        .with_velocity_stretch(0.05)
        .with_color(rgb(255, 214, 118))
        .with_secondary_color(rgb(255, 150, 44))
}

pub(super) fn of(warren: &Warren) -> Vec<Embers> {
    warren.lava().iter().map(|l| Embers::over(warren, l)).collect()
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
                LocalFog::haze(at + Vec3::Y * 1.9, Vec3::new(half * 2. + 3.5, 4.4, HAZE_EVERY_M + 2.))
                    .yaw(yaw)
                    .edge(1.6)
                    .density(0.018)
                    .patchiness(0.6)
                    .rising(1.8)
            })
            .collect();
        Self { path: path.into_iter().map(|(at, _)| at).collect(), embers, haze, near_m: NEAR_M, shown: None }
    }

    /// Gold that climbs a wall, `half` its width to either side: it splashes at
    /// its foot, throws drops on its way and lets go of more at the lip.
    pub(super) fn fall(foot: Vec3, lip: Vec3, half: f32) -> Self {
        let tall = lip.y - foot.y;
        let mid = (foot + lip) * 0.5;
        let on_the_way = drops(mid, Vec3::new(half * 1.1, tall * 0.5, half * 1.1), 5.).with_rate(tall * 1.6).with_lifetime(1.8);
        let mut out = Self::rising(foot, 0., half);
        out.embers.push(on_the_way);
        out.embers.push(drops(lip, Vec3::new(half, 0.3, half), 7.).with_rate(half * 10.).with_lifetime(2.6));
        out.path.push(lip);
        out
    }

    /// Gold that goes up free out of `foot`, `tall` metres high.
    pub(super) fn rising(foot: Vec3, tall: f32, half: f32) -> Self {
        // What the lake throws up falls back into it.
        let splash = drops(foot, Vec3::new(half, 0.1, half), 6.5)
            .with_rate(half * 24.)
            .with_velocity_jitter(Vec3::new(3.2, 3., 3.2))
            .with_acceleration(Vec3::NEG_Y * 9.)
            .with_lifetime(1.5);
        let mut embers = vec![splash];
        if tall > 0. {
            let mid = foot + Vec3::Y * tall * 0.5;
            embers.push(drops(mid, Vec3::new(half * 1.3, tall * 0.5, half * 1.3), 8.).with_rate(tall * 2.2).with_lifetime(2.4));
        }
        let haze = LocalFog::haze(foot + Vec3::Y * 2.5, Vec3::new(half * 3.2, 7., half * 3.2)).edge(2.4).density(0.03).patchiness(0.6).rising(2.4);
        Self { path: vec![foot], near_m: FALL_NEAR_M, embers, haze: vec![haze], shown: None }
    }

    /// Mist and nothing else, there for whoever is within `near_m` of its middle.
    pub(super) fn mist(middle: Vec3, near_m: f32, bank: LocalFog) -> Self {
        Self { path: vec![middle], near_m, embers: vec![], haze: vec![bank], shown: None }
    }

    /// Once a frame.
    pub fn sync(&mut self, world: &mut World) -> EngineResult<()> {
        let eye = world.camera().eye();
        let within = |m: f32| self.path.iter().any(|p| p.distance_squared(eye) < m * m);
        match self.shown.take() {
            Some(shown) if within(self.near_m + LINGER_M) => self.shown = Some(shown),
            Some((embers, haze)) => {
                world.particles_mut().stop_all(&embers);
                for id in haze {
                    world.local_fog_mut().remove(id);
                }
            }
            None if within(self.near_m) => {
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
