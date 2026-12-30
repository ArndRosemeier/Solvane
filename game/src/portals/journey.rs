//! The same recipe drives a portal in the world and the flight through it.
use super::*;
use solvane_areas::embassies::{CITIES, HUB};
use solvane_base::flat;

/// The journey a released spirit takes from its body to its bind point.
const RELEASE: &str = "release";

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Journeys {
    styles: BTreeMap<String, Style>,
    #[serde(default)]
    routes: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
// Stable numeric tags shared with tunnel.wgsl.
#[repr(u8)]
pub(super) enum Form {
    Prism = 0,
    Vine = 1,
    Tide = 2,
    Seal = 3,
    Leaf = 4,
    Scale = 5,
    Rift = 6,
    Ice = 7,
    Forge = 8,
    Gear = 9,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Style {
    pub form: Form,
    pub rays: u8,
    pub twist: f32,
    pub rate: f32,
    pub ink: [u8; 3],
    pub light: [u8; 3],
    pub spark: [u8; 3],
}

/// The surface of every doorway; a journey's look is in its parameters.
pub(crate) fn way_through() -> CustomMaterial {
    CustomMaterial::new(
        "Way through",
        concat!(
            include_str!("tunnel.wgsl"),
            "\n",
            include_str!("journey.wgsl")
        ),
    )
}

impl PortalLooks {
    /// The loading calibration uses the same camera and shader as the live gate.
    pub fn preview(
        &self,
        world: &mut World,
        frame: &Frame,
        shader: &UiShader,
        key: &str,
        t: f32,
        exit: f32,
    ) -> EngineResult<()> {
        let start = *self
            .journeys
            .styles
            .get(key)
            .ok_or_else(|| EngineError::InvalidValue(format!("Unknown journey {key}")))?;
        if frame.first {
            let mat = world.add_material(self.material(key))?;
            let id = world.place_prepared(
                surface(self.doorway.width_m, self.doorway.height_m)?,
                Place::new(0., self.doorway.height_m * 0.5, 4.).with_yaw_deg(180.),
            )?;
            world.set_custom_material(id, mat)?;
            world.set_casts_shadow(id, false)?;
        }
        let coverage = approach::coverage(t);
        if coverage > 0. {
            let centre = Vec3::new(0., self.doorway.height_m * 0.5, 4.);
            let entry = flight::Entry::new(world.camera(), centre, Quat::from_rotation_y(PI), self.doorway.width_m);
            flight::View::new(shader, entry, &self.doorway, Passage { start, end: start }).paint(
                &frame.ui,
                frame.time,
                t.max(0.),
                exit,
                coverage,
            );
        }
        Ok(())
    }

    pub(super) fn material(&self, key: &str) -> CustomMaterial {
        let mut mat = way_through();
        mat.params = self.journeys.styles[key].params(&self.doorway);
        mat
    }
}

impl Journeys {
    pub(super) fn check(&self) -> Result<(), String> {
        for name in CITIES
            .into_iter()
            .chain([HUB, "ley", "grove", RELEASE])
            .chain(self.routes.values().map(String::as_str))
        {
            if !self.styles.contains_key(name) {
                return Err(format!("Missing portal journey {name}"));
            }
        }
        for (name, s) in &self.styles {
            if !(3..=32).contains(&s.rays)
                || !(0.1..=4.).contains(&s.rate)
                || !(-2.0..=2.).contains(&s.twist)
            {
                return Err(format!("Invalid portal journey {name}"));
            }
        }
        Ok(())
    }

    pub(super) fn recipe<'a>(&'a self, door: &Doorway) -> Option<&'a str> {
        if door.look == DoorLook::Cave {
            return None;
        }
        if let Some(key) = door.to.as_ref().and_then(|id| self.routes.get(id)) {
            return Some(key);
        }
        if door.look == DoorLook::Embassy {
            // Older hosts sent no city key. Use the hub's brass gate for them.
            return Some(
                door.to
                    .as_ref()
                    .and_then(|id| self.styles.get_key_value(id))
                    .map_or(HUB, |(key, _)| key.as_str()),
            );
        }
        Some(door.look.key())
    }

    pub(super) fn passage(&self, door: &Doorway, returning: bool) -> Option<Passage> {
        let start = *self.styles.get(self.recipe(door)?)?;
        let end = if returning && door.look == DoorLook::Embassy {
            self.styles[HUB]
        } else {
            start
        };
        Some(Passage { start, end })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Passage {
    pub start: Style,
    pub end: Style,
}

/// One small, opaque, local surface. The shared Engine portal planes used
/// for spell traversal stay out of the render pass.
pub(super) fn surface(w: f32, h: f32) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let mut point = |p: Vec2| -> EngineResult<_> {
        let id = m.add_point((p.x, p.y, 0.))?;
        m.set_point_normal(id, Vec3::Z)?;
        m.set_point_uv(id, [2. * p.x / w, 2. * p.y / h])?;
        Ok(id)
    };
    let mid = point(Vec2::ZERO)?;
    let ring = (0..EDGE_POINTS)
        .map(|i| point(edge(w, h, i as f32 / EDGE_POINTS as f32 * TAU, 1.)))
        .collect::<EngineResult<Vec<_>>>()?;
    for i in 0..EDGE_POINTS {
        m.add_triangle(mid, ring[i], ring[(i + 1) % EDGE_POINTS])?;
        m.add_triangle(mid, ring[(i + 1) % EDGE_POINTS], ring[i])?;
    }
    Ok(m.prepare())
}

#[derive(Default)]
pub(super) enum Flight {
    #[default]
    Idle,
    Covered {
        settled: u8,
        elapsed: f32,
        reveal_s: f32,
    },
    Revealing(f32),
}

pub const REVEAL_S: f32 = 0.52;

impl Flight {
    pub(super) fn start(&mut self, world: &mut World, screen: LoadingScreen, reveal_s: f32) {
        world.show_loading(screen);
        world.set_loading_upload_budget(Some(std::time::Duration::from_millis(32)));
        *self = Self::Covered {
            settled: 0,
            elapsed: 0.,
            reveal_s,
        };
    }

    fn poll(&mut self, world: &mut World, feet: Vec3, local_ready: bool, dt: f32) -> bool {
        match self {
            Self::Idle => return false,
            Self::Covered { settled, elapsed, reveal_s } => {
                *elapsed += dt;
                // Don't hold a player forever for the distant horizon. Even
                // then require the actual landing, town and people, and let
                // Engine finish the uploads synchronously under cover.
                let slow = *elapsed >= 90.;
                if slow {
                    world.set_loading_upload_budget(None);
                }
                let ready = local_ready
                    && !world.loading_uploads_pending()
                    // The land is in the world before its meshes are on the
                    // card: without them the exit opens on ground with holes.
                    && (slow || !world.land_pending())
                    && world
                        .stream()
                        .is_none_or(|s| s.ground_ready_at(feet) && (slow || s.is_ready()));
                // The new camera and its first complete uploads must have
                // made it through the renderer before revealing the exit.
                *settled = if ready { *settled + 1 } else { 0 };
                if *settled == 3 {
                    let reveal_s = *reveal_s;
                    world.hide_loading(reveal_s);
                    *self = Self::Revealing(reveal_s);
                }
            }
            Self::Revealing(left) => {
                *left -= dt;
                if *left <= 0. {
                    *self = Self::Idle;
                    return true;
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_and_long_flights_both_wait_for_a_stable_view() {
        for delay in [0, 40, 100] {
            let mut world = World::new();
            let mut f = Flight::Covered {
                settled: 0,
                elapsed: 0.,
                reveal_s: REVEAL_S,
            };
            for _ in 0..delay {
                assert!(!f.poll(&mut world, Vec3::ZERO, false, 1.));
            }
            for ready in [true, true, false, true, true] {
                assert!(!f.poll(&mut world, Vec3::ZERO, ready, 0.016));
                assert!(matches!(f, Flight::Covered { .. }));
            }
            assert!(!f.poll(&mut world, Vec3::ZERO, true, 0.016));
            assert!(matches!(f, Flight::Revealing(_)));
            assert!(f.poll(&mut world, Vec3::ZERO, true, REVEAL_S));
            assert!(!f.poll(&mut world, Vec3::ZERO, true, REVEAL_S));
        }
    }

    #[test]
    fn embassy_returns_shift_to_the_hub_and_route_overrides_leave_caves_alone() {
        let mut book =
            serde_json::from_str::<PortalLooks>(include_str!("../../../data/looks/portals.json"))
                .unwrap()
                .journeys;
        let end = DoorEnd {
            at: [0.; 3],
            yaw_deg: 0.,
        };
        let mut door = Doorway {
            id: 1,
            near_up: crate::host::upward(),
            near: end,
            far: end,
            by: None,
            until: None,
            size: None,
            look: DoorLook::Embassy,
            to: Some("vael_root".into()),
        };
        let back = book.passage(&door, true).unwrap();
        assert_eq!(back.start.form, Form::Vine);
        assert_eq!(back.end.form, book.styles[HUB].form);
        door.look = DoorLook::Ley;
        door.to = Some("gate:deep".into());
        book.routes.insert("gate:deep".into(), "abyss".into());
        assert_eq!(book.passage(&door, false).unwrap().start.form, Form::Rift);
        door.look = DoorLook::Cave;
        assert!(book.passage(&door, false).is_none());
    }

    #[test]
    fn tunnel_encloses_the_whole_door_and_preserves_its_aspect() {
        let mut looks =
            serde_json::from_str::<PortalLooks>(include_str!("../../../data/looks/portals.json"))
                .unwrap();
        for (w, h) in [(2.5, 3.6), (1.8, 4.0), (5.0, 3.0)] {
            looks.doorway.width_m = w;
            looks.doorway.height_m = h;
            let surface = looks.material("ley");
            let [_, aspect, radius_sq, power] = surface.params[3];
            assert!(!surface.see_through);
            assert!((aspect * h - w).abs() < 1e-5);
            for j in 0..EDGE_POINTS {
                let v = edge(w, h, TAU * j as f32 / EDGE_POINTS as f32, 1.);
                let uv = v / Vec2::new(w * 0.5, h * 0.5);
                assert!(uv.length_squared() <= radius_sq + 1e-5);
                let rim = uv.x.abs().powf(power) + uv.y.abs().powf(power);
                assert!((rim - 1.).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn recipes_are_bounded_and_share_one_valid_material() {
        let looks =
            serde_json::from_str::<PortalLooks>(include_str!("../../../data/looks/portals.json"))
                .unwrap();
        looks.material("sylvaris").check().unwrap();
        flight_shader().unwrap();
        let mut book = looks.journeys;
        book.check().unwrap();
        assert_ne!(book.styles["khaz_durn"].form, book.styles["sylvaris"].form);
        book.styles.remove("valenport");
        assert!(book.check().is_err());
        book.styles
            .insert("valenport".into(), book.styles["oakhaven"]);
        book.check().unwrap();
        book.styles.remove(RELEASE);
        assert!(book.check().is_err());
    }
}

impl Portals {
    pub fn travelling(&self) -> bool {
        !matches!(self.flight, Flight::Idle)
    }

    pub fn board(&mut self, world: &mut World, door: &Doorway, returning: bool) {
        if let Some(p) = self.looks.journeys.passage(door, returning) {
            let size = &self.looks.doorway;
            let source = if returning { door.far } else { door.near };
            let turn = door.stands()[usize::from(returning)];
            let centre = Vec3::from_array(source.at)
                + turn * Vec3::Y * (0.5 * size.height_m - size.sunk_m);
            let entry = flight::Entry::new(world.camera(), centre, turn, size.width_m);
            self.flight.start(
                world,
                flight::View::new(&self.flight_shader, entry, size, p).screen(),
                REVEAL_S,
            );
        }
    }

    /// A released spirit leaves its body through a doorway that opens
    /// where the camera looks and flies home covered, like a long journey,
    /// while the host puts it at its bind point and the land there loads.
    pub(super) fn wake_at_home(&mut self, world: &mut World) {
        if self.travelling() {
            return;
        }
        let camera = world.camera();
        let centre = camera.target();
        let back = camera.eye() - centre;
        let size = &self.looks.doorway;
        let entry = flight::Entry::new(camera, centre, Quat::from_rotation_y(flat::yaw_of(back).to_radians()), size.width_m);
        let spirit = self.looks.journeys.styles[RELEASE];
        let passage = Passage {
            start: spirit,
            end: spirit,
        };
        self.flight.start(
            world,
            flight::View::new(&self.flight_shader, entry, size, passage).screen(),
            REVEAL_S,
        );
    }

    pub fn landed(&mut self, world: &mut World, feet: Vec3, ready: bool, dt: f32) -> bool {
        self.flight.poll(world, feet, ready && !self.picture_asked(), dt)
    }

    /// Engine links normally combine crossing and rendering. Spells only need
    /// the first. Expose both faces to the sweep, never to the renderer.
    /// Cave links stay live. Embassies are crossed exclusively on the host.
    fn spell_links(&self, world: &mut World, on: bool) -> EngineResult<()> {
        for s in &self.shown {
            if let Some(back) = s.back {
                world.set_portal_enabled(s.portal, on)?;
                world.set_portal_enabled(back, on)?;
            }
        }
        Ok(())
    }

    /// Takes whoever stands along `up` with this heading through an open
    /// doorway, on a floor or out of a wall. Whether it did: `chest`, `up` and
    /// `yaw` are then as they come out.
    pub fn travel(
        &mut self,
        world: &mut World,
        chest: &mut Vec3,
        up: &mut Vec3,
        yaw: &mut f32,
        reset: bool,
    ) -> EngineResult<bool> {
        // Engine asks this far over the feet it is given: here at the chest,
        // so that no sill catches anybody.
        const OVER_FEET_M: f32 = 0.25;
        let from = *chest;
        let mut low = from - *up * OVER_FEET_M;
        self.spell_links(world, !reset)?;
        let crossed = world.travel_upright(&mut low, up, yaw).is_some();
        self.spell_links(world, false)?;
        if !crossed {
            return Ok(false);
        }
        if up.y > 0.9999 {
            *up = Vec3::Y;
        }
        *chest = low + *up * OVER_FEET_M;
        if reset {
            return Ok(false);
        }
        if let Some((door, returning)) = self.shown.iter().find_map(|s| {
            let returning = s.door.spell_step(from.to_array(), chest.to_array())?;
            Some((s.door.clone(), returning))
        }) {
            self.board(world, &door, returning);
        }
        Ok(true)
    }
}
