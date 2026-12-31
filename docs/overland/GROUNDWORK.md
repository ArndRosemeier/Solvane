# The shared groundwork for the open land

Arnd, 2026-12-31: a swarm of agents makes all regions wild. This is what every region needs before that: eight work orders,
one agent each. Read [the principles](PRINCIPLES.md) first, then your order, then "Rules for all". Facts about the code are as
of 1.286 and come from reading it, not from running it: check them before you build on them.

**Shared or per region?** If a second region would need the same thing, it belongs here. **Nobody in this swarm reworks a
region.** Prove your piece in tests, and in Cinderwick's land, where all characters start, with one or two examples.

| | Work order | Needs | Its fields and files |
| --- | --- | --- | --- |
| A | Tracks and buried things | E for rain (later) | `trails` · `areas/src/life/trails.rs`, `host_trails.rs` |
| B | Pits, snares and ambushes | nothing | `traps`, `ambushes` · `areas/src/life/traps.rs`, `host_traps.rs` |
| C | Roads with owners | nothing | `data/world/veridia/roads.json` · `areas/src/life/roads.rs`, `host_roads.rs` |
| D | Places that change hands | nothing | `holders` · `areas/src/life/holders.rs`, `host_holders.rs` |
| E | Weather, night and vents | nothing | `data/ai.json` `weather`, `active` · `host_weather.rs`, `vents` |
| F | Beasts, carcasses and birds | nothing | `prey` in the habitats · `host_prey.rs`, `ambient.rs` |
| G | Pace, getting away, and something big | nothing | pace in `mobs.json`, `great` · `host_great.rs` |
| H | Measuring a walk, and files that don't collide | nothing | `sim/src/bin/region-walk.rs`, `data/areas/habitats/` |

All can start at once.

## Rules for all

- **First slice within the first hour or two:** the new field in the region file (`data/world/veridia/regions/<id>.json`, struct
  `RegionLife`, which refuses unknown fields), read and checked, with one example near Cinderwick. The agents of the regions can then write
  against it while you finish.
- **First look, then build.** `docs/SPINE.md` names the seams, above all "Camps, wars, world events and wilderness",
  "Dungeons" and "Fights and abilities". Much was built for dungeons this week and may work outside with little change:
  `Secret` and `Host::notices_m`, lurkers (`data/perception.json` `bodies.lurkers`), `Host::raise_alarm`, sweeps of a drake
  (`host_sweeps.rs`), hazard sites (`Host::install_hazard_site`), loads carried on a round (`hauls`). Extend it, and move
  what both need out of the dungeon part. No second version.
- `areas/src/life.rs` (2,757 lines) and `game/src/host.rs` are hotspots: new code goes into the child files named above, one call
  stays behind.
- **The land is streamed.** Open camps are planned per cell of 128 m on a worker (`areas/src/overland_cells.rs`) and dropped again when
  nobody is near. What you add comes and goes with its cell, is made off the main thread, and is the same for everybody from the
  world's seed and the clock. Save only what a player changed.
- **State reaches guests** (`host_view.rs`, `host_server.rs`) and old saves load. Say in your report how you proved each.
- **Low, normal and high density** (`Population`) change how many, never how large.
- **Start towns stay mild:** nothing hidden and nothing big in the inner band of a starter ring.
- **Numbers are data**, with a comment. Those below are first proposals.
- Fast tests stay under 100 ms. Merge in small steps with `tools/merge.py`, then its `check`. Work in the cloud, not on Arnd's PCs.
- A need outside your order goes to the agent who owns it. A design question goes to the thread "Discuss our dungeons in
  general".
- At the end: replace your order below by a few lines (what exists, how to use it, what nobody has played yet), add your row
  to docs/SPINE.md, and mend the principles where they are wrong.

## A. Tracks and buried things

