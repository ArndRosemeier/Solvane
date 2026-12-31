//! What a dungeon keeps its treasure in, by [`ChestLook`]: a body and what opens
//! it, made on the land worker, each a little different from the next of its kind.
//! The iron-bound trunk is a shared model and is not made here.
//!
//! Everything is made about the middle of its foot, its front to +Z.
use super::{collider_stand, leaves::hung, Motion};
use crate::dungeon::landmarks::forms::{boss, dimmed, hoop, lathe, root, skinned};
use crate::dungeon::landmarks::hewn::{block, stone_of, Cut, Dress};
use crate::dungeon::weather;
use engine::prelude::*;
use solvane_areas::dungeon::ChestLook;
use solvane_areas::noise::Rng;
use std::f32::consts::PI;

const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
/// How far a lid goes over.
const OPEN_DEG: f32 = -102.;
/// Sides of half a log.
const HALF_SIDES: usize = 9;
const PLANED: Dress = Dress { chip_m: 0.014, worn: 0.6 };
const HAMMERED: Dress = Dress { chip_m: 0.008, worn: 0.6 };

/// A chest ready to be set down.
#[derive(engine_shelf::Keep)]
pub(super) struct Made {
    body: Vec<PreparedMesh>,
    lid: Vec<PreparedMesh>,
    /// Its lid shut and open, in the chest's own frame.
    lies: [Place; 2],
    /// Half the box that stops a body.
    pub half: Vec3,
}

/// Half the size of the trunk's box.
pub(super) const TRUNK_HALF: Vec3 = Vec3::new(0.463, 0.22, 0.284);

/// Half the size of the box of the find called `id`.
#[cfg(test)]
pub(in crate::dungeon) fn half_of(look: ChestLook, id: &str) -> EngineResult<Vec3> {
    Ok(Made::of(look, id)?.map_or(TRUNK_HALF, |made| made.half))
}

impl Made {
    /// The one that stands where the fixture `id` is: always the same for the same name.
    pub fn of(look: ChestLook, id: &str) -> EngineResult<Option<Self>> {
        Self::make(look, solvane_base::rng::name_hash(0, id))
    }

    /// None for the trunk, which every dungeon shares.
    pub fn make(look: ChestLook, seed: u64) -> EngineResult<Option<Self>> {
        if look == ChestLook::Trunk {
            return Ok(None);
        }
        let mut j = Joiner { rng: Rng::new(seed), body: Parts::default(), lid: Parts::default() };
        let (lies, half) = j.make(look)?;
        Ok(Some(Self { body: j.body.finish()?, lid: j.lid.finish()?, lies, half }))
    }

    /// Set its body down. What is left to mount is its lid.
    pub fn stand(&self, world: &mut World, base: Place) -> EngineResult<()> {
        for mesh in &self.body {
            world.place_prepared(mesh.clone(), base)?;
        }
        collider_stand(world, base, self.half)
    }

    pub fn lids(&self, base: Place) -> impl Iterator<Item = (&PreparedMesh, Motion)> {
        self.lid.iter().map(move |mesh| (mesh, hung(base, Motion::Slide(self.lies))))
    }
}

/// Meshes by what they are made of.
#[derive(Default)]
struct Parts {
    wood: Mesh,
    iron: Mesh,
    stone: Mesh,
    bark: Mesh,
    bronze: Mesh,
    cloth: Mesh,
    /// Pale, new boards.
    pine: Mesh,
    clay: Mesh,
    /// Rope keeps its own colour.
    plain: Mesh,
}

impl Parts {
    fn surfaced(self) -> EngineResult<Vec<Mesh>> {
        let Self { mut wood, mut iron, mut stone, mut bark, mut bronze, mut cloth, mut pine, mut clay, plain } = self;
        for (m, layer, size) in [
            (&mut wood, weather::wood(), 1.1),
            (&mut iron, weather::metal(), 0.9),
            (&mut cloth, weather::canvas(), 0.8),
        ] {
            if m.face_count() > 0 {
                layer.apply_scaled(m, size)?;
            }
        }
        stone_of("limestone", 1.3, &mut stone)?;
        stone_of("bark", 1.1, &mut bark)?;
        stone_of("sawn_pine", 1.4, &mut pine)?;
        stone_of("concord_face", 0.7, &mut clay)?;
        stone_of("relic_bronze", 0.7, &mut bronze)?;
        Ok([wood, iron, stone, bark, bronze, cloth, pine, clay, plain].into_iter().filter(|m| m.face_count() > 0).collect())
    }

    fn finish(self) -> EngineResult<Vec<PreparedMesh>> {
        Ok(self.surfaced()?.into_iter().map(Mesh::prepare).collect())
    }
}

struct Joiner {
    rng: Rng,
    body: Parts,
    lid: Parts,
}

/// A lid on a hinge at the back, `h` over the floor and `d` behind the middle.
fn hinged(h: f32, d: f32) -> [Place; 2] {
    let shut = Place::new(0., h, -d);
    [shut, shut.with_pitch_deg(OPEN_DEG)]
}

impl Joiner {
    fn make(&mut self, look: ChestLook) -> EngineResult<([Place; 2], Vec3)> {
        match look {
            ChestLook::Trunk => Err(EngineError::InvalidValue("the trunk is a model".into())),
            ChestLook::SeaChest => self.sea_chest(),
            ChestLook::Coffer => self.coffer(),
            ChestLook::Strongbox => self.strongbox(),
            ChestLook::Log => self.log(),
            ChestLook::Crate => self.crate_box(),
            ChestLook::Casket => self.casket(),
            ChestLook::Sack => self.sack(),
            ChestLook::Cask => self.cask(),
            ChestLook::Crock => self.crock(),
            ChestLook::Tin => self.tin(),
        }
    }

