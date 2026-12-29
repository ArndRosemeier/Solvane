//! Four friends on the real standalone server: its own process, the real continent, real UDP.
//! They come in, are told when it is full, travel together and apart, fight, die, come back
//! with what they own, and the world goes on after the server was started again.
//!
//! `cargo build -p solvane_game --bins`, then
//! `cargo test -p solvane_game --test real_server -- --ignored --nocapture` (about 6 minutes).

use solvane_game::coop::{HubConfig, Notice};
use solvane_game::direct::DirectGuest;
use solvane_game::host::{Host, Motion, OpenGround};
use solvane_game::intent::{Cheat, Intent, PlayerId};
use solvane_rules::save::{Body, CharacterSave, Look, NewCharacter};
use solvane_rules::Rules;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// Another for each run, so that two do not meet.
fn port() -> u16 {
    18_000 + (std::process::id() % 1000) as u16
}

fn rules() -> &'static Rules {
    solvane_rules::test_rules()
}

fn version() -> String {
    std::fs::read_to_string(solvane_base::repo::root().join("VERSION")).unwrap().trim().to_string()
}

fn character(name: &str, people: &str, class: &str) -> CharacterSave {
    let deity = rules().deities_of(people, class).unwrap()[0].clone();
    let look = Look {
        body: Body::M,
        height_m: 1.8,
        face_seed: 1,
        persona: Default::default(),
        face: Default::default(),
        skin_tone: 0.0,
        hair: String::new(),
        beard: String::new(),
        hair_colour: None,
        skin_colour: None,
        brows: String::new(),
        complexion: String::new(),
        eye_colour: None,
    };
    let new = NewCharacter {
        name: name.into(),
        people: people.into(),
        class: class.into(),
        deity,
        look,
        world: "Veridia".into(),
        seed: 3,
    };
    rules().new_character(&new, &version(), 0).unwrap()
}

/// The server's process, and what it says on its console.
struct Server {
    child: Child,
    lines: Receiver<String>,
}

impl Server {
    fn start(saves: &std::path::Path) -> Self {
        // seam-ok: the program Cargo built for this test
        let exe = std::path::Path::new(env!("CARGO_BIN_EXE_solvane"));
        let mut child = Command::new(exe)
            .args(["--server", "--port", &port().to_string(), "--saves"])
            .arg(saves)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        let (tx, lines) = channel();
        engine::parallel::spawn_background("server lines", move || {
            for l in out.lines().map_while(Result::ok) {
                eprintln!("  server: {l}");
                if tx.send(l).is_err() {
                    break;
                }
            }
        })
        .unwrap();
        let s = Server { child, lines };
        s.wait_for("Open to players");
        s
    }

    fn wait_for(&self, what: &str) {
        loop {
            let l = self.lines.recv_timeout(Duration::from_secs(400)).unwrap_or_else(|_| panic!("never said: {what}"));
            if l.contains(what) {
                return;
            }
        }
    }

    fn quit(&mut self) {
        self.child.stdin.as_mut().unwrap().write_all(b"quit\n").unwrap();
    }

