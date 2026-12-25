//! The travelling merchant ship as a player sees it: she comes in under her
//! striped sails, lies at anchor off a strand, sends her boat ashore, and a
//! stall opens on the sand. Where she is follows from the event and the clock
//! ([`ShipDef::berth`]); the captain is one of the townsfolk
//! ([`crate::townsfolk::Folk::captain_near`]).
use crate::dungeon::landmarks::finish;
use crate::host::Host;
use crate::land::{add_box, quad};
use crate::sounds::{EventMoment, Sounds};
use crate::towns::landmarks::valenport::ships::HULL_SOLIDS;
use crate::towns::landmarks::{
    beam,
    valenport::{finish_oak, merchantman},
};
use engine::mesh::PreparedMesh;
use engine::parallel::Job;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_base::flat;
use solvane_rules::happenings::{Berth, Happening, Kind, ShipDef};
use std::f32::consts::TAU;
use std::sync::Arc;

/// She is there within this of the eye, and gone beyond the second.
const NEAR_M: f32 = 1700.0;
const FAR_M: f32 = 1850.0;
/// Against the merchantmen of the harbours.
const SCALE: f32 = 1.1;
/// Meshes handed to the world in one frame.
const A_FRAME: usize = 2;
/// How late her bell may still be heard by someone who arrives.
const HEARD_S: f64 = 2.0;
/// The boat ends this far out from the stall, or where the sand is this much
/// under the sea if that comes first.
const LANDS_M: f32 = 9.0;
const AGROUND_M: f32 = 0.25;
/// Out of the ship's side the boat leaves from, metres.
const BOARDS_M: f32 = 5.5;
/// The wake she draws behind her, and how often she stirs the water.
const WAKE_MPS: f32 = 0.8;
const STIRS_S: f32 = 0.3;

/// The far shore's colours.
const TEAL: (u8, u8, u8) = (31, 104, 104);
const OCHRE: (u8, u8, u8) = (214, 152, 62);

/// Her goods on deck: file, across, up, along and its turn. The decks lie as
/// [`HULL_SOLIDS`] says.
const CARGO: &[(&str, [f32; 3], f32)] = &[
    ("camps/prop_supply_crates.glb", [-1.35, 2.3, 1.9], 86.0),
    ("pockets/prop_barrel.glb", [1.7, 2.3, 3.5], 20.0),
    ("pockets/prop_barrel.glb", [1.65, 2.3, 2.55], 130.0),
    ("pockets/prop_canvas_bundle.glb", [1.3, 2.35, -3.9], 4.0),
    ("pockets/prop_crate.glb", [-1.5, 2.35, -3.6], 14.0),
    ("sovereign/prop_rope_coil.glb", [-0.2, 2.95, 9.0], 50.0),
    (
        "sovereign/prop_light_ship_lantern.glb",
        [0.0, 4.79, -12.6],
        180.0,
    ),
];
/// What lies about the stall: file, across, along (towards who comes to buy)
/// and its turn.
const GOODS: &[(&str, [f32; 2], f32)] = &[
    ("camps/prop_supply_crates.glb", [-2.5, -0.5], 82.0),
    ("pockets/prop_barrel.glb", [2.15, 0.5], 15.0),
    ("pockets/prop_barrel.glb", [2.35, -0.4], 140.0),
    ("pockets/prop_crate.glb", [2.1, 1.5], 33.0),
    ("pockets/prop_flour_sacks.glb", [-2.4, 1.2], 205.0),
    ("sovereign/prop_sea_chest.glb", [-0.9, -1.5], 176.0),
    ("pockets/prop_canvas_bundle.glb", [1.2, -1.6], 96.0),
];

/// The stall: half its width, where its posts stand before and behind the
/// captain, how high they are, and the counter.
const HALF_W: f32 = 1.75;
const POSTS: [f32; 2] = [-1.0, 1.55];
const HIGH: [f32; 2] = [2.85, 2.35];
const COUNTER: [f32; 3] = [0.95, 0.96, 0.62];

pub(super) struct Built {
    pub(super) planks: PreparedMesh,
    /// Rigging and canvas: furled, and set.
    pub(super) canvas: [PreparedMesh; 2],
    boat: PreparedMesh,
    pub(super) cargo: Vec<(PreparedMesh, Place)>,
    /// What the stall is of, where it stands, and whether it is spread
    /// (its awning) rather than carried out.
    pub(super) stall: Vec<(PreparedMesh, Place)>,
    foot: Vec3,
    /// Where the boat runs up the sand.
    lands: [f32; 2],
}

