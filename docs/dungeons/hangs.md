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
