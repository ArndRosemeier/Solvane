# Waiting under the roof (`hangs`)

A mob clings under the roof of a cave, threads that glitter hang below it, and it drops when
somebody comes near. Made for spiders; anything that can cling may use it.

## In a dungeon's file

In `data/encounters/<place>.json`, on the mob:

```json
{ "creature": "tunnel_weaver", "level": 3, "at": [0.0, 0.0], "yaw_deg": 90.0, "hangs": 6.5 }
```

- `at` is the spot on the **floor** under it, as for every mob. The game finds the roof over it.
- `hangs` is how near (m, 2 to 12) a visitor comes before it lets go. 6 to 7: it lands ahead of the
  player. 3: close by. The first one of a place should land ahead, so that everybody sees once what
  the threads mean.
- At most two of a camp hang. The camp needs `y` and has no patrol. Others of the same camp may
  stand on the floor.
- `from` (any mob, hung or not) is the lowest monster density at which it is there: `"high"`. So the
  lever adds spiders in new spots, not a bigger fight in the old ones.

## What happens

- **It can be seen.** The threads hang down to just over head height and sparkle, for everybody and
  from the first moment. Only its name, its mark on the map and the word of a sharp-eyed companion
  wait for Cunning (`perception.json` `bodies.hanging`), as for every lurker.
- It lets go for a visitor within `hangs`, for a shot, and for harm of any kind. Sneaking and hiding
  bring one nearer, by the same share as on the floor.
- The fall takes 0.8 s with its sound, and it needs 0.7 s more before it strikes
  (`ai.json` `hangs`).
- While two foes are busy with a visitor (`at_once`), the next ones stay up. A mob of another
  camp under the roof is not called along.
- With nobody within 14 m for 6 s it climbs up again. A camp that wakes starts under the roof.

## On a rope

A mob whose creature or family `ai.json` `hangs.on_a_rope` names (now `skeleton`) hangs upright and still from a rope round its middle, and has
no threads: the rope and the body show where it is. It falls feet first. The rest is the same. In use: the Sea-Cliff Roosts.

## Standing on the ceiling

For a mob with a tag that `ai.json` `hangs.upside_down` names (now `planar`: outsiders) the roof is the floor. It stands up there head down,
with no thread and no rope, so its own light and shape must give it away: put it where one looks up anyway, among things that also stand on the
ceiling. The rest is the same. In use: the refectory of [the Sheared Spire](sheared-spire.md).

## It comes back

`hangs` can name further roofs. One that hangs there breaks off when it is hurt and flies on to the next:

```json
"hangs": { "near": 9.0, "then": [
  { "at": [-1129.8, 5273.8], "y": 11.27, "near": 8.0, "yaw_deg": 100.0 },
  { "at": [-1087.4, 5299.2], "y": 11.27, "near": 9.0, "yaw_deg": 330.0 } ] }
```

- `at` of a further roof is in the **world**, not from the camp's middle; `y` is the floor under it.
- Its health is shared out over the places: with two further roofs it leaves the first at two thirds and the second at one third. The
  wounds stay (`Fight::keep_wounds`). At the last one it fights to the end.
- It is alone in its camp, and it needs a way it can walk from each place to the next, as for every mob that goes home.
- Dead, it starts at the first place again.
- The player is told in a line that it *breaks off, and is gone into the dark*. The next place should lie on the way on.

In use: Saar in [the Sunken Lens](the_sunken_lens.md).

## In the open

A group of the open land can wait on silk as well: a line in its recipe (`data/areas/camps/<id>.json`), with no patrol, no site and at most two mobs.

```json
"mobs": [{"creature": "bough_weaver", "count": [1, 1], "silk": {"near_m": 5.5, "high_m": 6.0}}]
```

It hangs head down `high_m` (4 to 12) over the ground on a thread from a crown, and beside it hangs what it has caught, wrapped up. The threads are its sign: they glint,
and one sees them from far off. Everything else is as under a roof. So that there is a crown over it, its habitat says `"giant_m": 25`: only that near to one of the
region's giant trees. A hidden threat like any other: far apart, off the roads ([principles of the open land](../overland/PRINCIPLES.md)). `vael_silk_waiter` near Vael-Root is the example.

## Where lamps burn low

A creature with a tag that `ai.json` `hangs.fire_eaters` names (now `dragonkin`) hangs by its feet like a bat, cinders fall from it, and
every lamp that flickers within `lamps_m` burns at `waits` of its strength, at `fights` while it is down (`bodies/lamps_low.rs`). So the
dark says where it is. Give the lamps of such a place a flicker of 0.3 or more, and put them where the player comes in, not under the beast.

## Where it may hang

The roof there is 4.2 to 16 m over the floor and does not fall more than a metre within the body's reach.
The slow test `dungeon_camps_stand_on_floors` (`DUNGEON=<id>`) checks that in the carved cave:

    DUNGEON=<id> cargo test -p solvane_game --lib dungeon_camps_stand_on_floors -- --ignored

Where is it level enough? This prints the roof over a room as numbers, `*` where one can hang:

    cargo run --release -p solvane_areas --example roofs -- <id> <x> <floor y> <z> <half wide> <half long>

Look at it with the viewer; `GNOLL_DROP=0.4` shows them on the way down:

    WARREN_ID=<id> GNOLL_MOBS=<camp> GNOLL_VIEW=here GNOLL_EYE=x,y,z GNOLL_LOOK=x,y,z ...

Stand where the player walks in: the threads must cross the open part of the view, against dark rock.

## In the code

`game/src/host_hangs.rs` decides (up or down, who lets go), `game/src/bodies/hangs.rs` draws (the
body, the fall, the threads). A guest gets one flag per mob and works out the rest.
