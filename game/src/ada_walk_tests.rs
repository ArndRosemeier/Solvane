//! The player's own controls, body and camera on every side of Ada's room.
use super::*;
use solvane_game::host::{DoorEnd, DoorLook, Doorway, Event, Motion, OpenGround};
use solvane_game::portals::Portals;
use thirteenth_hour::{standing, tour, ArchSite, Tour, Visit};

const DT: f32 = 1.0 / 60.0;

struct Guest {
    world: World,
    host: Host,
    who: PlayerId,
    me: EntityId,
    site: ArchSite,
    visit: Visit,
    cam: Cam,
    drawn_yaw: f32,
    seen: Option<(Quat, Quat, Vec3)>,
    /// The most the body and the view turned in a frame beyond what the mouse
    /// turned them (degrees), and how far the eye went (m).
    most: [f32; 3],
}

impl Guest {
    fn new() -> EngineResult<Guest> {
        let mut world = World::new();
        let site = ArchSite::west_of(Vec3::new(-1514.0, 121.0, 3450.0));
        tour::build(&mut world, site)?;
        let at = site.threshold();
        let me = world.spawn_pivot(Place::new(at.x, at.y, at.z));
        world.add_character(me, walker(1.0))?;
        let mut host = Host::new(crate::test_rules(), OpenGround, "Palace", vec![]);
        let who = host.join("guest", at.to_array(), ArchSite::WAY_IN_DEG);
        let (visit, cam) = (Visit::default(), Cam::new(-10.0, ArchSite::WAY_IN_DEG));
        Ok(Guest { world, host, who, me, site, visit, cam, drawn_yaw: ArchSite::WAY_IN_DEG, seen: None, most: [0.0; 3] })
    }

    fn stands(&self) -> Quat {
        standing(self.cam.upright.up(), self.host.player(self.who).unwrap().yaw_deg)
    }

    /// One frame in the order of the play loop.
    fn step(&mut self, hands: tour::Hands) -> EngineResult<()> {
        let who = self.who;
        let feet = self.world.world_transform(self.me)?.w_axis.truncate();
        let turned = self.cam.carry(Some(self.site), feet, DT);
        self.drawn_yaw += turned;
        let yaw_deg = self.host.player(who).unwrap().yaw_deg + turned - hands.turn;
        self.host.apply_intent(who, Intent::Face { yaw_deg });
        self.host.apply_intent(who, Intent::Move { forward: hands.walk.y, right: hands.walk.x });
        let order = self.host.move_order(who).unwrap();
        let put_back = self.visit.update(&mut self.world, self.me, walker(1.0), Some(self.site), DT)?;
        assert!(!put_back, "hung in the air");
        let up = self.cam.upright.up();
        self.world.walk(self.me, thirteenth_hour::walking_frame(up) * Vec3::from_array(order.velocity))?;
        self.drawn_yaw += angle_diff(order.yaw_deg, self.drawn_yaw).clamp(-720.0 * DT, 720.0 * DT);
        self.cam.follow(self.drawn_yaw, DT, hands.walk != Vec2::ZERO);
        let state = self.world.character(self.me).unwrap();
        self.cam.body(feet.y, &state, DT);
        self.cam.place(&mut self.world, self.me, feet, DT);
        let view = self.world.camera();
        let now = (standing(up, self.drawn_yaw), Quat::from_mat4(&view.view_matrix()), view.eye());
        if let Some(last) = self.seen.replace(now) {
            let deg = |a: Quat, b: Quat| a.angle_between(b).to_degrees() - hands.turn.abs();
            for (most, now) in self.most.iter_mut().zip([deg(last.0, now.0), deg(last.1, now.1), last.2.distance(now.2)]) {
                *most = most.max(now);
            }
        }
        self.world.tick_physics(DT);
        let state = self.world.character(self.me).unwrap();
        self.host.report_motion(
            who,
            Motion { feet: state.feet.to_array(), grounded: state.grounded, velocity: state.velocity.to_array(), ..Motion::default() },
        );
        Ok(())
    }
}

