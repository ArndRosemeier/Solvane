//! `solvane --server` (what `solvane-server` starts): the world built by the
//! game's own setup, without a window, run by the standalone server
//! (`standalone.rs`). Players join it with Join game.

use super::*;
use solvane_game::standalone::{Keep, ServerLoop};
use solvane_rules::data::Challenge;
use solvane_rules::XpRate;
use std::collections::BTreeMap;

/// The world a standalone server keeps, in its own save folder.
const SERVER_WORLD: &str = "Server";

/// What the command line asks of the server.
struct ServerArgs {
    name: String,
    port: Option<u16>,
    saves: Option<std::path::PathBuf>,
    xp: XpRate,
    difficulty: Challenge,
    monsters: Population,
    quit_with_console: bool,
}

const USAGE: &str = "solvane-server [--name <game name>] [--port <UDP port>] [--saves <folder>] [--xp <multiplier>]
               [--difficulty <level>] [--monsters <density>] [--quit-with-console]

Runs a Solvane world without a window. Players find it under Join game.
  --name   the game's name in the list of open games (default: Solvane server)
  --port   the UDP port players connect to (default: game_port in game/coop.json, 8492);
           forward it on the router when players come from outside your network
  --saves  where the world is kept (default: the save folder's `server` folder)
  --xp     how fast everyone in this world levels: 0.2, 0.6, 1, 1.5 or 2 (default: 1)
  --difficulty  how hard the fights are: story, normal, veteran, hard or legend (default: normal)
  --monsters    how many roam the wild: low, normal or high (default: normal)
  --quit-with-console  save and stop when the console closes (for a program that starts the server)
These settings are not kept in the world: give them at every start. server_launcher/ is a window for them.
On the console: `players`, `save`, `quit`.";

impl ServerArgs {
    fn parse(args: &[String]) -> Result<Option<Self>, String> {
        let mut out = ServerArgs {
            name: "Solvane server".into(),
            port: None,
            saves: None,
            xp: XpRate::Normal,
            difficulty: Challenge::Normal,
            monsters: Population::Normal,
            quit_with_console: false,
        };
        let mut it = args.iter();
        while let Some(a) = it.next() {
            let mut value = || {
                it.next()
                    .cloned()
                    .ok_or_else(|| format!("{a} needs a value\n\n{USAGE}"))
            };
            match a.as_str() {
                "--name" => out.name = value()?,
                "--port" => {
                    let v = value()?;
                    out.port = Some(
                        v.parse()
                            .map_err(|_| format!("--port expects a number, not `{v}`"))?,
                    );
                }
                "--saves" => out.saves = Some(value()?.into()),
                "--xp" => {
                    let v = value()?;
                    out.xp = XpRate::named(&v)
                        .ok_or_else(|| format!("--xp expects 0.2, 0.6, 1, 1.5 or 2, not `{v}`"))?;
                }
                "--difficulty" => {
                    let v = value()?;
                    out.difficulty = Challenge::named(&v).ok_or_else(|| format!("--difficulty expects story, normal, veteran, hard or legend, not `{v}`"))?;
                }
                "--monsters" => {
                    let v = value()?;
                    out.monsters = Population::named(&v).ok_or_else(|| {
                        format!("--monsters expects low, normal or high, not `{v}`")
                    })?;
                }
                "--quit-with-console" => out.quit_with_console = true,
                "--help" | "-h" => return Ok(None),
                other => return Err(format!("Unknown argument `{other}`\n\n{USAGE}")),
            }
        }
        if out.name.trim().is_empty() {
            return Err("--name cannot be empty".into());
        }
        Ok(Some(out))
    }
}

/// Builds the world as the game does and runs it until `quit`.
pub(super) fn run(rules: &'static Rules, args: &[String]) -> EngineResult<()> {
    let Some(args) = ServerArgs::parse(args).map_err(bad)? else {
        println!("{USAGE}");
        return Ok(());
    };
    println!(
        "Solvane server {}: building the world (this takes a while)...",
        version()
    );
    let started = std::time::Instant::now();
    let looped = build(rules, &args)?;
    println!(
        "The world is ready ({:.0} s).",
        started.elapsed().as_secs_f32()
    );
    looped.run(args.quit_with_console).map_err(bad)
}

/// The world, its server open to players, and the loop that runs it.
fn build(rules: &'static Rules, args: &ServerArgs) -> EngineResult<ServerLoop> {
    let Land {
        built,
        continent,
        map_id,
        area,
        veyn_rules,
        thornwall_rules,
        camps,
        overland_guidelines,
        looks,
        continent_id,
        encounters,
        pockets_plan,
        ..
    } = prepare_land(rules)?;
    let map_towns = Arc::new(solvane_game::towns::MapTowns::new(continent.clone()));
    let WorldHost {
        mut host,
        camp_plans,
        ..
    } = world_host(
        &map_towns,
        &continent,
        built,
        &area,
        rules,
        &veyn_rules,
        &thornwall_rules,
    )?;
    world_books(
        &mut host,
        &continent,
        rules,
        &root().join("../data/world").join(&continent_id),
    )?;
    host.set_world(format!("{}@{SERVER_WORLD}", front::WORLD));
    // Mobs find their way round the field walls, camps and pockets (as in the game).
    let mut walk = WalkMap::from_area(&area, area.map.bounds, 0.5);
    solvane_game::camps::block(&mut walk, &camp_plans);
    solvane_game::pockets::block(&mut walk, &pockets_plan);
    host.set_walk_map(Arc::new(walk), Some(map_towns.clone()));
    let floor = {
        let towns = map_towns.clone();
        move |x: f32, z: f32, y: Option<f32>| towns.camp_floor(x, z, y)
    };
    let mut overland = solvane_game::host::overland::OverlandStreamer::new(
        overland_guidelines.clone(),
        continent.clone(),
        Arc::new(solvane_game::ambient::CritterLand {
            area: area.clone(),
            continent: continent.clone(),
        }),
        looks,
        rules,
        floor,
    )
    .with_encounters(&mut host, camps, &encounters);
    let homes = homes(
        rules,
        &continent,
        &map_towns,
        &encounters,
        &opening_starts(&continent.map.id)?,
    )?;
    host.set_xp_rate(args.xp.times());
    overland.set_population(args.monsters);
    let (keep, clock_s) = keep(rules, args, &mut host, &area, &continent)?;
    if !host.choose_difficulty(args.difficulty) {
        return Err(bad(
            "the difficulty could not be set: the world started in a fight",
        ));
    }
    println!(
        "Difficulty {} (--difficulty), monsters {} (--monsters), everyone levels at ×{} (--xp).",
        args.difficulty.key(),
        args.monsters.key(),
        args.xp.times()
    );
    let server = open(rules, args, &mut host)?;
    let ground = {
        let towns = map_towns.clone();
        // Use the nominal swimming height when the server has no model.
        move |mob: &solvane_game::host::Mob, at| towns.mob_y(mob, at, 1.6)
    };
    let arrive = {
        let towns = map_towns.clone();
        move |_: &Host, _: PlayerId, c: &CharacterSave| arrival(c, &map_id, &towns, &homes)
    };
    Ok(ServerLoop {
        host,
        server,
        overland: Some(overland),
        ground: Box::new(ground),
        arrive: Box::new(arrive),
        clock_s,
        sky_speed: SkyClock::speed_from(None).map_err(bad)?,
        keep: Some(keep),
    })
}

/// Resolve the same new-character arrivals as the client once per server.
/// Veridia shares Cinderwick market across all peoples.
pub(super) fn homes(
    rules: &'static Rules,
    continent: &Arc<Continent>,
    map_towns: &Arc<solvane_game::towns::MapTowns>,
    encounters: &EncountersFile,
    starts: &Starts,
) -> EngineResult<BTreeMap<String, ([f32; 3], f32)>> {
    let spots = solvane_game::gate::Land::new(continent.clone(), map_towns.clone(), encounters);
    let mut out = BTreeMap::new();
    for people in rules.races.keys() {
        let home = starts.of(people).map_err(bad)?;
        let end = spots.start(home).map_err(|e| {
            bad(format!(
                "starts.json: the start of the people {people}: {e}"
            ))
        })?;
        let raised = home
            .spot
            .as_deref()
            .is_some_and(solvane_areas::destinations::Spot::raised);
        let y = if raised {
            end.at[1]
        } else {
            continent.height(end.at[0], end.at[2])
        };
        out.insert(
            people.clone(),
            (
                map_towns.safe_arrival([end.at[0], y + 0.05, end.at[2]]),
                end.yaw_deg,
            ),
        );
    }
    Ok(out)
}

/// Restore a saved position on this map before considering a fresh arrival.
pub(super) fn arrival(
    c: &CharacterSave,
    map_id: &str,
    towns: &solvane_game::towns::MapTowns,
    homes: &BTreeMap<String, ([f32; 3], f32)>,
) -> ([f32; 3], f32) {
    if let Some(p) = c.place.as_ref().filter(|p| p.map == map_id) {
        let y = towns.restore_floor(p.feet) + 0.05;
        return (towns.safe_arrival([p.feet[0], y, p.feet[2]]), p.yaw_deg);
    }
    homes
        .get(&c.people)
        .or_else(|| homes.values().next())
        .copied()
        .unwrap_or(([0.0; 3], 0.0))
}

/// The server's own world save, loaded into the host; and the world clock.
fn keep(
    rules: &'static Rules,
    args: &ServerArgs,
    host: &mut Host,
    area: &Arc<solvane_areas::Area>,
    continent: &solvane_areas::continent::Continent,
) -> EngineResult<(Keep, f64)> {
    let dir = args
        .saves
        .clone()
        .unwrap_or_else(|| default_save_root().join("server"));
    let saves = SaveDir::new(dir.clone(), rules);
    let base = match saves.load_world(SERVER_WORLD, version()).map_err(bad)? {
        Some(w) => {
            let laid = host.restore_world(&w);
            solvane_game::events::lay_craters(continent, host)?;
            println!(
                "The world goes on from {} ({laid} mobs still dead).",
                dir.display()
            );
            w
        }
        None => {
            println!("A new world, kept in {}.", dir.display());
            WorldSave::new(SERVER_WORLD, version(), now_s())
        }
    };
    let mut clock_s = base.clock_s;
    if clock_s <= 0.0 {
        let light = LightFile::load(&root().join("../data/looks/light.json")).map_err(bad)?;
        let hour = light.region(&area.biome.id).map_err(bad)?.hour;
        clock_s = rules.world.world_s_at(0, hour as f64);
    }
    Ok((
        Keep {
            saves,
            base,
            build: version().to_string(),
        },
        clock_s,
    ))
}

/// The game server, standalone, open to players: listed on gamehub and
/// introduced, listening on the UDP port.
fn open(
    rules: &'static Rules,
    args: &ServerArgs,
    host: &mut Host,
) -> EngineResult<solvane_game::game_server::GameServer> {
    let mut cfg = HubConfig::load(&root()).map_err(bad)?;
    if let Some(p) = args.port {
        cfg.game_port = p;
    }
    let mut options = net::host_options(rules, version(), front::WORLD, "a server");
    options.room_name = args.name.clone();
    let max = rules.session.party.max_players as usize;
    let mut server = solvane_game::game_server::GameServer::new(version(), max).standalone();
    server
        .open(host, &cfg, cfg.connect(&args.name), options)
        .map_err(bad)?;
    let port = server.port().unwrap_or(0);
    println!(
        "Open to players on UDP port {port} as \"{}\" (up to {max} players).",
        args.name
    );
    if port != cfg.game_port {
        println!(
            "Port {} was taken, so the server took {port}: forward that one on the router, or free {} and start again.",
            cfg.game_port, cfg.game_port
        );
    }
    Ok(server)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<ServerArgs, String> {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        ServerArgs::parse(&args).map(|a| a.expect("not --help"))
    }

    #[test]
    fn the_server_takes_the_five_xp_steps_of_the_title_and_no_other() {
        assert_eq!(parse(&[]).unwrap().xp, XpRate::Normal);
        for rate in XpRate::ALL {
            assert_eq!(
                parse(&["--xp", &rate.times().to_string()]).unwrap().xp,
                rate
            );
        }
        assert_eq!(parse(&["--xp", "x1.5"]).unwrap().xp, XpRate::Fast);
        for wrong in ["3", "0", "fast", "NaN"] {
            assert!(
                parse(&["--xp", wrong]).is_err_and(|e| e.contains("0.2, 0.6, 1, 1.5 or 2")),
                "{wrong}"
            );
        }
        assert!(parse(&["--xp"]).is_err());
    }

    #[test]
    fn the_server_takes_every_difficulty_and_monster_density_by_name() {
        let plain = parse(&[]).unwrap();
        assert_eq!(
            (plain.difficulty, plain.monsters),
            (Challenge::Normal, Population::Normal)
        );
        for mode in Challenge::ALL {
            assert_eq!(
                parse(&["--difficulty", mode.key()]).unwrap().difficulty,
                mode
            );
        }
        for density in Population::ALL {
            assert_eq!(
                parse(&["--monsters", density.key()]).unwrap().monsters,
                density
            );
        }
        assert!(parse(&["--difficulty", "easy"])
            .is_err_and(|e| e.contains("story, normal, veteran, hard or legend")));
        assert!(parse(&["--monsters", "many"]).is_err_and(|e| e.contains("low, normal or high")));
    }

    /// The launcher's window (`server_launcher/choices.json`) offers what the
    /// server takes: every step once, in order, and the same defaults.
    #[test]
    fn the_launcher_offers_exactly_what_the_server_takes() {
        #[derive(serde::Deserialize)]
        struct Setting {
            option: String,
            default: String,
            choices: Vec<Choice>,
        }
        #[derive(serde::Deserialize)]
        struct Choice {
            value: String,
            text: String,
        }
        let settings: Vec<Setting> =
            serde_json::from_str(include_str!("../../server_launcher/choices.json")).unwrap();
        let took = |option: &str| -> Vec<ServerArgs> {
            let s = settings
                .iter()
                .find(|s| s.option == option)
                .unwrap_or_else(|| panic!("no {option}"));
            // The default first, then every choice.
            [&s.default]
                .into_iter()
                .chain(s.choices.iter().map(|c| &c.value))
                .map(|v| parse(&[option, v]).unwrap())
                .collect()
        };
        assert_eq!(settings.len(), 3);
        // It describes the difficulties in the rules' own words.
        let combat: serde_json::Value =
            serde_json::from_str(include_str!("../../data/combat.json")).unwrap();
        for s in settings.iter().filter(|s| s.option == "--difficulty") {
            for c in &s.choices {
                assert_eq!(
                    combat["difficulty"][&c.value]["description"], c.text,
                    "{}",
                    c.value
                );
            }
        }
        assert_eq!(
            took("--difficulty")
                .iter()
                .map(|a| a.difficulty)
                .collect::<Vec<_>>(),
            [&[Challenge::Normal], &Challenge::ALL[..]].concat()
        );
        assert_eq!(
            took("--monsters")
                .iter()
                .map(|a| a.monsters)
                .collect::<Vec<_>>(),
            [&[Population::Normal], &Population::ALL[..]].concat()
        );
        assert_eq!(
            took("--xp").iter().map(|a| a.xp).collect::<Vec<_>>(),
            [&[XpRate::Normal], &XpRate::ALL[..]].concat()
        );
    }
}
