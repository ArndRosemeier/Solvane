# Wonders

Arnd (2026-12-11): people should *want* to go to dungeons and delves for what they see, not only
for the loot. Every delve and every dungeon wing gets at least one wonder, and the best sit
off the main path.

## Data

`data/wonders.json` (checked by `WondersFile::load` at start; parts laid out by
`wonders::prepare`, which the test `wonders_lay_out_in_their_dungeons` runs on every wonder):

- **kinds**: name, the book's page (`about`), `xp` (once), `found_m` (seen within this
  distance with a clear line through the air), and `parts`:
  - `jellies`: glow-jellies (core and skin colour, count, how many carry a lamp, size, reach,
    height over the floor). They drift, pulse and light the rock they pass.
  - `wisps`: warm lights over water or floor. They shy from people, and with `lead_to`, one
    drifts off to a spot when someone comes near (a hidden alcove).
  - `glow_worms`: a roof of tiny blue lights with silk threads, laid over the chamber by
    `spacing_m` and `area`.
  - `veins`: braided glowing seams that branch across the walls with a pulse running along
    them.
  - `geodes`, `crystals`: broken geodes and crystal clusters on the floor near the walls,
    each with a soft lamp.
  - `motes`: slow glowing dust.
- **places**: id, name, kind, `dungeon` (a `data/dungeons` id) and `chamber` (a chamber
  piece). Spots inside a chamber are fractions of its half extents in the chamber's own
  frame. Walls, floors and roofs come from the carved rock (`Warren::open`), never from the
  nominal sizes, so a re-carve moves the wonders with the walls.

## In the game

- `game/src/wonders.rs`: `prepare` builds every mesh on a worker thread while the land loads.
  `Wonders::spawn` hands them over behind the loading screen, together with the dungeons.
  `Wonders::update` steps the living lights near the player (swarms more than 70 m away
  sleep and drop their lamps), and `in_sight` reports a wonder when it comes into view.
- Finding one marks it on the map (ink symbol `ui/img/map/wonder.webp`, `Charting::mark_found`)
  and writes it into the **Wonders of Veridia** book (`wonders_ui.rs`, key U, top bar
  button). The page has an ink plate (`ui/img/wonders/<kind>.webp`) and the text. Finding one
  also gives its xp once (`Host::discover_with_xp`; the id stays in `kit.discovered`, which is
  saved). Unfound wonders show in the book as "An unknown wonder" with the dungeon they hide in.
- Engine draws them: `living_lights` (LivingLights, Swarm, GlowCeiling) and `minerals`
  (grow_veins, vein_material, geode, crystal_cluster). Engine 0.273, example `glow_cave`.
- Reports: `wonders`, `wonders_found`, `wonder_lights_awake`, `wonder_lamps`.

## Delves

A delve is a Warren made from a recipe (dungeon thread). Its recipe names a wonder kind and a
chamber, and adds a place to the list the game prepares. The parts lay themselves out from
that delve's rock.

## More kinds to make

Crystal grotto with a daylight shaft and a turquoise pool, fungal hall with spore snow,
Concord star-map murals, a fallen moon shard in star-ash (star-ash weather belongs to neon:
coordinate first), singing crystal columns, a mirror pool of stars that aren't there, a
breathing cave mouth, a petrified giant, a sleeping gentle giant, a root cathedral, and wisps
over the fens at night on the open land.