/// Up the arch, over all six sides and home again, `each` frame told.
fn round(mut each: impl FnMut(&Guest)) -> EngineResult<Guest> {
    let mut guest = Guest::new()?;
    let site = guest.site;
    let mut home = Tour::way_in(site);
    let way = [home.clone(), Tour::all_sides(site)].concat();
    home.reverse();
    home.push(site.threshold() + Vec3::X * 1.5);
    let mut tour = Tour::new([way, home].concat());
    for frame in 0.. {
        let feet = guest.world.character(guest.me).unwrap().feet;
        let Some(hands) = tour.hands(guest.stands(), feet) else { break };
        assert!(frame < 9000, "stuck on the way to stop {} at {feet}", tour.next);
        guest.step(hands)?;
        each(&guest);
    }
    Ok(guest)
}

/// Forward leads up the arch, over all six sides and home again; the view
/// neither flips nor rolls faster than the walker goes round the curves.
#[test]
#[ignore = "slow: a host and a world, and the whole walk round the room"]
fn forward_leads_round_adas_room_and_the_view_never_flips() -> EngineResult<()> {
    let guest = round(|_| ())?;
    let [body, view, eye] = guest.most;
    println!("most in a frame: body {body:.2} deg, view {view:.2} deg, eye {eye:.3} m");
    assert!(body < 2.0 && view < 3.0 && eye < 0.35, "{:?}", guest.most);
    assert_eq!(guest.cam.upright.up(), Vec3::Y);
    let yaw = guest.drawn_yaw;
    assert_eq!(guest.cam.bearing(yaw), yaw, "on the ground the compass is the heading");
    assert!(guest.host.fight().unit(guest.host.player(guest.who).unwrap().unit).alive());
    Ok(())
}

