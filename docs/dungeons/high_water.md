# Water that rises from time to time (`high_water`)

Every few minutes a bell strikes twice, and the canals of a place come up over their quays, stay there for half a minute and fall
again. At low water the quay is the quiet way under the bridge. At high water one swims there, and whoever lay on it gets up.

## In a dungeon's file

In `data/dungeons/<place>.json`:

```json
"high_water": {
  "pools": ["ferry_water", "grand_water"],
  "up_m": 1.45, "every_s": 150, "lasts_s": 46, "turns_s": 10, "warns_s": 8,
  "wings": ["Buried City"],
  "says": "Two strokes: high water. The canals rise, and what lies on the quays gets up.",
  "over": "The water falls back. The quays are dry."
}
```

- `pools` are pools of the same file. Their `level` is low water, `up_m` how far they rise.
- `every_s` is from one to the next, `lasts_s` how long one lasts with its rise and its fall (`turns_s` each), `warns_s` how long
  it is announced. At least 55 % of the time the water is low, or the game does not load.
- `wings` are the parts whose visitors hear the bell and read the lines.

## Carving a canal

- Three rooms inside each other: the hall with its streets, the quay some 4 m deeper, and the bed of the canal deeper still. An
  `arch` crosses it at the height of the streets, a ramp leads down to the quay.
- **Each hollow must hold its high water, too.** What leaves a quay has to rise over that level before it goes on, or the pool
  "runs on past its radius" (`warren_check <id>` says so). Two canals that a flooded passage joins would be one.
- Streets and bridges stay dry. The walks, the litter and the ways of foes are planned for low water.

## Who wakes with it

A nest with `"gets_up": true, "by_water": true` ([nests.md](nests.md)). Water one can stand in is waded by
whoever gets up. Never give them `"seabed": true`: such bottom dwellers notice only who swims under water, and let everybody walk past
(1.262 had it so). At high water a fight on a quay is worse than one on the bridge, at low water it is no fight at all: one
walks past, or strikes the sleepers down first.

## In the code

`areas/src/dungeon/high_water.rs` holds the rule: `HighWater::up` at a moment, and what asks for the water of now
(`Warren::water_beside`, `flooded_at`). `game/src/host_high_water.rs` sets the clock and tells visitors, `host_nests/water.rs` wakes
sleepers, and `game/src/dungeon/high_water.rs` draws the canals: Engine's still water keeps its level, so a worker makes a new sheet
for every centimetre and the main thread swaps it. Swimming follows the sheet. In the picture scene set `GNOLL_TIME` to a second at
which it is high (128 for the numbers above). First used in [the Buried City](underways_buried_city.md).