struct Shown {
    now: Happening,
    building: Option<Job<EngineResult<Built>>>,
    hull: Option<Hull>,
    /// The stall waits for the boat; these are up.
    waiting: Vec<(PreparedMesh, Place)>,
    stall: Vec<(EntityId, Place)>,
    foot: Vec3,
    counter: Option<ColliderBox>,
}

struct Hull {
    planks: EntityId,
    canvas: [EntityId; 2],
    boat: EntityId,
    cargo: Vec<EntityId>,
    lands: [f32; 2],
    lamp: LampId,
    /// What stops a swimmer, while she lies still.
    solids: Vec<ColliderBox>,
    was: Option<[f32; 2]>,
    stirs_s: f32,
}

#[derive(Default)]
pub struct Ships {
    shown: Option<Shown>,
    /// What was last heard: whose event, and whether she was leaving.
    heard: Option<(String, bool)>,
}

impl Ships {
    pub fn update(
        &mut self,
        world: &mut World,
        host: &Host,
        sounds: &mut Sounds,
        land: &Arc<Continent>,
        clock_s: f64,
        dt: f32,
    ) -> EngineResult<()> {
        let eye = world.camera().eye();
        let now = host
            .events()
            .now
            .as_ref()
            .filter(|n| n.kind == Kind::MerchantShip);
        let far = |n: &Happening| flat::dist(eye, n.at);
        if let Some(old) = self
            .shown
            .take_if(|s| now != Some(&s.now) || far(&s.now) > FAR_M)
        {
            old.take_down(world);
        }
        let Some(now) = now.filter(|n| clock_s < n.ends_s) else {
            return Ok(());
        };
        let def = &host.rules().events.ship;
        self.hear(world, sounds, def, now, eye, clock_s)?;
        if self.shown.is_none() && far(now) < NEAR_M {
            let (land, def, of) = (land.clone(), def.clone(), now.clone());
            self.shown = Some(Shown {
                now: now.clone(),
                building: Some(Job::start("merchant ship", move || {
                    build(&land, &def, &of)
                })?),
                hull: None,
                waiting: vec![],
                stall: vec![],
                foot: Vec3::from(now.at),
                counter: None,
            });
        }
        let Some(shown) = &mut self.shown else {
            return Ok(());
        };
        shown.launch(world)?;
        shown.sell(world, def.stall(now, clock_s))?;
        if let (Some(hull), Some(berth)) = (&mut shown.hull, def.berth(now, clock_s)) {
            let sea = land.map.frame.sea_level_m;
            hull.sail(world, &berth, def.boat(now, clock_s), sea, clock_s, dt)?;
        }
        Ok(())
    }

    /// Her bell as she comes in, and as she sets sail.
    fn hear(
        &mut self,
        world: &mut World,
        sounds: &mut Sounds,
        def: &ShipDef,
        now: &Happening,
        eye: Vec3,
        clock_s: f64,
    ) -> EngineResult<()> {
        for (leaves, when) in [(false, now.starts_s), (true, now.ends_s - def.sails_s)] {
            let told = self
                .heard
                .as_ref()
                .is_some_and(|(id, l)| *id == now.id() && *l == leaves);
            if (when..when + HEARD_S).contains(&clock_s)
                && !told
                && flat::dist(eye, now.at) < def.within_m
            {
                self.heard = Some((now.id(), leaves));
                let moment = if leaves {
                    EventMoment::ShipGoes
                } else {
                    EventMoment::ShipComes
                };
                sounds.event(world, moment, eye, Vec3::from(now.at))?;
            }
        }
        Ok(())
    }
}

impl Shown {
    fn launch(&mut self, world: &mut World) -> EngineResult<()> {
        let Some(made) = self.building.as_ref().and_then(Job::poll) else {
            return Ok(());
        };
        self.building = None;
        let made = made.map_err(EngineError::InvalidValue)??;
        let planks = world.place_prepared(made.planks, Place::default())?;
        let [furled, set] = made.canvas;
        let canvas = [
            world.place_prepared(furled, Place::default())?,
            world.place_prepared(set, Place::default())?,
        ];
        let boat = world.place_prepared(made.boat, Place::default())?;
        let mut cargo = vec![];
        for (mesh, local) in made.cargo {
            let id = world.place_prepared(mesh, local)?;
            world.attach(id, planks, local)?;
            cargo.push(id);
        }
        let lamp = world.add_lamp(lantern(Vec3::from(self.now.at)))?;
        let lands = made.lands;
        self.hull = Some(Hull {
            planks,
            canvas,
            boat,
            cargo,
            lands,
            lamp,
            solids: vec![],
            was: None,
            stirs_s: 0.0,
        });
        self.waiting = made.stall;
        self.foot = made.foot;
        Ok(())
    }

