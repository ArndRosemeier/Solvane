//! The sky and the air of the realms beyond the Veil. A realm lies far out on
//! the same world (`solvane_areas::dungeon::Realm`), but it has an hour, an
//! air and clouds of its own that no clock and no weather changes. Every
//! player's own game shows them, by where the camera is.
use crate::look::GradeShift;
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::{RingEnd, Warren};
use solvane_base::flat;
use solvane_rules::quests::{Person, QuestBook};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

/// How high over the lava sparks still go up, in metres.
const RISE_M: f32 = 110.;

/// Sparks rise in squares this wide, in those round the eye.
const SQUARE_M: f32 = 42.;
const SQUARES: i32 = 2;

/// `data/looks/realms.json`: a realm's look by the id of its dungeon.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealmLook {
    #[serde(default)]
    pub note: String,
    /// The hour its sky stands at, for good.
    pub hour: f32,
    /// What the air scatters per million metres (red, green, blue): its colour.
    pub scatters: [f32; 3],
    /// What it swallows on the way down, in the same measure: the tint of its
    /// sun and so of its clouds (a violet air that takes no green gives a
    /// green sun).
    pub swallows: [f32; 3],
    pub haze: f32,
    pub haze_height_m: f32,
    pub distance_scale: f32,
    /// Its sun, 1.6 on Solvane.
    pub sun: f32,
    /// The light its ground throws up, as a share of what falls on it: past 1
    /// where the ground itself glows.
    pub ground: [f32; 3],
    pub cover: f32,
    /// How high its clouds begin, how thick they are and how wide, m.
    pub clouds_m: [f32; 3],
    pub density: f32,
    pub grade: GradeShift,
    /// The light its lava throws up at everything over it: its colour, how
    /// bright it is, how far up it reaches and how much of it hangs in the
    /// air (Engine `FloorGlow`).
    pub glow: engine::srgb::Srgb,
    pub glow_strength: f32,
    pub glow_rise_m: f32,
    pub glow_air: f32,
    /// Sparks a second out of each square of its lava.
    pub sparks: f32,
}

impl RealmLook {
    fn sky(&self) -> PhysicalSky {
        PhysicalSky::at_hour(self.hour).with_weather(SkyWeather {
            cover: self.cover,
            density: self.density,
            ..SkyWeather::CLEAR
        })
    }

    fn air(&self) -> Atmosphere {
        let mut air = Atmosphere::earth()
            .haze(self.haze)
            .haze_height(self.haze_height_m)
            .distance_scale(self.distance_scale);
        air.rayleigh = Vec3::from_array(self.scatters) * 1e-6;
        air.ozone = Vec3::from_array(self.swallows) * 1e-6;
        air.sun_illuminance = self.sun;
        air.ground_albedo = Vec3::from_array(self.ground);
        air
    }
}

/// The one keeper of what a realm changes in the drawn world.
pub struct Realms {
    looks: BTreeMap<String, RealmLook>,
    /// The realm shown, by its dungeon's id.
    inside: Option<String>,
    sparks: Vec<([i32; 2], EmitterId)>,
}

/// What the sky was before a realm took its place.
pub struct Outside {
    pub sky: Option<PhysicalSky>,
    pub atmosphere: Option<Atmosphere>,
    pub clouds: Option<VolumetricClouds>,
}

impl Realms {
    pub fn load(file: &Path) -> Result<Self, String> {
        let looks = solvane_base::files::read_json(file)?;
        Ok(Self { looks, inside: None, sparks: vec![] })
    }

    /// Once a frame: shows the sky and the colours of the realm `eye` is in, its
    /// own alone, with nothing of Solvane's grade under them. False outside, once
    /// `back` has given Solvane its sky again.
    pub fn follow(
        &mut self,
        world: &mut World,
        land: &Continent,
        eye: Vec3,
        back: impl FnOnce() -> Outside,
    ) -> EngineResult<bool> {
        let Some(w) = land.realm_at(eye.x, eye.z) else {
            if self.inside.take().is_some() {
                let was = back();
                world.set_physical_sky(was.sky);
                world.set_atmosphere(was.atmosphere)?;
                world.set_volumetric_clouds(was.clouds)?;
                world.set_floor_glow(None)?;
                self.quench(world);
            }
            return Ok(false);
        };
        let look = (self.looks.get(w.id()))
            .ok_or_else(|| EngineError::InvalidValue(format!("realms.json has no sky for {}", w.id())))?
            .clone();
        if self.inside.as_deref() != Some(w.id()) {
            self.inside = Some(w.id().to_owned());
            world.set_physical_sky(Some(look.sky()));
            world.set_atmosphere(Some(look.air()))?;
            let clouds = VolumetricClouds::cumulus().bottom(look.clouds_m[0]).thickness(look.clouds_m[1]);
            world.set_volumetric_clouds(Some(clouds.size(look.clouds_m[2]).wind(5., 2.)))?;
            world.set_floor_glow(w.realm().map(|r| FloorGlow {
                center: Vec3::new(r.at[0], r.lava_m, r.at[1]),
                radius_m: r.basin_m,
                color: look.glow.into(),
                strength: look.glow_strength,
                rise_m: look.glow_rise_m,
                air_per_m: look.glow_air,
            }))?;
        }
        if let Some(r) = w.realm() {
            let on_lava = |x: f32, z: f32| {
                flat::dist([x, z], r.at) < r.basin_m && land.height(x, z) < r.lava_m
            };
            self.rise(world, eye, look.sparks, r.lava_m, on_lava)?;
        }
        let g = &look.grade;
        world.set_color_grade(ColorGrade {
            exposure: g.exposure,
            contrast: g.contrast,
            saturation: g.saturation,
            temperature: g.temperature,
            shadows: Vec3::from_array(g.shadows),
            highlights: Vec3::from_array(g.highlights),
            ..Default::default()
        })?;
        Ok(true)
    }

