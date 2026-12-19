//! The host as the world of the game server: a player joins with their
//! character over the server's own link, sees what is in their circle and
//! nothing beyond, and their intents reach the host.

use solvane_game::host::server::{Brought, HostWorld, SeatNet, Seats, Solvane};
use solvane_game::host::{starting_inventory, Born, Host, OpenGround};
use solvane_game::intent::{Intent, PlayerId};
use solvane_rules::save::{Body, CharacterSave, Look, NewCharacter};
use solvane_rules::Rules;
use solvane_server::transport::memory::{self, ClientEnd, ServerEnd};
use solvane_server::{Server, Settings, Standing, View};
use std::path::PathBuf;
use std::sync::OnceLock;

const BUILD: &str = "test";

fn rules() -> &'static Rules {
    static R: OnceLock<Rules> = OnceLock::new();
    R.get_or_init(|| {
        Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
    })
}

fn recruit(r: &Rules, name: &str) -> CharacterSave {
    let (people, class) = ("human", "warrior");
    let mut c = r
        .new_character(
            &NewCharacter {
                name: name.into(),
                people: people.into(),
                class: class.into(),
                deity: r.deities_of(people, class).unwrap()[0].clone(),
                look: Look {
                    body: Body::M,
                    height_m: 1.8,
                    face_seed: 1,
                    persona: Default::default(),
                    face: Default::default(),
                    skin_tone: 0.0,
                    hair: String::new(),
                    beard: String::new(),
                    hair_colour: "#5a3c26".into(),
                    skin_colour: String::new(),
                    eye_colour: "#4a6b8a".into(),
                },
                world: "Veridia".into(),
                seed: 3,
            },
            "test",
            0,
        )
        .unwrap();
    c.level = 10;
    c.inventory = starting_inventory(r, class, c.level, PlayerId(1), 3).unwrap();
    c
}

struct Bench {
    host: Host,
    seats: Seats,
    server: Server<Solvane, ServerEnd>,
}

impl Bench {
    fn new() -> Self {
        let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
        host.enable_net_events();
        Bench {
            host,
            seats: Seats::default(),
            server: Server::new(memory::network(), Settings::new(BUILD)),
        }
    }

    fn run(&mut self, views: &mut [&mut View<Solvane, ClientEnd>], ticks: usize) {
        let arrive = |_: &Host, _: PlayerId| ([0.0, 0.0, 5.0], 0.0);
        for _ in 0..ticks {
            let mut world = HostWorld {
                host: &mut self.host,
                seats: &mut self.seats,
                clock_s: 3600.0,
                arrive: &arrive,
                mover: None,
            };
            self.server.tick(&mut world);
            for v in views.iter_mut() {
                v.poll(0.05).expect("good data");
            }
        }
    }
}

fn id(u: usize) -> solvane_server::UnitId {
    solvane_server::UnitId(u as u32)
}

#[test]
fn a_player_joins_sees_the_mob_near_them_and_not_the_one_far_away() {
    let mut b = Bench::new();
    let near = b
        .host
        .spawn_mob("redjaw_guard", 10, [20.0, 0.0, 0.0], 270.0, 0, 0)
        .unwrap();
    let far = b
        .host
        .spawn_mob("redjaw_guard", 10, [2000.0, 0.0, 0.0], 270.0, 0, 0)
        .unwrap();
    let mut v = View::<Solvane, _>::join(
        b.server.net.connect(),
        BUILD,
        "Bea",
        Brought(recruit(rules(), "Bea")),
    );
    b.run(&mut [&mut v], 3);
    assert!(
        matches!(v.standing, Standing::In { .. }),
        "{:?}",
        v.standing
    );
    assert_eq!(v.private(), Some(&SeatNet(PlayerId(1))));
    let bea = b
        .host
        .player(PlayerId(1))
        .expect("Bea plays in the host's world");
    assert_eq!(bea.name, "Bea");
    match &v.unit(id(near)).expect("the near mob is in sight").info {
        Born::Mob { mob } => assert_eq!(mob.creature, "redjaw_guard"),
        other => panic!("{other:?}"),
    }
    assert!(v.unit(id(far)).is_none(), "2 km away is out of the circle");
    assert!(v.shared().is_some());

    // Her intent reaches the host: she targets the mob.
    v.act(Intent::Target(Some(near as u32)));
    b.run(&mut [&mut v], 2);
    let mine = b.host.player(PlayerId(1)).unwrap().unit;
    assert_eq!(b.host.fight().unit(mine).target(), Some(near));
    assert_eq!(
        v.unit(id(mine)).expect("her own unit").state.fight.target,
        Some(near),
        "and her screen hears it back"
    );
}