    /// The stall goes up as the boat is in, and comes down before it leaves.
    fn sell(&mut self, world: &mut World, up: f32) -> EngineResult<()> {
        // It is laid out of sight, and grows out of the sand it is carried to.
        let from = self.waiting.len().saturating_sub(A_FRAME);
        for (mesh, place) in self.waiting.drain(from..) {
            self.stall
                .push((world.place_prepared(mesh, place.with_scale(0.01))?, place));
        }
        for (id, place) in &self.stall {
            world.set_unseen(*id, up <= 0.0)?;
            let grown = solvane_base::ease::smoothstep(0.0, 1.0, up).max(0.01);
            world.set_place(*id, place.with_stretch(Vec3::new(1.0, grown, 1.0)))?;
        }
        match self.counter {
            None if up >= 1.0 => {
                let [z, y, deep] = COUNTER;
                let yaw = self.stall.first().map_or(0.0, |(_, p)| p.yaw_degrees);
                let [dx, dz] = flat::toward(yaw);
                let at = self.foot + Vec3::new(dx, 0.0, dz) * z + Vec3::Y * y * 0.5;
                let place = Place::new(at.x, at.y, at.z).with_yaw_deg(yaw);
                self.counter =
                    Some(world.add_collider_box(place, Vec3::new(HALF_W, y * 0.5, deep * 0.5))?);
            }
            Some(id) if up < 1.0 => {
                world.remove_collider_box(id);
                self.counter = None;
            }
            _ => {}
        }
        Ok(())
    }

    fn take_down(self, world: &mut World) {
        for (id, _) in self.stall {
            world.despawn(id);
        }
        if let Some(id) = self.counter {
            world.remove_collider_box(id);
        }
        let Some(hull) = self.hull else {
            return;
        };
        for id in hull.solids {
            world.remove_collider_box(id);
        }
        world.remove_lamp(hull.lamp);
        for id in hull
            .cargo
            .into_iter()
            .chain(hull.canvas)
            .chain([hull.boat, hull.planks])
        {
            world.despawn(id);
        }
    }
}

/// The lantern at her stern.
fn lantern(at: Vec3) -> Lamp {
    Lamp::point(at, rgb(255, 190, 110), 3.0, 14.0)
        .flicker(0.06)
        .shadows(false)
}

impl Hull {
    fn sail(
        &mut self,
        world: &mut World,
        berth: &Berth,
        ashore: f32,
        sea: f32,
        clock_s: f64,
        dt: f32,
    ) -> EngineResult<()> {
        let level =
            |world: &World, [x, z]: [f32; 2]| world.water_level_at(x, sea, z).unwrap_or(sea);
        let still = berth.sail == 0.0;
        // She rides the swell: slow, and never quite the same twice.
        let wave =
            |every_s: f64, phase: f64| ((clock_s / every_s + phase) * f64::from(TAU)).sin() as f32;
        let y = level(world, berth.at) + 0.07 * wave(5.3, 0.0) + 0.04 * wave(3.1, 0.3);
        let lean = 2.2 * berth.sail;
        let place = Place::new(berth.at[0], y, berth.at[1])
            .with_yaw_deg(berth.yaw_deg)
            .with_pitch_deg(0.6 * wave(6.1, 0.2))
            .with_roll_deg(1.3 * wave(7.7, 0.0) + lean)
            .with_scale(SCALE);
        world.set_place(self.planks, place)?;
        for (id, shown) in self.canvas.iter().zip([still, !still]) {
            world.set_place(*id, place)?;
            world.set_unseen(*id, !shown)?;
        }
        let stern = place
            .to_matrix()
            .transform_point3(Vec3::new(0.0, 5.3, -12.7));
        world.set_lamp(self.lamp, lantern(stern))?;
        self.wake(world, berth, y, dt)?;
        self.hold(world, place, still)?;
        self.row(world, berth, ashore, clock_s, &level)
    }