    fn of(&mut self, c: Color, low: f32, high: f32) -> Color {
        let by = self.rng.range([low, high]);
        dimmed(c, by)
    }

    /// Four walls of boards and a floor: half `w` by `d`, `h` high, `t` thick, in
    /// `rows` rows, narrower at the foot by `flare`.
    fn walls(&mut self, [w, d, h, t]: [f32; 4], rows: usize, flare: f32, gap: f32, dye: Color) -> EngineResult<()> {
        let tall = h / rows as f32;
        for row in 0..rows {
            let y = tall * (row as f32 + 0.5);
            let inset = flare * (1. - (row as f32 + 0.5) / rows as f32);
            for side in [-1., 1.] {
                let out = self.rng.range([-0.003, 0.003]);
                let color = self.of(dye, 0.7, 1.08);
                let front = Vec3::new(w - inset, tall * 0.5 - gap, t * 0.5);
                block(&mut self.body.wood, Vec3::new(0., y, side * (d - inset - t * 0.5 + out)), AXES, front, color, PLANED, &mut self.rng)?;
                let color = self.of(dye, 0.7, 1.08);
                let end = Vec3::new(t * 0.5, tall * 0.5 - gap, d - inset - t - 0.004);
                block(&mut self.body.wood, Vec3::new(side * (w - inset - t * 0.5 - 0.004 + out), y, 0.), AXES, end, color, PLANED, &mut self.rng)?;
            }
        }
        let color = self.of(dye, 0.45, 0.55);
        let floor = Vec3::new(w - flare - t - 0.004, 0.016, d - flare - t - 0.004);
        block(&mut self.body.wood, Vec3::new(0., 0.035, 0.), AXES, floor, color, PLANED, &mut self.rng)
    }

    /// Boards side by side, from the hinge forward.
    fn board_lid(&mut self, [w, d, t]: [f32; 3], boards: usize, askew: f32, dye: Color) -> EngineResult<()> {
        let wide = d * 2. / boards as f32;
        for i in 0..boards {
            let color = self.of(dye, 0.72, 1.1);
            let turn = self.rng.range([-askew, askew]).to_radians();
            let lie = [Vec3::new(turn.cos(), 0., -turn.sin()), Vec3::Y, Vec3::new(turn.sin(), 0., turn.cos())];
            let c = Vec3::new(self.rng.range([-1., 1.]) * askew * 0.006, t * 0.5 + 0.003 + self.rng.range([0., 0.004]), wide * (i as f32 + 0.5));
            let half = Vec3::new(w - self.rng.range([0., 0.012]), t * 0.5, wide * 0.5 - 0.004);
            block(&mut self.lid.wood, c, lie, half, color, PLANED, &mut self.rng)?;
        }
        Ok(())
    }

    /// A hasp on the lid and the ring that it comes down on.
    fn hasp(&mut self, d: f32, h: f32, dye: Color) -> EngineResult<()> {
        let at = Vec3::new(0., -0.045, d * 2. + 0.018);
        block(&mut self.lid.iron, at, AXES, Vec3::new(0.035, 0.075, 0.008), dye, HAMMERED, &mut self.rng)?;
        let plate = Vec3::new(0., h - 0.12, d + 0.006);
        block(&mut self.body.iron, plate, AXES, Vec3::new(0.055, 0.07, 0.006), dimmed(dye, 0.8), HAMMERED, &mut self.rng)?;
        hoop(&mut self.body.iron, plate + Vec3::new(0., -0.03, 0.026), Vec3::X, Vec3::Y, 0.038, 0.013, dimmed(dye, 1.3))
    }

    fn sea_chest(&mut self) -> EngineResult<([Place; 2], Vec3)> {
        let [w, d, h, t] = [0.49, 0.28, 0.4, 0.034];
        let flare = 0.07;
        let dye = self.of(rgb(122, 96, 70), 0.85, 1.1);
        let iron = rgb(104, 92, 84);
        self.walls([w, d, h, t], 4, flare, 0.003, dye)?;
        self.board_lid([w + 0.02, d + 0.01, 0.045], 4, 0., dye)?;
        for x in [-0.3, 0.3] {
            // Two straps over the lid, and down the front as far as they are wide.
            let strap = Vec3::new(0.024, 0.006, d + 0.014);
            block(&mut self.lid.iron, Vec3::new(x, 0.058, d + 0.008), AXES, strap, iron, HAMMERED, &mut self.rng)?;
            for i in 0..4 {
                boss(&mut self.lid.iron, Vec3::new(x, 0.065, 0.07 + 0.145 * i as f32), 0.011, dimmed(iron, 1.4))?;
            }
        }
        self.hasp(d + 0.01, h, iron)?;
        // Beckets of rope at the ends.
        for side in [-1., 1.] {
            let grip: [(Vec3, f32); 5] = std::array::from_fn(|i| {
                let a = PI * i as f32 / 4.;
                (Vec3::new(side * (w + 0.012 + 0.03 * a.sin()), h * 0.68 - 0.1 * a.sin(), 0.11 * a.cos()), 0.014)
            });
            root(&mut self.body.plain, grip, 0.2, rgb(150, 126, 88))?;
            for z in [-0.11, 0.11] {
                boss(&mut self.body.plain, Vec3::new(side * (w + 0.005), h * 0.69, z), 0.026, rgb(140, 116, 80))?;
            }
        }
        Ok((hinged(h, d), Vec3::new(w, (h + 0.05) * 0.5, d)))
    }

