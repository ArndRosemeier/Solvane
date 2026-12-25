//! The Hall of the Frost-Thane: furniture for people of five metres, in
//! basalt, black oak and iron. Every room is a casting of its own at the
//! room's middle, so a room out of sight is not drawn.
use super::*;
use blocks::{block, heap, hex};
use engine::texgen::TextureLayer;
use solvane_areas::noise::Rng;

mod halls;
mod works;

fn basalt() -> Color {
    rgb(96, 104, 120)
}
fn dark() -> Color {
    rgb(66, 71, 84)
}
fn oak() -> Color {
    rgb(126, 98, 74)
}
fn steel() -> Color {
    rgb(74, 78, 88)
}
fn bone() -> Color {
    rgb(214, 204, 182)
}
fn rune() -> Color {
    rgb(96, 190, 255)
}
fn fire() -> Color {
    rgb(255, 142, 56)
}
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// What a room's stone, wood and loose heaps are made of.
struct Stuff {
    stone: std::sync::Arc<TextureLayer>,
    timber: std::sync::Arc<TextureLayer>,
    bone: std::sync::Arc<TextureLayer>,
    chips: TextureLayer,
}

/// A room under construction: its casting, its heaps, and the roll of its dice.
struct Room {
    m: Casting,
    /// Loose stuff in the floor's own look.
    loose: Mesh,
    bones: Mesh,
    rng: Rng,
}