    /// White water at her bow and behind her, as long as she makes way.
    fn wake(&mut self, world: &mut World, berth: &Berth, y: f32, dt: f32) -> EngineResult<()> {
        let was = self.was.replace(berth.at).unwrap_or(berth.at);
        self.stirs_s += dt;
        let mps = flat::dist(was, berth.at) / dt.max(1e-3);
        if mps < WAKE_MPS || self.stirs_s < STIRS_S {
            return Ok(());
        }
        self.stirs_s = 0.0;
        for along in [11.0, 0.0, -14.0] {
            let [x, z] = flat::Frame::new(berth.at, berth.yaw_deg).to_world([0.0, along * SCALE]);
            if let Some(water) = world.water_mut() {
                water.disturb(Vec3::new(x, y, z), 3.2, (mps * 0.12).min(0.8));
            }
        }
        Ok(())
    }

    /// Her hull stops a swimmer while she lies still.
    fn hold(&mut self, world: &mut World, place: Place, still: bool) -> EngineResult<()> {
        if !still {
            for id in self.solids.drain(..) {
                world.remove_collider_box(id);
            }
        } else if self.solids.is_empty() {
            let level = place.with_pitch_deg(0.0).with_roll_deg(0.0);
            for (centre, half) in HULL_SOLIDS {
                let at = level.to_matrix().transform_point3(centre);
                let rigid = Place {
                    position: at,
                    scale: 1.0,
                    ..level
                };
                self.solids
                    .push(world.add_collider_box(rigid, half * SCALE)?);
            }
        }
        Ok(())
    }

    /// Her boat: alongside until she is at anchor, then in to the strand.
    fn row(
        &mut self,
        world: &mut World,
        berth: &Berth,
        ashore: f32,
        clock_s: f64,
        level: &impl Fn(&World, [f32; 2]) -> f32,
    ) -> EngineResult<()> {
        let own = flat::Frame::new(berth.at, berth.yaw_deg);
        // The land is on her left.
        let from = own.to_world([BOARDS_M, 0.0]);
        let to = self.lands;
        let at = [
            from[0] + (to[0] - from[0]) * ashore,
            from[1] + (to[1] - from[1]) * ashore,
        ];
        let bob = 0.05 * ((clock_s / 2.7 * f64::from(TAU)).sin() as f32) * (1.0 - ashore);
        // It lies along her side, and turns in as it leaves.
        let turned = solvane_base::ease::smoothstep(0.0, 0.18, ashore);
        let yaw = berth.yaw_deg
            + solvane_base::angle::turn_deg(berth.yaw_deg, flat::yaw_to(from, to)) * turned;
        let y = level(world, at) - 0.18 + bob;
        world.set_place(self.boat, Place::new(at[0], y, at[1]).with_yaw_deg(yaw))
    }
}

pub(super) fn build(land: &Continent, def: &ShipDef, now: &Happening) -> EngineResult<Built> {
    let landing = def
        .landing(now)
        .ok_or_else(|| EngineError::InvalidValue("no such strand".into()))?;
    let props = crate::pockets::props_dir();
    let model = |file: &str| crate::material_assets::mesh(props.join(file), &props);
    let (planks, furled) = merchantman(true)?;
    let (_, set) = merchantman(false)?;
    let mut cargo = vec![];
    for &(file, [x, y, z], turn) in CARGO {
        cargo.push((
            model(file)?.prepare(),
            Place::new(x, y, z).with_yaw_deg(turn),
        ));
    }
    let [x, z, yaw] = landing.stall;
    let own = flat::Frame::new([x, z], yaw);
    let mut stall = vec![];
    let foot = Vec3::new(x, land.drawn_height(x, z), z);
    let here = Place::new(foot.x, foot.y, foot.z).with_yaw_deg(yaw);
    let ground = |across: f32, ahead: f32| {
        let [x, z] = own.to_world([across, ahead]);
        land.drawn_height(x, z) - foot.y
    };
    for mesh in booth(&ground)? {
        stall.push((mesh.prepare(), here));
    }
    for &(file, [across, ahead], turn) in GOODS {
        let [x, z] = own.to_world([across, ahead]);
        // Sand gives way under a load.
        let place = Place::new(x, land.drawn_height(x, z) - 0.04, z).with_yaw_deg(yaw + turn);
        stall.push((model(file)?.prepare(), place));
    }
    let sea = land.map.frame.sea_level_m;
    let to_ship = flat::yaw_to([x, z], [landing.ship[0], landing.ship[1]]);
    let lands = (0..60)
        .map(|i| flat::ahead([x, foot.y, z], to_ship, LANDS_M + i as f32 * 0.5))
        .find(|p| land.height(p[0], p[2]) < sea - AGROUND_M)
        .ok_or_else(|| {
            EngineError::InvalidValue(format!("{}: no water before the stall", landing.id))
        })?;
    Ok(Built {
        planks: planks.prepare(),
        canvas: [furled.prepare(), set.prepare()],
        boat: model("dungeon/prop_boat_jolly.glb")?.prepare(),
        cargo,
        stall,
        foot,
        lands: [lands[0], lands[2]],
    })
}