    fn ended(&mut self) {
        assert!(self.child.wait().unwrap().success(), "the server ends well");
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

/// A friend's game without a picture.
struct Friend {
    brought: CharacterSave,
    guest: DirectGuest,
    copy: Host,
    out: Option<String>,
    walk: [f32; 2],
    began: Instant,
}

impl Friend {
    fn join(brought: CharacterSave, build: &str) -> Self {
        // The way the game joins from the list, with a meeting server nobody
        // can reach: the host's own address must do.
        let hub = HubConfig {
            url: String::new(),
            app: String::new(),
            key: String::new(),
            introducer: "nobody.invalid:8491".into(),
            game_port: port(),
        };
        let at = [format!("127.0.0.1:{}", port())];
        let guest = DirectGuest::find(&hub, "", &at, build, brought.clone()).unwrap();
        let copy = Host::new(rules(), OpenGround, "Joining", vec![]);
        Friend { brought, guest, copy, out: None, walk: [0.0; 2], began: Instant::now() }
    }

    fn me(&self) -> PlayerId {
        self.guest.me().expect("in the world")
    }

    fn feet(&self) -> [f32; 3] {
        self.copy.player(self.me()).unwrap().feet
    }

    /// One frame of their game, `dt` seconds long.
    fn frame(&mut self, dt: f32) {
        let make = |snap: &_, me| Host::from_snapshot(rules(), OpenGround, "Veridia", vec![], None, snap, me);
        for n in self.guest.poll(&mut self.copy, make) {
            if let Notice::Over { reason } = n {
                self.out = Some(reason);
            }
        }
        if self.out.is_some() || !self.copy.is_mirror() {
            return;
        }
        let me = self.me();
        let order = self.copy.move_order(me);
        let p = self.copy.player(me).unwrap();
        let mut feet = p.feet;
        let walk = if p.dead_since.is_some() { [0.0; 2] } else { self.walk };
        feet[0] += walk[0] * dt;
        feet[2] += walk[1] * dt;
        let feet = order.and_then(|o| o.teleport).unwrap_or(feet);
        let velocity = [walk[0], 0.0, walk[1]];
        self.copy.report_motion(me, Motion { feet, grounded: true, velocity, ..Default::default() });
        self.guest.report(&self.copy, self.began.elapsed().as_secs_f32());
        self.copy.take_events();
    }

    fn act(&mut self, i: Intent) {
        self.guest.act(&mut self.copy, i);
    }

    fn save(&self) -> CharacterSave {
        self.copy.character_save(self.me(), &self.brought, "Veridia", "veridia", 1.0, 0, &version()).unwrap()
    }

    /// The nearest living foe in sight: its unit and where it stands.
    fn foe(&self) -> Option<(usize, [f32; 3])> {
        let at = self.feet();
        let far = |f: [f32; 3]| solvane_base::flat::dist(at, f);
        (self.copy.mobs())
            .filter(|m| !m.gone() && m.dead_since.is_none() && self.copy.fight().unit(m.unit).alive())
            .map(|m| (m.unit, m.feet))
            .min_by(|a, b| far(a.1).total_cmp(&far(b.1)))
    }
}

/// Everyone's frames for up to `s` seconds or until `done`. Nobody may be put out.
fn play(friends: &mut [Friend], s: f32, mut done: impl FnMut(&mut [Friend]) -> bool) -> bool {
    let began = Instant::now();
    let mut last = Instant::now();
    while began.elapsed().as_secs_f32() < s {
        let dt = last.elapsed().as_secs_f32();
        last = Instant::now();
        for f in friends.iter_mut() {
            f.frame(dt);
            assert_eq!(f.out, None, "{} was put out", f.brought.name);
        }
        if friends.iter().all(|f| f.copy.is_mirror()) && done(friends) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    false
}

fn all_meet(friends: &mut [Friend]) {
    let n = friends.len();
    assert!(play(friends, 20.0, |f| f.iter().all(|f| f.copy.players().count() == n)), "all see each other");
}

#[test]
#[ignore = "slow: starts the real server twice and plays for minutes"]
fn four_friends_play_on_the_real_server_and_come_back_to_it() {
    let saves = std::env::temp_dir().join(format!("solvane-real-server-{}", std::process::id()));
    std::fs::create_dir_all(&saves).unwrap();
    let mut server = Server::start(&saves);
    let build = version();
    let party = [("Ada", "human", "warrior"), ("Bea", "human", "cleric"), ("Cole", "human", "wizard"), ("Dot", "human", "ranger")];

    // One of another version, four who come in, and a fifth.
    let mut old = Friend::join(character("Old", "human", "warrior"), "1.013");
    let mut friends: Vec<Friend> = party.iter().map(|(n, p, c)| Friend::join(character(n, p, c), &build)).collect();
    let refused = |f: &mut Friend, friends: &mut [Friend]| {
        play(friends, 10.0, |_| { f.frame(0.0); f.out.is_some() });
        f.out.clone().unwrap_or_else(|| panic!("{} was let in", f.brought.name))
    };
    eprintln!("another version: {}", refused(&mut old, &mut friends));
    all_meet(&mut friends);
    let mut fifth = Friend::join(character("Eve", "human", "warrior"), &build);
    eprintln!("the fifth: {}", refused(&mut fifth, &mut friends));

    // Each walks about the market; the others see it.
    for (i, f) in friends.iter_mut().enumerate() {
        f.act(Intent::Cheat(Cheat::SetLevel(20 + i as u32)));
        f.walk = [[3.0, 0.0], [0.0, 3.0], [-0.03, 0.0], [0.0, -5.0]][i];
        f.act(Intent::PartyChat(format!("Hello from {i}")));
    }
    play(&mut friends, 6.0, |_| false);
    friends.iter_mut().for_each(|f| f.walk = [0.0; 2]);
    play(&mut friends, 2.0, |_| false);
    same_places(&friends);

    // Together through the land, then each for themselves.
    let stops = [[-150.0, -2250.0], [2050.0, 700.0], [4250.0, -1500.0], [-1600.0, 1500.0], [600.0, -1250.0], [3300.0, 1150.0], [-2450.0, -400.0], [2700.0, -250.0]];
    let mut kills = 0;
    let rounds = engine::env::number::<usize>("ROUNDS").unwrap_or(1);
    for (n, stop) in stops.iter().cycle().take(stops.len() * rounds).enumerate() {
        let apart = n % 2 == 1;
        eprintln!("stop {n} {stop:?}{}", if apart { ", each their own" } else { "" });
        for i in 0..friends.len() {
            let to = if apart { stops[(n + i) % stops.len()] } else { *stop };
            let y = friends[i].feet()[1];
            friends[i].act(Intent::Cheat(Cheat::PutAt { feet: [to[0] + i as f32 * 2.0, y, to[1]], yaw_deg: 0.0 }));
        }
        play(&mut friends, 4.0, |_| false);
        kills += hunt(&mut friends, apart);
        all_meet(&mut friends);
        if misplaced(&friends) {
            for _ in 0..4 {
                play(&mut friends, 1.0, |_| false);
                eprintln!("  a second later: {}", misplaced(&friends));
            }
            same_places(&friends);
        }
    }
    eprintln!("{kills} foes fell");
    assert!(kills > 0, "they won a fight");

    // One dies, gets up at home and finds the grave again.
    friends[1].act(Intent::Cheat(Cheat::Die));
    assert!(play(&mut friends, 5.0, |f| f[1].copy.player(f[1].me()).unwrap().kit.gravestone.is_some()), "a stone");
    let stone = friends[1].copy.player(friends[1].me()).unwrap().kit.gravestone.clone().unwrap();
    friends[1].act(Intent::Release);
    assert!(play(&mut friends, 8.0, |f| f[1].copy.player(f[1].me()).unwrap().dead_since.is_none()), "up again");
    play(&mut friends, 1.0, |_| false);
    // Leaves with the stone standing, comes back: it is still there.
    let mine = friends[1].save();
    assert_eq!(mine.gravestone.as_ref().map(|s| s.feet), Some(stone.feet));
    let mut gone = friends.remove(1);
    gone.guest.leave();
    assert!(play(&mut friends, 8.0, |f| f.iter().all(|f| f.copy.players().count() == 3)), "the others see it");
    friends.push(Friend::join(mine.clone(), &build));
    all_meet(&mut friends);
    let back = friends.last().unwrap();
    eprintln!("back: level {} stone {:?}", back.save().level, back.save().gravestone.map(|s| s.feet));
    assert_eq!((back.save().level, &back.save().inventory), (mine.level, &mine.inventory));
    let at = stone.feet;
    friends[3].act(Intent::Cheat(Cheat::PutAt { feet: at, yaw_deg: 0.0 }));
    assert!(play(&mut friends, 10.0, |f| f[3].copy.player(f[3].me()).unwrap().kit.gravestone.is_none()), "the grave is found");

    // A friend's machine dies without a word: the others go on, and they come back in.
    let crashed = friends.remove(2);
    let theirs = crashed.save();
    drop(crashed);
    let quiet = Instant::now();
    assert!(play(&mut friends, 40.0, |f| f.iter().all(|f| f.copy.players().count() == 3)), "the lost one is gone");
    eprintln!("gone {:.0} s after the last word", quiet.elapsed().as_secs_f32());
    friends.push(Friend::join(theirs, &build));
    all_meet(&mut friends);

    // The server closes: everyone hears it, and the world goes on later.
    let kept: Vec<_> = friends.iter().map(Friend::save).collect();
    server.quit();
    let began = Instant::now();
    while friends.iter().any(|f| f.out.is_none()) && began.elapsed().as_secs() < 20 {
        friends.iter_mut().for_each(|f| f.frame(0.0));
        std::thread::sleep(Duration::from_millis(15));
    }
    eprintln!("told on closing: {:?}", friends.iter().map(|f| f.out.clone()).collect::<Vec<_>>());
    assert!(friends.iter().all(|f| f.out.is_some()));
    server.ended();
    let mut server = Server::start(&saves);
    let mut friends: Vec<Friend> = kept.into_iter().map(|c| Friend::join(c, &build)).collect();
    all_meet(&mut friends);
    play(&mut friends, 3.0, |_| false);
    friends.iter_mut().for_each(|f| f.guest.leave());
    server.quit();
    server.ended();
    std::fs::remove_dir_all(&saves).unwrap();
}

fn misplaced(friends: &[Friend]) -> bool {
    let mut bad = false;
    for f in friends {
        for o in friends {
            let (seen, is) = (f.copy.player(o.me()).unwrap(), o.copy.player(o.me()).unwrap());
            if solvane_base::flat::dist(seen.feet, is.feet) >= 0.6 {
                bad = true;
                eprintln!("  {} sees {} at {:?}, is at {:?}, dead {:?}", f.brought.name, o.brought.name, seen.feet, is.feet, is.dead_since);
            }
        }
    }
    bad
}

/// Everyone's copy has every friend where that friend stands themselves.
fn same_places(friends: &[Friend]) {
    for f in friends {
        for other in friends {
            let there = f.copy.player(other.me()).unwrap().feet;
            let d = solvane_base::flat::dist(there, other.feet());
            if d >= 0.6 {
                for g in friends {
                    let seen: Vec<_> = friends.iter().map(|o| g.copy.player(o.me()).unwrap().feet.map(f32::round)).collect();
                    eprintln!("  {}'s game: {seen:?}", g.brought.name);
                }
            }
            assert!(d < 0.6, "{} sees {} {d:.1} m off", f.brought.name, other.brought.name);
        }
    }
}

/// They go for the nearest foe, all for one unless `apart`. How many fell.
fn hunt(friends: &mut [Friend], apart: bool) -> usize {
    let first = friends[0].foe();
    let foes: Vec<_> = friends.iter().map(|f| if apart { f.foe() } else { first }).collect();
    for (f, foe) in friends.iter_mut().zip(&foes) {
        let Some((u, at)) = *foe else {
            eprintln!("  {} sees no foe at {:?}", f.brought.name, f.feet());
            continue;
        };
        f.act(Intent::Cheat(Cheat::Heal));
        f.act(Intent::Cheat(Cheat::PutAt { feet: [at[0] + 1.5, at[1], at[2]], yaw_deg: 270.0 }));
        f.act(Intent::Target(Some(u as u32)));
        f.act(Intent::AutoAttack(true));
    }
    let mut turn = 0usize;
    play(friends, 12.0, |fs| {
        turn += 1;
        for (f, foe) in fs.iter_mut().zip(&foes) {
            let mine = f.copy.player(f.me()).unwrap().unit;
            let known: Vec<String> = f.copy.fight().unit(mine).sheet().abilities.iter().map(|a| a.id.clone()).collect();
            if turn % 20 == 0 && !known.is_empty() {
                f.act(Intent::UseAbility(known[turn / 20 % known.len()].clone()));
            }
            if let Some((u, _)) = foe {
                // Stay with it.
                if let Some(m) = f.copy.mob(*u) {
                    let (a, b) = (f.feet(), m.feet);
                    let far = solvane_base::flat::dist(a, b);
                    let mps = if far > 2.0 { 6.0 / far } else { 0.0 };
                    f.walk = [(b[0] - a[0]) * mps, (b[2] - a[2]) * mps];
                }
            }
        }
        let dead = |f: &Friend, foe: &Option<(usize, [f32; 3])>| foe.is_none_or(|(u, _)| f.copy.mob(u).is_none_or(|m| m.dead_since.is_some()));
        fs.iter().zip(&foes).all(|(f, foe)| dead(f, foe))
    });
    let mut fell = 0;
    for (f, foe) in friends.iter_mut().zip(&foes) {
        f.walk = [0.0; 2];
        f.act(Intent::AutoAttack(false));
        if let Some((u, _)) = foe.filter(|(u, _)| f.copy.mob(*u).is_some_and(|m| m.dead_since.is_some())) {
            fell += 1;
            f.act(Intent::Loot { corpse: u as u32, index: None });
        }
        if f.copy.player(f.me()).unwrap().dead_since.is_some() {
            eprintln!("  {} fell", f.brought.name);
            f.act(Intent::Release);
        }
        f.act(Intent::Cheat(Cheat::Heal));
    }
    play(friends, 1.5, |_| false);
    fell
}
