//! What lies under Thornwall Estate: brick vaults on limestone footings, the
//! family's wine and its secrets, and the briar that grew down through all of
//! it. Every room is furnished in a frame of its own (x across, z along, the
//! origin on the floor of its middle), once, on the land worker.
use super::*;
use blocks::block;
use forms::{arc_line, dimmed, lathe};
use solvane_areas::noise::Rng;
use stand::{Stand, Ways};

mod cellars;
mod cells;
mod crypt;
mod heart;
mod landing;
pub(crate) mod parts;
mod rootwork;
mod still;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn red_brick() -> Color {
    rgb(142, 112, 98)
}
fn limestone() -> Color {
    rgb(188, 182, 168)
}
fn oak() -> Color {
    rgb(126, 98, 72)
}
fn old_iron() -> Color {
    rgb(92, 78, 70)
}
fn bark() -> Color {
    rgb(150, 122, 104)
}
fn heart_red() -> Color {
    rgb(255, 58, 96)
}
fn candle() -> Color {
    rgb(255, 176, 92)
}
/// Daylight that has come a long way down.
/// What the wind and the briar brought in.
fn dead_leaf() -> Color {
    rgb(112, 74, 40)
}

fn daylight() -> Color {
    rgb(158, 198, 236)
}

/// The looks of the one moving shader, as `params[0].x` of the material.
#[derive(Clone, Copy)]
enum Look {
    /// The briar's veins and its heart: they beat.
    Heart,
    /// Light falling through dust.
    Beam,
}

impl Look {
    fn name(self) -> &'static str {
        match self {
            Look::Heart => "briar heart",
            Look::Beam => "briar daylight",
        }
    }
    fn material(self, heart: Vec3) -> CustomMaterial {
        const CODE: &str = include_str!("briar/briar.wgsl");
        let m = CustomMaterial::new(self.name(), CODE)
            .param(0, [self as u32 as f32, 0., 0., 0.])
            .param(1, [heart.x, heart.y, heart.z, 0.]);
        match self {
            Look::Heart => m,
            Look::Beam => m.see_through(),
        }
    }
}

/// The moving shader, to be checked before play.
pub(crate) fn moving() -> CustomMaterial {
    Look::Heart.material(Vec3::ZERO)
}

/// Sheets of light through dust, for any place: `uv.x` runs 0 to 1 across them, `uv.y` along.
pub(super) fn beams(mesh: Mesh, at: Place) -> Live {
    Live { mesh: mesh.prepare(), at, name: Look::Beam.name(), material: Look::Beam.material(Vec3::ZERO) }
}

/// One room being furnished.
struct Room<'a> {
    w: &'a Warren,
    at: Place,
    rng: Rng,
    ways: Ways,
    /// The recesses made so far, and how many fingers each stands proud.
    recesses: Vec<(Vec3, usize)>,
    /// Limestone, iron, oak and cloth.
    m: Casting,
    brick: Mesh,
    bark: Mesh,
    glass: Mesh,
    /// What beats, and what falls through dust.
    veins: Mesh,
    beams: Mesh,
}

impl<'a> Room<'a> {
    fn new(w: &'a Warren, id: &str) -> EngineResult<Self> {
        let Stand { at, rng, ways } = Stand::new(w, id)?;
        Ok(Self {
            ways,
            ..Self::at(w, at, rng)
        })
    }

    fn at(w: &'a Warren, at: Place, rng: Rng) -> Self {
        Self {
            w,
            at,
            rng,
            ways: Ways::default(),
            recesses: vec![],
            m: Casting::default(),
            brick: Mesh::new(),
            bark: Mesh::new(),
            glass: Mesh::new(),
            veins: Mesh::new(),
            beams: Mesh::new(),
        }
    }

    /// One brick or one dressed stone: `half` along each of `axes`.
    fn lay(&mut self, p: Vec3, axes: [Vec3; 3], half: Vec3, brick: bool, shade: f32) -> EngineResult<()> {
        if brick {
            return add_turned_box(&mut self.brick, p, axes, half, dimmed(red_brick(), shade));
        }
        let c = dimmed(limestone(), shade);
        block(&mut self.m.stone, p, axes, half, 0.035, &mut self.rng, c)
    }