/// The stall: rough posts let into the sand, a counter of deck planks under
/// a carpet, and an awning cut from an old sail. +Z is towards the buyers.
fn booth(ground: &impl Fn(f32, f32) -> f32) -> EngineResult<[Mesh; 3]> {
    let mut oak = Mesh::new();
    let mut cloth = Mesh::new();
    let mut glazed = Mesh::new();
    let wood = rgb(236, 212, 182);
    let worn = rgb(206, 178, 148);
    let rope = rgb(150, 122, 84);
    let v = Vec3::new;
    for side in [-1.0f32, 1.0] {
        let x = side * HALF_W;
        for (z, high) in POSTS.into_iter().zip(HIGH) {
            // No two of them stand quite straight.
            let top = v(x + side * 0.05 * z, high, z + 0.04 * side);
            beam(
                &mut oak,
                v(x, ground(x, z) - 0.35, z),
                top + Vec3::Y * 0.12,
                0.11,
                wood,
            )?;
            // A stay to a peg in the sand.
            let peg = v(x + side * 0.9, 0.0, z + 0.55 * z.signum());
            let peg = peg.with_y(ground(peg.x, peg.z));
            beam(&mut cloth, top, peg + Vec3::Y * 0.1, 0.025, rope)?;
            beam(
                &mut oak,
                peg - Vec3::Y * 0.25,
                peg + v(side * 0.05, 0.16, 0.0),
                0.05,
                worn,
            )?;
        }
        beam(
            &mut oak,
            v(x, HIGH[0] - 0.06, POSTS[0]),
            v(x, HIGH[1] - 0.06, POSTS[1]),
            0.08,
            worn,
        )?;
    }
    for (z, high) in POSTS.into_iter().zip(HIGH) {
        beam(
            &mut oak,
            v(-HALF_W - 0.2, high, z),
            v(HALF_W + 0.2, high, z),
            0.085,
            wood,
        )?;
    }
    counter(&mut oak, &mut cloth, ground, wood, worn)?;
    awning(&mut cloth)?;
    hangings(&mut cloth)?;
    wares(&mut glazed)?;
    finish_oak(&mut oak, &texture_layer(MedievalLayer::Oak))?;
    finish::cloth()?.apply_triplanar(&mut cloth)?;
    glazed.smooth_normals(40.0);
    glazed.set_surface_material(SurfaceMaterial {
        roughness: 0.34,
        ..SurfaceMaterial::DEFAULT.with_variation(31.0, 9.0)
    });
    Ok([oak, cloth, glazed])
}