- **A trail** has a maker (one of the region's creatures, or people), a number of them, a start, an end and a `cunning`: the fixed value
  from which one sees it at all. Whoever has less sees nothing, in no way. This differs on purpose from every other hidden thing.
- **To be seen on the ground:** prints of a few sorts (paw, claw, hoof, boot, a dragged thing, a slither), laid along the
  way as marks on the land, a few hundred metres long, clearer near the end. Only the player who may see them sees them, also in a
  group. Some makers leave other signs beside it: hair on a branch, dung, a broken twig, a drop of blood.
- **To be read:** near a print, one short line says who, how many, which way and how fresh. Close, not from afar.
- **Fresh and old:** a trail is there for some hours of the game's clock, then another one is. Rain washes prints away (order E tells you),
  snow keeps them.
- **Ends:** a rare named beast, up only while its trail is there (`rares.json`, `host_named.rs`); a lair; something buried
  (goods by `Rules::loot`, a new source if none fits), which one digs out at a clue everybody can see; a ledge, a hidden small place.
- Cunning by level and class: print what a level 5, 20 and 50 character of the lowest and the highest cunning class has, and propose three steps
  (easy, sharp, rare) from it. A thief should see at level 10 what a warrior sees at 30.
- Tracking skills of the classes (`senses` in `data/perception.json`) should help here too.

## B. Pits, snares and ambushes

- **A pit** belongs to a camp of people. It lies on the way to that camp, 40 to 150 m out, never on a road, a bridge or near water, and never
  where the fall leads into rock or a house. Covered with branches and leaves: an `Apparent` distance like any secret, never
  below 1.5 m, and its cover looks a little wrong to anybody who looks.
- **Falling in:** about 15% of one's health, never deadly for somebody healthy, then a few seconds to climb out. A rider is
  thrown. The noise calls the nearest pair of the camp (`Host::raise_alarm`), nobody else. An open pit stays open until nobody is near.
- **Enemies fall in too**, when they chase somebody across it. A player who sees a pit can use it. Its owners walk round it.
- **A snare** is the small one: a loop at a tree that holds the foot for a moment. For poachers.
- **An ambush** is staged: something lies in the way beside a road or a path (a felled tree, a dead horse, a chest in the open), and two
  lurkers wait beside it. Both are given away by something true: a boot under the bush, birds that don't sing. Whoever notices them first gets
  the first blow. `red_briar_ambush` today is two or three robbers in plain sight: make it the first real one.
- **The broken cart** is one of these stages, very rare: a real trader or robbers, and the wheel tells which.
- **Smugglers by night:** two or three with a lantern carry loads (`hauls`) from a landing to a store that is buried or hidden at a place
  order A can dig out. Whoever follows quietly learns where.
- **How often:** all hidden threats of a region together about one per km of path in the wild, never two within 300 m. The planner keeps
  this limit, not the agent of the region.
- One player alone: at most two attack at once.

## C. Roads with owners

- **Every road** in `map.json` (39) gets an owner by stretches, or nobody. A stretch ends at a mark one can see: a post, a banner, a bridge. Owners are factions
  (`data/factions.json`). First proposal by you, for all roads, from who lives there; region agents change it.
- **Guards** walk in pairs, about one pair for 1.5 km, a few levels above the land beside the road, with a lantern at night. They fight whatever
  hostile creature comes within about 25 m of the road, and go back to it.
- **They judge by standing** (`tiers` in `factions.json`), as town guards do: friends are left alone and can lead an enemy to them, enemies are attacked.
  An enemy of the owner can go beside the road out of their sight.
- **Starting characters** must not be hunted off the only road out of Cinderwick or their home town. Print a table of all ten peoples against
  all owners, and find where a new character has no way at all.
- Five patrols walk roads already (`patrol.road`): make them part of this.
- What roams the wild keeps off a guarded road (`avoids.road`), so that the road is really the quiet way.
- Sometimes a pair is dead, or in a fight when one comes by. Rare, and seen from afar.

## D. Places that change hands

First slice built: who is there, by day and by night ([holders](holders.md)). Still to come: what one sees of them from outside, and camp sites.

- **`holders`** on a place, a story pocket or a camp site: two to four groups by weight, each with the times it can be there (order E adds
  weather) and what one sees from outside when it is at home: smoke, a banner, webs, bones, a light, birds over it.
- **Who is there** follows from the world's seed and the day, by day and by night. It changes only while no player is near (the camp
  sleeps), so nobody ever sees a swap. Killed holders stay dead as today; the next change brings others.