    fn crate_box(&mut self) -> EngineResult<([Place; 2], Vec3)> {
        let [w, d, h, t] = [0.44, 0.27, 0.42, 0.024];
        let dye = self.of(rgb(176, 164, 146), 0.62, 0.95);
        self.walls([w, d, h, t], 3, 0., 0.008, dye)?;
        for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            let color = self.of(dye, 0.75, 1.);
            let half = Vec3::new(0.034, h * 0.5 - 0.004, 0.011);
            block(&mut self.body.wood, Vec3::new(x * (w - 0.04), h * 0.5 - 0.002, z * (d + 0.013)), AXES, half, color, PLANED, &mut self.rng)?;
            for y in [0.07, 0.21, 0.35] {
                boss(&mut self.body.iron, Vec3::new(x * (w - 0.04), y, z * (d + 0.024)), 0.007, rgb(90, 80, 72))?;
            }
        }
        self.board_lid([w + 0.015, d + 0.02, 0.02], 4, 1.6, dye)?;
        for x in [-0.3, 0.3] {
            let color = self.of(dye, 0.7, 0.9);
            let batten = Vec3::new(0.034, 0.011, d + 0.006);
            block(&mut self.lid.wood, Vec3::new(x, 0.04, d + 0.02), AXES, batten, color, PLANED, &mut self.rng)?;
        }
        std::mem::swap(&mut self.body.wood, &mut self.body.pine);
        std::mem::swap(&mut self.lid.wood, &mut self.lid.pine);
        Ok((hinged(h, d + 0.02), Vec3::new(w, (h + 0.05) * 0.5, d + 0.02)))
    }

    fn coffer(&mut self) -> EngineResult<([Place; 2], Vec3)> {
        let [w, d, h, t] = [0.48, 0.29, 0.36, 0.085];
        let dye = self.of(rgb(176, 168, 152), 0.75, 1.);
        let dress = Dress { chip_m: 0.03, worn: 0.8 };
        let slab = 0.1;
        for side in [-1., 1.] {
            let color = self.of(dye, 0.85, 1.05);
            block(&mut self.body.stone, Vec3::new(0., h * 0.5, side * (d - t * 0.5)), AXES, Vec3::new(w, h * 0.5, t * 0.5), color, dress, &mut self.rng)?;
            let color = self.of(dye, 0.85, 1.05);
            let end = Vec3::new(t * 0.5, h * 0.5 - 0.004, d - t - 0.003);
            block(&mut self.body.stone, Vec3::new(side * (w - t * 0.5 - 0.006), h * 0.5 - 0.004, 0.), AXES, end, color, dress, &mut self.rng)?;
            // A raised panel on the front and the back.
            for x in [-0.25, 0.25] {
                let c = Vec3::new(x, h * 0.48, side * (d + 0.006));
                let color = self.of(dye, 0.9, 1.1);
                block(&mut self.body.stone, c, AXES, Vec3::new(0.18, h * 0.27, 0.016), color, Dress { chip_m: 0.012, worn: 0.7 }, &mut self.rng)?;
            }
        }
        let floor = Vec3::new(w - t - 0.012, 0.03, d - t - 0.004);
        block(&mut self.body.stone, Vec3::new(0., 0.034, 0.), AXES, floor, dimmed(dye, 0.5), dress, &mut self.rng)?;
        let half = Vec3::new(w + 0.03, slab * 0.5, d + 0.03);
        block(&mut self.lid.stone, Vec3::ZERO, AXES, half, dye, Dress { chip_m: 0.05, worn: 0.95 }, &mut self.rng)?;
        // Nobody hinges a slab: it is pushed off, and leans on the back.
        let shut = Place::new(0., h + slab * 0.5 + 0.004, 0.);
        let open = Place::new(0., 0.315, -d - 0.21).with_pitch_deg(-68.);
        Ok(([shut, open], Vec3::new(w, (h + slab) * 0.5, d + 0.01)))
    }

    fn strongbox(&mut self) -> EngineResult<([Place; 2], Vec3)> {
        let [w, d, h, t] = [0.4, 0.25, 0.33, 0.018];
        let dye = self.of(rgb(176, 160, 150), 0.85, 1.1);
        for side in [-1., 1.] {
            block(&mut self.body.iron, Vec3::new(0., h * 0.5, side * (d - t * 0.5)), AXES, Vec3::new(w, h * 0.5, t * 0.5), dye, HAMMERED, &mut self.rng)?;
            let end = Vec3::new(t * 0.5, h * 0.5 - 0.003, d - t - 0.002);
            block(&mut self.body.iron, Vec3::new(side * (w - t * 0.5 - 0.003), h * 0.5 - 0.003, 0.), AXES, end, dye, HAMMERED, &mut self.rng)?;
            let strip = dimmed(dye, 0.5);
            for (x, wide) in [(-w + 0.03, 0.034), (-0.16, 0.022), (0.16, 0.022), (w - 0.03, 0.034)] {
                let c = Vec3::new(x, h * 0.5 - 0.002, side * (d + 0.006));
                block(&mut self.body.iron, c, AXES, Vec3::new(wide, h * 0.5 - 0.005, 0.009), strip, HAMMERED, &mut self.rng)?;
                for i in 0..4 {
                    boss(&mut self.body.iron, Vec3::new(x, 0.04 + 0.083 * i as f32, side * (d + 0.015)), 0.014, dimmed(dye, 1.3))?;
                }
            }
            for z in [-0.6, 0.6] {
                let c = Vec3::new(side * (w + 0.004), h * 0.5 - 0.004, z * d);
                block(&mut self.body.iron, c, AXES, Vec3::new(0.007, h * 0.5 - 0.007, 0.03), strip, HAMMERED, &mut self.rng)?;
            }
            hoop(&mut self.body.iron, Vec3::new(side * (w + 0.03), h * 0.55, 0.), Vec3::Z, Vec3::Y, 0.055, 0.016, dimmed(dye, 1.2))?;
        }
        block(&mut self.body.iron, Vec3::new(0., 0.03, 0.), AXES, Vec3::new(w - t - 0.006, 0.012, d - t - 0.004), dimmed(dye, 0.4), HAMMERED, &mut self.rng)?;
        // Its lid: a plate with a rim that comes down outside the walls.
        let lip = 0.05;
        block(&mut self.lid.iron, Vec3::new(0., 0.02, d), AXES, Vec3::new(w + 0.018, 0.013, d + 0.018), dye, HAMMERED, &mut self.rng)?;
        for (c, half) in [
            (Vec3::new(0., -0.006, d * 2. + 0.02), Vec3::new(w + 0.024, lip * 0.5, 0.0055)),
            (Vec3::new(w + 0.02, -0.0065, d), Vec3::new(0.0055, lip * 0.5, d + 0.012)),
            (Vec3::new(-w - 0.02, -0.0065, d), Vec3::new(0.0055, lip * 0.5, d + 0.012)),
        ] {
            block(&mut self.lid.iron, c, AXES, half, dimmed(dye, 0.8), HAMMERED, &mut self.rng)?;
        }
        for x in [-0.16, 0.16] {
            block(&mut self.lid.iron, Vec3::new(x, 0.036, d), AXES, Vec3::new(0.022, 0.006, d + 0.012), dimmed(dye, 0.5), HAMMERED, &mut self.rng)?;
        }
        for i in 0..14 {
            let x = (i as f32 / 6.5 - 1.) * (w - 0.02);
            for z in [0.02, d * 2. - 0.01] {
                boss(&mut self.lid.iron, Vec3::new(x, 0.034, z), 0.0095, dimmed(dye, 1.35))?;
            }
        }
        self.hasp(d + 0.012, h, dimmed(dye, 1.15))?;
        Ok((hinged(h, d), Vec3::new(w + 0.02, (h + 0.04) * 0.5, d + 0.02)))
    }

    fn log(&mut self) -> EngineResult<([Place; 2], Vec3)> {
        let long = self.rng.range([0.44, 0.49]);
        let (r, hollow) = (0.255, 0.17);
        let up = r + 0.03;
        let bark = self.of(rgb(140, 158, 160), 0.75, 1.);
        let heart = self.of(rgb(176, 134, 88), 0.8, 1.);
        let knots: Vec<f32> = (0..=HALF_SIDES).map(|_| self.rng.range([0.95, 1.04])).collect();
        half_log(&mut self.body, Vec3::Y * up, long, [r, hollow], -1., [bark, heart], &knots)?;
        // Its hinge is the back edge of the cut.
        half_log(&mut self.lid, Vec3::new(0., 0.006, r), long - 0.004, [r, hollow], 1., [bark, heart], &knots)?;
        for x in [-0.3, 0.3] {
            // Wedged, so that it does not roll.
            for z in [-1., 1.] {
                let color = self.of(heart, 0.6, 0.8);
                let c = Vec3::new(x, 0.035, z * 0.165);
                block(&mut self.body.wood, c, AXES, Vec3::new(0.045, 0.036, 0.06), color, PLANED, &mut self.rng)?;
            }
            let turn = |from: f32, axis: Vec3| -> [(Vec3, f32); 9] {
                std::array::from_fn(|i| {
                    let a = from + PI * i as f32 / 8.;
                    (axis + Vec3::new(x, a.sin() * (r * 1.045), -a.cos() * (r * 1.045)), 0.013)
                })
            };
            root(&mut self.body.plain, turn(PI, Vec3::Y * (up - 0.012)), 0.2, rgb(156, 130, 90))?;
            root(&mut self.lid.plain, turn(0., Vec3::new(0., 0.018, r)), 0.2, rgb(156, 130, 90))?;
        }
        Ok((hinged(up, r), Vec3::new(long, (up + r) * 0.5, r)))
    }

    fn casket(&mut self) -> EngineResult<([Place; 2], Vec3)> {
        let [w, d, foot, h, t] = [0.36, 0.22, 0.07, 0.3, 0.02];
        let dye = self.of(rgb(112, 92, 56), 0.8, 1.05);
        let bright = dimmed(dye, 1.4);
        let mid = (foot + h) * 0.5;
        let half_h = (h - foot) * 0.5;
        for side in [-1., 1.] {
            block(&mut self.body.bronze, Vec3::new(0., mid, side * (d - t * 0.5)), AXES, Vec3::new(w, half_h, t * 0.5), dye, HAMMERED, &mut self.rng)?;
            let end = Vec3::new(t * 0.5, half_h - 0.003, d - t - 0.002);
            block(&mut self.body.bronze, Vec3::new(side * (w - t * 0.5 - 0.003), mid - 0.002, 0.), AXES, end, dye, HAMMERED, &mut self.rng)?;
            for (y, tall) in [(foot + 0.024, 0.018), (h - 0.021, 0.014)] {
                block(&mut self.body.bronze, Vec3::new(0., y, side * (d + 0.006)), AXES, Vec3::new(w + 0.012, tall, 0.01), bright, HAMMERED, &mut self.rng)?;
                block(&mut self.body.bronze, Vec3::new(side * (w + 0.005), y - 0.001, 0.), AXES, Vec3::new(0.009, tall - 0.002, d - 0.006), bright, HAMMERED, &mut self.rng)?;
            }
            // Three rosettes on the long sides.
            for x in [-0.23, 0., 0.23] {
                let c = Vec3::new(x, mid, side * (d + 0.003));
                hoop(&mut self.body.bronze, c, Vec3::X, Vec3::Y, 0.062, 0.012, bright)?;
                for i in 0..6 {
                    let a = PI * i as f32 / 3.;
                    boss(&mut self.body.bronze, c + Vec3::new(a.cos(), a.sin(), 0.) * 0.036, 0.014, bright)?;
                }
                boss(&mut self.body.bronze, c, 0.02, bright)?;
            }
            for z in [-1., 1.] {
                let c = Vec3::new(side * (w - 0.03), 0., z * (d - 0.03));
                lathe(&mut self.body.bronze, c, [Vec3::Y, Vec3::X], &[(0., 0.036, 0.), (0.02, 0.044, 0.), (0.045, 0.026, 0.), (foot + 0.012, 0.036, 0.)], 10, |_| bright)?;
            }
        }
        block(&mut self.body.bronze, Vec3::new(0., foot + 0.014, 0.), AXES, Vec3::new(w - t - 0.005, 0.012, d - t - 0.004), dimmed(dye, 0.4), HAMMERED, &mut self.rng)?;
        // A lid like a roof, hipped at both ends.
        let (rise, over) = (0.13, 0.016);
        let low = [(-w - over, -d - over), (w + over, -d - over), (w + over, d + over), (-w - over, d + over)].map(|(x, z)| Vec3::new(x, 0.004, z + d));
        let high = [(-0.2, -0.03), (0.2, -0.03), (0.2, 0.03), (-0.2, 0.03)].map(|(x, z)| Vec3::new(x, rise, z + d));
        let mut faces = vec![low.to_vec(), vec![high[3], high[2], high[1], high[0]]];
        for i in 0..4 {
            let j = (i + 1) % 4;
            faces.push(vec![low[j], low[i], high[i], high[j]]);
        }
        Cut::of(faces).lay(&mut self.lid.bronze, Vec3::ZERO, AXES, |i| if i < 2 { bright } else { dimmed(dye, 0.92 + 0.05 * i as f32) })?;
        for i in 0..5 {
            boss(&mut self.lid.bronze, Vec3::new(0.1 * (i as f32 - 2.), rise + 0.008, d), 0.018, bright)?;
        }
        self.hasp(d + over, h, rgb(168, 130, 70))?;
        Ok((hinged(h, d), Vec3::new(w + 0.01, (h + rise) * 0.5, d + 0.015)))
    }

    /// Cloth gathered by a cord: `profile` is height, how wide, and how deep its folds
    /// go there. It leans to one side and sags where nothing holds it.
    fn gathered(&mut self, foot: Vec3, lean: Vec3, profile: &[(f32, f32, f32)], dye: Color) -> EngineResult<Mesh> {
        const SIDES: usize = 44;
        let folds: [(f32, f32); 3] = [7., 11., 5.].map(|n| (n, self.rng.range([0., std::f32::consts::TAU])));
        let shade: Vec<f32> = (0..SIDES).map(|_| self.rng.range([0.9, 1.04])).collect();
        let tall = profile.iter().fold(0.01f32, |h, p| h.max(p.0));
        let mut m = Mesh::new();
        skinned(&mut m, [profile.len(), SIDES], |k| dimmed(dye, shade[k]), |i, k| {
            let (h, r, deep) = profile[i];
            let a = std::f32::consts::TAU * k as f32 / SIDES as f32;
            let wave: f32 = folds.iter().map(|(n, from)| (a * n + from + h * 2.).sin()).sum::<f32>() / 3.;
            // Two soft corners stand out at the foot, as on anything sewn from a flat piece.
            let corner = (1. - h / tall).max(0.) * 0.13 * (a * 2. + folds[2].1).cos();
            let r = r * (1. + corner) - deep * (0.5 + wave * 1.4);
            foot + lean * (h / tall).max(0.) + Vec3::new(a.cos() * r, h, a.sin() * r)
        })?;
        m.smooth_normals(32.);
        Ok(m)
    }

    fn sack(&mut self) -> EngineResult<([Place; 2], Vec3)> {
        let big = self.rng.range([0.92, 1.08]);
        let dye = self.of(rgb(168, 152, 124), 0.75, 1.);
        let lean = Vec3::new(self.rng.range([-0.05, 0.05]), 0., 0.02) * big;
        let sized = |p: &[(f32, f32, f32)]| p.iter().map(|(h, w, f)| (h * big, w * big, f * big)).collect::<Vec<_>>();
        let bag = sized(&[(0., 0.2, 0.), (0.02, 0.262, 0.006), (0.08, 0.292, 0.012), (0.16, 0.284, 0.022), (0.25, 0.248, 0.032), (0.32, 0.19, 0.04), (0.37, 0.126, 0.038), (0.392, 0.092, 0.026), (0.375, 0.07, 0.01), (0.2, 0.07, 0.)]);
        self.body.cloth = self.gathered(Vec3::ZERO, lean, &bag, dye)?;
        // The gathered neck is what opens: it falls over the back.
        let back = 0.09 * big;
        let neck = sized(&[(-0.012, 0.088, 0.016), (0.024, 0.056, 0.014), (0.044, 0.052, 0.013), (0.085, 0.084, 0.034), (0.13, 0.122, 0.056), (0.15, 0.128, 0.062), (0.13, 0.09, 0.04), (0.06, 0.03, 0.)]);
        self.lid.cloth = self.gathered(Vec3::Z * back, Vec3::ZERO, &neck, dye)?;
        for y in [0.027, 0.043] {
            hoop(&mut self.lid.plain, Vec3::new(0., y * big, back), Vec3::X, Vec3::Z, 0.06 * big, 0.014, rgb(140, 112, 74))?;
        }
        let mut lies = hinged(0.388 * big, back);
        for at in &mut lies {
            at.position += lean;
        }
        Ok((lies, Vec3::new(0.29, 0.25, 0.29) * big))
    }

    fn cask(&mut self) -> EngineResult<([Place; 2], Vec3)> {
        let h = 0.6;
        let dye = self.of(rgb(140, 104, 68), 0.8, 1.1);
        let shades: Vec<f32> = (0..18).map(|_| self.rng.range([0.72, 1.08])).collect();
        let staves = [(0., 0.215, 0.), (0.09, 0.24, 0.), (0.2, 0.26, 0.), (0.3, 0.267, 0.), (0.4, 0.26, 0.), (0.51, 0.24, 0.), (h, 0.215, 0.), (h, 0.19, 0.), (0.12, 0.2, 0.)];
        lathe(&mut self.body.wood, Vec3::ZERO, [Vec3::Y, Vec3::X], &staves, 18, |k| dimmed(dye, shades[k]))?;
        for (y, r) in [(0.05, 0.231), (0.17, 0.257), (0.43, 0.257), (0.55, 0.231)] {
            hoop(&mut self.body.iron, Vec3::Y * y, Vec3::X, Vec3::Z, r, 0.02, rgb(104, 92, 84))?;
        }
        // Its head: three boards on a round, set in under the rim.
        for i in 0..3 {
            let z = 0.122 * (i as f32 - 1.);
            let color = self.of(dye, 0.8, 1.15);
            let half = Vec3::new(if i == 1 { 0.183 } else { 0.128 }, 0.014, 0.059);
            block(&mut self.lid.wood, Vec3::new(0., 0.0015 * i as f32, z), AXES, half, color, PLANED, &mut self.rng)?;
        }
        let color = self.of(dye, 0.7, 0.8);
        block(&mut self.lid.wood, Vec3::Y * 0.026, AXES, Vec3::new(0.03, 0.012, 0.15), color, PLANED, &mut self.rng)?;
        let shut = Place::new(0., h - 0.035, 0.);
        let open = Place::new(0., 0.19, -0.335).with_pitch_deg(-74.);
        Ok(([shut, open], Vec3::new(0.25, h * 0.5, 0.25)))
    }

    fn crock(&mut self) -> EngineResult<([Place; 2], Vec3)> {
        let clay = self.of(rgb(150, 104, 78), 0.7, 1.);
        let glaze = self.of(rgb(96, 92, 66), 0.7, 1.2);
        let pot = [(0., 0.14, 0.), (0.03, 0.16, 0.), (0.13, 0.215, 0.), (0.24, 0.235, 0.), (0.33, 0.205, 0.), (0.375, 0.15, 0.), (0.39, 0.15, 0.), (0.41, 0.168, 0.), (0.425, 0.16, 0.), (0.42, 0.135, 0.), (0.12, 0.15, 0.)];
        lathe(&mut self.body.clay, Vec3::ZERO, [Vec3::Y, Vec3::X], &pot, 22, |k| dimmed(clay, 0.94 + 0.03 * (k * 5 % 4) as f32))?;
        self.body.clay.smooth_normals(40.);
        // Two ears, and a band of glaze that ran.
        for side in [-1., 1.] {
            let ear: [(Vec3, f32); 5] = std::array::from_fn(|i| {
                let a = PI * i as f32 / 4.;
                (Vec3::new(side * (0.19 + 0.075 * a.sin()), 0.29 + 0.055 * a.cos(), 0.), 0.017)
            });
            root(&mut self.body.clay, ear, 0.1, glaze)?;
        }
        for (y, r) in [(0.275, 0.228), (0.3, 0.219)] {
            hoop(&mut self.body.clay, Vec3::Y * y, Vec3::X, Vec3::Z, r, 0.012, glaze)?;
        }
        let top = [(0., 0.155, 0.), (0.016, 0.172, 0.), (0.03, 0.15, 0.), (0.045, 0.05, 0.), (0.055, 0.026, 0.), (0.075, 0.036, 0.), (0.09, 0.022, 0.)];
        lathe(&mut self.lid.clay, Vec3::ZERO, [Vec3::Y, Vec3::X], &top, 22, |_| glaze)?;
        let shut = Place::new(0., 0.424, 0.);
        let open = Place::new(0., 0.165, -0.32).with_pitch_deg(-66.);
        Ok(([shut, open], Vec3::new(0.22, 0.23, 0.22)))
    }

    fn tin(&mut self) -> EngineResult<([Place; 2], Vec3)> {
        let [w, d, h, t] = [0.23, 0.145, 0.15, 0.01];
        let paint = [rgb(214, 214, 190), rgb(230, 142, 104), rgb(150, 190, 214), rgb(240, 206, 124)];
        let dye = paint[(self.rng.f32() * 3.99) as usize];
        for side in [-1., 1.] {
            block(&mut self.body.iron, Vec3::new(0., h * 0.5, side * (d - t * 0.5)), AXES, Vec3::new(w, h * 0.5, t * 0.5), dye, HAMMERED, &mut self.rng)?;
            let end = Vec3::new(t * 0.5, h * 0.5 - 0.002, d - t - 0.001);
            block(&mut self.body.iron, Vec3::new(side * (w - t * 0.5 - 0.002), h * 0.5 - 0.002, 0.), AXES, end, dye, HAMMERED, &mut self.rng)?;
            // A pressed rib along it.
            block(&mut self.body.iron, Vec3::new(0., h * 0.4, side * (d + 0.002)), AXES, Vec3::new(w - 0.03, 0.012, 0.004), dimmed(dye, 0.8), HAMMERED, &mut self.rng)?;
        }
        block(&mut self.body.iron, Vec3::new(0., 0.012, 0.), AXES, Vec3::new(w - t - 0.003, 0.006, d - t - 0.002), dimmed(dye, 0.4), HAMMERED, &mut self.rng)?;
        let tip = self.rng.range([-1.5, 1.5]).to_radians();
        let lie = [Vec3::new(tip.cos(), tip.sin(), 0.), Vec3::new(-tip.sin(), tip.cos(), 0.), Vec3::Z];
        block(&mut self.lid.iron, Vec3::new(0., 0.016, d), lie, Vec3::new(w + 0.007, 0.016, d + 0.007), dimmed(dye, 0.9), HAMMERED, &mut self.rng)?;
        let grip: [(Vec3, f32); 5] = std::array::from_fn(|i| {
            let a = PI * i as f32 / 4.;
            (Vec3::new(0.07 * a.cos(), 0.028 + 0.038 * a.sin(), d), 0.006)
        });
        root(&mut self.lid.iron, grip, 0., rgb(110, 100, 92))?;
        let latch = Vec3::new(0., -0.008, d * 2. + 0.012);
        block(&mut self.lid.iron, latch, AXES, Vec3::new(0.018, 0.026, 0.004), rgb(120, 108, 96), HAMMERED, &mut self.rng)?;
        Ok((hinged(h, d), Vec3::new(w, (h + 0.03) * 0.5, d)))
    }
}