/// Planks over two trestles, with gaps between them and ends of any length.
fn counter(
    oak: &mut Mesh,
    cloth: &mut Mesh,
    ground: &impl Fn(f32, f32) -> f32,
    wood: Color,
    worn: Color,
) -> EngineResult<()> {
    let [z, high, deep] = COUNTER;
    let v = Vec3::new;
    for (i, off) in [-1.0f32, 0.0, 1.0].into_iter().enumerate() {
        let ends = [0.06, -0.04, 0.09][i];
        let at = Mat4::from_translation(v(
            ends * 0.5,
            high - 0.05 + 0.006 * i as f32,
            z + off * deep / 3.0,
        ));
        add_box(
            oak,
            &at,
            v(HALF_W * 2.0 - 0.15 + ends, 0.05, deep / 3.0 - 0.012),
            if i == 1 { worn } else { wood },
        )?;
    }
    for x in [-HALF_W * 0.72, HALF_W * 0.72] {
        for s in [-1.0f32, 1.0] {
            let foot = v(x, 0.0, z + s * deep * 0.52);
            beam(
                oak,
                foot.with_y(ground(foot.x, foot.z) - 0.12),
                v(x, high - 0.06, z + s * deep * 0.12),
                0.075,
                worn,
            )?;
        }
        beam(
            oak,
            v(x, high * 0.4, z - deep * 0.34),
            v(x, high * 0.4, z + deep * 0.34),
            0.05,
            wood,
        )?;
    }
    // A carpet over the front: a border, a field and a row of lozenges.
    let front = z + deep * 0.5 + 0.012;
    let (madder, night, sand) = (rgb(128, 38, 34), rgb(38, 44, 74), rgb(212, 172, 112));
    let [low, top] = [high - 0.68, high + 0.012];
    let mid = 0.35;
    let wide = 0.62;
    let mut flat_on = |[x0, y0, x1, y1]: [f32; 4], out: f32, dye: Color| {
        let p = [
            v(x0, y0, front + out),
            v(x1, y0, front + out),
            v(x1, y1, front + out),
            v(x0, y1, front + out),
        ];
        quad(cloth, &Mat4::IDENTITY, p, Vec3::Z, dye)
    };
    flat_on([mid - wide, low, mid + wide, top], 0.0, night)?;
    flat_on(
        [mid - wide + 0.07, low + 0.07, mid + wide - 0.07, top - 0.02],
        0.006,
        madder,
    )?;
    for i in 0..5 {
        let x = mid + (i as f32 - 2.0) * 0.22;
        let y = (low + top) * 0.5;
        let r = [0.085, 0.15];
        let p = [
            v(x - r[0], y, 0.0),
            v(x, y - r[1], 0.0),
            v(x + r[0], y, 0.0),
            v(x, y + r[1], 0.0),
        ];
        let dye = if i % 2 == 0 { sand } else { night };
        quad(
            cloth,
            &Mat4::from_translation(Vec3::Z * (front + 0.012)),
            p,
            Vec3::Z,
            dye,
        )?;
    }
    for i in 0..18 {
        let x = mid - wide + 0.035 + i as f32 * (wide * 2.0 - 0.07) / 17.0;
        beam(
            cloth,
            v(x, low, front),
            v(x + 0.01, low - 0.07, front + 0.01),
            0.018,
            sand,
        )?;
    }
    // The part that lies on the planks.
    let y = top + 0.004;
    let lies = [
        v(mid - wide, y, front),
        v(mid + wide, y, front),
        v(mid + wide, y, z - deep * 0.3),
        v(mid - wide, y, z - deep * 0.3),
    ];
    quad(cloth, &Mat4::IDENTITY, lies, Vec3::Y, madder)
}

/// Stripes of sailcloth that sag between the beams, with a scalloped edge and
/// a patch or two.
fn awning(m: &mut Mesh) -> EngineResult<()> {
    const STRIPES: usize = 9;
    const ALONG: usize = 6;
    let half = HALF_W + 0.24;
    let [z0, z1] = [POSTS[0] - 0.16, POSTS[1] + 0.5];
    let at = |u: f32, t: f32| {
        let sag = 0.13 * (t * TAU * 0.5).sin() + 0.05 * (u * TAU * 1.5).cos().abs() * t;
        let y = HIGH[0]
            + 0.07
            + (HIGH[1] - HIGH[0]) * (z0 + (z1 - z0) * t - POSTS[0]) / (POSTS[1] - POSTS[0]);
        Vec3::new((u * 2.0 - 1.0) * half, y - sag, z0 + (z1 - z0) * t)
    };
    let both = |m: &mut Mesh, p: [Vec3; 4], dye: Color| {
        let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::Y);
        let under = p.map(|q| q - n * n.y.signum() * 0.012);
        quad(m, &Mat4::IDENTITY, p, n * n.y.signum(), dye)?;
        quad(
            m,
            &Mat4::IDENTITY,
            under,
            -n * n.y.signum(),
            dye.lerp(rgb(40, 34, 28), 0.25),
        )
    };
    for i in 0..STRIPES {
        let (a, b) = (i as f32 / STRIPES as f32, (i + 1) as f32 / STRIPES as f32);
        let dye = if i % 2 == 0 { OCHRE } else { TEAL };
        let dye = rgb(dye.0, dye.1, dye.2);
        for j in 0..ALONG {
            let (s, t) = (j as f32 / ALONG as f32, (j + 1) as f32 / ALONG as f32);
            // Sun and salt have bleached it unevenly.
            let faded = dye.lerp(
                rgb(222, 204, 168),
                0.10 + 0.05 * ((i * 5 + j * 3) % 4) as f32,
            );
            both(m, [at(a, s), at(b, s), at(b, t), at(a, t)], faded)?;
        }
        let drop = |k: usize| {
            let e = k as f32 / 4.0;
            let p = at(a + (b - a) * e, 1.0);
            [p, p - Vec3::Y * (0.12 + 0.36 * e * (1.0 - e))]
        };
        for k in 0..4 {
            let ([p, q], [s, r]) = (drop(k), drop(k + 1));
            for n in [Vec3::Z, -Vec3::Z] {
                quad(m, &Mat4::from_translation(n * 0.004), [p, q, r, s], n, dye)?;
            }
        }
    }
    for (u, t, r, dye) in [
        (0.21f32, 0.42f32, 0.045f32, rgb(150, 92, 44)),
        (0.71, 0.66, 0.06, rgb(92, 112, 84)),
    ] {
        let lift = Vec3::Y * 0.016;
        both(
            m,
            [
                at(u - r, t - 0.1) + lift,
                at(u + r, t - 0.08) + lift,
                at(u + r, t + 0.1) + lift,
                at(u - r, t + 0.09) + lift,
            ],
            dye,
        )?;
    }
    Ok(())
}

