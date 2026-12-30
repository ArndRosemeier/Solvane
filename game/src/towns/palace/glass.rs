//! Faceted glass, opaque cut edges and independent physical support. All
//! preparation happens on the town worker, including signs and collision.
use super::*;
use crate::dungeon::landmarks::finish;
use crate::towns::{
    canopy,
    landmarks::{Art, TownMaterials},
    Here,
};
use canopy::carving::{self, bend, tapered};
use engine::solids::Solid;
use std::f32::consts::TAU;
mod form;
mod household;
pub(super) mod props;
mod rooms;
mod silhouette;
use form::{block, hoop, jewel, leaf, line, rib, shard, sheet, Form};
use silhouette::glaze;

fn gold() -> Color {
    rgb(204, 155, 88)
}
fn milk() -> Color {
    rgb(154, 189, 206)
}
fn deep() -> Color {
    rgb(34, 45, 70)
}
fn light() -> Color {
    rgb(255, 215, 141)
}
fn vec(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn at(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}
/// Everything still being cut, sorted by the surface it will wear.
#[derive(Default)]
struct Cut {
    /// Milk glass, engraved.
    stone: Form,
    /// The floors' tiles.
    floor: Form,
    wood: Form,
    cloth: Form,
    /// Etched panels with a fire behind them.
    amber: Form,
    metal: Form,
    panes: Form,
    glow: Form,
    /// The crowns of light round the wells, and the light in them.
    crowns: Mesh,
    veils: Mesh,
    signs: Vec<(Mesh, Place)>,
    /// Carpets and paintings by their picture.
    pictures: BTreeMap<&'static str, Form>,
    props: props::Props,
    /// Where a lamp shines, how strongly and how far.
    lamps: Vec<(Vec3, f32, f32)>,
    boxes: Vec<(Place, Vec3)>,
    /// The middle of what is being glazed: the outside is away from it.
    heart: Vec3,
}

/// One surface of a part of the house at its distances (`form`).
#[derive(engine_shelf::Keep)]
struct Cell {
    levels: Vec<(PreparedMesh, f32)>,
    place: Place,
    /// Thick enough for its shadow to reach the town.
    shades: bool,
}

impl Cell {
    /// `cells` ready to draw, off the owner's thread.
    fn ready(
        origin: Vec3,
        cells: Vec<(Vec3, Vec<(Mesh, f32)>)>,
        shades: bool,
    ) -> EngineResult<Vec<Self>> {
        build_all(&cells, |(middle, levels)| {
            Ok(Self {
                levels: (levels.iter())
                    .map(|(m, end)| (m.clone().prepare(), *end))
                    .collect(),
                place: at(origin + *middle),
                shades,
            })
        })
    }

    fn spawn(self, world: &mut World, glass: Option<CustomMaterialId>) -> EngineResult<LodId> {
        let id = world.spawn_lod_prepared(self.levels)?;
        world.set_lod_places(id, &[self.place])?;
        world.set_lod_detail_unload(id, true)?;
        for (i, level) in world.lod_levels(id)?.into_iter().enumerate() {
            world.set_exterior(level, true)?;
            if let Some(look) = glass {
                world.set_custom_material(level, look)?;
            }
            if glass.is_some() || (i > 0 && !self.shades) {
                world.set_casts_shadow(level, false)?;
            }
        }
        Ok(id)
    }
}

/// Mutate only via Build::prepare and Build::spawn_some.
#[derive(engine_shelf::Keep)]
pub(in crate::towns) struct Build {
    origin: Place,
    boxes: Vec<(Place, Vec3)>,
    shell: Vec<Cell>,
    /// Signs, the arch's frame and the crowns of the wells.
    opaque: Vec<(PreparedMesh, Place)>,
    glass: Vec<Cell>,
    veils: Option<PreparedMesh>,
    /// What carries a walker up the arch and round Ada's room, and whether
    /// it is seen: her own floors lie on it (`ada_room`).
    arch: Vec<(PreparedMesh, Place, bool)>,
    lamps: Vec<(Vec3, f32, f32)>,
    props: Vec<props::Set>,
}

impl Build {
    pub(in crate::towns) fn prepare(h: &Palace) -> EngineResult<Self> {
        let mut cut = Cut {
            // Each part of the glass is sorted by itself.
            panes: Form::split(Vec3::splat(22.)),
            ..Cut::default()
        };
        for (&key, d) in &h.decks {
            cut.deck(d, h.source.rooms.get(key).map(String::as_str), key)?;
        }
        for f in &h.walks {
            cut.stair(f)?;
        }
        for w in &h.wells {
            canopy::wells::column(w, h.origin, &mut cut.crowns, &mut cut.veils)?;
        }
        cut.great_rings(h.decks["crown"].center)?;
        cut.stair_hall(h)?;
        cut.indoors();
        cut.furnish(h)?;
        cut.household(h)?;
        let shell = cut.surfaced(h.origin)?;
        let glow = std::mem::take(&mut cut.glow).finish(&form::ENDS, shine)?;
        let glow = Cell::ready(h.origin, glow, false)?;
        let mut opaque: Vec<_> = (cut.signs.into_iter())
            .map(|(m, mut place)| {
                place.position += h.origin;
                (m.prepare(), place)
            })
            .collect();
        let (props, bodies) = cut.props.finish(h.origin)?;
        cut.boxes.extend(bodies);
        for (p, _) in &mut cut.boxes {
            p.position += h.origin;
        }
        let panes = cut.panes.finish(&form::GLASS_ENDS, |_| Ok(()))?;
        let mut glass = Cell::ready(h.origin, panes, false)?;
        let span = h.arch();
        let (deck, frame, panes) = span.parts()?;
        let place = span.place();
        opaque.extend(frame.into_iter().map(|m| (m, place)));
        glass.extend(panes.into_iter().map(|m| Cell {
            levels: vec![(m, f32::INFINITY)],
            place,
            shades: false,
        }));
        cut.boxes.extend(span.barriers());
        // (Light stops nobody: a well wears a crown of it.)
        let drawn: Vec<_> = (opaque.iter().map(|(m, place)| (m, *place)))
            .chain(shell.iter().map(|c| (&c.levels[0].0, c.place)))
            .collect();
        let trim = h.close_gaps(&drawn, &cut.boxes)?;
        cut.boxes.extend(trim);
        shine(&mut cut.crowns)?;
        opaque.extend(
            (cut.crowns.spatial_parts(48., 0.).into_iter())
                .map(|(p, part, _)| (part.prepare(), at(h.origin + p))),
        );
        let shell = shell.into_iter().chain(glow).collect();
        Ok(Self {
            lamps: cut.lamps,
            origin: at(h.origin),
            shell,
            opaque,
            boxes: cut.boxes,
            glass,
            veils: Some(cut.veils.prepare()),
            arch: vec![(deck, place, true), (span.ground()?, at(span.room()), false)],
            props,
        })
    }

    pub(in crate::towns) fn cover(
        &self,
    ) -> impl Iterator<Item = engine::settlement::solids::SolidBox> + '_ {
        Art::boxes(&self.boxes)
    }

    pub(in crate::towns) fn spawn_some(
        &mut self,
        world: &mut World,
        here: &mut Here,
        materials: &mut TownMaterials,
    ) -> EngineResult<bool> {
        if !self.arch.is_empty() {
            for (c, power, range) in self.lamps.drain(..) {
                here.effects.light(
                    world,
                    Lamp::point(self.origin.position + c, light(), power, range).flicker(0.06),
                )?;
            }
            for (m, p, seen) in self.arch.drain(..) {
                let id = world.place_prepared(m, p)?;
                world.add_body(id, Body::fixed().shape(BodyShape::Mesh))?;
                world.set_unseen(id, !seen)?;
                here.spawned.panes.push(id);
            }
        }
        if !self.boxes.is_empty() {
            let mut solids = Vec::new();
            let some = self.boxes.len().saturating_sub(BODIES_A_FRAME);
            for (p, half) in self.boxes.drain(some..) {
                if p.pitch_degrees == 0. {
                    solids.push(Solid::cuboid(p.position, half, p.yaw_degrees));
                } else {
                    here.spawned.solids.push(world.add_collider_box(p, half)?);
                }
            }
            here.spawned.bodies.push(world.add_solids(solids)?);
            return Ok(false);
        }
        if let Some(set) = self.props.pop() {
            here.spawned.sets.push(set.spawn(world)?);
            return Ok(false);
        }
        for _ in 0..8 {
            if let Some((m, p)) = self.opaque.pop() {
                let id = world.place_prepared(m, p)?;
                world.set_exterior(id, true)?;
                here.spawned.panes.push(id);
            } else if let Some(cell) = self.shell.pop() {
                here.spawned.sets.push(cell.spawn(world, None)?);
            } else if let Some(cell) = self.glass.pop() {
                let material = materials.glass(world)?;
                here.spawned.sets.push(cell.spawn(world, Some(material))?);
            } else if let Some(m) = self.veils.take() {
                let id = materials.well_light(world)?;
                here.shine(world, m, self.origin, id)?;
                world.set_passable(*here.spawned.panes.last().unwrap(), true)?;
            } else {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// How many bodies come into the world at a time.
const BODIES_A_FRAME: usize = 500;
/// About how long the boxes along a piece of trim are (m).
const CELL_M: f32 = 0.35;

impl Palace {
    /// Whether `p` lies over a floor or beside one, on its railing, no higher
    /// than someone's head.
    fn within_reach(&self, p: Vec3) -> bool {
        let over = |y: f32| (y..y + 2.25).contains(&p.y);
        let on = |d: &Deck, p: Vec3| over(d.center.y) && d.supports(p.with_y(d.center.y));
        let step = |p: Vec3, k: i32| p - Y * 0.5 * k as f32;
        let up = |w: &Flight, p: Vec3| (0..=4).any(|k| w.floor(step(p, k)).is_some_and(over));
        let mut beside = [Vec3::ZERO, X, -X, Z, -Z].into_iter().map(|d| p + d * 0.5);
        beside.any(|p| self.decks.values().any(|d| on(d, p)) || self.walks.iter().any(|w| up(w, p)))
    }

    /// Bodies for the posts, ribs and brackets that the boxes `laid` by hand
    /// leave open, read off what is drawn, where someone can come to them.
    fn close_gaps(
        &self,
        drawn: &[(&PreparedMesh, Place)],
        laid: &[(Place, Vec3)],
    ) -> EngineResult<Vec<(Place, Vec3)>> {
        use engine::solids::{fit::fit, gaps::Gaps};
        let air = |_: Vec3, _: f32| false;
        let gaps = Gaps::new(laid.iter().copied(), &air);
        let found = build_all(drawn, |(mesh, place)| {
            let mut near = fit(mesh.built(), CELL_M);
            near.retain(|b| {
                let mid = place.to_matrix().transform_point3(b.center) - self.origin;
                let y = |k: f32| mid + Y * b.half.y * k;
                [-1., 0., 1.].into_iter().any(|k| self.within_reach(y(k)))
            });
            Ok(gaps.close(&near, place))
        })?;
        let boxes = found.into_iter().flatten().filter_map(|s| match s {
            Solid::Box {
                center,
                half,
                yaw_deg,
            } => Some((at(center).with_yaw_deg(yaw_deg), half)),
            Solid::Post { .. } => None,
        });
        Ok(boxes.collect())
    }
}

/// How wide a tile of the floors is.
const TILE: f32 = 2.25;
fn tile(d: f32) -> i32 {
    (d / TILE).floor() as i32
}

/// What shines by itself.
fn shine(m: &mut Mesh) -> EngineResult<()> {
    m.set_surface_material(SurfaceMaterial {
        emission: 1.24,
        ..Default::default()
    });
    Ok(())
}

impl Cut {
    /// From here on everything is cut for whoever is inside.
    fn indoors(&mut self) {
        for form in [
            &mut self.stone,
            &mut self.floor,
            &mut self.wood,
            &mut self.cloth,
            &mut self.amber,
            &mut self.metal,
            &mut self.glow,
        ] {
            form.indoors = true;
        }
        self.props.indoors = true;
    }

    /// The meshes in their surfaces.
    fn surfaced(&mut self, origin: Vec3) -> EngineResult<Vec<Cell>> {
        let of = |metallic, roughness| SurfaceMaterial {
            metallic,
            roughness,
            ..Default::default()
        };
        let mut out = Vec::new();
        for (form, surface, layer, shades) in [
            (&mut self.stone, of(0.16, 0.5), finish::etched_glass()?, true),
            (&mut self.floor, of(0.1, 0.44), finish::midnight_glass()?, true),
            (&mut self.wood, of(0., 0.7), finish::walnut()?, true),
            (&mut self.cloth, of(0., 1.), finish::damask()?, true),
            (&mut self.metal, of(0.72, 0.5), finish::gold_leaf()?, false),
        ] {
            let cells = std::mem::take(form).finish(&form::ENDS, |m| {
                m.set_surface_material(surface);
                layer.apply_triplanar(m)
            })?;
            out.extend(Cell::ready(origin, cells, shades)?);
        }
        let layer = crate::material_assets::layer(
            crate::land::textures_dir().join("palace_amber_glass"),
            1.7,
        )?;
        let amber = std::mem::take(&mut self.amber).finish(&form::ENDS, |m| {
            m.set_surface_material(SurfaceMaterial {
                emission: 0.5,
                ..of(0., 0.4)
            });
            layer.apply_triplanar(m)
        })?;
        out.extend(Cell::ready(origin, amber, false)?);
        for (name, form) in std::mem::take(&mut self.pictures) {
            let path = crate::pockets::props_dir().join(format!("palace/pictures/{name}.jpg"));
            let (w, h, rgba) = crate::dojo_room::image_rgba(&path)?;
            let mut hung = Mesh::new();
            hung.set_albedo_rgba(w, h, rgba)?;
            let map = hung.albedo().cloned();
            let cells = form.finish(&form::ENDS, |m| {
                m.set_surface_material(of(0., 0.9));
                map.iter().try_for_each(|map| m.set_albedo_map(map.clone()))
            })?;
            out.extend(Cell::ready(origin, cells, false)?);
        }
        Ok(out)
    }
    fn solid(&mut self, p: Vec3, size: Vec3) {
        self.boxes.push((at(p), size * 0.5));
    }
    /// A floor: the glass that bears it and its tiles, laid out from
    /// `middle` in two tones with gold let into the joints.
    fn slab(&mut self, p: Vec3, span: Vec3, middle: Vec3, tones: [Color; 2]) -> EngineResult<()> {
        let size = span + Y * 0.48;
        self.solid(p - Y * 0.24, size);
        self.stone
            .add_box(p - Y * 0.244, size - vec(0.006, 0.008, 0.006), deep())?;
        let half = span * 0.5 - vec(0.003, 0., 0.003);
        let (lo, hi) = (p - half, p + half);
        let (i0, i1) = (tile(lo.x - middle.x), tile(hi.x - middle.x));
        let (k0, k1) = (tile(lo.z - middle.z), tile(hi.z - middle.z));
        // The corners of `n` tiles by `n` from (i, k) on.
        let field = |i: i32, k: i32, n: i32| {
            let corner = |i: i32, k: i32| middle + vec(i as f32, 0., k as f32) * TILE;
            let a = corner(i, k).max(lo).with_y(p.y);
            let b = corner(i + n, k + n).min(hi).with_y(p.y);
            (b.x - a.x >= 0.001 && b.z - a.z >= 0.001).then_some([a, a.with_z(b.z), b, b.with_z(a.z)])
        };
        // A patch of tiles is one sheet from afar, in the tone between.
        const PATCH: i32 = 8;
        let patch = |i: i32| i.div_euclid(PATCH);
        let [one, two] = tones;
        let mean = Color { r: (one.r + two.r) * 0.5, g: (one.g + two.g) * 0.5, b: (one.b + two.b) * 0.5, a: 1. };
        for i in patch(i0)..=patch(i1) {
            for k in patch(k0)..=patch(k1) {
                let Some(whole) = field(i * PATCH, k * PATCH, PATCH) else { continue };
                let home = (whole[0] + whole[2]) * 0.5;
                let mut far = Mesh::new();
                sheet(&mut far, whole, [[0.; 2]; 4], mean)?;
                self.floor.rough(home, &far)?;
                for (i, k) in (0..PATCH * PATCH).map(|n| (i * PATCH + n / PATCH, k * PATCH + n % PATCH)) {
                    if let Some(four) = field(i, k, 1) {
                        let tone = tones[(i + k).rem_euclid(2) as usize];
                        leaf(&mut self.floor, home, four, [[0.; 2]; 4], tone)?;
                    }
                }
            }
        }
        self.inlays(lo, hi, middle)
    }

    /// Gold let into the joints of a floor from `lo` to `hi`.
    fn inlays(&mut self, lo: Vec3, hi: Vec3, middle: Vec3) -> EngineResult<()> {
        let mut inlay = |four: [Vec3; 4]| {
            let home = (four[0] + four[2]) * 0.5;
            leaf(&mut self.metal, home, four, [[0.; 2]; 4], gold())
        };
        let strip = |a: Vec3, b: Vec3| [a, a.with_z(b.z), b, b.with_z(a.z)];
        let y = middle.y;
        let joint = |i: i32, k: i32| middle + vec(i as f32, 0., k as f32) * TILE;
        let across = tile(lo.x - middle.x) + 1..=tile(hi.x - middle.x);
        let along = tile(lo.z - middle.z) + 1..=tile(hi.z - middle.z);
        for x in across.clone().map(|i| joint(i, 0).x) {
            inlay(strip(
                vec(x - 0.014, y + 0.007, lo.z),
                vec(x + 0.014, y + 0.007, hi.z),
            ))?;
        }
        for z in along.clone().map(|k| joint(0, k).z) {
            inlay(strip(
                vec(lo.x, y + 0.0075, z - 0.014),
                vec(hi.x, y + 0.0075, z + 0.014),
            ))?;
        }
        for i in across {
            for c in along.clone().map(|k| joint(i, k) + Y * 0.015) {
                let near = (c - lo).min(hi - c);
                if near.x > 0.2 && near.z > 0.2 {
                    let r = 0.15;
                    inlay([c - X * r, c + Z * r, c + X * r, c - Z * r])?;
                }
            }
        }
        Ok(())
    }
    fn pane(&mut self, points: [Vec3; 4], c: Color) -> EngineResult<()> {
        form::pane(&mut self.panes, points, self.heart, c)
    }

    fn deck(&mut self, d: &Deck, room: Option<&str>, key: &str) -> EngineResult<()> {
        let p = d.center;
        let half = d.half;
        self.heart = p + Y * 4.;
        let tint = glaze(key);
        for &(top, span) in &d.slabs {
            let tones = match key {
                "kitchen" | "pantry" => [rgb(196, 158, 112), rgb(120, 98, 92)],
                "suite" | "dressing" | "linen" => [rgb(170, 134, 134), rgb(96, 74, 92)],
                "garden" | "roses" => [rgb(112, 158, 150), rgb(48, 90, 96)],
                "library" | "index" => [rgb(108, 92, 132), rgb(58, 52, 88)],
                _ if room.is_some() => [rgb(112, 132, 162), rgb(46, 58, 86)],
                _ => [rgb(168, 190, 204), rgb(120, 146, 172)],
            };
            self.slab(top, span, p, tones)?;
        }
        for dir in [X, -X, Z, -Z] {
            let along = dir.cross(Y);
            let edge = p + half * dir;
            let w = half.dot(along.abs());
            if d.exits.contains(&dir) {
                for s in [-1., 1.] {
                    self.wall(
                        edge + along * s * HALF,
                        edge + along * s * w,
                        room.is_some(),
                        tint,
                    )?;
                }
                if let Some(name) = room {
                    self.door(edge, dir, name)?;
                }
            } else {
                self.wall(edge - along * w, edge + along * w, room.is_some(), tint)?;
            }
        }
        if room.is_some() {
            self.roof(d, key, tint)?;
        } else if d.slabs.len() == 1 {
            self.pendant(d, 5.)?;
            self.newels(d)?;
        }
        Ok(())
    }

    fn wall(&mut self, a: Vec3, b: Vec3, enclosed: bool, tint: Color) -> EngineResult<()> {
        let span = (b - a).abs();
        let top = if enclosed { 8. } else { 1.28 };
        self.solid((a + b) * 0.5 + Y * top * 0.5, span + vec(0.12, top, 0.12));
        let n = (a.distance(b) / 4.3).ceil() as usize;
        for i in 0..n {
            let l = a.lerp(b, i as f32 / n as f32);
            let r = a.lerp(b, (i + 1) as f32 / n as f32);
            self.pane([l + Y * 0.09, r + Y * 0.09, r + Y * top, l + Y * top], tint)?;
            line(&mut self.stone, l - Y * 0.45, l + Y * top, 0.117, milk())?;
            if enclosed {
                self.dado(l, r)?;
                self.lancet(l, r, 8.)?;
                let end = (r - l).normalize() * 0.03 + Y * 7.98;
                line(
                    &mut self.metal,
                    l + end,
                    r + end - end.with_y(0.) * 2.,
                    0.138,
                    gold(),
                )?;
            }
        }
        for y in [0.09, 1.21] {
            line(&mut self.metal, a + Y * y, b + Y * y, 0.086, gold())?;
        }
        let (on, low) = ((b - a) * 0.04 / a.distance(b), Y * 0.24);
        line(&mut self.stone, a + on - low, b - on - low, 0.27, deep())
    }

    /// The engraved panel that a glass wall stands on, framed on both sides.
    fn dado(&mut self, l: Vec3, r: Vec3) -> EngineResult<()> {
        let along = (r - l).normalize();
        let out = along.cross(Y);
        let mid = (l + r) * 0.5;
        let wide = l.distance(r) - 0.24;
        let size = along.abs() * wide + out.abs() * 0.1;
        self.stone
            .add_box(mid + Y * 0.62, size + Y * 1.12, rgb(124, 152, 174))?;
        for s in [-1., 1.] {
            let face = mid + out * s * 0.052 + Y * 0.64;
            let (u, v) = (along * (wide * 0.5 - 0.2), Y * 0.36);
            let corners = [face - u - v, face + u - v, face + u + v, face - u + v];
            for i in 0..4 {
                line(
                    &mut self.metal,
                    corners[i],
                    corners[(i + 1) % 4],
                    0.018,
                    gold(),
                )?;
            }
        }
        Ok(())
    }

    fn door(&mut self, p: Vec3, out: Vec3, title: &str) -> EngineResult<()> {
        let side = out.cross(Y);
        for s in [-1., 1.] {
            let foot = p + side * s * HALF;
            line(
                &mut self.stone,
                foot - Y * 0.03,
                foot + Y * 5.8,
                0.22,
                milk(),
            )?;
            line(
                &mut self.metal,
                foot + Y * 5.65,
                p + Y * 7.94,
                0.165,
                gold(),
            )?;
            line(
                &mut self.glow,
                foot + Y * 1.6 + out * 0.22,
                foot + Y * 3. + out * 0.22,
                0.073,
                light(),
            )?;
        }
        self.stone.add_box(
            p + Y * 4.68,
            side.abs() * 5.28 + Y * 0.94 + out.abs() * 0.22,
            deep(),
        )?;
        self.sign(p + Y * 4.68, out, title)
    }
    fn sign(&mut self, p: Vec3, out: Vec3, title: &str) -> EngineResult<()> {
        let mut text =
            Inscription::new(SignFont::Noble, 4.91, 0.58).raised(title, 0.028, light())?;
        text.set_surface_material(SurfaceMaterial {
            emission: 0.55,
            ..Default::default()
        });
        let r = if out == -Z {
            Quat::from_rotation_y(std::f32::consts::PI)
        } else {
            Quat::from_rotation_arc(Z, out)
        };
        self.signs
            .push((text, at(p + out * 0.126).with_rotation(r)));
        Ok(())
    }

    // Individual roof lines and the belfry share the passenger deck survey.

    fn star(&mut self, p: Vec3, r: f32) -> EngineResult<()> {
        let at =
            |i: f32, d| p + Y * 0.028 + vec((i * TAU / 13.).sin(), 0., (i * TAU / 13.).cos()) * d;
        for i in 0..13 {
            let a = i as f32;
            line(&mut self.metal, at(a, r), at(a + 1., r), 0.034, gold())?;
            line(
                &mut self.metal,
                at(a, r),
                at(a + 0.5, r * 0.53),
                0.025,
                gold(),
            )?;
            line(
                &mut self.metal,
                at(a + 0.5, r * 0.53),
                at(a + 1., r),
                0.025,
                gold(),
            )?;
        }
        Ok(())
    }

    fn stair(&mut self, f: &Flight) -> EngineResult<()> {
        let side = f.dir.cross(Y);
        let rise = f.end.y - f.start.y;
        let step = f.run / f.count as f32;
        let tint = if f.start.y.min(f.end.y) < 36. {
            rgb(102, 127, 163)
        } else {
            rgb(183, 181, 156)
        };
        let mid = (f.start + f.end) * 0.5;
        // A single continuous support per flight keeps the capsule clear of
        // the next riser even when feet round to different world coordinates.
        let pitch = -(rise / f.run).atan();
        let up = Y * pitch.cos() + f.dir * pitch.sin();
        let body = at(mid - up * 0.24)
            .with_yaw_deg(solvane_base::flat::yaw_of(f.dir))
            .with_pitch_deg(pitch.to_degrees());
        self.boxes
            .push((body, vec(HALF, 0.24, f.start.distance(f.end) * 0.5 + 0.015)));
        self.heart = mid;
        for i in 0..f.count {
            let top = (f.start + f.dir * step * (i as f32 + 0.5)).with_y(f.top(i));
            // From afar a few steps together are one ramp.
            const RAMP: usize = 8;
            let first = i / RAMP * RAMP;
            let share = |i: usize| f.start.lerp(f.end, i.min(f.count) as f32 / f.count as f32);
            let (a, b) = (share(first), share(first + RAMP));
            let home = (a + b) * 0.5 - up * 0.24;
            if i == first {
                let turn = engine::glam::Mat3::from_cols(up.cross(b - a).normalize(), up, (b - a).normalize());
                let size = vec(HALF * 2. - 0.02, 0.48, a.distance(b));
                let ramp = form::turned_box(home, Quat::from_mat3(&turn), size, tint)?;
                self.stone.rough(home, &ramp)?;
            }
            self.stone.fine_box(
                home,
                top - Y * 0.24,
                // (A finger inside the pane of its railing.)
                f.dir.abs() * (step - 0.004) + side.abs() * (HALF * 2. - 0.02) + Y * 0.48,
                tint,
            )?;
            if f.count > 1 {
                let nose = top - f.dir * rise.signum() * (step * 0.5 - 0.017);
                self.metal.fine_box(
                    home,
                    nose - Y * 0.018,
                    side.abs() * 5.29 + f.dir.abs() * 0.045 + Y * 0.062,
                    gold(),
                )?;
            }
        }
        for sign in [-1., 1.] {
            let offset = side * sign * HALF;
            let a = f.start + offset;
            let b = f.end + offset;
            self.baluster(b)?;
            for end in [a, b] {
                jewel(&mut self.metal, end + Y * 1.35, 0.154, gold())?;
            }
            let n = (f.run / 3.2).ceil() as usize;
            for k in 0..n {
                let l = a.lerp(b, k as f32 / n as f32);
                let r = a.lerp(b, (k + 1) as f32 / n as f32);
                self.solid(
                    (l + r) * 0.5 + Y * 0.72,
                    (r - l).abs() + side.abs() * 0.15 + Y * 1.52,
                );
                self.pane(
                    [l, r, r + Y * 1.25, l + Y * 1.25],
                    Color { a: 0.115, ..tint },
                )?;
                self.baluster(l)?;
                line(&mut self.stone, l - Y * 0.35, l + Y * 1.3, 0.076, milk())?;
            }
            let (on, low) = ((b - a) * 0.02 / a.distance(b), Y * 0.26);
            line(&mut self.stone, a + on - low, b - on - low, 0.29, deep())?;
            line(&mut self.metal, a + Y * 0.20, b + Y * 0.20, 0.048, gold())?;
            for f in [0.83, 0.875] {
                line(
                    &mut self.metal,
                    a - offset * (1. - f) - Y * 0.057,
                    b - offset * (1. - f) - Y * 0.057,
                    0.03,
                    gold(),
                )?;
            }
            for y in [1.08, 1.3] {
                line(&mut self.metal, a + Y * y, b + Y * y, 0.073, gold())?;
            }
            if f.start.y >= 72.
                || (rise == 0.
                    && f.run > 19.
                    && f.start.y >= 0.
                    && f.start.y < 38.
                    && f.start.z > -40.)
            {
                self.arcade(a, b, offset)?;
            }
            if rise != 0. {
                let p = mid + offset + Y * 1.28;
                if f.start.y.min(f.end.y) >= 36. {
                    for i in 0..13 {
                        let ray = |t: f32, d| {
                            p + Y * 0.73
                                + (Y * (TAU * t / 13.).cos() + f.dir * (TAU * t / 13.).sin()) * d
                        };
                        line(
                            &mut self.glow,
                            ray(i as f32, 0.37),
                            ray(i as f32, 0.63),
                            0.031,
                            light(),
                        )?;
                    }
                    jewel(&mut self.metal, p + Y * 0.73, 0.3, gold())?;
                } else {
                    line(&mut self.metal, p, p + Y * 0.98, 0.066, gold())?;
                    jewel(&mut self.glow, p + Y, 0.22, light())?;
                    jewel(&mut self.glow, p + Y * 1.2, 0.2, light())?;
                }
            }
        }
        Ok(())
    }

    fn furnish(&mut self, h: &Palace) -> EngineResult<()> {
        let at = |key: &str| h.decks[key].center;
        for (p, key, _, _) in h.fixtures() {
            if key == "thirteenth_hour/bowl" {
                self.props.stand_at(
                    "plinth",
                    Place::new(p.x, p.y, p.z).with_stretch(vec(0.62, 0.86, 0.62)),
                );
                line(&mut self.glow, p + Y * 1.0, p + Y * 1.17, 0.29, milk())?;
            } else {
                let from = h
                    .decks
                    .values()
                    .map(|d| d.center)
                    .min_by(|a, b| p.distance_squared(*a).total_cmp(&p.distance_squared(*b)));
                let to = from.unwrap_or(p) - p;
                self.props
                    .stand("lectern", p, solvane_base::flat::yaw_of(to));
                self.lamps.push((p + Y * 1.9, 1.6, 4.));
            }
        }
        for i in 0..13 {
            // (The way in from the bridge runs between two of them.)
            let a = TAU * (i as f32 + 0.5) / 13.;
            let ray = vec(a.sin(), 0., a.cos());
            let p = at("drum") + ray * 16.;
            line(&mut self.metal, p, p + Y * 6., 0.12, gold())?;
            self.solid(p + Y * 3., vec(0.5, 6., 0.5));
            // A lamp of the chime, in a cage of gold.
            let lamp = p + Y * (1.9 + 1.4 * a.sin());
            jewel(&mut self.glow, lamp, 0.4, light())?;
            hoop(&mut self.metal, lamp, 0.47, 0.022, Quat::IDENTITY, gold())?;
            for k in 0..4 {
                let turn = Quat::from_rotation_y(TAU * k as f32 / 8.);
                let tilt = turn * Quat::from_rotation_x(TAU / 4.);
                hoop(&mut self.metal, lamp, 0.45, 0.018, tilt, gold())?;
            }
            for y in [-0.52, 0.52] {
                hoop(
                    &mut self.metal,
                    lamp + Y * y,
                    0.15,
                    0.035,
                    Quat::IDENTITY,
                    gold(),
                )?;
            }
        }
        for (p, s) in [
            (at("garden") + vec(-7., 0., 6.), 1.),
            (at("hedge") + X * 3., 0.08),
        ] {
            line(&mut self.metal, p, p + Y * 5. * s, 0.19 * s, gold())?;
            self.solid(p + Y * 2.5 * s, vec(0.3, 5., 0.3) * s);
            line(
                &mut self.metal,
                p + (Y * 5. - X) * s,
                p + (Y * 5. + X) * s,
                0.14 * s,
                gold(),
            )?;
            for i in [-1., -0.34, 0.34, 1.] {
                line(
                    &mut self.metal,
                    p + (Y * 5. + X * i) * s,
                    p + (Y * 7. + X * i) * s,
                    0.09 * s,
                    gold(),
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
impl Build {
    /// All of it at once, where a search for faults can read it.
    pub(super) fn show(self, world: &mut World) -> EngineResult<()> {
        let close = |c: Cell| (c.levels.into_iter().next().unwrap().0, c.place);
        let cut = self.opaque.into_iter().chain(self.shell.into_iter().map(close));
        let glass = self.glass.into_iter().map(close);
        for (kind, meshes) in [("cut", cut.collect::<Vec<_>>()), ("pane", glass.collect())] {
            for (mesh, place) in meshes {
                let id = world.place_prepared(mesh, place)?;
                world.set_name(id, kind);
            }
        }
        for (mesh, place, seen) in self.arch {
            let id = world.place_prepared(mesh, place)?;
            world.set_name(id, "arch");
            world.add_body(id, Body::fixed().shape(BodyShape::Mesh))?;
            world.set_unseen(id, !seen)?;
        }
        for set in self.props {
            set.show(world)?;
        }
        for (place, half) in self.boxes {
            world.add_collider_box(place, half)?;
        }
        Ok(())
    }
}

/// Whether a place in the world lies in the glass of the house's floors: they
/// are the ground of what stands on them.
#[cfg(test)]
pub(super) fn in_a_floor(house: &Palace) -> impl Fn(Vec3) -> bool + Sync + '_ {
    move |p| {
        let p = p - house.origin;
        let on = |y: f32| (y - 0.3..y).contains(&p.y);
        let deck = |d: &Deck| on(d.center.y) && d.supports(p.with_y(d.center.y));
        house.decks.values().any(deck) || house.walks.iter().any(|w| w.floor(p).is_some_and(on))
    }
}

/// The palace by itself: nothing on its floors hangs, no two faces fight over
/// one place, nothing is inside out and nothing solid is walked through.
#[cfg(test)]
#[test]
#[ignore = "slow: furnishes the whole palace and searches it for faults"]
fn no_face_of_the_palace_flickers_and_nothing_hangs() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let land = crate::land::game_continent(&data, crate::land::game_area()?, 8.)?;
    let house = Palace::survey(&land).expect("Veridia has the palace");
    let build = Build::prepare(&house)?;
    let mut world = World::new();
    build.show(&mut world)?;
    let floor = in_a_floor(&house);
    let scan = engine::world::WorldScan {
        max_triangles: 60_000_000,
        ..Default::default()
    };
    // Nobody stands on the walls' tops: only what is over a floor counts.
    let shut = |p: Vec3| floor(p) || !(1..=9).any(|k| floor(p - Y * 0.25 * k as f32));
    let faults = crate::faults::count_round("palace", &world, &floor, scan.clone())
        + crate::faults::walk_through(("palace", "palace"), &mut world, &shut, scan);
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}

#[cfg(test)]
impl Build {
    /// How many corners of the shell and the glass, and of what stands in
    /// the rooms, are drawn for an eye there.
    fn drawn_from(&self, eye: Vec3) -> [usize; 2] {
        let share = |levels: &[(PreparedMesh, f32)], p: Vec3| {
            let off = p.distance(eye);
            (levels.iter().find(|l| off < l.1)).map_or(0, |l| l.0.vertex_count())
        };
        let cells = self.shell.iter().chain(&self.glass);
        let shell = cells.map(|c| share(&c.levels, c.place.position)).sum();
        [shell, self.props.iter().map(|set| set.drawn_with(share)).sum()]
    }
}

/// Cinderwick lies under the house and its people look up at it all day: they
/// see its outline, and nothing of its rooms.
#[cfg(test)]
#[test]
#[ignore = "slow: furnishes the whole palace"]
fn the_streets_below_draw_the_outline_alone() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let land = crate::land::game_continent(&data, crate::land::game_area()?, 8.)?;
    let house = Palace::survey(&land).expect("Veridia has the palace");
    let build = Build::prepare(&house)?;
    let whole = build.drawn_from(house.origin);
    let mut most = [0; 2];
    for (x, z) in [(164., -42.), (0., 0.), (120., 60.), (-60., 90.), (200., -140.)] {
        let [shell, rooms] = build.drawn_from(house.origin + vec(x, -84., z));
        eprintln!("from ({x}, {z}): shell {shell}, rooms {rooms}; in the hall {whole:?}");
        most = [most[0].max(shell), most[1].max(rooms)];
    }
    assert!(most[0] < 400_000 && most[1] < 110_000, "{most:?} corners of the shell and the rooms");
    Ok(())
}
