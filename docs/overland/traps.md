# Pits, snares and ambushes in the open

How a region gets them. Why there are few, and what they owe the player: [the principles](PRINCIPLES.md).

**State:** pits, snares, ambushes and broken carts work, for guests too. Nobody has played them yet. To come: smugglers by night.

## In the region's file

`data/world/veridia/regions/<id>.json`:

```json
"traps": [
  { "kind": "pit", "owner": "cliff_bandit_lurkers", "per_km2": 0.4 }
],
"ambushes": [
  { "stage": "felled_tree", "recipe": "cliff_bandit_ambush", "per_km2": 0.3,
    "at": [{ "place": "contraband_cove", "offset_m": [210, -100] }] }
]
```

- `kind`: `pit` or `snare`. `owner` is the camp recipe of its people, one that stays at home (no `patrol`). Camps of theirs that
  stand in the region anyway get the traps first, one each. If there are too few, new camps come, each with its trap.
- `stage`: what lies by the road: `felled_tree`, `dead_horse`, `chest`, `broken_cart`. `recipe`: who waits, one or two and never more.
- `per_km2` is per km² of the region's land. All lines of a region together stay at 2 or below.
- `at` puts one at a spot you choose, east and south of a place's pin. If it can't be there the game doesn't load, and says why.
- `honest` on a line of broken carts: the share of them (0 to 1) that are a trader's, with nobody there and a chest among the load.
- `active` on an ambush: the times at which it is out, as for camps.

## What the planner sees to

- Nothing hidden within 300 m of anything else hidden; two ambushes by one road at least 1 km apart.
- Nothing where newcomers hunt (the bands of a start town's ring with creatures up to level 2).
- A trap lies 40 to 110 m from its camp, on the side people come from: off roads, away from water, walls, rock, caves and other camps, on
  gentle ground.
- An ambush lies beside a road that no guards walk, 45 m from any other camp. Where the roads have no room it lies beside the straight way from one
  place to the next.

## What the player meets

- **A pit** is a real hole in the land under a mat of branches and leaves. The mat is a little paler and flatter than the ground, branch ends
  stick out at its rim, and a bank of fresh earth lies on one side: everybody can see that. Whoever has the cunning sees it marked from up to
  6 m. A click pulls the cover off. Falling in costs 15% of full health and never kills somebody healthy; six seconds until one climbs out; a
  rider is thrown. Two of the camp come, nobody else.
- **A snare** holds the foot for three seconds. Marked from up to 4 m; a click cuts it.
- **Once sprung** it stays so while anybody is within 120 m, and is laid out again after that. An open pit hurts nobody.
- **Enemies** who chase somebody fall in too. The owners know the way round.
- **Those who wait** crouch behind bushes to both sides of what lies there. Whoever has the cunning sees them from up to 9 m, and they
  spring up at 6 m or when they are hurt, and need 0.9 s before they strike. When nobody is left they go back. No bird sings within 45 m.
- **The broken cart** gives itself away by its wheel: the spokes are sawn through, all at the same length. An honest one has
  splintered spokes, nobody behind the bush, and a chest one may open in peace.

The numbers: `traps` and `hangs` in `data/ai.json`, `bodies.hanging` in `data/perception.json`. The rules: `game/src/host_traps.rs`, and
`lies` in `game/src/host_hangs.rs`. The looks: `game/src/dungeon/delves/traps.rs` and `ambush.rs`; see them with `SIGHT=traps` and
`SIGHT=ambushes` ([pictures](../../calibration/traps/README.md)).

With few enemies (density low) some of the camps are not there: then nobody comes to a pit, or what lies by the road is just that. With
many there are no more than usual.

What is sprung is kept in the save and reaches guests like the doors that stand open. A save from before has nothing sprung.

## See what came of it

`HIDDEN=1 cargo test -p solvane_game --test world_life -- --ignored --nocapture hidden_threats` prints every one with its place, its
people and their level, and for each line that got fewer than it asked for, the reasons.