    fn world(&self, p: Vec3) -> Vec3 {
        self.at.to_matrix().transform_point3(p)
    }

    /// How far it is from `from` to the rock along `to`, at most `most`.
    fn reach(&self, from: Vec3, to: Vec3, most: f32) -> f32 {
        const STEP: f32 = 0.15;
        let (a, d) = (
            self.world(from),
            self.at.to_matrix().transform_vector3(to.normalize()),
        );
        let n = (most / STEP) as usize;
        (1..=n)
            .map(|i| i as f32 * STEP)
            .find(|t| self.w.open((a + d * *t).to_array()) <= 0.)
            .unwrap_or(most)
    }

    /// The floor under `p` as the voxels draw it, in the room's own height.
    fn ground(&self, p: Vec3) -> Option<f32> {
        let q = self.world(p);
        self.w
            .drawn_floor(q.x, q.y, q.z)
            .map(|y| y - self.at.position.y)
            .filter(|y| (y - p.y).abs() < 1.2)
    }

    fn free(&self, p: Vec3, margin: f32) -> bool {
        self.ways.free(p + Y * 0.5, margin)
    }

    fn publish(
        mut self,
        heart: Vec3,
        live: &mut Vec<Live>,
        batches: &mut Batch,
        lamps: &mut Vec<Lamp>,
        solids: &mut Stops,
    ) -> EngineResult<()> {
        for (mesh, look) in [(self.veins, Look::Heart), (self.beams, Look::Beam)] {
            if mesh.face_count() > 0 {
                live.push(Live {
                    mesh: mesh.prepare(),
                    at: self.at,
                    name: look.name(),
                    material: look.material(heart),
                });
            }
        }
        for (mut mesh, stuff) in [
            (self.brick, finish::brick()?),
            (self.bark, finish::bark()?),
        ] {
            if mesh.face_count() > 0 {
                stuff.apply_triplanar(&mut mesh)?;
                batches.push((mesh.prepare(), vec![self.at]));
            }
        }
        if self.glass.face_count() > 0 {
            self.glass.set_surface_material(SurfaceMaterial {
                roughness: 0.16,
                ..Default::default()
            });
            batches.push((self.glass.prepare(), vec![self.at]));
        }
        if self.m.stone.face_count() > 0 {
            finish::limestone()?.apply_triplanar(&mut self.m.stone)?;
        }
        if self.m.bronze.face_count() > 0 {
            finish::pitted_iron()?.apply_triplanar(&mut self.m.bronze)?;
            self.m.bronze.set_surface_material(SurfaceMaterial {
                metallic: 0.45,
                roughness: 0.74,
                ..Default::default()
            });
        }
        if self.m.enamel.face_count() > 0 {
            finish::oak()?.apply_triplanar(&mut self.m.enamel)?;
        }
        self.m.publish(vec![self.at], batches, lamps, solids)
    }
}

pub(in crate::dungeon) fn prepare(
    w: &Warren,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<Vec<Live>> {
    let heart = heart::beating(w)?;
    let mut live = vec![];
    type Build = fn(&mut Room) -> EngineResult<()>;
    let rooms: [(&str, Build); 10] = [
        ("wine_cellar", cellars::wine_cellar),
        ("bottle_store", cellars::bottle_store),
        ("still_room", still::still_room),
        ("boat_cellar", landing::boat_cellar),
        ("cells", cells::cells),
        ("root_cellar", rootwork::root_cellar),
        ("well_house", rootwork::well_house),
        ("crypt", crypt::crypt),
        ("ossuary", crypt::ossuary),
        ("heart", heart::heart),
    ];
    for (id, build) in rooms {
        let mut room = Room::new(w, id)?;
        build(&mut room)?;
        room.publish(heart, &mut live, batches, lamps, solids)?;
    }
    for run in stand::runs(w, 6.5) {
        let o = run.origin;
        let mut room = Room::at(w, Place::new(o.x, o.y, o.z), Rng::new(run.seed));
        rootwork::passage(&mut room, &run)?;
        room.publish(heart, &mut live, batches, lamps, solids)?;
    }
    Ok(live)
}

#[test]
fn the_briar_and_the_daylight_are_valid() {
    for look in [Look::Heart, Look::Beam] {
        look.material(Vec3::ZERO).check().unwrap();
    }
}