pub(in crate::dungeon) fn prepare(
    w: &Warren,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<Vec<super::Bed>> {
    let stuff = Stuff {
        stone: finish::rimed_basalt()?,
        bone: finish::old_bone()?,
        timber: texgen::layer(MedievalLayer::Oak),
        chips: crate::material_assets::layer(crate::land::textures_dir().join("forge_chips"), 3.0)?,
    };
    let mut beds = vec![];
    type Build = fn(&mut Room, &Warren, Place) -> EngineResult<()>;
    let rooms: [(&str, Build); 10] = [
        ("gate_of_skulls", works::gate_of_skulls),
        ("west_bastion", works::bastion),
        ("middle_bastion", works::bastion),
        ("east_bastion", works::bastion),
        ("barracks", works::barracks),
        ("rune_anvil", works::foundry),
        ("runesteel_vault", works::vault),
        ("undercroft", works::undercroft),
        ("mead_hall", halls::mead_hall),
        ("oath_table", halls::oath_table),
    ];
    let mut build =
        |at: Place, seed: u64, build: &dyn Fn(&mut Room) -> EngineResult<()>| -> EngineResult<()> {
            let mut room = Room {
                m: Casting::default(),
                loose: Mesh::new(),
                bones: Mesh::new(),
                rng: Rng::new(w.file().seed ^ seed),
            };
            build(&mut room)?;
            let Room {
                m: mut casting,
                mut loose,
                mut bones,
                ..
            } = room;
            beds.extend(
                casting
                    .beds
                    .iter()
                    .map(|&(p, r)| (at.to_matrix().transform_point3(p), r)),
            );
            if casting.stone.face_count() > 0 {
                stuff.stone.apply_triplanar(&mut casting.stone)?;
            }
            if casting.enamel.face_count() > 0 {
                stuff.timber.apply_triplanar(&mut casting.enamel)?;
            }
            if loose.face_count() > 0 {
                stuff.chips.apply_triplanar(&mut loose)?;
                batches.push((loose.prepare(), vec![at]));
            }
            if bones.face_count() > 0 {
                stuff.bone.apply_triplanar(&mut bones)?;
                batches.push((bones.prepare(), vec![at]));
            }
            casting.publish(vec![at], batches, lamps, solids)
        };
    for (i, (id, make)) in rooms.into_iter().enumerate() {
        let (p, yaw) = w.chamber_spot(id, [0., 0.]).map_err(bad)?;
        let at = Place::new(p[0], p[1], p[2]).with_yaw_deg(yaw);
        build(at, i as u64 + 1, &|room| make(room, w, at))?;
    }
    let (p, yaw) = w.chamber_spot("throne", [0., 0.]).map_err(bad)?;
    build(Place::new(p[0], p[1], p[2]).with_yaw_deg(yaw), 31, &|r| {
        halls::throne(r)
    })?;
    // The gate and the wall walks stand in the world's own axes.
    let yard = Vec3::from_array(w.file().site.yard.at);
    build(Place::new(yard.x, yard.y, yard.z), 32, &|r| {
        works::skull_gate(r)
    })?;
    build(Place::new(yard.x, yard.y, yard.z), 33, &|r| {
        works::ramparts(r, w, yard)
    })?;
    Ok(beds)
}

impl Room {
    /// An iron basket of coals on three legs, `h` to its rim: a fire a giant
    /// feeds with whole logs.
    fn fire_basket(&mut self, foot: Vec3, h: f32, r: f32) -> EngineResult<()> {
        let m = &mut self.m;
        for k in 0..3 {
            let d = Vec2::from_angle(TAU * k as f32 / 3. + 0.4);
            let out = v(d.x, 0., d.y);
            beam(
                &mut m.bronze,
                foot + out * r * 1.25 - Y * 0.3,
                foot + out * r * 0.62 + Y * h * 0.62,
                r * 0.2,
                steel(),
            )?;
            beam(
                &mut m.bronze,
                foot + out * r * 0.62 + Y * h * 0.6,
                foot + out * r * 1.06 + Y * h * 1.08,
                r * 0.16,
                steel(),
            )?;
        }
        let bowl = foot + Y * h * 0.56;
        turned(
            &mut m.bronze,
            bowl,
            [
                (0., r * 0.3, 0.),
                (h * 0.1, r * 0.72, 0.),
                (h * 0.22, r * 0.86, 0.),
                (h * 0.24, r * 0.8, 0.),
                (h * 0.17, r * 0.5, 0.),
            ],
            16,
            steel(),
        )?;
        for (y, wide) in [(h * 0.32, 0.92), (h * 0.44, 1.02)] {
            hoop(
                &mut m.bronze,
                bowl + Y * y,
                X,
                Z,
                r * wide,
                r * 0.13,
                steel(),
            )?;
        }
        for k in 0..9 {
            let d = Vec2::from_angle(TAU * k as f32 / 9.);
            let out = v(d.x, 0., d.y);
            beam(
                &mut m.bronze,
                bowl + out * r * 0.8 + Y * h * 0.2,
                bowl + out * r * 1.04 + Y * h * 0.5,
                r * 0.09,
                steel(),
            )?;
        }
        m.beds.push((bowl + Y * h * 0.3, r * 0.74));
        m.lamps.push((
            bowl + Y * (h * 0.44 + r * 1.2),
            fire(),
            7. * r,
            13. + 5. * r,
        ));
        m.stops
            .push((foot + Y * h * 0.5, v(r * 0.95, h * 0.5, r * 0.95)));
        Ok(())
    }

    /// Angular runes cut into a face at `at`, glowing: `along` runs with the
    /// line, `up` with the staves, `out` away from the stone.
    fn runes(
        &mut self,
        at: Vec3,
        along: Vec3,
        up: Vec3,
        out: Vec3,
        size: f32,
        n: usize,
    ) -> EngineResult<()> {
        for i in 0..n {
            let c = at + along * (size * 1.15 * (i as f32 - (n as f32 - 1.) * 0.5)) + out * 0.03;
            let p = |x: f32, y: f32| c + along * (x * size) + up * (y * size);
            let w = size * 0.1;
            let light = &mut self.m.light;
            beam(light, p(0., -0.5), p(0., 0.5), w, rune())?;
            let arms: &[[f32; 4]] = match (self.rng.f32() * 5.) as usize {
                0 => &[[0., 0.5, 0.32, 0.2], [0., 0.15, 0.32, -0.15]],
                1 => &[[0., 0.5, 0.3, 0.22], [0.3, 0.22, 0., -0.05]],
                2 => &[[-0.3, 0.3, 0.3, -0.1]],
                3 => &[[0., 0.2, 0.3, 0.5], [0., 0.2, -0.3, 0.5]],
                _ => &[[0., -0.2, 0.3, -0.5], [0., 0.5, -0.3, 0.2]],
            };
            for a in arms {
                beam(light, p(a[0], a[1]), p(a[2], a[3]), w, rune())?;
            }
        }
        Ok(())
    }
}
