# Roads with owners

Every road of the map belongs to somebody, by stretches, or to nobody (principle 5). All of it is data:
`data/world/veridia/roads.json`.

| Field | What it says |
| --- | --- |
| `roads.<id>.stretches` | From the first point of the road's line to the last: `owner` (a faction or `nobody`), `to` (where the stretch ends; the nearest point of the road counts), `ends_at` (`post`, `banner` or `bridge`). The last one has only its owner |
| `owners.<faction>` | `sign`: what the signposts call them. `guards`: the two of a pair, creatures of that faction (`data/bestiary.json`), at home in every region they walk |
| `foes.<region>` | Who falls upon the guards there: the first `[creature, how many]` whose levels fit |
| `walk` | The same for all: a pair for how much road, how far off they fight, levels above the land, how far the wild keeps off, how often there is trouble |

## How it plays

- **Pairs.** A road is cut where nobody can walk it (towns, bridges, lava, a dungeon's mouth, the Circle of Nations), and each part of 350 m or more has a pair for about
  every 1.5 km. They walk it out and back. Where they are follows from the world's clock, whether anybody is near or not. At low
  density every second pair is missing; at high density long parts have two.
- **What they fight.** Every monster and outlaw within 25 m of the road, and enemies of their faction. Then they go back to it.
- **How they meet a player.** By standing, like a town's watch: friends are helped or let be, enemies are attacked. An enemy can go beside
  the road, out of their sight.
- **The wild keeps off.** No round of a camp or a pack comes within 35 m of a road with guards, unless it is the owner's own people. A road
  without guards is crossed like any other land. War parties (`patrol.road` in a camp's recipe) still use roads: they are raiders.
  Not held by it: the story's own groups (`story_life.json`, set down by hand) and what goes round a start town in a wide ring.
- **At night** one of the pair has a lantern (`game/src/lantern.rs`). Any camp gets one with `"lantern": true` in its recipe
  (`data/areas/camps/<id>.json`): the first of the group carries it, so it must be a humanoid.
- **Where the owner changes** stands a signpost: whose road, which way, for how far. At a `banner` their flags stand there too.
- **Trouble.** The clock is cut into turns of 40 minutes. In 8 of 100 turns of a beat one finds the pair in a fight with raiders, and
  in a third of those dead on the road. The same for everybody, at another spot each time. Dead guards leave nothing and give nothing.

## Where it is

`areas/src/life/roads.rs` (the file, the pairs, their foes), `areas/src/pockets/borders.rs` (signposts and flags),
`game/src/host_roads.rs` (where they are, trouble), `Camp::is_watch` and `watch_notice` (whom they fight, shared with the towns' guards).
Nothing of it is saved: it all follows from the clock. A guest is told which mobs are a watch and which has a lantern (`MobNet`).