/// The half of a hollowed log along X that lies `way` (1 up, -1 down) of its axis.
fn half_log(to: &mut Parts, axis: Vec3, long: f32, [out, within]: [f32; 2], way: f32, [bark, heart]: [Color; 2], knots: &[f32]) -> EngineResult<()> {
    let at = |x: f32, r: f32, i: usize| {
        let a = PI * i as f32 / HALF_SIDES as f32;
        // (The cut edges of both halves lie on each other.)
        let r = if r == out && i > 0 && i < HALF_SIDES { r * knots[i] } else { r };
        axis + Vec3::new(x, way * r * a.sin(), -r * a.cos())
    };
    let quad = |m: &mut Mesh, p: [Vec3; 4], n: Vec3, dye: Color| -> EngineResult<()> {
        let turned = (p[1] - p[0]).cross(p[2] - p[0]).dot(n) < 0.;
        let ids = p.map(|p| m.add_point(p));
        let [a, b, c, d] = ids;
        let ids = [a?, b?, c?, d?];
        for id in ids {
            m.set_point_color(id, dye)?;
        }
        let [a, b, c, d] = ids;
        if turned {
            m.add_quad(d, c, b, a)
        } else {
            m.add_quad(a, b, c, d)
        }
    };
    // The hollow ends short of the log's own ends.
    let inner = long - 0.07;
    for i in 0..HALF_SIDES {
        let n = (at(0., out, i) + at(0., out, i + 1)) * 0.5 - axis;
        let shade = dimmed(bark, 0.88 + 0.06 * (i * 5 % 3) as f32);
        quad(&mut to.bark, [at(-long, out, i), at(long, out, i), at(long, out, i + 1), at(-long, out, i + 1)], n, shade)?;
        quad(&mut to.wood, [at(-inner, within, i), at(inner, within, i), at(inner, within, i + 1), at(-inner, within, i + 1)], -n, dimmed(heart, 0.6))?;
        for s in [-1., 1.] {
            let mid = |x: f32| axis + Vec3::X * x;
            let ends = [(s * long, out, Vec3::X * s, 1.), (s * inner, within, Vec3::X * -s, 0.55)];
            for (x, r, n, light) in ends {
                let p = [mid(x), at(x, r, i), at(x, r, i + 1)];
                let turned = (p[1] - p[0]).cross(p[2] - p[0]).dot(n) < 0.;
                let ids = p.map(|p| to.wood.add_point(p));
                let [a, b, c] = ids;
                let [a, b, c] = [a?, b?, c?];
                for id in [a, b, c] {
                    to.wood.set_point_color(id, dimmed(heart, light))?;
                }
                if turned {
                    to.wood.add_triangle(a, c, b)?;
                } else {
                    to.wood.add_triangle(a, b, c)?;
                }
            }
        }
    }
    // The sawn face round the hollow.
    let face = Vec3::Y * -way;
    for s in [-1., 1.] {
        let p = |x: f32, z: f32| axis + Vec3::new(x, 0., z);
        quad(&mut to.wood, [p(-long, s * within), p(long, s * within), p(long, s * out), p(-long, s * out)], face, heart)?;
        quad(&mut to.wood, [p(s * inner, -within), p(s * long, -within), p(s * long, within), p(s * inner, within)], face, heart)?;
    }
    Ok(())
}

