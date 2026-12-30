//! The player's own controls, body and camera on every side of Ada's room.
use super::*;
use solvane_game::host::{Motion, OpenGround};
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
        self.visit.update(&mut self.world, self.me, walker(1.0), Some(self.site))?;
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
