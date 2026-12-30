//! Lit candles: a flame on every wick, and by night a small warm light.
use super::super::*;
use super::make;
use engine::lamps::LampId;

/// Where the flames of a candelabrum stand over its foot; a candlestick has one.
const BRANCHES: [Vec3; 5] = [Vec3::new(0., 0.516, 0.), Vec3::new(0.135, 0.441, 0.), Vec3::new(-0.135, 0.441, 0.), Vec3::new(0., 0.441, 0.135), Vec3::new(0., 0.441, -0.135)];
const STICK: [Vec3; 1] = [Vec3::new(0.001, 0.357, 0.)];
/// Farther off nobody misses its light.
const LIT_M: f32 = 32.;

pub(in super::super) struct Candle {
    lamp: Lamp,
    id: Option<LampId>,
}

impl Candle {
    /// Sets the model `name` at `foot`, lit.
    pub fn new(cast: &mut Cast, name: &str, foot: Vec3, scale: f32) -> EngineResult<Self> {
        let at = |p: Vec3| Place::new(p.x, p.y, p.z).with_scale(scale);
        cast.add(prop(name)?.prepare(), at(foot));
        let wicks: &[Vec3] = if name == "palace_candelabrum" { &BRANCHES } else { &STICK };
        for wick in wicks {
            cast.add(flame()?, at(foot + *wick * scale));
        }
        let power = 1.1 + 0.4 * wicks.len() as f32;
        let over = foot + (wicks[0] + Y * 0.12) * scale;
        Ok(Self { lamp: Lamp::point(over, rgb(255, 184, 104), power, 7.).flicker(0.2), id: None })
    }

    pub fn step(&mut self, world: &mut World, see: &Seen<'_>) -> EngineResult<()> {
        let on = see.daylight < 0.5 && see.eye.distance_squared(self.lamp.position) < LIT_M * LIT_M;
        match (on, self.id) {
            (true, None) => self.id = Some(world.add_lamp(self.lamp)?),
            (false, Some(_)) => self.leave(world),
            _ => {}
        }
        Ok(())
    }

    pub fn leave(&mut self, world: &mut World) {
        if let Some(id) = self.id.take() {
            world.remove_lamp(id);
        }
    }
}

fn flame() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    make::turned(&mut m, Vec3::ZERO, &[(0., 0.), (0.0062, 0.006), (0.0082, 0.014), (0.0058, 0.028), (0.0024, 0.041), (0., 0.052)], 10, rgb(255, 196, 92))?;
    m.smooth_normals(80.);
    m.set_surface_material(SurfaceMaterial { roughness: 1., emission: 5., ..Default::default() });
    Ok(m.prepare())
}
