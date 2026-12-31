# Lurkers: something swims under the pier

A big beast lives in a lake. It swims round its spots, one after the other, and at each the water swells into a dome, falls, and the beast comes up with its mouth open. Whoever still stands at the edge is bitten once and dragged in. Two steps back are enough.

A player who reads nothing learns it in one crossing: a wake ran up to the planks, the water stood up like a hill, and then it jumped. **Go to its home and it is there, and the water lies still.** Once it is dead, the lake is quiet.

## Put one down

In the `fittings` of `data/dungeons/<place>.json`:

```json
{"kind": "lurker", "id": "blackwater_lurker", "pool": "blackwater", "radius": 3, "every": 8,
 "spots": [[-1734, 3481.4], [-1742, 3474.6], [-1750, 3484.1]], "damage": 130, "foes": 180, "keeper": "uw_netbreaker"}
```

- **`pool`** is the water it lives in; `spots` are places in it (x and z), at least two. It snatches at them in this order and begins again. Put one beside each stretch of a pier, 1 to 1.5 m from its edge, so that `radius` (2 to 6 m) reaches over half of the planks and the other half is safe.
- **`every`** is its time for one spot, 8 s at least. It swims for the first part, the water swells for a quarter of it, the snatch is the last eighth. Two spots that follow each other may lie six metres apart for each second.
- **`damage`** is for the one bite; `foes` is what an enemy takes at that spot. About a tenth of a visitor's health: the drag into the water is the real danger, and the swim back to a ladder or a shore.
- **`keeper`** is the creature whose doing it is. It has to stand in some camp of the place, on a shore of the same water.

Give a place its first snatch where one can stand safely and look on: from a stone quay, at planks one has yet to walk.

## What it does for a fight

- It is quiet as soon as its keeper has a fight, is on its way home or is dead, and while anybody is within 24 m of the keeper's home. So nobody is bitten in the back during the fight with it.
- It strikes enemies too. An eft pulled out to the planks at the right moment is the lake's.

## How it works

`HazardKind::Lurker` (`areas/src/dungeon/lurker.rs`: where it is, how far the water swells, whom it strikes), read in `fittings.rs`. `game/src/host_lurker.rs` says when the keeper is out in the water. The host keeps it at home the whole time: only the body slides into the lake and comes ashore again (`game/src/bodies/dives.rs`), so guests of a party see the same. Wake, dome, and the beast as it comes up: `game/src/dungeon/delves/lurker.rs`. Sounds: `ambience/lurker_swells` and `ambience/lurker_snatches`.

Guards: `it_swims_swells_and_drags_whoever_stayed_into_the_water`, `it_snatches_once_and_drags_who_stays_at_the_edge`, `the_water_lies_still_while_it_fights_or_somebody_is_at_its_home`. Example: [Blackwater](underways_blackwater.md).

# Jetties

The planks one walks over the water are a crossing of kind `jetty` (`crossings` in the same file: `from`, `to`, `width_m`): old boards on piles that stand on the bed, with nothing at the sides that would keep one out of the water. Several in a row make a walk with corners, a wide one a platform for a hut. Drawn by `game/src/dungeon/landmarks/jetty.rs`. Lay the boards 0.5 to 0.7 m over the water, and give both ends a floor at the same height.