- **Dressing** belongs to the holder: a small set for each kind of holder (people, the dead, beasts, spiders, drakes) that is laid
  out and taken away with it. Prepare it off the main thread.
- **Quests and stories win:** a place that a quest needs keeps its people as long as somebody in the group has that quest, and named ones never move out.
- **The wild itself moves on.** Measured near Cinderwick (order H): the same walk a day later meets 0 to 3% other groups, because only a few places have
  holders. So ordinary wild groups change with the day as well, without a line in any region's file: a group's spot has two or three sites and some of
  the kinds that its habitat allows there, and the world's clock draws. Aim at a third of the groups being other ones, or elsewhere, on the next day. As many
  groups as before, the same levels. Quest targets, named ones, story groups, held places and the start towns' inner bands stay where they are.
- **Nobody at home** is a result too, now and then, with what the last ones left behind.
- Levels follow the land, as for every camp.
- Print which places of all regions could use it (ruins, pockets, wells, camps that never change), as a start for the region agents.

## E. Weather, night and vents

The first slice is there: [WEATHER.md](WEATHER.md) says what exists and how to use it. Still open: camp fires and guards' lights seen from
afar, hot springs, gas and waves as vents, and nobody has played it yet.

- The weather is worked out from the clock and the place alone (`evaluate_at` in `game/src/weather.rs`), but only the picture uses it. Give
  the host the same answer, `Host::weather_at(pos)`, the same for guests and with the cheat menu's override.
- **Senses:** fog and heavy rain shorten the distance at which enemies notice somebody and at which players notice enemies (first proposal: thick fog
  0.6, heavy rain 0.75, snowfall 0.8). In rain a noise carries less far. Under a roof and below ground nothing changes.
- **Times:** `active` knows day, night, dawn and dusk. Add `fog`, `rain`, `storm`, `clear`, `snow`, alone and with an hour. Who comes with the
  fog appears far enough away and leaves when it lifts, never in front of somebody's eyes. First example: the mist wraiths near Cinderwick.
- **Light in the dark:** a lantern, a camp's fire and a guard's light are seen from far off by players. An enemy notices a lit player earlier
  at night (`light.lit_mult` in `ai.json` is 1.0 because of the dungeons: give the open land its own value).
- **Vents under the open sky:** steam, hot springs, gas, a gust on a cliff, waves over a causeway. The vents of the dungeons
  ([steam](../dungeons/steam.md)) as a field of the region file: on their own beat, seen before they come, and they hit enemies too. First example:
  Penny Springs.
- Tell order A when it rains hard enough to wash tracks away.

## F. Beasts, carcasses and birds

- **Who eats whom:** `prey` in a habitat entry. Now and then, when a player is near enough to see it and nobody fights, a hunter goes for one of
  its prey: other enemies, or wild animals (`game/src/wildlife.rs`). At most one hunt near a player at a time, one every few minutes. Those who die so give no experience and
  no loot of their own.
- **A carcass** lies there and draws the next eater: a wolf, a bear, crows. So does what the player kills, sometimes. The eater comes alone.
- **Circling birds** mark a carcass, and a camp's fresh dead, from several hundred metres. The flocks are drawn by `game/src/ambient.rs` and Engine's `critters`:
  add the circle there. In a cave land it may be bats, in snow ravens.
- **Birds fly up** from a wood or a field when somebody runs through: the player, or enemies on their round. A camp near the player's
  birds looks that way for a while (it notices from farther), so walking is quieter than running. Birds that rise elsewhere tell the player that
  somebody walks there. Not every time.
- **Two groups that fight:** eight `skirmish_*` recipes exist in the older regions. Make sure they are met now and then on an ordinary walk,
  and make it easy to add one for a region that has none: Cinderwick first.
- Everything only near players, few at a time, and nothing heavy on the main thread. The laptop NIGHTSTAR already spends 9 ms on wildlife in open
  land: measure before and after.

