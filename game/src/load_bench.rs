//! `solvane --load-bench`: loads a new character's world as an entry does,
//! without a window or a graphics card, and prints what took how long.
//! What the card adds (uploads, pipelines) is not in it.
//!
//! `solvane --starts` is the same for the check of main (tools/starts.py),
//! with one guard dressed instead of everybody: two minutes less.
use super::*;
use solvane_rules::save::{Body, Look, NewCharacter};

pub(super) fn run(rules: &'static Rules, everybody: bool) -> EngineResult<()> {
    use solvane_game::loading::timeline;
    let level = rules.character.races.get("human").ok_or_else(|| bad("no humans"))?;
    let look = Look {
        body: Body::F,
        height_m: (level.height_m[0] + level.height_m[1]) * 0.5,
        face_seed: 7,
        persona: Default::default(),
        face: Default::default(),
        skin_tone: 0.0,
        hair: String::new(),
        beard: String::new(),
        brows: String::new(),
        complexion: String::new(),
        hair_colour: None,
        eye_colour: None,
        skin_colour: None,
    };
    let who = NewCharacter {
        name: "Bencher".into(), people: "human".into(), class: "warrior".into(), deity: None,
        look, world: front::WORLD.into(), seed: 7,
    };
    let who = rules.new_character(&who, version(), 0).map_err(|e| bad(e.0))?;
    timeline::enter();
    let (prep, mut backstage) = prepare_whole(rules, Some(who), false, Coop::Solo, Population::default())?;
    let mut world = World::new();
    world.show_loading(solvane_game::loading::screen(&engine::prelude::UiSkin::load(root().join("ui/skin.json"))?, ""));
    let feet = prep.feet.ok_or_else(|| bad("no start"))?;
    backstage.open(&mut world, feet, 0., 0.)?;
    let mut stock = backstage.take_stock()?;
    let (mut worked, mut longest) = (0., 0f32);
    loop {
        let began = std::time::Instant::now();
        let done = backstage.step(&mut world, &mut stock.towns, &mut stock.dungeons)?;
        if backstage.land_stands() {
            world.tick_stream();
        }
        let took = began.elapsed().as_secs_f32();
        worked += took;
        longest = longest.max(took);
        if done {
            break;
        }
        if took < 0.001 {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    // The land in view, by the stream's own workers.
    world.look_first_person(feet, 0., 0.);
    let land = backstage.continent().clone();
    {
        let _timed = timeline::span("stream: the ground at the feet");
        while !world.stream().is_none_or(|s| s.ground_ready_at(feet)) {
            world.prepare_stream(0.05);
        }
    }
    {
        let _timed = timeline::span("stream: the whole view");
        while !world.stream().is_none_or(|s| s.is_ready()) {
            world.prepare_stream(0.2);
        }
    }
    built_sites(rules, &mut world, &land)?;
    if everybody {
        people(rules, &["cinderwick_town_guard", "undercroft_smuggler", "undercroft_lookout"])?;
        townsfolk(rules, &mut world, &stock.towns.map())?;
    } else {
        people(rules, &["cinderwick_town_guard"])?;
    }
    println!("{}main thread worked {worked:.2} s after the preparation, {longest:.2} s at most in one step", timeline::finish().1);
    solvane_game::shelf::ground::keep(&world, &land, feet);
    solvane_game::shelf::finish(std::time::Duration::from_secs(60));
    Ok(())
}

/// Of Engine's 512 materials so many at most are taken by a world just entered. The title, the
/// planes and whatever comes in on the way need some too.
const MATERIALS: usize = 256;

/// What a play puts into the world once its host stands: the Keep, Thornwall, Saint Veyn and the
/// fittings of every dungeon. No world loaded after these had asked for more than Engine holds.
fn built_sites(rules: &'static Rules, world: &mut World, land: &Arc<Continent>) -> EngineResult<()> {
    let _timed = solvane_game::loading::timeline::span("built sites");
    let BuiltPlans { veyn, thornwall, keep, delves } = built_plans(land)?;
    let host = Host::new(rules, solvane_game::host::OpenGround, "Nowhere", vec![]);
    veyn.spawn(world, &host)?;
    thornwall.spawn(world)?;
    keep.spawn(world, &host)?;
    delves.spawn(world, &host, &land.dungeons)?;
    let taken = world.custom_material_count();
    println!("{taken} custom materials of {MATERIALS} at most");
    if taken > MATERIALS {
        return Err(bad(format!("{taken} custom materials in a world just entered, {MATERIALS} at most: share one and vary it with set_material_param")));
    }
    Ok(())
}

/// The guards of Cinderwick and the smugglers under it, who stand near
/// where a new character arrives.
fn people(rules: &'static Rules, creatures: &[&str]) -> EngineResult<()> {
    use solvane_game::humanoids::{HumanoidSpec, Humanoids};
    let data = root().join("../data");
    let spec = HumanoidSpec::load(&data).map_err(bad)?;
    let book = solvane_game::clips::ClipBook::load(data.join("looks/clips.json")).map_err(|e| bad(e.to_string()))?;
    let items = solvane_game::items_look::ItemLooks::load(data.join("looks/items.json")).map_err(bad)?;
    let mut looks = solvane_game::encounters::CreatureLooks::load(&data.join("looks/creatures.json")).map_err(bad)?;
    spec.register(&mut looks);
    let mut models = CreatureModels { models: Default::default(), looks };
    let mut people = Humanoids::new(&root(), spec, book, items, rules);
    for creature in creatures {
        people.prepare(creature)?;
    }
    while people.busy() {
        people.tick(&mut models, 3)?;
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    Ok(())
}

/// The people with a function in Cinderwick.
fn townsfolk(rules: &'static Rules, world: &mut World, towns: &solvane_game::towns::MapTowns) -> EngineResult<()> {
    let quests = root().join("../data/world").join(&towns.world_map().id).join("quests.json");
    let book = QuestBook::load(quests, rules).map_err(bad)?;
    let mut folk = Folk::new(&root(), FolkSpec::load(&root()).map_err(bad)?, Arc::new(book)).map_err(bad)?;
    let town = "cinderwick";
    let planned = towns.plan_of(town).ok_or_else(|| bad("Cinderwick has no plan"))?;
    folk.dress_ahead(town, &planned, towns.world_map(), None).map_err(bad)?;
    while folk.dressing() {
        folk.tick(world, &[], false, &|_, _| 0.)?;
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    Ok(())
}
