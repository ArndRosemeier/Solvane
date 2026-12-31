//! `solvane --soak <hours>`: the standalone server's world played for hours of
//! its own time as fast as the machine can, by four players nobody steers, to
//! see whether its memory levels off. It opens no port and lists no game.
//!
//! A tour is always the same: everyone goes from place to place over the
//! whole map, fights what is there with everything their class has, loots,
//! dies now and then, leaves and comes back. After each tour it prints what
//! the Rust heap holds: a leak is a figure that goes on growing. Who holds it:
//! `SOLVANE_HEAP_SITES=<file>` (`memory_watch::sites`).
use super::*;
use engine::rng::SplitMix64;
use solvane_game::memory_watch::{heap, sites};
use solvane_rules::fight::PetCommand;
use solvane_rules::save::{Body, CharacterSave, Look, NewCharacter};

/// World time at one place, and places in a tour.
const STAY_S: usize = 20;
const PLACES: usize = 45;
const CLASSES: [&str; 4] = ["magician", "warrior", "necromancer", "druid"];

pub(super) fn run(rules: &'static Rules, args: &[String]) -> EngineResult<()> {
    let hours: f32 = args.first().map_or(Ok(2.0), |h| h.parse()).map_err(|e| bad(format!("--soak <hours>: {e}")))?;
    let saves = std::env::temp_dir().join(format!("solvane-soak-{}", std::process::id()));
    let mut server = server_mode::world_of_its_own(rules, saves.clone(), Population::Normal)?;
    let places: Vec<[f32; 2]> = server.places.iter().step_by((server.places.len() / PLACES).max(1)).copied().collect();
    let tours = (hours * 3600.0 / (STAY_S * places.len()) as f32).ceil() as usize;
    println!("{} places, {tours} tours of {:.0} minutes", places.len(), (STAY_S * places.len()) as f32 / 60.0);
    let party = (0..4u8).map(|i| hero(rules, i)).collect::<EngineResult<Vec<_>>>()?;
    let mut rng = SplitMix64::new(7);
    let mut start = 0;
    for tour in 0..=tours {
        for (i, save) in party.iter().enumerate() {
            let who = PlayerId(i as u8);
            server.looped.host.join_saved_as(who, save, server.floor(places[i])?, 0.0).map_err(bad)?;
            for c in [Cheat::God(i != 1), Cheat::Heal] {
                server.looped.host.apply_intent(who, Intent::Cheat(c));
            }
        }
        for n in 0..places.len() {
            for who in 0..4 {
                // Two and two, so that two parts of the map live at a time.
                let at = places[(n + who / 2 * places.len() / 2) % places.len()];
                let feet = server.floor(at)?;
                server.looped.host.apply_intent(PlayerId(who as u8), Intent::Cheat(Cheat::PutAt { feet, yaw_deg: 0.0 }));
            }
            for _ in 0..STAY_S * TICK_HZ as usize {
                play(&mut server.looped.host, &mut rng);
                server.looped.tick().map_err(bad)?;
            }
        }
        // They come back as they first came, so that every tour begins alike.
        for who in (0..4).map(PlayerId) {
            server.looped.host.leave(who);
        }
        server.looped.save().map_err(bad)?;
        if tour == 1 {
            sites::compare_from_next();
        }
        sites::write(&format!("tour {tour}"));
        let now = heap();
        if tour == 1 {
            start = now;
        }
        println!(
            "tour {tour}: heap {:.1} MiB ({:+.2} since tour 1), {} units, {} mobs",
            now as f64 / 1048576.0,
            if tour == 0 { 0.0 } else { (now as f64 - start as f64) / 1048576.0 },
            server.looped.host.fight().units().len(),
            server.looped.host.mobs().count(),
        );
    }
    std::fs::remove_dir_all(&saves).map_err(|e| bad(format!("{}: {e}", saves.display())))
}

fn hero(rules: &'static Rules, i: u8) -> EngineResult<CharacterSave> {
    let class = CLASSES[i as usize];
    let people = (rules.races.keys())
        .find(|p| rules.creation(p).is_ok_and(|c| c.classes.iter().any(|c| c == class)))
        .ok_or_else(|| bad(format!("no people has a {class}")))?;
    let mut c = somebody(rules, &format!("Soaker{}", "abcd".split_at(i as usize).1), people, class)?;
    c.level = 40;
    Ok(c)
}

/// A new character nobody made at a screen, for a run without a window.
pub(super) fn somebody(rules: &'static Rules, name: &str, people: &str, class: &str) -> EngineResult<CharacterSave> {
    let look = Look {
        body: Body::F, height_m: rules.creation(people).map_err(|e| bad(e.0))?.height_m[0], face_seed: 7,
        persona: Default::default(), face: Default::default(), skin_tone: 0.0, hair: String::new(),
        beard: String::new(), brows: String::new(), complexion: String::new(), hair_colour: None,
        eye_colour: None, skin_colour: None,
    };
    let deity = rules.deities_of(people, class).map_err(|e| bad(e.0))?.into_iter().next().flatten();
    let who = NewCharacter {
        name: name.into(), people: people.into(), class: class.into(), deity,
        look, world: front::WORLD.into(), seed: 7,
    };
    rules.new_character(&who, version(), 0).map_err(|e| bad(e.0))
}

/// Everyone does something now and then, and walks where the host puts them.
fn play(host: &mut Host, rng: &mut SplitMix64) {
    for who in (0..4).map(PlayerId) {
        let order = host.move_order(who);
        let Some(p) = host.player(who) else { continue };
        let feet = order.as_ref().and_then(|o| o.teleport).unwrap_or(p.feet);
        let (unit, dead) = (p.unit, p.dead_since.is_some());
        if !dead {
            host.report_motion(who, Motion { feet, grounded: true, ..Default::default() });
        }
        host.apply_intent(who, Intent::Face { yaw_deg: (rng.next_u64() % 360) as f32 });
        if rng.next_u64() % 10 != 0 {
            continue;
        }
        let known: Vec<String> = host.fight().unit(unit).sheet().abilities.iter().map(|a| a.id.clone()).collect();
        let pile = host.corpses().find(|(_, c)| c.owner == who).map(|(u, _)| u as u32);
        let any = |n: usize, r: &mut SplitMix64| (r.next_u64() % n.max(1) as u64) as usize;
        host.apply_intent(who, match any(24, rng) {
            _ if dead => Intent::Release,
            0..=3 => Intent::TabTarget,
            4 => Intent::AutoAttack(true),
            5 => Intent::Pet(PetCommand::Attack),
            6 => Intent::Pet(PetCommand::Dismiss),
            7 | 8 => Intent::Cheat(Cheat::KillTarget),
            9 => Intent::Cheat(Cheat::Heal),
            10 if any(20, rng) == 0 => Intent::Cheat(Cheat::Die),
            11 | 12 => pile.map_or(Intent::TabTarget, |corpse| Intent::Loot { corpse, index: None }),
            _ => known.get(any(known.len(), rng)).map_or(Intent::TabTarget, |a| Intent::UseAbility(a.clone())),
        });
    }
}
