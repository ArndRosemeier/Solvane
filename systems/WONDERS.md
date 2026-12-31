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
  - `motes`: drifting dust, falling spore snow or rising spark-streak cinders (`velocity`,
    `size_m`, `streak`, `lifetime_s`, `glow`).
  - `daylight_shaft`: angled ceiling sky-crack mesh + downward spotlight + volumetric haze
    (keeps `MIN_COVER_M = 8.0` intact).
  - `shallow_pool`: clipped walkable glassy floor sheet, optionally with a shimmering inverted
    `phantom_stars` custom material.
  - `mist`: local volumetric ground mist or haze (`LocalFog`).
  - `wall_props`: wall-anchored `.glb` props along `rock_near` arcs with optional soft lamps
    (preserving 3.2 m center/tunnel clearance).
  - `root_vault`: 6–8 floor-to-ceiling ribbed root arches (`fx_roots::root_mesh`), hanging ivy
    (`IvyGrowth::hang`) and optional root-plate bases keeping the central combat floor open.
  - `wall_murals`: glowing Silver Concord geometric astrolabe & star-map decals projected onto
    curved apse walls (`Decal`).
  - `thermal_vent`: breathing `FxVolume` (`Shimmer` + `Glow`) pulsed on a slow ~10 s `sin(t)`
    cycle.
  - `sound`: spatial ambient loop or chime registered into `Sounds` (`data/sounds.json`).
- **places**: id, name, kind, `dungeon` (a `data/dungeons` or `hollows.json` id), `chamber`
  (a chamber piece), optional site-specific `about`, `vent_light` (what its breathing vent lights here, instead of the kind's `light`), and optional `suppress_braziers` (data-driven
  chamber brazier suppression for dark/cool Wonder rooms). Spots inside a chamber are fractions
  of its half extents in the chamber's own frame. Walls, floors and roofs come from the carved
  rock (`Warren::open`), never from nominal sizes, so a re-carve moves the wonders with the walls.

## In the game

- `game/src/wonders.rs`: `prepare_with_props` builds every mesh and decodes `.glb` props on a
  worker thread while the land loads. `Wonders::spawn` hands them over behind the loading screen,
  together with the dungeons. `Wonders::update` steps living lights, thermal vents and 70 m
  sleep culling for distant lamps, particles, local fogs and vents, and `in_sight` reports a
  wonder when it comes into view.
- Finding one marks it on the map (ink symbol `ui/img/map/wonder.webp`, `Charting::mark_found`)
  and writes it into the **Wonders of Veridia** book (`wonders_ui.rs`, key U, top bar button,
  paginated left index for 12+ wonders). The page has an ink plate (`ui/img/wonders/<kind>.webp`)
  and the site's field note. Finding one also gives its xp once (`Host::discover_with_xp`; the
  id stays in `kit.discovered`, which is saved). Unfound wonders show in the book as "An unknown
  wonder" with the dungeon they hide in.
- Engine draws them: `living_lights` (LivingLights, Swarm, GlowCeiling), `minerals`
  (grow_veins, vein_material, geode, crystal_cluster), `local_fog`, `fx_volumes`, `decals`,
  `fx_roots`, and `vegetation::IvyGrowth`.
- Reports: `wonders`, `wonders_found`, `wonder_lights_awake`, `wonder_lamps`.

## Starter Hollows & Delves

All eight Starter Hollows (`data/world/veridia/hollows.json`) carry a named Wonder in `data/wonders.json`:
Saltwick Cut (*The Brine-Glass Skylight*), Bellkeeper's Rest (*The Drowned Belfry*), Briarjaw
Hollow (*The Lantern-Cap Fall*), The Copper Lode (*The Singing Seam*), Silkroot Grotto (*The
Dew-Bell Canopy*), Greybough Deep (*The Heart-Root Vault*), The Ash Vault (*The Concord
Astrolabe*), and Emberweb Rift (*The Cinder-Loom*), alongside the three Gnollcrag Wonders and
Duskhollow Keep's *The Last Reins*.

## More kinds to make

A fallen moon shard in star-ash (star-ash weather belongs to neon: coordinate first), a petrified
giant, a sleeping gentle giant, and wisps over the fens at night on the open land.
