# Pits, snares, webs, ambushes and smugglers in the open

How a region gets them. Why there are few, and what they owe the player: [the principles](PRINCIPLES.md).

**State:** everything here works, for guests and in saves too (proved by tests). Nobody has played it yet.

## In the region's file

`data/world/veridia/regions/<id>.json`:

```json
"traps": [
  { "kind": "pit", "owner": "cliff_bandit_lurkers", "per_km2": 0.4 }
],
"ambushes": [
  { "stage": "felled_tree", "recipe": "cliff_bandit_ambush", "per_km2": 0.3,
    "at": [{ "place": "contraband_cove", "offset_m": [210, -100] }] }
],
"smugglers": [
  { "recipe": "cove_smugglers", "trail": "cove_crate", "from": [-2193, 3380],
    "load": "assets/props/pockets/prop_crate.glb", "idle": 1 }
]
```

- `kind`: `pit`, `snare` or `web` (its owner is a camp of spiders). `owner` is the camp recipe of its people, one that stays at home (no `patrol`). Camps of theirs that
  stand in the region anyway get the traps first, one each. If there are too few, new camps come, each with its trap.
- `stage`: what lies by the road: `felled_tree`, `dead_horse`, `chest`, `broken_cart`. `recipe`: who waits, one or two and never more.
- `per_km2` is per km² of the region's land. All lines of a region together stay at 2 or below.
- `at` puts one at a spot you choose, east and south of a place's pin. If it can't be there the game doesn't load, and says why.
- `honest` on a line of broken carts: the share of them (0 to 1) that are a trader's, with nobody there and a chest among the load.
- `active` on an ambush: the times at which it is out, as for camps.
- `smugglers`: who carries (`recipe`, one or two people with `"lantern": true` and no `patrol`), from which landing (`from`, x and z), what
  (`load`, a .glb), and to the ends of which [trail](trails.md) of the region that leads to something `buried` (`trail`). One end a night;
  `idle` is how often nobody comes, against 1 for each end. The game doesn't load when no way leads there on foot. Give the trail
  `fills_h` too, so that what was dug up is buried again.

## What the planner sees to

- Nothing hidden within 300 m of anything else hidden; two ambushes by one road at least 1 km apart.
- Nothing where newcomers hunt (the bands of a start town's ring with creatures up to level 2).
- A trap lies 40 to 110 m from its camp, on the side people come from: off roads, away from water, walls, rock, caves and other camps, on
  gentle ground.
- An ambush lies beside a road that no guards walk, 45 m from any other camp. Where the roads have no room it lies beside the straight way from one
  place to the next.

## What the player meets

- **A pit** is a real hole in the land under a mat. In a meadow the mat is grass cut long ago, a little yellower than what grows and lying
  flat; on bare or littered ground it is dead leaves and straw (the game picks by the ground at the pit). A few branch ends stick out at its
  rim, and a low bank of fresh earth lies on one side: everybody can see that, but one has to look twice. Whoever has the cunning sees it marked from up to
  6 m. A click pulls the cover off. Falling in costs 15% of full health and never kills somebody healthy; six seconds until one climbs out; a
  rider is thrown. Two of the camp come, nobody else.
- **A pit under snow**: where snow lies (`snow_lies` in `areas/src/continent.rs`) the same pit has a crust of snow for a lid. It has sunk a little, shows blue in its cracks, and what came out of the hole lies beside it as a white bank.
- **A snare** holds the foot for three seconds. Marked from up to 4 m; a click cuts it.
- **A web** hangs between two saplings, 2.4 m wide, in threads so fine that one hardly sees them. Marked from up to 4 m; a click cuts it. It
  holds for three seconds, and two of its spiders come. Its sign sits 8 to 14 m before it, on the side people come from: a pale dead
  stump with white moths on it. When somebody comes within 6 m, or clicks on it, they fly up and swarm to the web, and their dust lies on it:
  for 90 seconds everybody sees it, whatever their cunning. Then they come back, unless somebody still stands there. The planner gives every web
  its moths and keeps trees and bushes away from both.
- **Once sprung** it stays so while anybody is within 120 m, and is laid out again after that. An open pit hurts nobody.
- **Enemies** who chase somebody fall in too. The owners know the way round.
- **Those who wait** crouch behind bushes to both sides of what lies there. Whoever has the cunning sees them from up to 9 m, and they
  spring up at 6 m or when they are hurt, and need 0.9 s before they strike. When nobody is left they go back. No bird sings within 45 m.
- **The broken cart** gives itself away by its wheel: the spokes are sawn through, all at the same length. An honest one has
  splintered spokes, nobody behind the bush, and a chest one may open in peace.
- **Smugglers** walk from dusk to dawn between their landing and one of the places where they bury things, the crate on the first one's back
  on the way there. They stop and listen every 40 m or so, and wade brooks. The lantern shows them from afar. Whoever follows without
  being seen learns where to dig; whoever attacks finds the crate on the ground beside them, as with any crew that hauls.

The numbers: `traps` and `hangs` in `data/ai.json`, `bodies.hanging` in `data/perception.json`. The rules: `game/src/host_traps.rs`, and
`lies` in `game/src/host_hangs.rs`. The looks: `game/src/dungeon/delves/traps.rs`, `moths.rs` and `ambush.rs`; see them with `SIGHT=traps`,
`SIGHT=webs` and `SIGHT=ambushes` ([pictures](../../calibration/traps/README.md)).

With few enemies (density low) some of the camps are not there: then nobody comes to a pit, or what lies by the road is just that. With
many there are no more than usual.

What is sprung is kept in the save and reaches guests like the doors that stand open. A save from before has nothing sprung.

## See what came of it

`cargo test -p solvane_game --test world_life -- --ignored --nocapture smugglers_carry` prints the way of all smugglers.

`HIDDEN=1 cargo test -p solvane_game --test world_life -- --ignored --nocapture hidden_threats` prints every one where the game has it, with its
people and their level, and for each line that got fewer than it asked for, the reasons.
Ask again after any change to a region's camps: the spots move with them. (Lists from before 2026-12-31, 19:00 are of another plan than the game's.)
