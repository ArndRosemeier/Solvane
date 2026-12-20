//! A local reading session, one volume per floor. The answers are baked on
//! the town worker. A turn of the page changes only which leaf is visible.
use super::*;

const SPACING: f32 = 1.69;
const TOPICS: [&str; 3] = ["The Low Roads", "Fire and Ice", "Beyond the Pass"];

pub(in crate::towns::landmarks) struct Desk {
    keeper: keeper::Keeper,
    seat: Place,
    books: Vec<(Place, Vec<PreparedMesh>)>,
}

pub(in crate::towns) struct Reader {
    historian: EntityId,
    volumes: Vec<Volume>,
}
struct Volume {
    at: Place,
    leaves: Vec<EntityId>,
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
        self.solid(frame(v(0., 1.1, 0.87), 0.), v(0.56, 1.1, 0.48));
        self.f
            .enamel
            .add_box(v(0., 0.59, 0.88), v(1., 1.18, 0.88), wood)?;
        self.f
            .enamel
            .add_box(v(0., 1.11, 0.44), v(1., 2.22, 0.12), deep())?;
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
            let msg = format!(
                "{topic}\nAsk me about {}. Use Talk here to read my notes, one page at a time.",
                group[0].title
            );
            let mut leaves = vec![leaf(&msg)?];
            for w in group {
                leaves.push(leaf(&format!("{}\n{}", w.title, w.reply))?);
            }
            books.push((self.place(at), leaves));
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
        let keeper = keeper::Keeper::prepare()?;
        let seat = self.place(frame(v(0., 1.21, 0.91), 0.).with_scale(1.24));
        self.art.archive = Some(Desk {
            keeper,
            seat,
            books,
        });
        Ok(())
    }
}

impl Desk {
    pub(in crate::towns::landmarks) fn spawn(
        self,
        world: &mut World,
        here: &mut Here,
    ) -> EngineResult<Reader> {
        let historian = self.keeper.spawn(world, here, self.seat)?;
        let mut volumes = Vec::new();
        for (at, pages) in self.books {
            let mut leaves = Vec::new();
            for m in pages {
                let id = world.place_prepared(m, at)?;
                here.spawned.panes.push(id);
                world.set_casts_shadow(id, false)?;
                world.set_unseen(id, !leaves.is_empty())?;
                leaves.push(id);
            }
            volumes.push(Volume {
                at,
                leaves,
                open: 0,
            });
        }
        Ok(Reader { historian, volumes })
    }
}

fn distance(at: Place, feet: Vec3) -> Option<f32> {
    let p =
        Mat4::from_rotation_y(-at.yaw_degrees.to_radians()).transform_vector3(feet - at.position);
    (p.x.abs() <= 1.2 && (0.25..2.45).contains(&p.z) && (-1.6..0.25).contains(&p.y))
        .then_some(p.x.abs())
}

impl Reader {
    pub(in crate::towns) fn consult(
        &mut self,
        world: &mut World,
        feet: Vec3,
    ) -> EngineResult<bool> {
        let nearest = self
            .volumes
            .iter_mut()
            .filter_map(|book| Some((distance(book.at, feet)?, book)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, book)) = nearest else {
            return Ok(false);
        };
        world.play_layer(
            self.historian,
            "answer",
            "Talk",
            LayerPlay::once().from_joint("chest").fade(0.22),
        )?;
        let next = (book.open + 1) % book.leaves.len();
        world.set_unseen(book.leaves[book.open], true)?;
        world.set_unseen(book.leaves[next], false)?;
        book.open = next;
        Ok(true)
    }
}