    /// Sparks and drops of gold go up round the eye, from the lava to over
    /// the roofs. They begin at every height, so the air is never empty.
    fn rise(
        &mut self,
        world: &mut World,
        eye: Vec3,
        rate: f32,
        lava_m: f32,
        on_lava: impl Fn(f32, f32) -> bool,
    ) -> EngineResult<()> {
        let here = [eye.x, eye.z].map(|v| (v / SQUARE_M).floor() as i32);
        let near = |c: &[i32; 2]| (0..2).all(|k| (c[k] - here[k]).abs() <= SQUARES);
        for (_, id) in self.sparks.extract_if(.., |(c, _)| !near(c)) {
            world.particles_mut().stop(id)?;
        }
        for i in -SQUARES..=SQUARES {
            for j in -SQUARES..=SQUARES {
                let c = [here[0] + i, here[1] + j];
                let mid = c.map(|k| (k as f32 + 0.5) * SQUARE_M);
                if self.sparks.iter().any(|(s, _)| *s == c) || !on_lava(mid[0], mid[1]) {
                    continue;
                }
                let up = ParticleEmitter::embers(Vec3::new(mid[0], lava_m + RISE_M * 0.5, mid[1]), 1.)
                    .with_silhouette(ParticleSilhouette::SparkStreak)
                    .with_rate(rate)
                    .with_spread(Vec3::new(SQUARE_M * 0.5, RISE_M * 0.5, SQUARE_M * 0.5))
                    .with_velocity(Vec3::Y * 9.)
                    .with_velocity_jitter(Vec3::new(1.2, 4., 1.2))
                    .with_acceleration(Vec3::Y * 0.5)
                    .with_drag(0.)
                    .with_lifetime(4.5)
                    .with_size(0.32)
                    .with_velocity_stretch(0.14)
                    .with_color(rgb(255, 205, 104))
                    .with_secondary_color(rgb(255, 142, 40));
                self.sparks.push((c, world.particles_mut().start(up)?));
            }
        }
        Ok(())
    }

    fn quench(&mut self, world: &mut World) {
        let ids: Vec<EmitterId> = self.sparks.drain(..).map(|s| s.1).collect();
        world.particles_mut().stop_all(&ids);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every realm of the game has a sky, and Engine takes its air.
    #[test]
    fn every_realm_has_a_sky_of_its_own() {
        let data = solvane_base::repo::data();
        let realms = Realms::load(&data.join("looks/realms.json")).unwrap();
        for look in realms.looks.values() {
            look.air().validate().unwrap();
        }
        let w = solvane_areas::dungeon::Warren::load(&data.join("dungeons"), "veil_of_flame").unwrap();
        assert!(w.realm().is_some() && realms.looks.contains_key(w.id()));
    }
}

/// Where a hand of the one who holds the door is, arms held out to the
/// chains: -1 the right one, 1 the left.
pub fn hand(keeper: RingEnd, side: f32) -> Vec3 {
    let turn = Quat::from_rotation_y(keeper.yaw_deg.to_radians());
    Vec3::from_array(keeper.at) + turn * Vec3::new(side * 0.56, 1.2, 0.17)
}

/// Those who hold the realms' doors, and where each stands.
pub fn keepers<'a>(dungeons: &'a [Arc<Warren>], book: &'a QuestBook) -> impl Iterator<Item = (&'a Person, RingEnd)> {
    dungeons.iter().filter_map(|w| Some((w.id(), w.realm()?.keeper))).flat_map(|(id, end)| {
        book.people_of(id).filter(|p| p.realm().is_some()).map(move |p| (p, end))
    })
}