/// Wherever somebody stands in Ada's room, a gate opened before them stands
/// on that ground, and they walk through it to its far end and back again
/// (Arnd, 2026-12-30: "i need to move to the gate. And the gate has a problem
/// too").
#[test]
#[ignore = "slow: loads the gate's sounds and builds a world for each side"]
fn a_gate_opens_upright_on_every_side_and_leads_out_and_back() -> EngineResult<()> {
    use thirteenth_hour::{room::Side, walking_frame};
    let game = solvane_base::repo::game();
    let looks = solvane_game::portals::PortalLooks::load(&game.join("../data/looks/portals.json")).map_err(bad)?;
    let site = Guest::new()?.site;
    let spots = [(0.6, 1.0, 20.0), (-2.0, 4.6, 100.0), (4.8, -3.0, 250.0)];
    for (side, (u, v, yaw)) in Side::ALL.into_iter().flat_map(|s| spots.map(|at| (s, at))) {
        let mut world = World::new();
        tour::build(&mut world, site)?;
        let away = world.spawn(Shape::box_at((0.0, -0.5, 0.0), (40.0, 1.0, 40.0), rgb(90, 90, 90))?);
        world.set_place(away, Place::new(300.0, 20.0, 0.0))?;
        world.add_body(away, engine::prelude::Body::fixed())?;
        let (at, _) = side.at(u, v);
        let feet = site.on_the_ground(site.room() + at).unwrap();
        let up = site.up_at(feet).unwrap();
        let (door_at, door_up, on) = site.along(feet, yaw, solvane_game::host::DOOR_AHEAD_M).unwrap();
        assert!(site.surface(door_at).unwrap().1.abs() < 0.02, "the sill lies on the ground");
        let near = DoorEnd { at: door_at.to_array(), yaw_deg: on + 180.0 };
        let far = DoorEnd { at: [300.0, 20.0, 0.0], yaw_deg: 70.0 };
        let door = Doorway {
            id: 1, look: DoorLook::Ley, near, far, near_up: door_up.to_array(),
            by: None, to: None, until: Some(60.0), size: None,
        };
        let mut gates = Portals::load(looks.clone(), &game.join("assets/fx"))?;
        gates.on_event(&mut world, &Event::DoorOpened(door.clone()), PlayerId(0), 0.0)?;
        gates.update(&mut world, 5.0)?;
        let what = format!("{side:?} {u} {v}");
        let ahead = |up: Vec3, yaw: f32| standing(up, yaw) * Vec3::Z;
        assert!(ahead(door_up, near.yaw_deg).dot((feet - door_at).normalize()) > 0.75, "{what}: it faces them");

        // Out: straight on along the ground, as they stand.
        let me = world.spawn_pivot(Place::new(feet.x, feet.y, feet.z));
        world.add_character(me, walker(1.0))?;
        let mut visit = Visit::default();
        let mut walk = |world: &mut World, mut up: Vec3, mut yaw: f32, gates: &mut Portals| -> EngineResult<(Vec3, Vec3, f32)> {
            for frame in 0..200 {
                visit.update(world, me, walker(1.0), Some(site), DT)?;
                let feet = world.world_transform(me)?.w_axis.truncate();
                let now = site.up_at(feet).unwrap_or(Vec3::Y);
                yaw += thirteenth_hour::carried(up, now);
                up = now;
                world.walk(me, ahead(up, yaw) * 3.0)?;
                let mut chest = feet + up;
                if let Some(out) = gates.travel(world, &mut chest, &mut yaw, frame == 0)? {
                    let step = play_loop::exit_step(chest, Vec3::ZERO, yaw, 0.0, out);
                    return Ok((step, out, yaw));
                }
                world.tick_physics(DT);
            }
            panic!("never went through")
        };
        let (out, out_up, yaw) = walk(&mut world, up, yaw, &mut gates)?;
        assert_eq!(out_up, Vec3::Y, "{what}");
        assert!((out.y - 20.0).abs() < 0.15 && angle_diff(yaw, 70.0).abs() < 25.0, "{what}: out at {out} facing {yaw}");
        assert!(ahead(Vec3::Y, 70.0).dot(out - Vec3::from_array(far.at)) > 0.3, "{what}: before the far end");

        // And back, by the same way.
        let mut gates = Portals::load(looks.clone(), &game.join("assets/fx"))?;
        gates.on_event(&mut world, &Event::DoorOpened(door), PlayerId(0), 0.0)?;
        gates.update(&mut world, 5.0)?;
        let from = Vec3::from_array(far.at) + ahead(Vec3::Y, 70.0) * 2.0 + Vec3::Y * 0.05;
        world.set_place(me, Place::new(from.x, from.y, from.z))?;
        let (back, back_up, yaw) = walk(&mut world, Vec3::Y, 250.0, &mut gates)?;
        assert!((back_up - door_up).length() < 0.01, "{what}");
        let (_, high) = site.surface(back).expect("in the room");
        assert!(high.abs() < 0.3 && back.distance(door_at) < 1.5, "{what}: back at {back}, {high} m up");
        assert!((ahead(back_up, yaw).dot(walking_frame(door_up) * Quat::from_rotation_y(near.yaw_deg.to_radians()) * Vec3::Z)) > 0.9, "{what}");
        // They stand there and walk on.
        let on = site.on_the_ground(back).unwrap();
        world.set_place(me, Place::new(on.x, on.y, on.z))?;
        let mut visit = Visit::default();
        world.set_gravity_field(None);
        for _ in 0..40 {
            visit.update(&mut world, me, walker(1.0), Some(site), DT)?;
            world.walk(me, ahead(back_up, yaw) * 2.0)?;
            world.tick_physics(DT);
        }
        let state = world.character(me).unwrap();
        assert!(state.grounded && state.feet.distance(on) > 0.8, "{what}: {state:?}");
    }
    Ok(())
}

/// The glass beside the porch stands under the feet of whoever walks over it.
/// They were set back out of it every frame: "completely stuck".
#[test]
#[ignore = "slow: builds the room's ground and glass"]
fn nobody_is_set_back_over_the_porch() -> EngineResult<()> {
    let guest = Guest::new()?;
    let (at, up) = thirteenth_hour::room::Side::SOUTH.at(0.2, 7.2);
    let feet = guest.site.room() + at + up * 0.02;
    assert!(guest.world.solid_blocks(feet, 0.05), "the glass is there");
    assert_eq!(play_loop::out_of_a_solid(&guest.world, Some(guest.site), feet), None);
    Ok(())
}