## G. Pace, getting away, and something big

**Built** (nobody has played it yet):

- **Pace per kind.** `paces` in `data/mobs.json`: trudging, heavy, steady, swift, pouncing. Each family names one, `pace` on a creature or boss of the bestiary overrides it.
- **Getting away.** Outdoors an enemy gives up by how far it ran from where the fight began (`gives_up_m` of its pace), if it was not hurt for 6 s. A pack fetches no other on the way and goes home past
  whoever only stands there. How far one runs with each kind behind one: `cargo test -p solvane_game --lib who_runs_far -- --nocapture`.
- **Riders.** A test sends one past wolves, a puma, lions, bandits and skeletons at 15 m.
- **Something big, now and then.** `great` in a region's file, a list of things that may cross its wild; the example is Cinderwick's:

  ```json
  "great": { "often": 0.25, "may": [
    { "id": "old_bellows", "what": "crosses", "who": ["old_bellows"], "weight": 2, "times": ["day", "dusk"] },
    { "id": "crab_march", "what": "crosses", "who": ["shore_crab", "shore_crab"], "weight": 1, "times": ["dawn", "night"], "apart_m": 2.0 } ] }
  ```

  `often` is the share of days that have one (at most 0.45), `who` one alone or a band of up to 16 in its order. At least two things, so that none comes twice in a row. Everybody in `who` must live in the
  region by the bestiary. It passes a player at 60 to 170 m, keeps to the region, off towns, farms and places, and off the ground right outside a start town. `great_things_find_their_way_from_most_places`
  (slow) prints a map of your region's room for them and whether they find a way.
  Near Cinderwick they do from 9 of 12 places.

- **Two that meet and fight:** `"what": "fights"` with `who` and their `foes` (the same kind of list). They come from the two ends of one way and meet beside a player. Both are the player's enemies too, but whoever
  strikes one of them down is let be by the other. Whoever is left walks on, wounded.
- **What comes up:** `"what": "comes_up"`. The ground knocks for seven seconds, faster and faster, then it breaks through 75 to 130 m from a player and walks off across the land. For creatures that
  live in the ground (`great_borer`, level 10 to 24). Out of the water nothing comes yet.
- **Felt before seen:** `treads` in `data/sounds.json` (a creature's own step, `shakes_m`), one line per great beast. Small trees do not sway: Engine has one wind for all of them.
- **What flies over:** built: `"what": "flies_over"`, one alone, whose look has an `aloft` clip (`great_drake` for any land of level 14 and up). Its shadow passes over
  somebody first; it comes down, once, on whoever stays in the open for four seconds, and leaves alone whoever is in a wood, under a rock or a roof, or hidden. A single tree does not hide
  anybody yet. `"round": {"place": "slag_tooth_roost", "m": 900}` keeps it to people near a place. Call it from the cheat menu ("Great beast").

## H. Measuring a walk, and files that don't collide

- **First, today: one file per habitat.** `data/areas/habitats.json` holds all entries in one file, and ten agents will edit it at once. Split it into
  `data/areas/habitats/<id>.json` with `solvane_base::files::read_folder`, as the enemies of the dungeons were. Tell the others when it is merged.
- **`region-walk <id>`** (a program in `sim/`, or in `game/` if the planner needs the land from there): twelve walks of ten minutes through a region, on its roads and straight across, by day and by night, at a chosen
  density, for a character of the region's level. Not a fight simulation: it says for each walk what one passes, at what distance one notices it, who notices one first, how many fights one
  cannot avoid on foot and mounted, how many at once, hidden threats, tracks for low, middle and high cunning, holders of places, and how much differs from the day
  before. A short page of text with the walks that break a principle at the top. Under two minutes. It uses the game's own planner, never a copy of its rules.
- As the others merge their parts, add them to it.
- **Every region at once:** `region-walk all` prints one line per region, so that dull and deadly ones stand out. Send that table to the thread
  "Discuss our dungeons in general" once it is there: it checks the order of the queue.
- **Fights:** `combat-sim --region <id>`, like `--dungeon`: every group of the region against every class alone.