/// Rugs for sale over the beam behind the captain, in folds.
fn hangings(m: &mut Mesh) -> EngineResult<()> {
    let rugs = [
        (
            -1.55f32,
            0.82f32,
            1.55f32,
            rgb(140, 44, 38),
            rgb(214, 176, 112),
        ),
        (-0.62, 0.5, 1.2, rgb(40, 62, 104), rgb(196, 146, 66)),
        (1.02, 0.62, 1.4, rgb(48, 100, 92), rgb(226, 208, 170)),
    ];
    for (x, wide, long, dye, band) in rugs {
        const FOLDS: usize = 12;
        let at = |i: usize, y: f32| {
            let u = i as f32 / FOLDS as f32;
            let deep =
                0.035 * (u * TAU * 2.5 + x).sin() * (1.0 - (y - HIGH[0] + long) / long * 0.6);
            Vec3::new(x + u * wide, y, POSTS[0] + 0.07 + deep)
        };
        // Bands across it, woven ones and plain.
        let rows = [
            0.0f32, 0.05, 0.12, 0.16, 0.5, 0.56, 0.62, 0.86, 0.9, 0.96, 1.0,
        ];
        for (k, w) in rows.windows(2).enumerate() {
            let [top, low] = [w[0], w[1]].map(|t| HIGH[0] + 0.03 - long * t);
            for i in 0..FOLDS {
                let figure = k == 4 && i % 4 < 2;
                let c = if k % 2 == 1 || figure { band } else { dye };
                for s in [1.0f32, -1.0] {
                    let p = [at(i, low), at(i + 1, low), at(i + 1, top), at(i, top)]
                        .map(|p| p + Vec3::Z * 0.005 * s);
                    quad(m, &Mat4::IDENTITY, p, Vec3::Z * s, c)?;
                }
            }
        }
    }
    Ok(())
}