/// Arnd (2026-12-30): "completely stuck, cant move an inch. jumping tells me i
/// am in the air, but not falling." From any side of the room, with no floor
/// underfoot and without a step, Stuck puts the player on firm ground.
#[test]
#[ignore = "slow: a host and a world, and the walk up to the room's ceiling"]
fn stuck_gets_out_of_adas_room_from_the_air() -> EngineResult<()> {
    let mut guest = Guest::new()?;
    let market = guest.site.threshold() + Vec3::new(300.0, 0.0, 0.0);
    guest.world.add_collider_box(Place::new(market.x, market.y - 1.0, market.z), Vec3::new(20.0, 1.0, 20.0))?;
    guest.host.set_haven(market.to_array(), 90.0);
    let mut tour = Tour::new([Tour::way_in(guest.site), Tour::all_sides(guest.site)].concat());
    // Until a side that is not the ground's holds the walker.
    for frame in 0.. {
        assert!(frame < 9000, "never came to another side");
        let feet = guest.world.character(guest.me).unwrap().feet;
        let hands = tour.hands(guest.stands(), feet).expect("the tour goes over all sides");
        guest.step(hands)?;
        if guest.site.contains(feet) && guest.cam.upright.up().y < 0.1 && tour.next > 10 {
            break;
        }
    }
    // Off its floor, in the middle of the room.
    let room = guest.site.room();
    guest.world.set_place(guest.me, Place::new(room.x, room.y, room.z))?;
    guest.world.remove_character(guest.me);
    guest.world.add_character(guest.me, walker(1.0).up(CharacterUp::field()))?;
    assert!(guest.world.has_gravity_field());

    guest.host.apply_intent(guest.who, Intent::Unstick);
    let order = guest.host.move_order(guest.who).unwrap();
    let to = order.teleport.expect("the host puts the player down");
    guest.cam.carry(None, Vec3::from_array(to), DT);
    let mut arrival = Default::default();
    let waits = play_loop::put_down(&mut guest.world, guest.me, &mut arrival, &mut guest.visit, to, order.yaw_deg, 1.0, 1.0, Some(guest.site))?;
    assert!(!waits && !guest.world.has_gravity_field(), "the room's pull went on");
    guest.drawn_yaw = order.yaw_deg;
    for _ in 0..60 {
        guest.step(tour::Hands::default())?;
    }
    let stood = guest.world.character(guest.me).unwrap();
    assert!(stood.grounded && stood.feet.distance(market) < 0.5, "{stood:?}");
    assert!(stood.up.dot(Vec3::Y) > 0.999 && guest.cam.upright.up().dot(Vec3::Y) > 0.999);
    for _ in 0..60 {
        guest.step(tour::Hands { walk: Vec2::Y, ..Default::default() })?;
    }
    let walked = guest.world.character(guest.me).unwrap();
    assert!(walked.feet.distance(stood.feet) > 2.0, "they walk again: {walked:?}");
    Ok(())
}

/// Writes that walk down, camera and body, for the calibration scene to show
/// (`HOUR_FILM`).
#[test]
#[ignore = "slow: only writes the file that HOUR_FILM_TO names"]
fn film_the_walk_round_adas_room() -> EngineResult<()> {
    let to = engine::env::path("HOUR_FILM_TO").expect("set HOUR_FILM_TO");
    let mut film = String::new();
    round(|g| {
        let view = g.world.camera();
        let turn = Quat::from_mat4(&view.view_matrix()).inverse();
        let body = standing(g.cam.upright.up(), g.drawn_yaw);
        let feet = g.world.character(g.me).unwrap().feet;
        let line: Vec<String> = [view.eye() - g.site.room(), turn * Vec3::NEG_Z, turn * Vec3::Y, feet - g.site.room()]
            .iter()
            .flat_map(|v| v.to_array())
            .chain(body.to_array())
            .map(|n| format!("{n:.4}"))
            .collect();
        film += &(line.join(" ") + "\n");
    })?;
    std::fs::write(&to, film).map_err(|e| EngineError::InvalidValue(e.to_string()))
}
