# Rot that creeps over the floor (`creeps`)

A knot of rot sits on the floor. While somebody is near, rot spreads out of it, one slow step after the other. Whoever stands in it is hurt a little and all the time, and what the rot has taken is mended by it. Break the knot, and the rot goes. First used in the [Star-Circle Barrow](star_circle_barrow.md).

## In a dungeon's file

In `data/encounters/<place>.json`, a [nest](nests.md) from which nobody comes:

```json
{"id": "barrow_knot_sour", "name": "Rot knot", "source": "rot_knot", "level": 29,
 "at": [3809.4, 44.2, 584.6], "yaw_deg": 0, "wakes_m": 14, "creeps": [2, 5]}
```

- **`creeps`**: how far it reaches at first and in the end (m), 1 to 9. In a room of 16 m, 5 leaves enough floor; 9 is for a hall.
- **`wakes_m`**: it creeps while somebody is within this and nothing is in between. With nobody near it draws back the way it came.
- **`from`**: more knots at a higher density, never faster rot.
- `broods` can stay away. With them it is a nest whose floor rots as well.
- Another source than `rot_knot` creeps too, with the same rot.

How fast (`step_m` every `every_s`), how long the next ring is shown before it hurts (`warns_s`), how much it hurts (`inside`, a share of the visitor's health a second: a knot has no strength of its own, and a blow smaller than what one heals at rest would be none) and how much it mends and whom (`mends`, `mends_tags`: treants) stand in `data/ai.json` under `nests.creeps`, once for all places.

## What makes it fair

- The first one is alone, or beside one enemy, in a room with a clear way back.
- A knot can be reached without crossing its own rot for long: it can be shot, it is weak to fire and to blades, and it does not fight.
- Keep knots 2 m off the rounds of a crew, and off the only way through.
- In a boss's room put them where a visitor can see them from outside. Whoever prepares has an easier fight.

## In the code

`game/src/host_nests/creep.rs` lets it spread, draw back and mend; the patch on the floor is an ordinary ground effect of the kind `rot` (`Fight::spread_ground`, `game/assets/fx/ground_rot.json`). A boss can lay the same rot with `"ground": {"kind": "rot", ...}` in an ability. The model is made by `tools/creatures/rot_knot.py`.