/// Jars and bowls in glaze and brass on the counter, and lanterns and strings
/// of shells under the front beam.
fn wares(m: &mut Mesh) -> EngineResult<()> {
    let [z, high, _] = COUNTER;
    let top = high + 0.02;
    let glaze = [
        rgb(36, 84, 120),
        rgb(172, 74, 46),
        rgb(52, 118, 104),
        rgb(204, 156, 72),
    ];
    let mut turned = |at: Vec3, rings: &[(f32, f32)], dye: Color| -> EngineResult<()> {
        const SIDES: usize = 20;
        let p = |k: usize, (r, y): (f32, f32)| {
            let a = k as f32 * TAU / SIDES as f32;
            at + Vec3::new(a.sin() * r, y, a.cos() * r)
        };
        for (ring, pair) in rings.windows(2).enumerate() {
            // The shoulder wears a band of figures under the glaze.
            let band = rings.len() == 7 && ring == 2;
            for k in 0..SIDES {
                let q = [
                    p(k, pair[0]),
                    p(k + 1, pair[0]),
                    p(k + 1, pair[1]),
                    p(k, pair[1]),
                ];
                let out = ((q[0] + q[2]) * 0.5 - at).with_y(0.0)
                    + Vec3::Y * 0.2 * (pair[0].0 - pair[1].0).signum();
                let dye = if band && k % 4 < 2 {
                    rgb(222, 206, 170)
                } else {
                    dye
                };
                // Glaze runs, and pools darker toward the foot.
                let shade = 0.1 * ((k * 7 + ring * 3) % 5) as f32 / 4.0
                    + if ring == 0 { 0.22 } else { 0.0 };
                quad(m, &Mat4::IDENTITY, q, out, dye.lerp(rgb(30, 24, 20), shade))?;
            }
        }
        Ok(())
    };
    let jar = [
        (0.05, 0.0),
        (0.095, 0.07),
        (0.1, 0.14),
        (0.06, 0.21),
        (0.045, 0.24),
        (0.062, 0.265),
        (0.0, 0.25),
    ];
    for (i, (x, off, s)) in [
        (-1.45f32, 0.1f32, 1.15f32),
        (-1.2, -0.12, 0.9),
        (-0.98, 0.12, 0.75),
        (1.3, 0.02, 1.2),
        (1.52, -0.16, 0.8),
    ]
    .into_iter()
    .enumerate()
    {
        turned(
            Vec3::new(x, top, z + off),
            &jar.map(|(r, y)| (r * s, y * s)),
            glaze[i % glaze.len()],
        )?;
    }
    let bowl = [
        (0.04, 0.0),
        (0.05, 0.02),
        (0.12, 0.075),
        (0.11, 0.07),
        (0.0, 0.03),
    ];
    for (x, off) in [(-0.62f32, 0.03f32), (1.08, -0.14)] {
        turned(Vec3::new(x, top, z + off), &bowl, rgb(196, 146, 66))?;
    }
    let lamp = [
        (0.0, 0.3),
        (0.05, 0.25),
        (0.085, 0.2),
        (0.085, 0.06),
        (0.05, 0.02),
        (0.0, 0.0),
    ];
    let hung = [-1.25f32, -0.45, 0.55, 1.35]
        .map(|x| Vec3::new(x, HIGH[1] - 0.34 - 0.07 * x.abs(), POSTS[1]));
    for (i, at) in hung.into_iter().enumerate() {
        turned(
            at - Vec3::Y * 0.3,
            &lamp,
            if i % 2 == 0 {
                rgb(206, 154, 70)
            } else {
                glaze[2]
            },
        )?;
    }
    for at in hung {
        beam(
            m,
            at - Vec3::Y * 0.02,
            at.with_y(HIGH[1]),
            0.014,
            rgb(150, 122, 84),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// She never touches ground, passes under no bridge and runs into nobody's
    /// pier, and the stall is on dry, even sand.
    #[test]
    #[ignore = "slow: shapes the whole continent"]
    fn every_landing_has_deep_water_all_the_way_and_dry_sand() {
        let events = &solvane_rules::test_rules().events;
        let (def, lasts_s) = (&events.ship, events.kinds[&Kind::MerchantShip].lasts_s);
        let area = crate::land::game_area().unwrap();
        let land = crate::land::game_continent(&solvane_base::repo::data(), area, 8.0).unwrap();
        let sea = land.map.frame.sea_level_m;
        let mut wrong = vec![];
        for l in &def.landings {
            let [x, z, yaw] = l.stall;
            let own = flat::Frame::new([x, z], yaw);
            let high = |across: f32, ahead: f32| {
                let [x, z] = own.to_world([across, ahead]);
                land.drawn_height(x, z) - sea
            };
            let round: Vec<f32> = (-3..=3)
                .flat_map(|a| (-2..=3).map(move |b| (a, b)))
                .map(|(a, b)| high(a as f32, b as f32))
                .collect();
            let (low, top) = round
                .iter()
                .fold((f32::MAX, f32::MIN), |(l, t), h| (l.min(*h), t.max(*h)));
            if low < 0.5 || top - low > 1.1 {
                wrong.push(format!(
                    "{}: the stall's sand lies {low:.2} to {top:.2} m over the sea",
                    l.id
                ));
            }
            let Some(way) = crate::host::ship_way::sea_way(&land, l) else {
                wrong.push(format!("{}: no way through the sea", l.id));
                continue;
            };
            let now = Happening {
                kind: Kind::MerchantShip,
                at: [x, sea + high(0.0, 0.0), z],
                way,
                leg: Default::default(),
                starts_s: 0.0,
                ends_s: lasts_s,
                level: 1,
            };
            let [shoal, off_span, turns] =
                crate::host::ship_way::sailed(&land, def, l, now.way.clone(), lasts_s);
            println!("{}: sand {low:.2} to {top:.2} m, least water {shoal:.1} m, {off_span:.0} m off the span, turns {turns:.1}", l.id);
            if shoal < 2.4 {
                wrong.push(format!("{}: only {shoal:.1} m of water on her way", l.id));
            }
            if turns > 5.0 {
                wrong.push(format!(
                    "{}: she turns by {turns:.1} degrees a second",
                    l.id
                ));
            }
            if off_span < 60.0 {
                wrong.push(format!("{}: {off_span:.0} m from the Concord", l.id));
            }
            if let Err(e) = build(&land, def, &now) {
                wrong.push(format!("{}: {e:?}", l.id));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