/// Everything that is made here.
const ALL: [ChestLook; 10] = [
    ChestLook::SeaChest,
    ChestLook::Coffer,
    ChestLook::Strongbox,
    ChestLook::Log,
    ChestLook::Crate,
    ChestLook::Casket,
    ChestLook::Sack,
    ChestLook::Cask,
    ChestLook::Crock,
    ChestLook::Tin,
];

/// All of them shut, and open in a second row before those, to look at.
pub(crate) fn show(art: &mut crate::towns::landmarks::Art, at: Place) -> EngineResult<()> {
    for (i, look) in ALL.into_iter().enumerate() {
        for (row, z) in [0., 1.7].into_iter().enumerate() {
            let foot = Place { position: at.position + Vec3::new(1.4 * i as f32, 0., z), ..at };
            show_one(art, look, (i * 2 + row) as u64, foot, row == 1)?;
        }
    }
    Ok(())
}

pub(super) fn show_one(art: &mut crate::towns::landmarks::Art, look: ChestLook, seed: u64, foot: Place, open: bool) -> EngineResult<()> {
    let mut j = Joiner { rng: Rng::new(seed), body: Parts::default(), lid: Parts::default() };
    let (lies, _) = j.make(look)?;
    for mesh in j.body.surfaced()? {
        art.add(mesh, foot);
    }
    let lid = hung(foot, Motion::Slide(lies)).at(if open { 1. } else { 0. });
    for mesh in j.lid.surfaced()? {
        art.add(mesh, lid);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bare of their textures: reading those takes longer than all of this. Each kind on a core of its own.
    #[test]
    fn every_chest_looks_out_stands_on_the_floor_and_fills_its_box() {
        use rayon::prelude::*;
        ALL.into_par_iter().for_each(|look| {
            let mut j = Joiner { rng: Rng::new(7), body: Parts::default(), lid: Parts::default() };
            let (lies, half) = j.make(look).unwrap();
            let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
            for (parts, at) in [(j.body, Place::new(0., 0., 0.)), (j.lid, lies[0])] {
                let Parts { wood, iron, stone, bark, bronze, cloth, pine, clay, plain } = parts;
                for (name, m) in [("wood", wood), ("iron", iron), ("stone", stone), ("bark", bark), ("bronze", bronze), ("cloth", cloth), ("pine", pine), ("clay", clay), ("plain", plain)] {
                    if m.face_count() == 0 {
                        continue;
                    }
                    let inside = engine::inside_out::find(&m.build());
                    assert!(inside.is_empty(), "{look:?} {name}: {inside:?}");
                    let (a, b) = m.bounds().unwrap();
                    low = low.min(a + at.position);
                    high = high.max(b + at.position);
                }
            }
            assert!(low.y.abs() < 0.02, "{look:?} stands at {}", low.y);
            assert!((high.y - half.y * 2.).abs() < 0.09, "{look:?} is {} m high and its box {}", high.y, half.y * 2.);
            assert!(high.x - half.x < 0.1 && high.z - half.z < 0.08, "{look:?} sticks out of its box: {high}, {half}");
        });
    }

    /// Every treasure of the game's dungeons lay in the same iron-bound trunk once.
    #[test]
    fn no_dungeon_keeps_its_treasure_in_one_kind_of_box() {
        let dir = solvane_base::repo::data().join("dungeons");
        let mut all = std::collections::BTreeMap::<String, usize>::new();
        for file in std::fs::read_dir(dir).unwrap() {
            let path = file.unwrap().path();
            let w: serde_json::Value = solvane_base::files::read_json(&path).unwrap();
            let kept: Vec<String> = (w["fittings"].as_array().into_iter().flatten())
                .filter(|f| f["kind"] == "cache")
                .map(|f| f["look"].as_str().unwrap().to_string())
                .collect();
            for look in &kept {
                *all.entry(look.clone()).or_default() += 1;
                let same = kept.iter().filter(|l| *l == look).count();
                assert!(same == 1 || same * 3 <= kept.len(), "{path:?}: {same} of {} caches are a {look}", kept.len());
            }
        }
        let total: usize = all.values().sum();
        for (look, n) in &all {
            assert!(n * 5 <= total, "{n} of {total} caches are a {look}");
        }
    }

    #[test]
    #[ignore = "slow: compares every face of every chest with its neighbours"]
    fn no_chest_flickers() {
        for look in ALL {
            for seed in [1, 2, 3] {
                let mut j = Joiner { rng: Rng::new(seed), body: Parts::default(), lid: Parts::default() };
                let (lies, _) = j.make(look).unwrap();
                let mut scan = engine::zfight::ZFightCheck::new();
                for (what, parts, at) in [("body", j.body, Place::new(0., 0., 0.)), ("lid", j.lid, lies[0])] {
                    for (i, m) in parts.surfaced().unwrap().into_iter().enumerate() {
                        scan.add(format!("{look:?} {seed} {what} {i}"), &m, at);
                    }
                }
                scan.run().assert_clean();
            }
        }
    }
}
