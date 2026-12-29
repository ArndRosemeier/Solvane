//! A local reading session, one volume per floor. The answers are baked on
//! the town worker. A turn of the page changes only which leaf is visible.
use super::*;

const SPACING: f32 = 1.69;
const TOPICS: [&str; 3] = ["The Low Roads", "Fire and Ice", "Beyond the Pass"];

// The actor's foot plane, relative to the raised gallery floor.
pub(super) const SEAT: Vec3 = Vec3::new(0., 0.83, 0.73);

#[derive(engine_shelf::Keep)]
struct Book {
    at: Place,
    pages: Vec<(String, PreparedMesh)>,
}
#[derive(engine_shelf::Keep)]
pub(in crate::towns::landmarks) struct Desk {
    books: Vec<Book>,
}

pub(in crate::towns) struct Reader {
    volumes: Vec<Volume>,
}
struct Volume {
    leaves: Vec<(String, EntityId)>,
    open: usize,
}

fn leaf(text: &str) -> EngineResult<PreparedMesh> {
    let mut m = Inscription::new(SignFont::Calligraphy, 1.48, 0.88)
        .paragraph()
        .painted(text, rgb(48, 20, 7), rgb(253, 222, 167))?;
    m.set_surface_material(SurfaceMaterial {
        emission: 0.08,
        roughness: 0.93,
        ..SurfaceMaterial::DEFAULT
    });
    Ok(m.prepare())
}

impl Hall<'_> {
    pub(super) fn desk(&mut self, works: &[collection::Work]) -> EngineResult<()> {
        let wood = rgb(103, 46, 26);
        for (y, width, depth, thick, c) in [
            (0.44, 4.94, 1., 0.88, wood),
            (0.14, 5.08, 1.12, 0.14, brass()),
            (0.85, 5.29, 1.24, 0.12, wood),
            (0.76, 5.21, 1.2, 0.045, brass()),
        ] {
            self.f
                .enamel
                .add_box(v(0., y, 1.87), v(width, thick, depth), c)?;
        }
        self.solid(frame(v(0., 0.59, 1.9), 0.), v(2.64, 0.59, 0.64));
        self.chair()?;
        let pot = v(2.36, 0.99, 1.42);
        self.f.metal.add_box(pot, v(0.17, 0.16, 0.17), brass())?;
        self.art.add(quill()?, self.place(frame(pot, 0.)));
        let mut books = Vec::new();
        for (i, (topic, group)) in TOPICS.iter().zip(works.chunks_exact(6)).enumerate() {
            let x = (i as f32 - 1.) * SPACING;
            let at = frame(v(x, 1.15, 2.09), 0.).with_pitch_deg(-56.);
            for (shift, size, c) in [
                (0.13, v(1.59, 0.99, 0.082), deep()),
                (0.084, v(1.54, 0.93, 0.08), brass()),
                (0.042, v(1.5, 0.9, 0.071), cream()),
            ] {
                let t = at.to_matrix() * Mat4::from_translation(v(0., -size.y * 0.5, -shift));
                add_box(&mut self.f.enamel, &t, size, c)?;
            }
            let msg = format!("{topic}\nAsk Tivik about the paintings on this floor.");
            let mut pages = vec![(topic.to_lowercase(), leaf(&msg)?)];
            for w in group {
                let text = format!("{}\n{}", w.title, w.caption);
                pages.push((w.title.to_lowercase(), leaf(&text)?));
            }
            books.push(Book {
                at: self.place(at),
                pages,
            });
        }
        let name = Inscription::new(SignFont::Noble, 3.98, 0.34).raised(
            "Tivik   The Historian",
            0.028,
            brass(),
        )?;
        self.art.levels(
            vec![(name, collection::WORK_REACH)],
            self.place(frame(v(0., 0.49, 2.38), 0.)),
        );
        self.lamp(v(0., 3.2, 3.4), 7., 9.);
        self.art.archive = Some(Desk { books });
        Ok(())
    }

    fn chair(&mut self) -> EngineResult<()> {
        let wood = rgb(103, 46, 26);
        // On the town goblin rig the seated hip is 26 cm above the soles.
        let seat = SEAT + UP * 0.20 - Vec3::Z * 0.055;
        let z = SEAT.z;
        let top = seat.y + 0.32;
        self.solid(frame(v(0., top / 2., z), 0.), v(0.44, top / 2., 0.48));
        for (centre, size, dye) in [
            (v(0., SEAT.y / 2., z), v(0.84, SEAT.y, 0.94), wood),
            (v(0., SEAT.y - 0.04, z), v(0.86, 0.05, 0.96), brass()),
            (seat - UP * 0.14, v(0.58, 0.2, 0.29), wood),
            (seat - UP * 0.04, v(0.62, 0.08, 0.34), deep()),
            (v(0., (top + 0.02) / 2., z - 0.28), v(0.67, top - 0.02, 0.1), deep()),
            (v(0., top, z - 0.28), v(0.73, 0.04, 0.12), brass()),
        ] {
            self.f.enamel.add_box(centre, size, dye)?;
        }
        Ok(())
    }
}

impl Desk {
    pub(in crate::towns::landmarks) fn spawn(
        self,
        world: &mut World,
        here: &mut Here,
    ) -> EngineResult<Reader> {
        let mut volumes = Vec::new();
        for Book { at, pages } in self.books {
            let mut leaves = Vec::new();
            for (topic, m) in pages {
                let id = world.place_prepared(m, at)?;
                here.spawned.panes.push(id);
                world.set_casts_shadow(id, false)?;
                world.set_unseen(id, !leaves.is_empty())?;
                leaves.push((topic, id));
            }
            volumes.push(Volume { leaves, open: 0 });
        }
        Ok(Reader { volumes })
    }
}

impl Reader {
    pub(in crate::towns) fn consult(
        &mut self,
        world: &mut World,
        topic: &str,
    ) -> EngineResult<bool> {
        for book in &mut self.volumes {
            let Some(next) = book.leaves.iter().position(|(key, _)| key == topic) else {
                continue;
            };
            if book.open != next {
                world.set_unseen(book.leaves[book.open].1, true)?;
                world.set_unseen(book.leaves[next].1, false)?;
                book.open = next;
            }
            return Ok(true);
        }
        Ok(false)
    }
}

fn quill() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let shaft = |t: f32| v(0.083 * t * t, 0.06 + t * 0.41, 0.011);
    beam(&mut m, shaft(0.), shaft(0.26), 0.015, brass())?;
    for i in 0..14 {
        let t = i as f32 / 14.;
        let u = t + 1. / 14.;
        beam(&mut m, shaft(t), shaft(u), 0.009, brass())?;
        let edge = |t: f32, s: f32| {
            let w = (PI * t).sin().max(0.).sqrt();
            shaft(t) + v(s * w * 0.054, w * 0.058, w * 0.011)
        };
        for s in [-1., 1.] {
            let points = [shaft(t), edge(t + 0.006, s), edge(u - 0.006, s), shaft(u)];
            for normal in [-Vec3::Z, Vec3::Z] {
                quad(
                    &mut m,
                    &Mat4::IDENTITY,
                    points,
                    normal,
                    if s > 0. {
                        rgb(255, 244, 197)
                    } else {
                        rgb(157, 219, 207)
                    },
                )?;
            }
        }
    }
    Ok(m)
}
